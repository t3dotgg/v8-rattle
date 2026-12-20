// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-wasm-unittest.cc

use crate::imports::{join, strcmp};
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_initialization::{V8, v8_wasm_memory_type};
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_promise::{Promise, Promise_PromiseState};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{
    CompiledWasmModule, OwnedBuffer, WasmMemoryObject, WasmModuleCompilation, WasmModuleObject,
    WasmModuleObject_CompileOptions, WasmModuleObject_CompileOptions_Builtins, WasmStreaming,
    WasmStreaming_ModuleCachingInterface,
};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_abaf9;
use crate::lib::__algorithm::ranges_equal::equal;
use crate::lib::__atomic::atomic::{__atomic_base_i32_0, atomic_i32};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__functional::identity::identity;
use crate::lib::__functional::ranges_operations::equal_to;
use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0976_40976, __Cr_unique_ptr_615f_5615f, __Cr_unique_ptr_66d9_266d9, __Cr_unique_ptr_997f_8997f,
    __Cr_unique_ptr_d0ba_ed0ba, __Cr_unique_ptr_f87d_bf87d, make_unique_T_712, make_unique_usize, unique_ptr_0e21,
    unique_ptr_10fc, unique_ptr_1868, unique_ptr_248f, unique_ptr_290b, unique_ptr_58f6, unique_ptr_70f3,
    unique_ptr_7742, unique_ptr_82f2, unique_ptr_8805, unique_ptr_8f2a, unique_ptr_WasmModuleCompilation,
    unique_ptr_b841, unique_ptr_const_u8_array, unique_ptr_d953, unique_ptr_d960, unique_ptr_f16e, unique_ptr_f770,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair_Local_Promise_45d0};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::variant::{__Cr_get_T_1393_0fdf7, __Cr_holds_alternative_T_1345_975eb, variant_5f3a};
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value};
use crate::src::base::logging::{
    CmpEQImpl_usize, CmpEQImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{base_VectorOf_T_256_28c37, base_Vector_d161b};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::wasm::streaming_decoder::StreamingDecoder_Finish_CachingInterface;
use crate::src::wasm::wasm_constants::{
    kCodeSectionCode, kExternRefCode, kExternalFunction, kExternalGlobal, kFunctionSectionCode, kI32Code, kI64Code,
    kImportSectionCode, kTypeSectionCode, kWasmFunctionTypeCode, kWasmMagic, kWasmVersion,
};
use crate::src::wasm::wasm_features::WasmEnabledFeatures;
use crate::src::wasm::wasm_module::GetImports;
use crate::src::wasm::wasm_opcodes::{kExprEnd, kExprI32Const};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_WasmModuleCompilation_0;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_string_view_ref_string_ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_usize_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ApiWasmTest;
use crate::test_::unittests::heap::heap_utils::InvokeMemoryReducingMajorGCs;
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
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

pub static wasm_streaming_callback_got_called: rt::Global<bool> = rt::Global::new(false);

pub static wasm_streaming_data_got_collected: rt::Global<bool> = rt::Global::new(false);

/// The bytes of a minimal WebAssembly module.
pub static kMinimalWasmModuleBytes: rt::Const<[u8; 8]> = rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest),
    pub delete: unsafe fn(*mut ApiWasmTest),
    pub SetUp: unsafe fn(*mut ApiWasmTest),
    pub TearDown: unsafe fn(*mut ApiWasmTest),
    pub TestBody: unsafe fn(*mut ApiWasmTest),
    pub Setup: unsafe fn(*mut ApiWasmTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_VTABLE: rt::Const<(rt::VTable<ApiWasmTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_vtable {
        destroy: ApiWasmTest::dtor,
        delete: |p0| unsafe {
            ApiWasmTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const ApiWasmTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn TestWasmStreaming(
        this: *mut Self,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        expected_state: Promise_PromiseState,
    ) {
        Isolate::SetWasmStreamingCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            callback,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Call {WebAssembly.compileStreaming} with {null} as parameter. The
        // parameter is only really processed by the embedder, so for this test the
        // value is irrelevant.
        let promise = Local::<Promise>::v8_Cast_T_416_d5435::<Value>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"WebAssembly.compileStreaming(null)".as_ptr(),
        ));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            expected_state,
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_state == promise->State()");
    }

    #[inline]
    pub unsafe fn FinishModuleCompilation(
        this: *mut Self,
        compilation: *mut WasmModuleCompilation,
        bytes: __Cr_span_af3c9<u8, *const u8>,
    ) -> Local<WasmModuleObject> {
        WasmModuleCompilation::OnBytesReceived(compilation, bytes.data(), bytes.size());
        // The resolution callback runs within a separate task with its own
        // HandleScope, so persist the result in a Global.
        let mut module_object = Global::<WasmModuleObject>::new();
        let _module_object = rt::guard(&raw mut module_object);
        {
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>);
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>);
            WasmModuleCompilation::Finish(
                compilation,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    *t_2.p() = __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57();
                    t_2.live()
                },
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_ctor_Lambda_void_Lambda_647_d1cbe(t_1.p(), ApiWasmTest_FinishModuleCompilation_Lambda { this_: this, module_object: &raw mut module_object });
                    t_1.live()
                },
            );
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::check!(!module_object.base.base.IsEmpty(), V8_Fatal, c"!module_object.IsEmpty()");
        PersistentBase::<WasmModuleObject>::Get(
            &raw const module_object.base,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_FinishModuleCompilation_Lambda {
    pub this_: *mut ApiWasmTest,
    pub module_object: *mut Global<WasmModuleObject>,
}

impl ApiWasmTest_FinishModuleCompilation_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module_or_error: variant_5f3a) {
        rt::check!(
            __Cr_holds_alternative_T_1345_975eb::<Local<WasmModuleObject>, Local<Value>, 0>(module_or_error),
            V8_Fatal,
            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
        );
        PersistentBase::<WasmModuleObject>::v8_Reset_Isolate_ptr_T_465_379b9(
            (*this).module_object as *mut PersistentBase<WasmModuleObject>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            __Cr_get_T_1393_0fdf7::<Local<WasmModuleObject>, Local<Value>>(&raw mut module_or_error),
        );
    }
}

pub unsafe fn WasmStreamingTestFinalizer(data: *const WeakCallbackInfo<(), rt::c_void>) {
    rt::check!(!*wasm_streaming_data_got_collected.p(), V8_Fatal, c"!wasm_streaming_data_got_collected");
    *wasm_streaming_data_got_collected.p() = true;
    GlobalHandles::Destroy(WeakCallbackInfo::<(), rt::c_void>::GetParameter(data) as *mut usize);
}

pub unsafe fn WasmStreamingCallbackTestCallbackIsCalled(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    rt::check!(!*wasm_streaming_callback_got_called.p(), V8_Fatal, c"!wasm_streaming_callback_got_called");
    *wasm_streaming_callback_got_called.p() = true;
    let global_handle = GlobalHandles::Create_Tagged_Object(
        crate::src::execution::isolate::Isolate::global_handles(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
            as *const crate::src::execution::isolate::Isolate),
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Data>::op_deref(&FunctionCallbackInfo::<Value>::DataV2::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            false,
        )
        .internal_op_deref_const_1a7e3(),
    );
    GlobalHandles::MakeWeak_usize_ptr(
        global_handle.base.location(),
        global_handle.base.location() as *mut rt::c_void,
        Some(WasmStreamingTestFinalizer),
        weak_callback_type::kParameter,
    );
}

pub unsafe fn WasmStreamingCallbackTestFinishWithSuccess(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let mut streaming = WasmStreaming::Unpack(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _streaming = rt::guard(&raw mut streaming);
    WasmStreaming::OnBytesReceived(
        streaming.op_arrow(),
        kMinimalWasmModuleBytes.p() as *const u8,
        rt::len(kMinimalWasmModuleBytes.p()),
    );
    WasmStreaming::Finish(
        streaming.op_arrow(),
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57(),
        )
        .0,
    );
}

pub unsafe fn WasmStreamingCallbackTestFinishWithFailure(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let mut streaming = WasmStreaming::Unpack(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _streaming = rt::guard(&raw mut streaming);
    WasmStreaming::Finish(
        streaming.op_arrow(),
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57(),
        )
        .0,
    );
}

pub unsafe fn WasmStreamingCallbackTestAbortWithReject(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let mut streaming = WasmStreaming::Unpack(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _streaming = rt::guard(&raw mut streaming);
    WasmStreaming::Abort(
        streaming.op_arrow(),
        MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Object>(Object::New(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info))),
    );
}

pub unsafe fn WasmStreamingCallbackTestAbortNoReject(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let mut streaming = WasmStreaming::Unpack(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _streaming = rt::guard(&raw mut streaming);
    WasmStreaming::Abort(streaming.op_arrow(), MaybeLocal::<Value>::new());
}

pub unsafe fn WasmStreamingCallbackTestOnBytesReceived(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let mut streaming = WasmStreaming::Unpack(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _streaming = rt::guard(&raw mut streaming);
    // The first bytes of the WebAssembly magic word.
    WasmStreaming::OnBytesReceived(
        streaming.op_arrow(),
        WasmStreamingCallbackTestOnBytesReceived_bytes.p() as *const u8,
        rt::len(WasmStreamingCallbackTestOnBytesReceived_bytes.p()),
    );
}

/// The first bytes of the WebAssembly magic word.
pub static WasmStreamingCallbackTestOnBytesReceived_bytes: rt::Const<[u8; 3]> = rt::Const::new([0, 0x61, 0x73]);

pub unsafe fn WasmStreamingMoreFunctionsCanBeSerializedCallback(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let mut streaming = WasmStreaming::Unpack(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _streaming = rt::guard(&raw mut streaming);
    {
        rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule>);
        WasmStreaming::SetMoreFunctionsCanBeSerializedCallback(streaming.op_arrow(), {
            __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_ctor_Lambda_void_Lambda_647_200dd(t_1.p(), WasmStreamingMoreFunctionsCanBeSerializedCallback_Lambda { _empty: 0 });
            t_1.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStreamingMoreFunctionsCanBeSerializedCallback_Lambda {
    pub _empty: u8,
}

impl WasmStreamingMoreFunctionsCanBeSerializedCallback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut CompiledWasmModule) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingCallback_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingCallback_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmStreamingCallback_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmStreamingCallback_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmStreamingCallback_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmStreamingCallback_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmStreamingCallback_Test),
    pub Setup: unsafe fn(*mut ApiWasmTest_WasmStreamingCallback_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmStreamingCallback_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmStreamingCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmStreamingCallback_Test_vtable {
        destroy: ApiWasmTest_WasmStreamingCallback_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmStreamingCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmStreamingCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmStreamingCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmStreamingCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ApiWasmTest::TestWasmStreaming(
            this as *mut ApiWasmTest,
            Some(WasmStreamingCallbackTestCallbackIsCalled),
            Promise::kPending,
        );
        rt::check!(*wasm_streaming_callback_got_called.p(), V8_Fatal, c"wasm_streaming_callback_got_called");
        {
            // We need to invoke GC without stack, otherwise the WasmStreaming data may
            // not be reclaimed.
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                ),
            );
            let _no_css_scope = rt::guard(no_css_scope);
            InvokeMemoryReducingMajorGCs(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        }
        rt::check!(*wasm_streaming_data_got_collected.p(), V8_Fatal, c"wasm_streaming_data_got_collected");
    }
}

pub static ApiWasmTest_WasmStreamingCallback_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmStreamingCallback_Test_test_info_() {
    *ApiWasmTest_WasmStreamingCallback_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b841);
            string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WasmStreamingCallback".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_ApiWasmTest(),
                SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                    151,
                ),
                SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                    151,
                ),
                unique_ptr_b841::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmStreamingCallback_Test>>(
                        TestFactoryImpl::<ApiWasmTest_WasmStreamingCallback_Test>::internal_new_ed140(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ApiWasmTest_WasmStreamingCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingOnBytesReceived_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingOnBytesReceived_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmStreamingOnBytesReceived_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmStreamingOnBytesReceived_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmStreamingOnBytesReceived_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmStreamingOnBytesReceived_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmStreamingOnBytesReceived_Test),
    pub Setup: unsafe fn(*mut ApiWasmTest_WasmStreamingOnBytesReceived_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmStreamingOnBytesReceived_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmStreamingOnBytesReceived_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmStreamingOnBytesReceived_Test_vtable {
        destroy: ApiWasmTest_WasmStreamingOnBytesReceived_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmStreamingOnBytesReceived_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmStreamingOnBytesReceived_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmStreamingOnBytesReceived_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmStreamingOnBytesReceived_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ApiWasmTest::TestWasmStreaming(
            this as *mut ApiWasmTest,
            Some(WasmStreamingCallbackTestOnBytesReceived),
            Promise::kPending,
        );
    }
}

pub static ApiWasmTest_WasmStreamingOnBytesReceived_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmStreamingOnBytesReceived_Test_test_info_() {
    *ApiWasmTest_WasmStreamingOnBytesReceived_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e21);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStreamingOnBytesReceived".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                165,
            ),
            unique_ptr_0e21::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmStreamingOnBytesReceived_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmStreamingOnBytesReceived_Test>::internal_new_36677(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmStreamingOnBytesReceived_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingFinishWithSuccess_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingFinishWithSuccess_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithSuccess_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithSuccess_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithSuccess_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithSuccess_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithSuccess_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithSuccess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmStreamingFinishWithSuccess_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmStreamingFinishWithSuccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmStreamingFinishWithSuccess_Test_vtable {
        destroy: ApiWasmTest_WasmStreamingFinishWithSuccess_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmStreamingFinishWithSuccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmStreamingFinishWithSuccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmStreamingFinishWithSuccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmStreamingFinishWithSuccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ApiWasmTest::TestWasmStreaming(
            this as *mut ApiWasmTest,
            Some(WasmStreamingCallbackTestFinishWithSuccess),
            Promise::kFulfilled,
        );
    }
}

pub static ApiWasmTest_WasmStreamingFinishWithSuccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmStreamingFinishWithSuccess_Test_test_info_() {
    *ApiWasmTest_WasmStreamingFinishWithSuccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f87d_bf87d);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStreamingFinishWithSuccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                170,
            ),
            __Cr_unique_ptr_f87d_bf87d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmStreamingFinishWithSuccess_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmStreamingFinishWithSuccess_Test>::internal_new_28fe6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmStreamingFinishWithSuccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingFinishWithFailure_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingFinishWithFailure_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithFailure_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithFailure_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithFailure_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithFailure_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithFailure_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_WasmStreamingFinishWithFailure_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmStreamingFinishWithFailure_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmStreamingFinishWithFailure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmStreamingFinishWithFailure_Test_vtable {
        destroy: ApiWasmTest_WasmStreamingFinishWithFailure_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmStreamingFinishWithFailure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmStreamingFinishWithFailure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmStreamingFinishWithFailure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmStreamingFinishWithFailure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ApiWasmTest::TestWasmStreaming(
            this as *mut ApiWasmTest,
            Some(WasmStreamingCallbackTestFinishWithFailure),
            Promise::kRejected,
        );
    }
}

pub static ApiWasmTest_WasmStreamingFinishWithFailure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmStreamingFinishWithFailure_Test_test_info_() {
    *ApiWasmTest_WasmStreamingFinishWithFailure_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_58f6);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStreamingFinishWithFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_58f6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmStreamingFinishWithFailure_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmStreamingFinishWithFailure_Test>::internal_new_828e1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmStreamingFinishWithFailure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingAbortWithReject_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingAbortWithReject_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithReject_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithReject_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithReject_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithReject_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithReject_Test),
    pub Setup: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithReject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmStreamingAbortWithReject_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmStreamingAbortWithReject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmStreamingAbortWithReject_Test_vtable {
        destroy: ApiWasmTest_WasmStreamingAbortWithReject_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmStreamingAbortWithReject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmStreamingAbortWithReject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmStreamingAbortWithReject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmStreamingAbortWithReject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ApiWasmTest::TestWasmStreaming(
            this as *mut ApiWasmTest,
            Some(WasmStreamingCallbackTestAbortWithReject),
            Promise::kRejected,
        );
    }
}

pub static ApiWasmTest_WasmStreamingAbortWithReject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmStreamingAbortWithReject_Test_test_info_() {
    *ApiWasmTest_WasmStreamingAbortWithReject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f16e);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStreamingAbortWithReject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                180,
            ),
            unique_ptr_f16e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmStreamingAbortWithReject_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmStreamingAbortWithReject_Test>::internal_new_33599(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmStreamingAbortWithReject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingAbortWithoutReject_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingAbortWithoutReject_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithoutReject_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithoutReject_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithoutReject_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithoutReject_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithoutReject_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_WasmStreamingAbortWithoutReject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmStreamingAbortWithoutReject_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmStreamingAbortWithoutReject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmStreamingAbortWithoutReject_Test_vtable {
        destroy: ApiWasmTest_WasmStreamingAbortWithoutReject_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmStreamingAbortWithoutReject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmStreamingAbortWithoutReject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmStreamingAbortWithoutReject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmStreamingAbortWithoutReject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ApiWasmTest::TestWasmStreaming(
            this as *mut ApiWasmTest,
            Some(WasmStreamingCallbackTestAbortNoReject),
            Promise::kPending,
        );
    }
}

pub static ApiWasmTest_WasmStreamingAbortWithoutReject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmStreamingAbortWithoutReject_Test_test_info_() {
    *ApiWasmTest_WasmStreamingAbortWithoutReject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_10fc);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStreamingAbortWithoutReject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                185,
            ),
            unique_ptr_10fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmStreamingAbortWithoutReject_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmStreamingAbortWithoutReject_Test>::internal_new_6610a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmStreamingAbortWithoutReject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

pub static g_captured_streaming: rt::Global<*mut shared_ptr<WasmStreaming, *mut WasmStreaming>> =
    rt::Global::new(std::ptr::null_mut::<shared_ptr<WasmStreaming, *mut WasmStreaming>>());

pub unsafe fn CaptureWasmStreamingCallback(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(!(*g_captured_streaming.p()).is_null(), V8_Fatal, c"(g_captured_streaming) != nullptr");
    rt::check!(
        __Cr_op_eq_T_mutrtcvoid_1005_5d793::<WasmStreaming>(
            **g_captured_streaming.p(),
            std::ptr::null_mut::<rt::c_void>()
        ),
        V8_Fatal,
        c"(*g_captured_streaming) == nullptr"
    );
    {
        rt::temp!(t_2, shared_ptr<WasmStreaming, *mut WasmStreaming>);
        *t_2.p() = WasmStreaming::Unpack(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            FunctionCallbackInfo::<Value>::DataV2::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
        );
        let a_1 = t_2.live();
        shared_ptr::<WasmStreaming, *mut WasmStreaming>::__Cr_op_assign_T_9eac1(*g_captured_streaming.p(), a_1);
    }
}

/// Regression test for crbug.com/590127500: v8::WasmStreaming::Finish must
/// always defer completion (and any user JS callbacks such as import getters or
/// WebAssembly.Module.prototype.then getters) to a foreground task, even when
/// called with JavaScript execution allowed on the Isolate (e.g. inside Blink's
/// ScriptForbiddenScope).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test),
    pub Setup: unsafe fn(
        *mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_vtable {
        destroy: ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for crbug.com/590127500: v8::WasmStreaming::Finish must
        // always defer completion (and any user JS callbacks such as import getters or
        // WebAssembly.Module.prototype.then getters) to a foreground task, even when
        // called with JavaScript execution allowed on the Isolate (e.g. inside Blink's
        // ScriptForbiddenScope).
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_cache, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_cache, &raw mut (*v8_flags.p()).wasm_native_module_cache, false);
        let _no_cache = rt::guard(no_cache);
        Isolate::SetWasmStreamingCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(CaptureWasmStreamingCallback),
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let start_streaming = ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_214 { this_: this };
        // 1. WebAssembly.instantiateStreaming (OnFinishedStream): import getter must
        // not run synchronously inside WasmStreaming::Finish.
        {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"globalThis.ranImportGetter = false;".as_ptr(),
            );
            let mut parts = ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_214::call(&raw const start_streaming, c"WebAssembly.instantiateStreaming(null, {a: {get x() { globalThis.ranImportGetter = true; return () => {}; }}})".as_ptr());
            let _parts = rt::guard(&raw mut parts);
            let promise =
                __Cr_get_T_610_8d36b::<Local<Promise>, shared_ptr<WasmStreaming, *mut WasmStreaming>>(&raw mut parts);
            let streaming =
                __Cr_get_T_610_04e97::<Local<Promise>, shared_ptr<WasmStreaming, *mut WasmStreaming>>(&raw mut parts);
            WasmStreaming::OnBytesReceived(
                (*streaming).op_arrow(),
                ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_codeless_module_with_import_bytes.p()
                    as *const u8,
                size_of::<[u8; 23]>(),
            );
            WasmStreaming::Finish(
                (*streaming).op_arrow(),
                &mut rt::scoped(__Cr_function_703b7::<
                    *const __policy_storage,
                    *mut WasmStreaming_ModuleCachingInterface,
                >::__Cr_new_5da57())
                .0,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                        Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"globalThis.ranImportGetter".as_ptr(),
                        )),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            240,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranImportGetter\")->BooleanValue(isolate())".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"v8::Promise::kPending".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &Promise::kPending,
                    &Promise::State(Local::<Promise>::op_arrow(promise)),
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
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            241,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                        Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"globalThis.ranImportGetter".as_ptr(),
                        )),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            244,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranImportGetter\")->BooleanValue(isolate())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"v8::Promise::kFulfilled".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &Promise::kFulfilled,
                    &Promise::State(Local::<Promise>::op_arrow(promise)),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            245,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
        // 2. WebAssembly.instantiateStreaming (Deserialize): import getter must not
        // run synchronously inside WasmStreaming::Finish on a cached module hit.
        if !FlagValues::wasm_jitless.to_bool() {
            rt::local!(no_liftoff, FlagScope<bool>);
            FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_liftoff, &raw mut (*v8_flags.p()).liftoff, false);
            let _no_liftoff = rt::guard(no_liftoff);
            rt::local!(no_lazy_compilation, FlagScope<bool>);
            FlagScope::<bool>::ctor_FlagValue_bool_ptr(
                no_lazy_compilation,
                &raw mut (*v8_flags.p()).wasm_lazy_compilation,
                false,
            );
            let _no_lazy_compilation = rt::guard(no_lazy_compilation);
            let precompiled_module = MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<33>(
                    ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_module_with_code_and_import_bytes
                        .p(),
                ),
            ));
            rt::local!(serialized_module, OwnedBuffer);
            {
                rt::temp!(t_15, CompiledWasmModule);
                WasmModuleObject::GetCompiledModule(
                    t_15.p(),
                    Local::<WasmModuleObject>::op_arrow(&raw const precompiled_module),
                );
                CompiledWasmModule::Serialize(serialized_module, t_15.live());
            }
            let _serialized_module = rt::guard(serialized_module);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(OwnedBuffer::empty(serialized_module)),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_19, string);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_18.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            265,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_19.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"serialized_module.empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_19.live()
                            }),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                    return;
                }
            }
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"globalThis.ranCachedImportGetter = false;".as_ptr(),
            );
            let mut parts_2 = ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_214::call(&raw const start_streaming, c"WebAssembly.instantiateStreaming(null, {a: {get x() { globalThis.ranCachedImportGetter = true; return () => {}; }}})".as_ptr());
            let _parts_2 = rt::guard(&raw mut parts_2);
            let promise =
                __Cr_get_T_610_8d36b::<Local<Promise>, shared_ptr<WasmStreaming, *mut WasmStreaming>>(&raw mut parts_2);
            let streaming =
                __Cr_get_T_610_04e97::<Local<Promise>, shared_ptr<WasmStreaming, *mut WasmStreaming>>(&raw mut parts_2);
            WasmStreaming::SetHasCompiledModuleBytes((*streaming).op_arrow());
            WasmStreaming::OnBytesReceived(
                (*streaming).op_arrow(),
                ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_module_with_code_and_import_bytes.p()
                    as *const u8,
                size_of::<[u8; 33]>(),
            );
            let mut accepted_cache = false;
            {
                rt::temp!(
                    t_20,
                    __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>
                );
                WasmStreaming::Finish((*streaming).op_arrow(), {
                    __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_ctor_Lambda_void_Lambda_647_2cd0d(t_20.p(), ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_277 { accepted_cache: &raw mut accepted_cache, serialized_module });
                    t_20.live()
                });
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(accepted_cache),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, string);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            281,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"accepted_cache".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                        Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"globalThis.ranCachedImportGetter".as_ptr(),
                        )),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    expected_result: false,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, string);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            283,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranCachedImportGetter\")->BooleanValue(isolate())".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"v8::Promise::kPending".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &Promise::kPending,
                    &Promise::State(Local::<Promise>::op_arrow(promise)),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            284,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                        Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"globalThis.ranCachedImportGetter".as_ptr(),
                        )),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_32, Message);
                        rt::temp!(t_35, string);
                        rt::temp!(t_34, AssertHelper);
                        Message::ctor(t_32.p());
                        let a_33 = t_32.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_34.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            288,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_35.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranCachedImportGetter\")->BooleanValue(isolate())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_35.live()
                            }),
                        );
                        AssertHelper::op_assign(t_34.live(), a_33);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"v8::Promise::kFulfilled".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &Promise::kFulfilled,
                    &Promise::State(Local::<Promise>::op_arrow(promise)),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_36, Message);
                        rt::temp!(t_38, AssertHelper);
                        Message::ctor(t_36.p());
                        let a_37 = t_36.live() as *const Message;
                        AssertHelper::ctor(
                            t_38.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            289,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_38.live(), a_37);
                    }
                }
            }
        }
        // 3. WebAssembly.compileStreaming: WebAssembly.Module.prototype.then getter
        // must not run synchronously inside WasmStreaming::Finish.
        {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"globalThis.ranThenGetter = false;Object.defineProperty(WebAssembly.Module.prototype, 'then', {  configurable: true,  get() { globalThis.ranThenGetter = true; return undefined; }});".as_ptr());
            let mut parts_3 = ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_214::call(
                &raw const start_streaming,
                c"WebAssembly.compileStreaming(null)".as_ptr(),
            );
            let _parts_3 = rt::guard(&raw mut parts_3);
            let promise =
                __Cr_get_T_610_8d36b::<Local<Promise>, shared_ptr<WasmStreaming, *mut WasmStreaming>>(&raw mut parts_3);
            let streaming =
                __Cr_get_T_610_04e97::<Local<Promise>, shared_ptr<WasmStreaming, *mut WasmStreaming>>(&raw mut parts_3);
            WasmStreaming::OnBytesReceived(
                (*streaming).op_arrow(),
                kMinimalWasmModuleBytes.p() as *const u8,
                size_of::<[u8; 8]>(),
            );
            WasmStreaming::Finish(
                (*streaming).op_arrow(),
                &mut rt::scoped(__Cr_function_703b7::<
                    *const __policy_storage,
                    *mut WasmStreaming_ModuleCachingInterface,
                >::__Cr_new_5da57())
                .0,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                        Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"globalThis.ranThenGetter".as_ptr(),
                        )),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    expected_result: false,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_39, Message);
                        rt::temp!(t_42, string);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            306,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_42.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranThenGetter\")->BooleanValue(isolate())".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_42.live()
                            }),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"v8::Promise::kPending".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &Promise::kPending,
                    &Promise::State(Local::<Promise>::op_arrow(promise)),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            307,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                        Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"globalThis.ranThenGetter".as_ptr(),
                        )),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_49, string);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            310,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_49.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"RunJS(\"globalThis.ranThenGetter\")->BooleanValue(isolate())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_49.live()
                            }),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"v8::Promise::kFulfilled".as_ptr(),
                    c"promise->State()".as_ptr(),
                    &Promise::kFulfilled,
                    &Promise::State(Local::<Promise>::op_arrow(promise)),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_50, Message);
                        rt::temp!(t_52, AssertHelper);
                        Message::ctor(t_50.p());
                        let a_51 = t_50.live() as *const Message;
                        AssertHelper::ctor(
                            t_52.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            311,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_52.live(), a_51);
                    }
                }
            }
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"delete WebAssembly.Module.prototype.then;".as_ptr(),
            );
        }
    }
}

pub static ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_test_info_() {
    *ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f770);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStreamingFinishDefersJsCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_f770::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test>::internal_new_429d4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_214 {
    pub this_: *mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test,
}

impl ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_214 {
    #[inline]
    pub unsafe fn call(this: *const Self, js: *const i8) -> pair_Local_Promise_45d0 {
        let mut captured = shared_ptr::<WasmStreaming, *mut WasmStreaming>::__Cr_new_2f63b();
        let _captured = rt::guard(&raw mut captured);
        *g_captured_streaming.p() = &raw mut captured;
        let promise = Local::<Promise>::v8_Cast_T_416_d5435::<Value>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::RunJS(
            (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            js,
        ));
        Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        *g_captured_streaming.p() = std::ptr::null_mut::<shared_ptr<WasmStreaming, *mut WasmStreaming>>();
        rt::check!(
            !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<WasmStreaming>(captured, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(captured) != nullptr"
        );
        pair_Local_Promise_45d0::__Cr_new_T_T_155_6645f(promise, &raw mut captured)
    }
}

pub static ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_codeless_module_with_import_bytes: rt::Const<
    [u8; 23],
> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    0,
    0,
    kImportSectionCode as u8,
    7,
    1 & ((1 << 7) - 1),
    1,
    b'a',
    1,
    b'x',
    kExternalFunction,
    0,
]);

pub static ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_module_with_code_and_import_bytes: rt::Const<
    [u8; 33],
> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    0,
    0,
    kImportSectionCode as u8,
    7,
    1 & ((1 << 7) - 1),
    1,
    b'a',
    1,
    b'x',
    kExternalFunction,
    0,
    kFunctionSectionCode as u8,
    2,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    2,
    0,
    kExprEnd as u8,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_277 {
    pub accepted_cache: *mut bool,
    pub serialized_module: *mut OwnedBuffer,
}

impl ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_277 {
    #[inline]
    pub unsafe fn call(this: *const Self, caching_interface: *mut WasmStreaming_ModuleCachingInterface) {
        *(*this).accepted_cache = StreamingDecoder_Finish_CachingInterface::SetCachedCompiledModuleBytes(
            caching_interface as *mut StreamingDecoder_Finish_CachingInterface,
            OwnedBuffer::as_span((*this).serialized_module),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileToWasmModuleObject_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileToWasmModuleObject_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmCompileToWasmModuleObject_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmCompileToWasmModuleObject_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmCompileToWasmModuleObject_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmCompileToWasmModuleObject_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmCompileToWasmModuleObject_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_WasmCompileToWasmModuleObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmCompileToWasmModuleObject_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmCompileToWasmModuleObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmCompileToWasmModuleObject_Test_vtable {
        destroy: ApiWasmTest_WasmCompileToWasmModuleObject_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmCompileToWasmModuleObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmCompileToWasmModuleObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmCompileToWasmModuleObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmCompileToWasmModuleObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let maybe_module = WasmModuleObject::Compile(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<8>(kMinimalWasmModuleBytes.p()),
        );
        rt::check!(!maybe_module.IsEmpty(), V8_Fatal, c"!maybe_module.IsEmpty()");
    }
}

pub static ApiWasmTest_WasmCompileToWasmModuleObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmCompileToWasmModuleObject_Test_test_info_() {
    *ApiWasmTest_WasmCompileToWasmModuleObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7742);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmCompileToWasmModuleObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_7742::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmCompileToWasmModuleObject_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmCompileToWasmModuleObject_Test>::internal_new_bb159(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmCompileToWasmModuleObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

/// Number of imports reflected by `WebAssembly.Module.imports`. Compile-time
/// imports are bound during compilation and are not reflected here.
pub unsafe fn ReflectedImportCount(isolate: *mut Isolate, module: Local<WasmModuleObject>) -> i32 {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let module_object =
        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, crate::src::wasm::wasm_objects::WasmModuleObject>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<WasmModuleObject>::op_deref(&raw const module) as *const Object,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
    let imports = GetImports(i_isolate, module_object);
    rt::f64_to_i32(crate::src::objects::objects::Object::NumberValue_Tagged_Number(JSArray::length(
        imports.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileWithJsStringBuiltins_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmCompileWithJsStringBuiltins_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmCompileWithJsStringBuiltins_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmCompileWithJsStringBuiltins_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmCompileWithJsStringBuiltins_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmCompileWithJsStringBuiltins_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_WasmCompileWithJsStringBuiltins_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_vtable {
        destroy: ApiWasmTest_WasmCompileWithJsStringBuiltins_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmCompileWithJsStringBuiltins_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmCompileWithJsStringBuiltins_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmCompileWithJsStringBuiltins_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Imports `charCodeAt` from the "wasm:js-string" builtins module with the
        // signature (externref, i32) -> i32, matching the builtin.
        // The same import but declaring an i64 result, which no builtin provides.
        let options = WasmModuleObject_CompileOptions {
            builtins: WasmModuleObject_CompileOptions_Builtins::kJsString as i32,
            imported_string_constants_module: std::ptr::null::<i8>(),
            source_url: basic_string_view::<i8, char_traits_i8>::new(),
        };
        // Without compile-time imports the "wasm:js-string" import is an ordinary
        // import resolved at instantiation, so it is reflected and both modules
        // compile.
        let plain = MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<48>(
                ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_TestBody_valid_module.p(),
            ),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            ReflectedImportCount(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                plain,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == ReflectedImportCount(isolate(), plain)");
        rt::check!(
            !WasmModuleObject::Compile(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                ),
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<48>(
                    ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_TestBody_invalid_module.p()
                )
            )
            .IsEmpty(),
            V8_Fatal,
            c"!WasmModuleObject::Compile(isolate(), invalid_module).IsEmpty()"
        );
        // With the builtins enabled the valid import is bound at compile time, so it
        // is no longer reflected.
        let bound = MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile_CompileOptions_ref(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<48>(
                ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_TestBody_valid_module.p(),
            ),
            &raw const options,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            ReflectedImportCount(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                bound,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == ReflectedImportCount(isolate(), bound)");
        // The invalid signature is rejected at compile time.
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            rt::check!(
                WasmModuleObject::Compile_CompileOptions_ref(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                    ),
                    __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<48>(
                        ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_TestBody_invalid_module.p()
                    ),
                    &raw const options
                )
                .IsEmpty(),
                V8_Fatal,
                c"WasmModuleObject::Compile(isolate(), invalid_module, options) .IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
    }
}

pub static ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_test_info_() {
    *ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1868);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmCompileWithJsStringBuiltins".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                337,
            ),
            unique_ptr_1868::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmCompileWithJsStringBuiltins_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmCompileWithJsStringBuiltins_Test>::internal_new_a6610(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmCompileWithJsStringBuiltins_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

/// Imports `charCodeAt` from the "wasm:js-string" builtins module with the
/// signature (externref, i32) -> i32, matching the builtin.
pub static ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_TestBody_valid_module: rt::Const<[u8; 48]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kTypeSectionCode as u8,
        7,
        1 & ((1 << 7) - 1),
        kWasmFunctionTypeCode,
        2,
        kExternRefCode,
        kI32Code,
        1,
        kI32Code,
        kImportSectionCode as u8,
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
        kExternalFunction,
        0,
    ]);

/// The same import but declaring an i64 result, which no builtin provides.
pub static ApiWasmTest_WasmCompileWithJsStringBuiltins_Test_TestBody_invalid_module: rt::Const<[u8; 48]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kTypeSectionCode as u8,
        7,
        1 & ((1 << 7) - 1),
        kWasmFunctionTypeCode,
        2,
        kExternRefCode,
        kI32Code,
        1,
        kI64Code,
        kImportSectionCode as u8,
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
        kExternalFunction,
        0,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileWithImportedStringConstants_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileWithImportedStringConstants_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmCompileWithImportedStringConstants_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmCompileWithImportedStringConstants_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmCompileWithImportedStringConstants_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmCompileWithImportedStringConstants_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmCompileWithImportedStringConstants_Test),
    pub Setup: unsafe fn(
        *mut ApiWasmTest_WasmCompileWithImportedStringConstants_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmCompileWithImportedStringConstants_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmCompileWithImportedStringConstants_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmCompileWithImportedStringConstants_Test_vtable {
        destroy: ApiWasmTest_WasmCompileWithImportedStringConstants_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmCompileWithImportedStringConstants_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmCompileWithImportedStringConstants_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmCompileWithImportedStringConstants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmCompileWithImportedStringConstants_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Imports an externref global "foo" from the "strings" module, which is
        // turned into a string constant when the constants module is provided.
        // Without a constants module the global is an ordinary reflected import.
        let plain = MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<26>(
                ApiWasmTest_WasmCompileWithImportedStringConstants_Test_TestBody_module.p(),
            ),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            ReflectedImportCount(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                plain,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == ReflectedImportCount(isolate(), plain)");
        // Naming "strings" as the constants module binds the import at compile time,
        // so it is no longer reflected.
        let bound = MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile_CompileOptions_ref(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<26>(
                ApiWasmTest_WasmCompileWithImportedStringConstants_Test_TestBody_module.p(),
            ),
            &WasmModuleObject_CompileOptions {
                builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                imported_string_constants_module: c"strings".as_ptr(),
                source_url: basic_string_view::<i8, char_traits_i8>::new(),
            },
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            ReflectedImportCount(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                bound,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == ReflectedImportCount(isolate(), bound)");
    }
}

pub static ApiWasmTest_WasmCompileWithImportedStringConstants_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmCompileWithImportedStringConstants_Test_test_info_() {
    *ApiWasmTest_WasmCompileWithImportedStringConstants_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_248f);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmCompileWithImportedStringConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_248f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmCompileWithImportedStringConstants_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmCompileWithImportedStringConstants_Test>::internal_new_eda87(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmCompileWithImportedStringConstants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

/// Imports an externref global "foo" from the "strings" module, which is
/// turned into a string constant when the constants module is provided.
pub static ApiWasmTest_WasmCompileWithImportedStringConstants_Test_TestBody_module: rt::Const<[u8; 26]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kImportSectionCode as u8,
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
        kExternalGlobal,
        kExternRefCode,
        0,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileWithSourceUrl_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileWithSourceUrl_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmCompileWithSourceUrl_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmCompileWithSourceUrl_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmCompileWithSourceUrl_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmCompileWithSourceUrl_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmCompileWithSourceUrl_Test),
    pub Setup: unsafe fn(*mut ApiWasmTest_WasmCompileWithSourceUrl_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmCompileWithSourceUrl_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmCompileWithSourceUrl_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmCompileWithSourceUrl_Test_vtable {
        destroy: ApiWasmTest_WasmCompileWithSourceUrl_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmCompileWithSourceUrl_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmCompileWithSourceUrl_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmCompileWithSourceUrl_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmCompileWithSourceUrl_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let with_url1 =
            MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile_CompileOptions_ref(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<8>(kMinimalWasmModuleBytes.p()),
                &WasmModuleObject_CompileOptions {
                    builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                    imported_string_constants_module: std::ptr::null::<i8>(),
                    source_url: *ApiWasmTest_WasmCompileWithSourceUrl_Test_TestBody_kUrl1.p(),
                },
            ));
        let _cmp: bool = {
            rt::temp!(t_1, CompiledWasmModule);
            CmpEQImpl_string_view_ref_string_ref(
                *ApiWasmTest_WasmCompileWithSourceUrl_Test_TestBody_kUrl1.p(),
                CompiledWasmModule::source_url({
                    WasmModuleObject::GetCompiledModule(
                        t_1.p(),
                        Local::<WasmModuleObject>::op_arrow(&raw const with_url1),
                    );
                    t_1.live()
                }),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"kUrl1 == with_url1->GetCompiledModule().source_url()");
        // Compiling the same module bytes with a different source URL creates a
        // separate script with its own URL rather than reusing the previous URL.
        let with_url2 =
            MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile_CompileOptions_ref(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<8>(kMinimalWasmModuleBytes.p()),
                &WasmModuleObject_CompileOptions {
                    builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                    imported_string_constants_module: std::ptr::null::<i8>(),
                    source_url: *ApiWasmTest_WasmCompileWithSourceUrl_Test_TestBody_kUrl2.p(),
                },
            ));
        let _cmp: bool = {
            rt::temp!(t_2, CompiledWasmModule);
            CmpEQImpl_string_view_ref_string_ref(
                *ApiWasmTest_WasmCompileWithSourceUrl_Test_TestBody_kUrl2.p(),
                CompiledWasmModule::source_url({
                    WasmModuleObject::GetCompiledModule(
                        t_2.p(),
                        Local::<WasmModuleObject>::op_arrow(&raw const with_url2),
                    );
                    t_2.live()
                }),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"kUrl2 == with_url2->GetCompiledModule().source_url()");
        // Without a source URL, a wasm:// URL is synthesized even when a script with
        // an explicit URL already exists for the same module bytes.
        let plain = MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<8>(kMinimalWasmModuleBytes.p()),
        ));
        let _cmp: bool = {
            rt::temp!(t_3, CompiledWasmModule);
            WasmModuleObject::GetCompiledModule(t_3.p(), Local::<WasmModuleObject>::op_arrow(&raw const plain));
            CmpEQImpl_usize(
                0,
                string::find_i8_ptr_usize_const(
                    CompiledWasmModule::source_url(t_3.live()),
                    c"wasm://wasm/".as_ptr(),
                    0,
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"0u == plain->GetCompiledModule().source_url().find(\"wasm://wasm/\")");
    }
}

pub static ApiWasmTest_WasmCompileWithSourceUrl_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmCompileWithSourceUrl_Test_test_info_() {
    *ApiWasmTest_WasmCompileWithSourceUrl_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_615f_5615f);
            string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WasmCompileWithSourceUrl".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_ApiWasmTest(),
                SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                    420,
                ),
                SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                    420,
                ),
                __Cr_unique_ptr_615f_5615f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmCompileWithSourceUrl_Test>>(
                        TestFactoryImpl::<ApiWasmTest_WasmCompileWithSourceUrl_Test>::internal_new_41d36(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ApiWasmTest_WasmCompileWithSourceUrl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

pub static ApiWasmTest_WasmCompileWithSourceUrl_Test_TestBody_kUrl1: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"file:///test/module1.wasm".as_ptr(),
        __size_: 25,
        _of: std::marker::PhantomData,
    });

/// Compiling the same module bytes with a different source URL creates a
/// separate script with its own URL rather than reusing the previous URL.
pub static ApiWasmTest_WasmCompileWithSourceUrl_Test_TestBody_kUrl2: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"file:///test/module2.wasm".as_ptr(),
        __size_: 25,
        _of: std::marker::PhantomData,
    });

/// Regression test for https://crbug.com/564190098.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test),
    pub Setup: unsafe fn(
        *mut ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_vtable {
        destroy: ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for https://crbug.com/564190098.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _iscope =
            rt::scoped(Isolate_Scope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // Minimal Wasm module exporting `boom()` which traps with `unreachable`.
        let victim_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
            rt::local!(victim_scope, Context_Scope);
            Context_Scope::ctor(victim_scope, victim_context);
            let _victim_scope = rt::guard(victim_scope);
            victim_module =
                MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile_CompileOptions_ref(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<35>(
                        ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kTrappingModuleBytes
                            .p(),
                    ),
                    &WasmModuleObject_CompileOptions {
                        builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                        imported_string_constants_module: std::ptr::null::<i8>(),
                        source_url: *ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kVictimUrl
                            .p(),
                    },
                ));
            let _cmp: bool = {
                rt::temp!(t_1, CompiledWasmModule);
                CmpEQImpl_string_view_ref_string_ref(
                    *ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kVictimUrl.p(),
                    CompiledWasmModule::source_url({
                        WasmModuleObject::GetCompiledModule(
                            t_1.p(),
                            Local::<WasmModuleObject>::op_arrow(&raw const victim_module),
                        );
                        t_1.live()
                    }),
                )
            };
            rt::check!(_cmp, V8_Fatal, c"kVictimUrl == victim_module->GetCompiledModule().source_url()");
        }
        let attacker_context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
            rt::local!(attacker_scope, Context_Scope);
            Context_Scope::ctor(attacker_scope, attacker_context);
            let _attacker_scope = rt::guard(attacker_scope);
            let attacker_module =
                MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile_CompileOptions_ref(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<35>(
                        ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kTrappingModuleBytes
                            .p(),
                    ),
                    &WasmModuleObject_CompileOptions {
                        builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                        imported_string_constants_module: std::ptr::null::<i8>(),
                        source_url:
                            *ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kAttackerUrl.p(),
                    },
                ));
            let _cmp: bool = {
                rt::temp!(t_2, CompiledWasmModule);
                CmpEQImpl_string_view_ref_string_ref(
                    *ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kAttackerUrl.p(),
                    CompiledWasmModule::source_url({
                        WasmModuleObject::GetCompiledModule(
                            t_2.p(),
                            Local::<WasmModuleObject>::op_arrow(&raw const attacker_module),
                        );
                        t_2.live()
                    }),
                )
            };
            rt::check!(_cmp, V8_Fatal, c"kAttackerUrl == attacker_module->GetCompiledModule().source_url()");
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const attacker_context))), attacker_context, Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), c"mod".as_ptr() as *const [i8; 4], new_string_type::kNormal)), Local::<Value>::new_T_373::<WasmModuleObject>(attacker_module))), V8_Fatal, c"attacker_context->Global() ->Set(attacker_context, String::NewFromUtf8Literal(isolate(), \"mod\"), attacker_module) .FromJust()");
            let stack_val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"try {\n  new WebAssembly.Instance(mod).exports.boom();\n} catch (e) {\n  e.stack;\n}".as_ptr(),
            );
            rt::local!(stack_utf8, String__Utf8Value);
            String__Utf8Value::ctor(
                stack_utf8,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                stack_val,
            );
            let _stack_utf8 = rt::guard(stack_utf8);
            let stack = basic_string_view::<i8, char_traits_i8>::new_T(
                String__Utf8Value::op_deref(stack_utf8),
                String__Utf8Value::length(stack_utf8),
            );
            let _cmp = CmpNEImpl_usize_usize(
                usize::MAX,
                stack.find_string_view(
                    *ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kAttackerUrl.p(),
                    0,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"std::string_view::npos != stack.find(kAttackerUrl)");
            let _cmp = CmpEQImpl_usize_usize(
                usize::MAX,
                stack.__Cr_find_i8_ptr_usize_const_47807(c"VICTIM_SECRET".as_ptr(), 0),
            );
            rt::check!(_cmp, V8_Fatal, c"std::string_view::npos == stack.find(\"VICTIM_SECRET\")");
        }
    }
}

pub static ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_test_info_() {
    *ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d0ba_ed0ba);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmCompileSourceUrlNotLeakedAcrossTrapStacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                449,
            ),
            __Cr_unique_ptr_d0ba_ed0ba::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test>,
                >(TestFactoryImpl::<
                    ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test,
                >::internal_new_c57dc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

/// Minimal Wasm module exporting `boom()` which traps with `unreachable`.
pub static ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kTrappingModuleBytes: rt::Const<
    [u8; 35],
> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 7, 8, 1, 4, 0x62, 0x6f, 0x6f, 0x6d, 0, 0, 0x0a,
    5, 1, 3, 0, 0, 0x0b,
]);

pub static ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kVictimUrl: rt::Const<
    basic_string_view<i8, char_traits_i8>,
> = rt::Const::new(basic_string_view::<i8, char_traits_i8> {
    __data_: c"https://victim.example/module.wasm?secret=VICTIM_SECRET".as_ptr(),
    __size_: 55,
    _of: std::marker::PhantomData,
});

pub static ApiWasmTest_WasmCompileSourceUrlNotLeakedAcrossTrapStacks_Test_TestBody_kAttackerUrl: rt::Const<
    basic_string_view<i8, char_traits_i8>,
> = rt::Const::new(basic_string_view::<i8, char_traits_i8> {
    __data_: c"https://attacker.example/module.wasm".as_ptr(),
    __size_: 36,
    _of: std::marker::PhantomData,
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingSetCallback_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmStreamingSetCallback_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmStreamingSetCallback_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmStreamingSetCallback_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmStreamingSetCallback_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmStreamingSetCallback_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmStreamingSetCallback_Test),
    pub Setup: unsafe fn(*mut ApiWasmTest_WasmStreamingSetCallback_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmStreamingSetCallback_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmStreamingSetCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmStreamingSetCallback_Test_vtable {
        destroy: ApiWasmTest_WasmStreamingSetCallback_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmStreamingSetCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmStreamingSetCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmStreamingSetCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmStreamingSetCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ApiWasmTest::TestWasmStreaming(
            this as *mut ApiWasmTest,
            Some(WasmStreamingMoreFunctionsCanBeSerializedCallback),
            Promise::kPending,
        );
    }
}

pub static ApiWasmTest_WasmStreamingSetCallback_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmStreamingSetCallback_Test_test_info_() {
    *ApiWasmTest_WasmStreamingSetCallback_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_70f3);
            string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WasmStreamingSetCallback".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_ApiWasmTest(),
                SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                    501,
                ),
                SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                    501,
                ),
                unique_ptr_70f3::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmStreamingSetCallback_Test>>(
                        TestFactoryImpl::<ApiWasmTest_WasmStreamingSetCallback_Test>::internal_new_a3e90(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ApiWasmTest_WasmStreamingSetCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test),
    pub Setup: unsafe fn(*mut ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test_vtable {
        destroy: ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _iscope =
            rt::scoped(Isolate_Scope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(cscope, Context_Scope);
        Context_Scope::ctor(cscope, context);
        let _cscope = rt::guard(cscope);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        // A fairly minimal Wasm module that produces an error at runtime:
        // it returns {null} from an imported function that's typed to return
        // a non-null reference.
        let expected_message: *const i8 =
            c"Uncaught TypeError: type incompatibility when transforming from/to JS".as_ptr();
        let src: *const i8 = c"let raw = new Uint8Array([  0x00, 0x61, 0x73, 0x6d,  // wasm magic                            \n  0x01, 0x00, 0x00, 0x00,  // wasm version                          \n  0x01, 0x06,              // Type section, length 6                \n  0x01, 0x60,              // 1 type, kind: func                    \n  0x00, 0x01, 0x64, 0x6f,  // 0 params, 1 result: (ref extern)      \n  0x02, 0x07, 0x01,        // Import section, length 7, 1 import    \n  0x01, 0x6d, 0x01, 0x6e,  // 'm' 'n'                               \n  0x00, 0x00,              // kind: function $type0                 \n  0x03, 0x02,              // Function section, length 2            \n  0x01, 0x00,              // 1 function, $type0                    \n  0x07, 0x05, 0x01,        // Export section, length 5, 1 export    \n  0x01, 0x66, 0x00, 0x01,  // 'f': function #1                      \n  0x0a, 0x06, 0x01,        // Code section, length 6, 1 function    \n  0x04, 0x00,              // body size 4, 0 locals                 \n  0x10, 0x00, 0x0b,        // call $m.n; end                        \n]);                                                                 \nlet mod = new WebAssembly.Module(raw.buffer);                       \nlet instance = new WebAssembly.Instance(mod, {m: {n: () => null}}); \ninstance.exports.f();".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            src,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(try_catch)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        547,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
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
        let message = TryCatch::Message(try_catch);
        let _cmp: bool = {
            rt::temp!(t_5, String__Utf8Value);
            String__Utf8Value::ctor(
                t_5.p(),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Local::<Value>::new_T_373::<String_>(crate::include::v8_message::Message::Get(Local::<
                    crate::include::v8_message::Message,
                >::op_arrow(
                    &raw const message
                ))),
            );
            base_CmpEQImpl_T_T_424_52daf(0, strcmp(String__Utf8Value::op_deref(t_5.live()), expected_message))
        };
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(*String::Utf8Value(isolate(), message->Get()), expected_message)");
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    crate::include::v8_message::Message::IsSharedCrossOrigin(Local::<
                        crate::include::v8_message::Message,
                    >::op_arrow(
                        &raw const message
                    )),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, string);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        551,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"message->IsSharedCrossOrigin()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test_test_info_() {
    *ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f2a);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmErrorIsSharedCrossOrigin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                506,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                506,
            ),
            unique_ptr_8f2a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test>::internal_new_1eb59(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmErrorIsSharedCrossOrigin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmEnableDisableCustomDescriptors_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmEnableDisableCustomDescriptors_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmEnableDisableCustomDescriptors_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmEnableDisableCustomDescriptors_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmEnableDisableCustomDescriptors_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmEnableDisableCustomDescriptors_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_WasmEnableDisableCustomDescriptors_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_vtable {
        destroy: ApiWasmTest_WasmEnableDisableCustomDescriptors_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmEnableDisableCustomDescriptors_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmEnableDisableCustomDescriptors_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmEnableDisableCustomDescriptors_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context_local = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context_local);
        let _context_scope = rt::guard(context_scope);
        let context = Utils::OpenDirectHandle_Context_ptr(Local::<Context>::op_deref(&raw const context_local), false);
        // Test enabling/disabling via flag.
        {
            rt::local!(flag_descriptors, FlagScope<bool>);
            FlagScope::<bool>::ctor_FlagValue_bool_ptr(
                flag_descriptors,
                &raw mut (*v8_flags.p()).wasm_custom_descriptors,
                true,
            );
            let _flag_descriptors = rt::guard(flag_descriptors);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        crate::src::execution::isolate::Isolate::IsWasmCustomDescriptorsEnabled(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            context,
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            563,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
            // When flag is on, callback return value has no effect.
            Isolate::SetWasmCustomDescriptorsEnabledCallback(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_567::to_fn_Local_Context(
                    &ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_567 { _empty: 0 },
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        crate::src::execution::isolate::Isolate::IsWasmCustomDescriptorsEnabled(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            context,
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            568,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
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
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WasmEnabledFeatures::FromIsolate(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                        )
                        .has_custom_descriptors(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, string);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            570,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            Isolate::SetWasmCustomDescriptorsEnabledCallback(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_572::to_fn_Local_Context(
                    &ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_572 { _empty: 0 },
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        crate::src::execution::isolate::Isolate::IsWasmCustomDescriptorsEnabled(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            context,
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, string);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            573,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WasmEnabledFeatures::FromIsolate(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                        )
                        .has_custom_descriptors(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_20, string);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            575,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
        }
        {
            rt::local!(flag_descriptors, FlagScope<bool>);
            FlagScope::<bool>::ctor_FlagValue_bool_ptr(
                flag_descriptors,
                &raw mut (*v8_flags.p()).wasm_custom_descriptors,
                false,
            );
            let _flag_descriptors_2 = rt::guard(flag_descriptors);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        crate::src::execution::isolate::Isolate::IsWasmCustomDescriptorsEnabled(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            context,
                        ),
                    ),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, string);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            580,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
            // Test enabling/disabling via callback.
            Isolate::SetWasmCustomDescriptorsEnabledCallback(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_584::to_fn_Local_Context(
                    &ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_584 { _empty: 0 },
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        crate::src::execution::isolate::Isolate::IsWasmCustomDescriptorsEnabled(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            context,
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, string);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            585,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WasmEnabledFeatures::FromIsolate(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                        )
                        .has_custom_descriptors(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_32, string);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            587,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_32.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_32.live()
                            }),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
            {
                // Test that the kill switch overrides any Origin Trial.
                rt::local!(flag_kill_switch, FlagScope<bool>);
                FlagScope::<bool>::ctor_FlagValue_bool_ptr(
                    flag_kill_switch,
                    &raw mut (*v8_flags.p()).wasm_custom_descriptors_permitted,
                    false,
                );
                let _flag_kill_switch = rt::guard(flag_kill_switch);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            crate::src::execution::isolate::Isolate::IsWasmCustomDescriptorsEnabled(
                                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                ),
                                context,
                            ),
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_33, Message);
                            rt::temp!(t_36, string);
                            rt::temp!(t_35, AssertHelper);
                            Message::ctor(t_33.p());
                            let a_34 = t_33.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_35.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                    __size_: 45,
                                    _of: std::marker::PhantomData,
                                },
                                592,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_36.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_36.live()
                                }),
                            );
                            AssertHelper::op_assign(t_35.live(), a_34);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            WasmEnabledFeatures::FromIsolate(
                                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                ),
                            )
                            .has_custom_descriptors(),
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_37, Message);
                            rt::temp!(t_40, string);
                            rt::temp!(t_39, AssertHelper);
                            Message::ctor(t_37.p());
                            let a_38 = t_37.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_39.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                    __size_: 45,
                                    _of: std::marker::PhantomData,
                                },
                                594,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(t_40.p(), &raw const gtest_are_.assertion_result, c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                    t_40.live()
                                }),
                            );
                            AssertHelper::op_assign(t_39.live(), a_38);
                        }
                    }
                }
            }
            Isolate::SetWasmCustomDescriptorsEnabledCallback(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_597::to_fn_Local_Context(
                    &ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_597 { _empty: 0 },
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        crate::src::execution::isolate::Isolate::IsWasmCustomDescriptorsEnabled(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            context,
                        ),
                    ),
                    expected_result: false,
                };
                let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_44, string);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            598,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_44.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->IsWasmCustomDescriptorsEnabled(context)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_44.live()
                            }),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        WasmEnabledFeatures::FromIsolate(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                        )
                        .has_custom_descriptors(),
                    ),
                    expected_result: false,
                };
                let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_45, Message);
                        rt::temp!(t_48, string);
                        rt::temp!(t_47, AssertHelper);
                        Message::ctor(t_45.p());
                        let a_46 = t_45.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_47.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                                __size_: 45,
                                _of: std::marker::PhantomData,
                            },
                            600,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_48.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::wasm::WasmEnabledFeatures::FromIsolate(i_isolate()) .has_custom_descriptors()"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_48.live()
                            }),
                        );
                        AssertHelper::op_assign(t_47.live(), a_46);
                    }
                }
            }
        }
    }
}

pub static ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_test_info_() {
    *ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_997f_8997f);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmEnableDisableCustomDescriptors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                554,
            ),
            __Cr_unique_ptr_997f_8997f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmEnableDisableCustomDescriptors_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmEnableDisableCustomDescriptors_Test>::internal_new_8e04b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmEnableDisableCustomDescriptors_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_567 {
    pub _empty: u8,
}

impl ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_567 {
    #[inline]
    pub unsafe fn __invoke_Local_Context(p1: Local<Context>) -> bool {
        Self::call_Local_Context(std::ptr::null::<Self>(), p1)
    }

    pub unsafe fn __invoke_Local_Context_plain(p0: usize) -> bool { Self::__invoke_Local_Context(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn_Local_Context(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        Some(Self::__invoke_Local_Context_plain)
    }

    #[inline]
    pub unsafe fn call_Local_Context(this: *const Self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_572 {
    pub _empty: u8,
}

impl ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_572 {
    #[inline]
    pub unsafe fn __invoke_Local_Context(p1: Local<Context>) -> bool {
        Self::call_Local_Context(std::ptr::null::<Self>(), p1)
    }

    pub unsafe fn __invoke_Local_Context_plain(p0: usize) -> bool { Self::__invoke_Local_Context(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn_Local_Context(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        Some(Self::__invoke_Local_Context_plain)
    }

    #[inline]
    pub unsafe fn call_Local_Context(this: *const Self, p1: Local<Context>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_584 {
    pub _empty: u8,
}

impl ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_584 {
    #[inline]
    pub unsafe fn __invoke_Local_Context(p1: Local<Context>) -> bool {
        Self::call_Local_Context(std::ptr::null::<Self>(), p1)
    }

    pub unsafe fn __invoke_Local_Context_plain(p0: usize) -> bool { Self::__invoke_Local_Context(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn_Local_Context(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        Some(Self::__invoke_Local_Context_plain)
    }

    #[inline]
    pub unsafe fn call_Local_Context(this: *const Self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_597 {
    pub _empty: u8,
}

impl ApiWasmTest_WasmEnableDisableCustomDescriptors_Test_TestBody_Lambda_597 {
    #[inline]
    pub unsafe fn __invoke_Local_Context(p1: Local<Context>) -> bool {
        Self::call_Local_Context(std::ptr::null::<Self>(), p1)
    }

    pub unsafe fn __invoke_Local_Context_plain(p0: usize) -> bool { Self::__invoke_Local_Context(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn_Local_Context(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        Some(Self::__invoke_Local_Context_plain)
    }

    #[inline]
    pub unsafe fn call_Local_Context(this: *const Self, p1: Local<Context>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_Basic_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_Basic_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_Basic_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_Basic_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_Basic_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_Basic_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_Basic_Test),
    pub Setup: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_Basic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmModuleCompilation_Basic_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmModuleCompilation_Basic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmModuleCompilation_Basic_Test_vtable {
        destroy: ApiWasmTest_WasmModuleCompilation_Basic_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmModuleCompilation_Basic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmModuleCompilation_Basic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmModuleCompilation_Basic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmModuleCompilation_Basic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _iscope =
            rt::scoped(Isolate_Scope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(cscope, Context_Scope);
        Context_Scope::ctor(cscope, context);
        let _cscope = rt::guard(cscope);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        // Start compilation.
        rt::local!(compilation, WasmModuleCompilation);
        WasmModuleCompilation::ctor(
            compilation,
            &WasmModuleObject_CompileOptions {
                builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                imported_string_constants_module: std::ptr::null::<i8>(),
                source_url: basic_string_view::<i8, char_traits_i8>::new(),
            },
        );
        let _compilation = rt::guard(compilation);
        // Pass minimal bytes.
        WasmModuleCompilation::OnBytesReceived(
            compilation,
            kMinimalWasmModuleBytes.p() as *const u8,
            size_of::<[u8; 8]>(),
        );
        // Finish compilation.
        let mut no_caching_callback =
            __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57();
        let _no_caching_callback = rt::guard(&raw mut no_caching_callback);
        let mut module_object = MaybeLocal::<WasmModuleObject>::new();
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>);
            WasmModuleCompilation::Finish(
                compilation,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const no_caching_callback,
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_ctor_Lambda_void_Lambda_647_98b32(t_1.p(), ApiWasmTest_WasmModuleCompilation_Basic_Test_TestBody_Lambda { module_object: &raw mut module_object });
                    t_1.live()
                },
            );
        }
        // Execute pending tasks.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // The callback must have been called without any exception.
        rt::check!(!module_object.IsEmpty(), V8_Fatal, c"!module_object.IsEmpty()");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        rt::check!(
            !Isolate::HasPendingException(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->HasPendingException()"
        );
    }
}

pub static ApiWasmTest_WasmModuleCompilation_Basic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmModuleCompilation_Basic_Test_test_info_() {
    *ApiWasmTest_WasmModuleCompilation_Basic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_66d9_266d9);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmModuleCompilation_Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                604,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                604,
            ),
            __Cr_unique_ptr_66d9_266d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmModuleCompilation_Basic_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmModuleCompilation_Basic_Test>::internal_new_45189(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmModuleCompilation_Basic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_Basic_Test_TestBody_Lambda {
    pub module_object: *mut MaybeLocal<WasmModuleObject>,
}

impl ApiWasmTest_WasmModuleCompilation_Basic_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module_or_error: variant_5f3a) {
        rt::check!(
            __Cr_holds_alternative_T_1345_975eb::<Local<WasmModuleObject>, Local<Value>, 0>(module_or_error),
            V8_Fatal,
            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
        );
        rt::check!((*(*this).module_object).IsEmpty(), V8_Fatal, c"module_object.IsEmpty()");
        *(*this).module_object =
            MaybeLocal::<WasmModuleObject>::v8_new_T_741_65e77(*__Cr_get_T_1393_0fdf7::<
                Local<WasmModuleObject>,
                Local<Value>,
            >(&raw mut module_or_error));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_CompileOptions_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_CompileOptions_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_CompileOptions_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_CompileOptions_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_CompileOptions_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_CompileOptions_Test),
    pub Setup: unsafe fn(
        *mut ApiWasmTest_WasmModuleCompilation_CompileOptions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_vtable {
        destroy: ApiWasmTest_WasmModuleCompilation_CompileOptions_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmModuleCompilation_CompileOptions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmModuleCompilation_CompileOptions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmModuleCompilation_CompileOptions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _iscope =
            rt::scoped(Isolate_Scope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(cscope, Context_Scope);
        Context_Scope::ctor(cscope, context);
        let _cscope = rt::guard(cscope);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        // Imports `charCodeAt` from the "wasm:js-string" builtins module, matching
        // the builtin signature, so it binds at compile time when enabled.
        rt::local!(compilation, WasmModuleCompilation);
        WasmModuleCompilation::ctor(
            compilation,
            &WasmModuleObject_CompileOptions {
                builtins: WasmModuleObject_CompileOptions_Builtins::kJsString as i32,
                imported_string_constants_module: std::ptr::null::<i8>(),
                source_url: *ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_TestBody_kUrl.p(),
            },
        );
        let _compilation = rt::guard(compilation);
        let module = ApiWasmTest::FinishModuleCompilation(
            this as *mut ApiWasmTest,
            compilation,
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<48>(
                ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_TestBody_module_bytes.p(),
            ),
        );
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            ReflectedImportCount(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                module,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == ReflectedImportCount(isolate(), module)");
        let _cmp: bool = {
            rt::temp!(t_1, CompiledWasmModule);
            CmpEQImpl_string_view_ref_string_ref(
                *ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_TestBody_kUrl.p(),
                CompiledWasmModule::source_url({
                    WasmModuleObject::GetCompiledModule(
                        t_1.p(),
                        Local::<WasmModuleObject>::op_arrow(&raw const module),
                    );
                    t_1.live()
                }),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"kUrl == module->GetCompiledModule().source_url()");
    }
}

pub static ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_test_info_() {
    *ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0976_40976);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmModuleCompilation_CompileOptions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                640,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                640,
            ),
            __Cr_unique_ptr_0976_40976::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmModuleCompilation_CompileOptions_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmModuleCompilation_CompileOptions_Test>::internal_new_de35e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmModuleCompilation_CompileOptions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

/// Imports `charCodeAt` from the "wasm:js-string" builtins module, matching
/// the builtin signature, so it binds at compile time when enabled.
pub static ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_TestBody_module_bytes: rt::Const<[u8; 48]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kTypeSectionCode as u8,
        7,
        1 & ((1 << 7) - 1),
        kWasmFunctionTypeCode,
        2,
        kExternRefCode,
        kI32Code,
        1,
        kI32Code,
        kImportSectionCode as u8,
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
        kExternalFunction,
        0,
    ]);

pub static ApiWasmTest_WasmModuleCompilation_CompileOptions_Test_TestBody_kUrl: rt::Const<
    basic_string_view<i8, char_traits_i8>,
> = rt::Const::new(basic_string_view::<i8, char_traits_i8> {
    __data_: c"file:///test/async-module.wasm".as_ptr(),
    __size_: 30,
    _of: std::marker::PhantomData,
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_SourceUrl_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_SourceUrl_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_SourceUrl_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_SourceUrl_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_SourceUrl_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_SourceUrl_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_SourceUrl_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_vtable {
        destroy: ApiWasmTest_WasmModuleCompilation_SourceUrl_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmModuleCompilation_SourceUrl_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmModuleCompilation_SourceUrl_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmModuleCompilation_SourceUrl_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _iscope =
            rt::scoped(Isolate_Scope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(cscope, Context_Scope);
        Context_Scope::ctor(cscope, context);
        let _cscope = rt::guard(cscope);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        // SetUrl cleanly replaces a URL provided via compile options.
        {
            rt::local!(compilation, WasmModuleCompilation);
            WasmModuleCompilation::ctor(
                compilation,
                &WasmModuleObject_CompileOptions {
                    builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                    imported_string_constants_module: std::ptr::null::<i8>(),
                    source_url: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"file:///test/original.wasm".as_ptr(),
                        __size_: 26,
                        _of: std::marker::PhantomData,
                    },
                },
            );
            let _compilation = rt::guard(compilation);
            WasmModuleCompilation::SetUrl(
                compilation,
                (*ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_TestBody_kSetUrl.p()).data(),
                26,
            );
            let module = ApiWasmTest::FinishModuleCompilation(
                this as *mut ApiWasmTest,
                compilation,
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<8>(kMinimalWasmModuleBytes.p()),
            );
            let _cmp: bool = {
                rt::temp!(t_1, CompiledWasmModule);
                CmpEQImpl_string_view_ref_string_ref(
                    *ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_TestBody_kSetUrl.p(),
                    CompiledWasmModule::source_url({
                        WasmModuleObject::GetCompiledModule(
                            t_1.p(),
                            Local::<WasmModuleObject>::op_arrow(&raw const module),
                        );
                        t_1.live()
                    }),
                )
            };
            rt::check!(_cmp, V8_Fatal, c"kSetUrl == module->GetCompiledModule().source_url()");
        }
        // Without a URL, a wasm:// URL is synthesized even for the same module bytes.
        {
            rt::local!(compilation, WasmModuleCompilation);
            WasmModuleCompilation::ctor(
                compilation,
                &WasmModuleObject_CompileOptions {
                    builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                    imported_string_constants_module: std::ptr::null::<i8>(),
                    source_url: basic_string_view::<i8, char_traits_i8>::new(),
                },
            );
            let _compilation_2 = rt::guard(compilation);
            let module = ApiWasmTest::FinishModuleCompilation(
                this as *mut ApiWasmTest,
                compilation,
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<8>(kMinimalWasmModuleBytes.p()),
            );
            let _cmp: bool = {
                rt::temp!(t_2, CompiledWasmModule);
                WasmModuleObject::GetCompiledModule(t_2.p(), Local::<WasmModuleObject>::op_arrow(&raw const module));
                CmpEQImpl_usize(
                    0,
                    string::find_i8_ptr_usize_const(
                        CompiledWasmModule::source_url(t_2.live()),
                        c"wasm://wasm/".as_ptr(),
                        0,
                    ),
                )
            };
            rt::check!(_cmp, V8_Fatal, c"0u == module->GetCompiledModule().source_url().find(\"wasm://wasm/\")");
        }
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_test_info_() {
    *ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_290b);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmModuleCompilation_SourceUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                669,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                669,
            ),
            unique_ptr_290b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmModuleCompilation_SourceUrl_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmModuleCompilation_SourceUrl_Test>::internal_new_8013b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmModuleCompilation_SourceUrl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

pub static ApiWasmTest_WasmModuleCompilation_SourceUrl_Test_TestBody_kSetUrl: rt::Const<
    basic_string_view<i8, char_traits_i8>,
> = rt::Const::new(basic_string_view::<i8, char_traits_i8> {
    __data_: c"file:///test/replaced.wasm".as_ptr(),
    __size_: 26,
    _of: std::marker::PhantomData,
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test_vtable {
        destroy: ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kCapacity: usize = 64 * 1024; // 64 KiB
        let reservation = V8::GetWasmMemoryReservationSizeInBytes(v8_wasm_memory_type::kMemory32, kCapacity);
        let reservation64 = V8::GetWasmMemoryReservationSizeInBytes(v8_wasm_memory_type::kMemory64, kCapacity);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"reservation".as_ptr(),
                c"kCapacity".as_ptr(),
                &raw const reservation,
                &raw const kCapacity,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        705,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"reservation64".as_ptr(),
                c"kCapacity".as_ptr(),
                &raw const reservation64,
                &raw const kCapacity,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        706,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test_test_info_() {
    *ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8805);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetWasmMemoryReservationSizeInBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                697,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                697,
            ),
            unique_ptr_8805::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test>>(
                    TestFactoryImpl::<ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test>::internal_new_6ee11(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_GetWasmMemoryReservationSizeInBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_vtable {
        destroy: ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The module we are about to compile. It contains two functions, each
        // returning a constant.
        if ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_module_bytes_guard.begin() {
            *ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_module_bytes.start() = [
                kWasmMagic as u8,
                (kWasmMagic >> 8) as u8,
                (kWasmMagic >> 16) as u8,
                (kWasmMagic >> 24) as u8,
                kWasmVersion as u8,
                (kWasmVersion >> 8) as u8,
                (kWasmVersion >> 16) as u8,
                (kWasmVersion >> 24) as u8,
                kTypeSectionCode as u8,
                5,
                (1i32 & ((1 << 7) - 1)) as u8,
                kWasmFunctionTypeCode,
                0,
                1,
                kI32Code,
                kFunctionSectionCode as u8,
                3,
                (2i32 & ((1 << 7) - 1)) as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kCodeSectionCode as u8,
                11,
                (2i32 & ((1 << 7) - 1)) as u8,
                4,
                0,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
                4,
                0,
                kExprI32Const as u8,
                (2i32 & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ];
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_module_bytes_guard.end();
        }
        let mut remaining_bytes = base_VectorOf_T_256_28c37::<u8, 33>(
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_module_bytes.p(),
        );
        let mut next_split = rt::room!(ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_726);
        next_split.remaining_bytes = &raw mut remaining_bytes;
        RandomNumberGenerator::ctor_isize(&raw mut next_split.rng, (*v8_flags.p()).random_seed.to_i32() as isize);
        let mut bytes_0 =
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_726::call(&raw mut next_split);
        let mut bytes_1 =
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_726::call(&raw mut next_split);
        // We spawn multiple threads to start compilation and deliver the bytes in
        // pieces from multiple threads. Eventually the foreground task will finish
        // compilation.
        let mut next_step = atomic_i32::__Cr_new_T_c444d(0);
        let mut compilation = unique_ptr_WasmModuleCompilation::new_157();
        let _compilation = rt::guard(&raw mut compilation);
        let mut threads = rt::room!([thread; 4]);
        {
            let mut t_2 = rt::room!(ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750);
            let mut t_3 = rt::room!(ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756);
            let mut t_1 = ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745 {
                compilation: &raw mut compilation,
                next_step: &raw mut next_step,
            };
            thread::__Cr_ctor_Lambda_0_Lambda_ref_218_eca1a(&raw mut threads as *mut thread, &raw mut t_1);
            thread::__Cr_ctor_Lambda_0_Lambda_ref_218_d843e((&raw mut threads as *mut thread).add(1), {
                t_2 = ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750 {
                    next_step: &raw mut next_step,
                    compilation: &raw mut compilation,
                    bytes_0: &raw mut bytes_0,
                };
                &raw mut t_2
            });
            thread::__Cr_ctor_Lambda_0_Lambda_ref_218_d9f71((&raw mut threads as *mut thread).add(2), {
                t_3 = ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756 {
                    next_step: &raw mut next_step,
                    compilation: &raw mut compilation,
                    bytes_1: &raw mut bytes_1,
                };
                &raw mut t_3
            });
            thread::__Cr_ctor_Lambda_0_Lambda_ref_218_4199d(
                (&raw mut threads as *mut thread).add(3),
                &mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762 {
                    next_step: &raw mut next_step,
                    compilation: &raw mut compilation,
                    remaining_bytes: &raw mut remaining_bytes,
                },
            );
        }
        let _threads = rt::guard(&raw mut threads);
        // Wait for background work to finish.
        while __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const next_step.base.base,
            memory_order_acquire,
        ) != 4
        {}
        let _iscope =
            rt::scoped(Isolate_Scope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(cscope, Context_Scope);
        Context_Scope::ctor(cscope, context);
        let _cscope = rt::guard(cscope);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        // Finish compilation from foreground.
        let mut no_caching_callback =
            __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57();
        let _no_caching_callback = rt::guard(&raw mut no_caching_callback);
        let mut module_object = MaybeLocal::<WasmModuleObject>::new();
        {
            rt::temp!(t_4, __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>);
            WasmModuleCompilation::Finish(
                compilation.op_arrow(),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const no_caching_callback,
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_ctor_Lambda_void_Lambda_647_75fa4(t_4.p(), ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_786 { module_object: &raw mut module_object });
                    t_4.live()
                },
            );
        }
        // Execute pending tasks.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::EmptyMessageQueues(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // The callback must have been called without any exception.
        rt::check!(!module_object.IsEmpty(), V8_Fatal, c"!module_object.IsEmpty()");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        rt::check!(
            !Isolate::HasPendingException(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->HasPendingException()"
        );
        // Join all background threads before finishing.
        for t in rt::each_in(&raw mut threads) {
            join(t);
        }
    }
}

pub static ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_test_info_() {
    *ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d953);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmModuleCompilation_MultiThreaded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                713,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                713,
            ),
            unique_ptr_d953::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test>::internal_new_0160c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

/// The module we are about to compile. It contains two functions, each
/// returning a constant.
pub static ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_module_bytes: rt::Late<[u8; 33]> =
    rt::Late::zeroed();

pub static ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_module_bytes_guard: rt::StaticGuard =
    rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_726 {
    pub remaining_bytes: *mut base_Vector_d161b<u8>,
    pub rng: RandomNumberGenerator,
}

impl ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_726 {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> base_Vector_d161b<u8> {
        if (*(*this).remaining_bytes).empty() {
            return base_Vector_d161b::<u8>::new();
        }
        let split =
            RandomNumberGenerator::NextInt_i32(&raw mut (*this).rng, (*(*this).remaining_bytes).size() as i32) as usize;
        let split_bytes = (*(*this).remaining_bytes).SubVector(0, split);
        base_Vector_d161b::<u8>::op_add_assign((*this).remaining_bytes, split);
        split_bytes
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745 {
    /// Start compilation.
    pub compilation: *mut unique_ptr_WasmModuleCompilation,
    pub next_step: *mut atomic_i32,
}

impl ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Start compilation.
        unique_ptr_WasmModuleCompilation::op_assign_unique_ptr_WasmModuleCompilation_ref(
            (*this).compilation,
            &mut rt::scoped(make_unique_WasmModuleCompilation_0(&WasmModuleObject_CompileOptions {
                builtins: WasmModuleObject_CompileOptions_Builtins::kNone as i32,
                imported_string_constants_module: std::ptr::null::<i8>(),
                source_url: basic_string_view::<i8, char_traits_i8>::new(),
            }))
            .0,
        );
        __atomic_base_i32_0::store(&raw mut (*(*this).next_step).base.base, 1, memory_order_release);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750 {
    pub next_step: *mut atomic_i32,
    /// Deliver first split of the module bytes.
    pub compilation: *mut unique_ptr_WasmModuleCompilation,
    pub bytes_0: *mut base_Vector_d161b<u8>,
}

impl ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        while __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(*this).next_step).base.base,
            memory_order_acquire,
        ) != 1
        {}
        // Deliver first split of the module bytes.
        WasmModuleCompilation::OnBytesReceived(
            (*(*this).compilation).op_arrow(),
            (*(*this).bytes_0).data(),
            (*(*this).bytes_0).size(),
        );
        __atomic_base_i32_0::store(&raw mut (*(*this).next_step).base.base, 2, memory_order_release);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756 {
    pub next_step: *mut atomic_i32,
    /// Deliver second split of the module bytes.
    pub compilation: *mut unique_ptr_WasmModuleCompilation,
    pub bytes_1: *mut base_Vector_d161b<u8>,
}

impl ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        while __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(*this).next_step).base.base,
            memory_order_acquire,
        ) != 2
        {}
        // Deliver second split of the module bytes.
        WasmModuleCompilation::OnBytesReceived(
            (*(*this).compilation).op_arrow(),
            (*(*this).bytes_1).data(),
            (*(*this).bytes_1).size(),
        );
        __atomic_base_i32_0::store(&raw mut (*(*this).next_step).base.base, 3, memory_order_release);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762 {
    pub next_step: *mut atomic_i32,
    /// Deliver remaining module bytes.
    pub compilation: *mut unique_ptr_WasmModuleCompilation,
    pub remaining_bytes: *mut base_Vector_d161b<u8>,
}

impl ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        while __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(*this).next_step).base.base,
            memory_order_acquire,
        ) != 3
        {}
        // Deliver remaining module bytes.
        WasmModuleCompilation::OnBytesReceived(
            (*(*this).compilation).op_arrow(),
            (*(*this).remaining_bytes).data(),
            (*(*this).remaining_bytes).size(),
        );
        __atomic_base_i32_0::store(&raw mut (*(*this).next_step).base.base, 4, memory_order_release);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_786 {
    pub module_object: *mut MaybeLocal<WasmModuleObject>,
}

impl ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_786 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module_or_error: variant_5f3a) {
        rt::check!(
            __Cr_holds_alternative_T_1345_975eb::<Local<WasmModuleObject>, Local<Value>, 0>(module_or_error),
            V8_Fatal,
            c"std::holds_alternative<Local<WasmModuleObject>>(module_or_error)"
        );
        rt::check!((*(*this).module_object).IsEmpty(), V8_Fatal, c"module_object.IsEmpty()");
        *(*this).module_object =
            MaybeLocal::<WasmModuleObject>::v8_new_T_741_65e77(*__Cr_get_T_1393_0fdf7::<
                Local<WasmModuleObject>,
                Local<Value>,
            >(&raw mut module_or_error));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmMemoryObjectGetBuffer_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_WasmMemoryObjectGetBuffer_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_WasmMemoryObjectGetBuffer_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_WasmMemoryObjectGetBuffer_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_WasmMemoryObjectGetBuffer_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_WasmMemoryObjectGetBuffer_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_WasmMemoryObjectGetBuffer_Test),
    pub Setup: unsafe fn(*mut ApiWasmTest_WasmMemoryObjectGetBuffer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_WasmMemoryObjectGetBuffer_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_WasmMemoryObjectGetBuffer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_WasmMemoryObjectGetBuffer_Test_vtable {
        destroy: ApiWasmTest_WasmMemoryObjectGetBuffer_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_WasmMemoryObjectGetBuffer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_WasmMemoryObjectGetBuffer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_WasmMemoryObjectGetBuffer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_WasmMemoryObjectGetBuffer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let unshared_memory = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"new WebAssembly.Memory({initial: 1})".as_ptr(),
        )
        .v8_As_const_432_fa655::<WasmMemoryObject>();
        let unshared_buffer =
            WasmMemoryObject::GetBuffer(Local::<WasmMemoryObject>::op_arrow(&raw const unshared_memory));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArrayBufferBase(
                    Local::<ArrayBufferBase>::op_arrow(&raw const unshared_buffer) as *const Value,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        813,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_buffer->IsArrayBufferBase()".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArrayBuffer(
                    Local::<ArrayBufferBase>::op_arrow(&raw const unshared_buffer) as *const Value,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        814,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_buffer->IsArrayBuffer()".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsSharedArrayBuffer(
                    Local::<ArrayBufferBase>::op_arrow(&raw const unshared_buffer) as *const Value,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        815,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_buffer->IsSharedArrayBuffer()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ArrayBufferBase::IsShared(
                    Local::<ArrayBufferBase>::op_arrow(&raw const unshared_buffer),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        816,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_buffer->IsShared()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let shared_memory = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"new WebAssembly.Memory({initial: 1, maximum: 1, shared: true})".as_ptr(),
        )
        .v8_As_const_432_fa655::<WasmMemoryObject>();
        let shared_buffer = WasmMemoryObject::GetBuffer(Local::<WasmMemoryObject>::op_arrow(&raw const shared_memory));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArrayBufferBase(
                    Local::<ArrayBufferBase>::op_arrow(&raw const shared_buffer) as *const Value,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        822,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_buffer->IsArrayBufferBase()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArrayBuffer(
                    Local::<ArrayBufferBase>::op_arrow(&raw const shared_buffer) as *const Value,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        823,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_buffer->IsArrayBuffer()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsSharedArrayBuffer(
                    Local::<ArrayBufferBase>::op_arrow(&raw const shared_buffer) as *const Value,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        824,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_buffer->IsSharedArrayBuffer()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ArrayBufferBase::IsShared(
                    Local::<ArrayBufferBase>::op_arrow(&raw const shared_buffer),
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        825,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_buffer->IsShared()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArrayBuffer(Local::<ArrayBuffer>::op_arrow(
                    &WasmMemoryObject::Buffer(Local::<WasmMemoryObject>::op_arrow(&raw const unshared_memory)),
                ) as *const Value)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unshared_memory->Buffer()->IsArrayBuffer()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsSharedArrayBuffer(
                    Local::<ArrayBuffer>::op_arrow(&WasmMemoryObject::Buffer(Local::<WasmMemoryObject>::op_arrow(
                        &raw const shared_memory,
                    ))) as *const Value,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        829,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_memory->Buffer()->IsSharedArrayBuffer()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }
}

pub static ApiWasmTest_WasmMemoryObjectGetBuffer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_WasmMemoryObjectGetBuffer_Test_test_info_() {
    *ApiWasmTest_WasmMemoryObjectGetBuffer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d960);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmMemoryObjectGetBuffer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                805,
            ),
            unique_ptr_d960::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_WasmMemoryObjectGetBuffer_Test>>(
                    TestFactoryImpl::<ApiWasmTest_WasmMemoryObjectGetBuffer_Test>::internal_new_2e4e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_WasmMemoryObjectGetBuffer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test {
    pub base: ApiWasmTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_vtable {
    pub destroy: unsafe fn(*mut ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test),
    pub delete: unsafe fn(*mut ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test),
    pub SetUp: unsafe fn(*mut ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test),
    pub TearDown: unsafe fn(*mut ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test),
    pub TestBody: unsafe fn(*mut ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test),
    pub Setup:
        unsafe fn(*mut ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_VTABLE: rt::Const<(
    rt::VTable<ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_vtable {
        destroy: ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test::dtor,
        delete: |p0| unsafe {
            ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiWasmTest::ctor(this as *mut ApiWasmTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut empty_buffer = OwnedBuffer::new();
        let _empty_buffer = rt::guard(&raw mut empty_buffer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OwnedBuffer::empty(&raw const empty_buffer)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        835,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty_buffer.empty()".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OwnedBuffer::as_span(&raw const empty_buffer).empty()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        836,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty_buffer.as_span().empty()".as_ptr(),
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
            EqHelper::Compare_const_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"empty_buffer.as_span().data()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                OwnedBuffer::as_span(&raw const empty_buffer).data(),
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
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        837,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let mut backing = make_unique_usize::<u8>(size_of::<[u8; 4]>());
        let _backing = rt::guard(&raw mut backing);
        __Cr_copy_T_T_T_128_abaf9::<u8>(
            __Cr_begin_T_23_2e67b::<u8, 4>(ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_TestBody_kPayload.p()),
            __Cr_end_T_28_45b61::<u8, 4>(ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_TestBody_kPayload.p()),
            backing.get(),
        );
        let raw_ptr = backing.get() as *const u8;
        let mut owned = OwnedBuffer::new_unique_ptr_const_u8_array(
            unique_ptr_const_u8_array::new_u8_array_4f44(&raw mut backing),
            size_of::<[u8; 4]>(),
        );
        let _owned = rt::guard(&raw mut owned);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OwnedBuffer::empty(&raw const owned)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        849,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"owned.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8_ptr_const_u8_ptr(
                &raw mut gtest_ar,
                c"raw_ptr".as_ptr(),
                c"owned.as_span().data()".as_ptr(),
                &raw const raw_ptr,
                &OwnedBuffer::as_span(&raw const owned).data(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        850,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(kPayload)".as_ptr(),
                c"owned.as_span().size()".as_ptr(),
                &size_of::<[u8; 4]>(),
                &OwnedBuffer::as_span(&raw const owned).size(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        851,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(equal.call_u8_array_ref_5aa9(
                    ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_TestBody_kPayload.p(),
                    OwnedBuffer::as_span(&raw const owned),
                    equal_to { _empty: 0 },
                    identity { _empty: 0 },
                    identity { _empty: 0 },
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, string);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        852,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::ranges::equal(kPayload, owned.as_span())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        // Move construction transfers ownership and leaves the source empty.
        let mut move_constructed = OwnedBuffer::new_OwnedBuffer_ref(&raw mut owned);
        let _move_constructed = rt::guard(&raw mut move_constructed);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OwnedBuffer::empty(&raw const owned)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, string);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        856,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"owned.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OwnedBuffer::as_span(&raw const owned).empty()),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, string);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        857,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"owned.as_span().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"owned.as_span().data()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                OwnedBuffer::as_span(&raw const owned).data(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        858,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8_ptr_const_u8_ptr(
                &raw mut gtest_ar,
                c"raw_ptr".as_ptr(),
                c"move_constructed.as_span().data()".as_ptr(),
                &raw const raw_ptr,
                &OwnedBuffer::as_span(&raw const move_constructed).data(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        859,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(kPayload)".as_ptr(),
                c"move_constructed.as_span().size()".as_ptr(),
                &size_of::<[u8; 4]>(),
                &OwnedBuffer::as_span(&raw const move_constructed).size(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        860,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        // Move assignment also leaves the source empty.
        let mut move_assigned = OwnedBuffer::new();
        let _move_assigned = rt::guard(&raw mut move_assigned);
        OwnedBuffer::op_assign(&raw mut move_assigned, &raw mut move_constructed);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OwnedBuffer::empty(&raw const move_constructed)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_47, string);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        865,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_47.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_constructed.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_47.live()
                        }),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    OwnedBuffer::as_span(&raw const move_constructed).empty(),
                ),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_51, string);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        866,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_51.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_constructed.as_span().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_51.live()
                        }),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"move_constructed.as_span().data()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                OwnedBuffer::as_span(&raw const move_constructed).data(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        867,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8_ptr_const_u8_ptr(
                &raw mut gtest_ar,
                c"raw_ptr".as_ptr(),
                c"move_assigned.as_span().data()".as_ptr(),
                &raw const raw_ptr,
                &OwnedBuffer::as_span(&raw const move_assigned).data(),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        868,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(kPayload)".as_ptr(),
                c"move_assigned.as_span().size()".as_ptr(),
                &size_of::<[u8; 4]>(),
                &OwnedBuffer::as_span(&raw const move_assigned).size(),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                        869,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
    }
}

pub static ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_test_info_() {
    *ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82f2);
        string::ctor_0(t_1.p(), c"ApiWasmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OwnedBufferSpanAndMoveSemantics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiWasmTest(),
            SuiteApiResolver::<ApiWasmTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                833,
            ),
            SuiteApiResolver::<ApiWasmTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-wasm-unittest.cc".as_ptr(),
                833,
            ),
            unique_ptr_82f2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test>>(
                    TestFactoryImpl::<ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test>::internal_new_914b9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiWasmTest::dtor(this as *mut ApiWasmTest); }
}

pub static ApiWasmTest_OwnedBufferSpanAndMoveSemantics_Test_TestBody_kPayload: rt::Const<[u8; 4]> =
    rt::Const::new([10, 20, 30, 40]);
