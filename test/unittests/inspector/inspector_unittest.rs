// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/inspector/inspector-unittest.cc

use crate::gen_::src::inspector::protocol::Runtime::RemoteObject;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::Exception;
use crate::include::v8_external::{External, kExternalPointerTypeTagDefault};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{
    StringBuffer, StringBuffer_vtable, StringView, V8ContextInfo, V8Inspector, V8InspectorClient,
    V8InspectorClient_vtable, V8InspectorSession, V8InspectorSession_EvaluateResult, V8Inspector_Channel,
    V8Inspector_Channel_vtable, V8StackTrace, v8_inspector_session_evaluate_result_result_type,
};
use crate::include::v8_isolate::{Isolate, Isolate_MessageErrorLevel};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Integer, Name, Null, Primitive, String_, String__Utf8Value, Undefined, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, constructor_behavior,
    intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_43a5_643a5, __Cr_unique_ptr_578c_7578c, __Cr_unique_ptr_9e9d_09e9d,
    __Cr_unique_ptr_DeepSerializedValue_a42c1, __Cr_unique_ptr_RemoteObject_1e809, __Cr_unique_ptr_bab3_1bab3,
    __Cr_unique_ptr_eb08_feb08, __Cr_unique_ptr_f81d_cf81d, make_unique_T_712, make_unique_unique_ptr_StringBuffer_ref,
    make_unique_usize, unique_ptr_076e, unique_ptr_08aa, unique_ptr_21e3, unique_ptr_29ec, unique_ptr_36d8,
    unique_ptr_4425, unique_ptr_495c, unique_ptr_4a91, unique_ptr_4f19, unique_ptr_5a01, unique_ptr_614c,
    unique_ptr_6475, unique_ptr_8b1f, unique_ptr_DeepSerializationResult, unique_ptr_StringBuffer,
    unique_ptr_V8Inspector, unique_ptr_V8InspectorImpl, unique_ptr_V8InspectorSession, unique_ptr_V8StackTrace,
    unique_ptr_a7f0, unique_ptr_abf7, unique_ptr_b91a, unique_ptr_b97b, unique_ptr_c770, unique_ptr_cdcb,
    unique_ptr_e092, unique_ptr_f023, unique_ptr_fa8f, unique_ptr_fe0a,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ScriptOrigin_1};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_String16, vector_string, vector_unique_ptr_u8_array};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::map_i32_string;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_i32_String16};
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::common::globals::garbage_collection_reason;
use crate::src::copies::base::logging::CmpEQImpl_isize_i32;
use crate::src::debug::debug::Debug;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::heap::{EmbedderStackStateScope, Heap, embedder_stack_state_origin, gc_flag};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, toString16, toStringView};
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_ref_string_ref;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_8b32;
use crate::test_::unittests::copies::lib::string::string_npos_;
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_Local_Value_ref_Local_Value_ref, CmpEQImpl_ResultType_ResultType, CmpEQImpl_string_ref_const_i8_ptr,
    CmpEQImpl_u8_i32, CmpEQImpl_vector_u8_ref_vector_u8_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestShadowRealmWithContext, GetTypeId_TestWithContext,
};
use crate::test_::unittests::heap::heap_utils::InvokeMajorGC_GCFlag;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateMixin_dc3d,
    WithIsolateScopeMixin, WithShadowRealmFeatureFlagsMixin_Test,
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
    CodeLocation, SuiteApiResolver_TestShadowRealmWithContext, SuiteApiResolver_TestWithContext, TestFactoryBase,
    TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::libc__::src::src::string::to_string_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopChannel {
    pub base: V8Inspector_Channel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopChannel_vtable {
    pub destroy: unsafe fn(*mut NoopChannel),
    pub delete: unsafe fn(*mut NoopChannel),
    pub sendResponse: unsafe fn(*mut NoopChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut NoopChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut NoopChannel),
}

pub static NoopChannel_VTABLE: rt::Const<(rt::VTable<NoopChannel_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoopChannel_vtable {
        destroy: NoopChannel::dtor,
        delete: |p0| unsafe {
            NoopChannel::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sendResponse: |p0, p1, p2| unsafe { NoopChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
        sendNotification: |p0, p1| unsafe { NoopChannel::sendNotification(p0, rt::same_bytes(p1)) },
        flushProtocolNotifications: NoopChannel::flushProtocolNotifications,
    },
},));

impl NoopChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8Inspector_Channel::new() };
        this.base.vptr = &raw const NoopChannel_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel); }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}
}

pub unsafe fn WrapOnInterrupt(isolate: *mut Isolate, data: *mut rt::c_void) {
    let object_group: *const i8 = rt::EMPTY.as_ptr();
    let object_group_view = StringView::new_u8_ptr(object_group as *const u8, rt::strlen(object_group));
    &mut rt::scoped(V8InspectorSessionImpl::wrapObject(
        data as *mut V8InspectorSessionImpl,
        Isolate::GetCurrentContext(isolate),
        Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
        object_group_view,
        false,
    ))
    .0 as *mut __Cr_unique_ptr_RemoteObject_1e809;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_WrapInsideWrapOnInterrupt_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_WrapInsideWrapOnInterrupt_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_WrapInsideWrapOnInterrupt_Test),
    pub delete: unsafe fn(*mut InspectorTest_WrapInsideWrapOnInterrupt_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_WrapInsideWrapOnInterrupt_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_WrapInsideWrapOnInterrupt_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_WrapInsideWrapOnInterrupt_Test),
    pub Setup: unsafe fn(*mut InspectorTest_WrapInsideWrapOnInterrupt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_WrapInsideWrapOnInterrupt_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_WrapInsideWrapOnInterrupt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_WrapInsideWrapOnInterrupt_Test_vtable {
        destroy: InspectorTest_WrapInsideWrapOnInterrupt_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_WrapInsideWrapOnInterrupt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_WrapInsideWrapOnInterrupt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_WrapInsideWrapOnInterrupt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_WrapInsideWrapOnInterrupt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let name: *const i8 = rt::EMPTY.as_ptr();
        let name_view = StringView::new_u8_ptr(name as *const u8, rt::strlen(name));
        let context_info = V8ContextInfo::new(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            1,
            name_view,
        );
        let this_1 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_1 as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = NoopChannel::new();
        let state: *const i8 = c"{}".as_ptr();
        let state_view = StringView::new_u8_ptr(state as *const u8, rt::strlen(state));
        let this_2 = inspector.op_arrow();
        let mut session: unique_ptr_V8InspectorSession = V8InspectorImpl::connect(
            this_2 as *mut V8InspectorImpl,
            1,
            &raw mut channel as *mut V8Inspector_Channel,
            state_view,
            V8Inspector::kFullyTrusted,
            V8Inspector::kNotWaitingForDebugger,
        );
        let _session = rt::guard(&raw mut session);
        let object_group: *const i8 = rt::EMPTY.as_ptr();
        let object_group_view = StringView::new_u8_ptr(object_group as *const u8, rt::strlen(object_group));
        Isolate::RequestInterrupt(isolate, Some(WrapOnInterrupt), session.get() as *mut rt::c_void);
        let this_3 = session.op_arrow();
        &mut rt::scoped(V8InspectorSessionImpl::wrapObject(
            this_3 as *mut V8InspectorSessionImpl,
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
            object_group_view,
            false,
        ))
        .0 as *mut __Cr_unique_ptr_RemoteObject_1e809;
    }
}

pub static InspectorTest_WrapInsideWrapOnInterrupt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_WrapInsideWrapOnInterrupt_Test_test_info_() {
    *InspectorTest_WrapInsideWrapOnInterrupt_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4425);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapInsideWrapOnInterrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_4425::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_WrapInsideWrapOnInterrupt_Test>>(
                    TestFactoryImpl::<InspectorTest_WrapInsideWrapOnInterrupt_Test>::internal_new_1dc0c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_WrapInsideWrapOnInterrupt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn CreateShadowRealmContext(initiator_context: Local<Context>) -> MaybeLocal<Context> {
    MaybeLocal::<Context>::v8_new_T_741_65e77(Context::New(
        Isolate::GetCurrent(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    ))
}

pub unsafe fn CreateShadowRealmContext_plain(p0: usize) -> MaybeLocal<Context> {
    CreateShadowRealmContext(rt::same_bytes(p0))
}

/// Collects every protocol response so the test can inspect the JSON.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectingChannel {
    pub base: V8Inspector_Channel,
    pub m_responses: vector_String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectingChannel_vtable {
    pub destroy: unsafe fn(*mut CollectingChannel),
    pub delete: unsafe fn(*mut CollectingChannel),
    pub sendResponse: unsafe fn(*mut CollectingChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut CollectingChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut CollectingChannel),
}

impl rt::Destroy for CollectingChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectingChannel) { CollectingChannel::dtor(this) }
}

pub static CollectingChannel_VTABLE: rt::Const<(rt::VTable<CollectingChannel_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectingChannel_vtable {
            destroy: CollectingChannel::dtor,
            delete: |p0| unsafe {
                CollectingChannel::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe { CollectingChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { CollectingChannel::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: CollectingChannel::flushProtocolNotifications,
        },
    },));

impl CollectingChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8Inspector_Channel::new(), m_responses: vector_String16::new() };
        this.base.vptr = &raw const CollectingChannel_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CollectingChannel_VTABLE.0.0.slots as *const rt::Table;
        vector_String16::__Cr_dtor_2ee67(&raw mut (*this).m_responses);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        {
            let mut t_3 = rt::room!(StringView);
            rt::temp!(t_1, String16);
            toString16(t_1.p(), {
                let this_2 = message.op_arrow() as *const StringBuffer;
                t_3 = ((**(this_2 as *const *const StringBuffer_vtable)).string)(this_2);
                &raw const t_3
            });
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut (*this).m_responses, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn lastResponse(this: *const Self) -> *const String16 {
        vector_String16::back_const(&raw const (*this).m_responses)
    }
}

/// Runtime.getProperties must not invoke a getter that is a ShadowRealm wrapped
/// function: such a getter runs user JavaScript in the shadow realm.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test),
    pub delete: unsafe fn(*mut InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test),
    pub SetUp: unsafe fn(*mut InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test),
    pub TearDown: unsafe fn(*mut InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test),
    pub TestBody: unsafe fn(*mut InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test),
    pub Setup: unsafe fn(
        *mut InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_vtable {
        destroy: InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test::dtor,
        delete: |p0| unsafe {
            InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>::v8_ctor_4fd15(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Runtime.getProperties must not invoke a getter that is a ShadowRealm wrapped
        // function: such a getter runs user JavaScript in the shadow realm.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Isolate::SetHostCreateShadowRealmContextCallback(isolate, Some(CreateShadowRealmContext_plain));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info = V8ContextInfo::new(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>::v8_context::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin_Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>),
            1,
            StringView::new(),
        );
        let this_1 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_1 as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = CollectingChannel::new();
        let _channel = rt::guard(&raw mut channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_3, String16);
            let this_2 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_2 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_3.p(), c"{}".as_ptr());
                    t_3.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        // The holder is itself callable so that the wrapped getter's receiver can
        // be wrapped for the shadow realm (GetWrappedValue requires a callable or a
        // primitive).
        WithIsolateScopeMixin::<WithIsolateMixin_dc3d>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_dc3d>, c"globalThis.realm = new ShadowRealm();realm.evaluate('globalThis.calls = 0');globalThis.obj = function holder() {};Object.defineProperty(obj, 'x', {  configurable: true, enumerable: true,  get: realm.evaluate('() => { globalThis.calls++; return 42; }')});".as_ptr());
        {
            rt::temp!(t_5, String16);
            let this_4 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_4 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"obj\", \"contextId\": 1}}".as_ptr());
                    t_5.live()
                }),
                StringView::new(),
            );
        }
        rt::local!(response, string);
        String16::utf8(response, CollectingChannel::lastResponse(&raw const channel));
        let _response = rt::guard(response);
        let mut object_id_start = string::find_i8_ptr_usize_const(
            response,
            InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_TestBody_kObjectIdKey.p()
                as *const i8,
            0,
        );
        let _cmp = CmpNEImpl_usize_usize(object_id_start, usize::MAX);
        rt::check!(_cmp, V8_Fatal, c"object_id_start != std::string::npos");
        object_id_start = object_id_start.wrapping_add(12);
        let object_id_end = string::find_i8_ptr_usize_const(response, c"\"".as_ptr(), object_id_start);
        let _cmp = CmpNEImpl_usize_usize(object_id_end, usize::MAX);
        rt::check!(_cmp, V8_Fatal, c"object_id_end != std::string::npos");
        let mut object_id = rt::room!(string);
        string::__Cr_substr_usize_usize_const_bd081(
            &raw mut object_id,
            response,
            object_id_start,
            object_id_end.wrapping_sub(object_id_start),
        );
        let _object_id = rt::guard(&raw mut object_id);
        let mut command = rt::room!(string);
        {
            rt::temp!(t_6, string);
            op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c"{\"id\": 2, \"method\": \"Runtime.getProperties\", \"params\": {\"ownProperties\": true, \"objectId\": \"".as_ptr(), &raw const object_id);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut command,
                t_6.live(),
                c"\"}}".as_ptr(),
            );
        }
        let _command = rt::guard(&raw mut command);
        {
            rt::temp!(t_8, String16);
            let this_7 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_7 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_8.p(), string::__Cr_c_str_const_e0295(&raw const command));
                    t_8.live()
                }),
                StringView::new(),
            );
        }
        // The property must be reported as an accessor, not as an eagerly evaluated
        // value: the inspector must not run the wrapped getter.
        let _cmp: bool = {
            rt::temp!(t_9, string);
            String16::utf8(t_9.p(), CollectingChannel::lastResponse(&raw const channel));
            CmpEQImpl_usize_usize(
                string::find_i8_ptr_usize_const(
                    t_9.live(),
                    c"\"name\":\"x\",\"value\":{\"type\":\"number\",\"value\":42".as_ptr(),
                    0,
                ),
                usize::MAX,
            )
        };
        rt::check!(_cmp, V8_Fatal, c"channel.lastResponse().utf8().find( \"\\\"name\\\":\\\"x\\\",\\\"value\\\":{\\\"type\\\":\\\"number\\\",\\\"value\\\":42\") == std::string::npos");
        // And the wrapped function must not have run.
        let calls = WithIsolateScopeMixin::<WithIsolateMixin_dc3d>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_dc3d>,
            c"realm.evaluate('String(calls)')".as_ptr(),
        );
        rt::local!(calls_utf8, String__Utf8Value);
        String__Utf8Value::ctor(calls_utf8, isolate, calls);
        let _calls_utf8 = rt::guard(calls_utf8);
        let _cmp: bool = {
            rt::temp!(t_10, string);
            rt::temp!(t_11, string);
            string::ctor_0(t_10.p(), String__Utf8Value::op_deref(calls_utf8), rt::zeroed!(allocator<i8>));
            CmpEQImpl_string_ref_string_ref(t_10.live(), {
                string::ctor_0(t_11.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                t_11.live()
            })
        };
        rt::check!(_cmp, V8_Fatal, c"std::string(*calls_utf8) == std::string(\"0\")");
    }
}

pub static InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_test_info_() {
    *InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f023);
        string::ctor_0(t_1.p(), c"InspectorShadowRealmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetPropertiesDoesNotCallWrappedFunctionGetter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTypeId_TestShadowRealmWithContext(),
            SuiteApiResolver_TestShadowRealmWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver_TestShadowRealmWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_f023::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test>,
                >(TestFactoryImpl::<
                    InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test,
                >::internal_new_39e19());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>::v8_dtor_edfee(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>,
        );
    }
}

pub static InspectorShadowRealmTest_GetPropertiesDoesNotCallWrappedFunctionGetter_Test_TestBody_kObjectIdKey:
    rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"\"objectId\":\""));

/// Runtime.getProperties still eagerly evaluates builtin getters (e.g.
/// Map.prototype.size).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test),
    pub delete: unsafe fn(*mut InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_vtable {
        destroy: InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Runtime.getProperties still eagerly evaluates builtin getters (e.g.
        // Map.prototype.size).
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info = V8ContextInfo::new(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            1,
            StringView::new(),
        );
        let this_1 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_1 as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = CollectingChannel::new();
        let _channel = rt::guard(&raw mut channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_3, String16);
            let this_2 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_2 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_3.p(), c"{}".as_ptr());
                    t_3.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"globalThis.map = new Map([['a', 1], ['b', 2]]);".as_ptr(),
        );
        {
            rt::temp!(t_5, String16);
            let this_4 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_4 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"map\", \"contextId\": 1}}".as_ptr());
                    t_5.live()
                }),
                StringView::new(),
            );
        }
        rt::local!(response, string);
        String16::utf8(response, CollectingChannel::lastResponse(&raw const channel));
        let _response = rt::guard(response);
        let mut object_id_start = string::find_i8_ptr_usize_const(
            response,
            InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_TestBody_kObjectIdKey.p() as *const i8,
            0,
        );
        let _cmp = CmpNEImpl_usize_usize(object_id_start, usize::MAX);
        rt::check!(_cmp, V8_Fatal, c"object_id_start != std::string::npos");
        object_id_start = object_id_start.wrapping_add(12);
        let object_id_end = string::find_i8_ptr_usize_const(response, c"\"".as_ptr(), object_id_start);
        let _cmp = CmpNEImpl_usize_usize(object_id_end, usize::MAX);
        rt::check!(_cmp, V8_Fatal, c"object_id_end != std::string::npos");
        let mut object_id = rt::room!(string);
        string::__Cr_substr_usize_usize_const_bd081(
            &raw mut object_id,
            response,
            object_id_start,
            object_id_end.wrapping_sub(object_id_start),
        );
        let _object_id = rt::guard(&raw mut object_id);
        let mut command = rt::room!(string);
        {
            rt::temp!(t_6, string);
            op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c"{\"id\": 2, \"method\": \"Runtime.getProperties\", \"params\": {\"ownProperties\": false, \"accessorPropertiesOnly\": false, \"objectId\": \"".as_ptr(), &raw const object_id);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut command,
                t_6.live(),
                c"\"}}".as_ptr(),
            );
        }
        let _command = rt::guard(&raw mut command);
        {
            rt::temp!(t_8, String16);
            let this_7 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_7 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_8.p(), string::__Cr_c_str_const_e0295(&raw const command));
                    t_8.live()
                }),
                StringView::new(),
            );
        }
        // Map.prototype.size is a builtin getter, so it must be eagerly evaluated to
        // value: 2.
        let _cmp: bool = {
            rt::temp!(t_9, string);
            String16::utf8(t_9.p(), CollectingChannel::lastResponse(&raw const channel));
            CmpNEImpl_usize_usize(
                string::find_i8_ptr_usize_const(
                    t_9.live(),
                    c"\"name\":\"size\",\"value\":{\"type\":\"number\",\"value\":2".as_ptr(),
                    0,
                ),
                usize::MAX,
            )
        };
        rt::check!(_cmp, V8_Fatal, c"channel.lastResponse().utf8().find( \"\\\"name\\\":\\\"size\\\",\\\"value\\\":{\\\"type\\\":\\\"number\\\",\\\"value\\\":2\") != std::string::npos");
    }
}

pub static InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_test_info_() {
    *InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_bab3_1bab3);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetPropertiesEagerlyEvaluatesBuiltinGetter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    182,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                182,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                182,
            ),
            __Cr_unique_ptr_bab3_1bab3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test,
                >::internal_new_ea263());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static InspectorTest_GetPropertiesEagerlyEvaluatesBuiltinGetter_Test_TestBody_kObjectIdKey: rt::Const<[i8; 13]> =
    rt::Const::new(rt::chars(b"\"objectId\":\""));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_BinaryFromBase64_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_BinaryFromBase64_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_BinaryFromBase64_Test),
    pub delete: unsafe fn(*mut InspectorTest_BinaryFromBase64_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_BinaryFromBase64_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_BinaryFromBase64_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_BinaryFromBase64_Test),
    pub Setup: unsafe fn(*mut InspectorTest_BinaryFromBase64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_BinaryFromBase64_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_BinaryFromBase64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_BinaryFromBase64_Test_vtable {
        destroy: InspectorTest_BinaryFromBase64_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_BinaryFromBase64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_BinaryFromBase64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_BinaryFromBase64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_BinaryFromBase64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let checkBinary = InspectorTest_BinaryFromBase64_Test_TestBody_Lambda { _empty: 0 };
        {
            let mut success = false;
            let mut binary: Binary = {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                Binary::fromBase64(t_1.live(), &raw mut success)
            };
            let _binary = rt::guard(&raw mut binary);
            rt::check!(success, V8_Fatal, c"success");
            {
                rt::temp!(t_4, vector_JsType);
                *t_4.p() = vector_JsType::new();
                let a_3 = t_4.live() as *const vector_JsType;
                InspectorTest_BinaryFromBase64_Test_TestBody_Lambda::call(&raw const checkBinary, binary, a_3);
            }
        }
        {
            let mut success = false;
            let mut binary: Binary = {
                rt::temp!(t_5, String16);
                String16::ctor_i8_ptr(t_5.p(), c"YQ==".as_ptr());
                Binary::fromBase64(t_5.live(), &raw mut success)
            };
            let _binary_2 = rt::guard(&raw mut binary);
            rt::check!(success, V8_Fatal, c"success");
            {
                let mut t_9 = rt::room!([u8; 1]);
                rt::temp!(t_7, vector_JsType);
                vector_JsType::__Cr_ctor_T_494ed(
                    t_7.p(),
                    initializer_list::<u8> {
                        __begin_: {
                            t_9 = [b'a'];
                            &raw const t_9
                        } as *const u8,
                        __size_: 1,
                    },
                );
                let a_8 = t_7.live() as *const vector_JsType;
                InspectorTest_BinaryFromBase64_Test_TestBody_Lambda::call(&raw const checkBinary, binary, a_8);
            }
        }
        {
            let mut success = false;
            let mut binary: Binary = {
                rt::temp!(t_10, String16);
                String16::ctor_i8_ptr(t_10.p(), c"YWI=".as_ptr());
                Binary::fromBase64(t_10.live(), &raw mut success)
            };
            let _binary_3 = rt::guard(&raw mut binary);
            rt::check!(success, V8_Fatal, c"success");
            {
                let mut t_14 = rt::room!([u8; 2]);
                rt::temp!(t_12, vector_JsType);
                vector_JsType::__Cr_ctor_T_494ed(
                    t_12.p(),
                    initializer_list::<u8> {
                        __begin_: {
                            t_14 = [b'a', b'b'];
                            &raw const t_14
                        } as *const u8,
                        __size_: 2,
                    },
                );
                let a_13 = t_12.live() as *const vector_JsType;
                InspectorTest_BinaryFromBase64_Test_TestBody_Lambda::call(&raw const checkBinary, binary, a_13);
            }
        }
        {
            let mut success = false;
            let mut binary: Binary = {
                rt::temp!(t_15, String16);
                String16::ctor_i8_ptr(t_15.p(), c"YWJj".as_ptr());
                Binary::fromBase64(t_15.live(), &raw mut success)
            };
            let _binary_4 = rt::guard(&raw mut binary);
            rt::check!(success, V8_Fatal, c"success");
            {
                let mut t_19 = rt::room!([u8; 3]);
                rt::temp!(t_17, vector_JsType);
                vector_JsType::__Cr_ctor_T_494ed(
                    t_17.p(),
                    initializer_list::<u8> {
                        __begin_: {
                            t_19 = [b'a', b'b', b'c'];
                            &raw const t_19
                        } as *const u8,
                        __size_: 3,
                    },
                );
                let a_18 = t_17.live() as *const vector_JsType;
                InspectorTest_BinaryFromBase64_Test_TestBody_Lambda::call(&raw const checkBinary, binary, a_18);
            }
        }
        {
            let mut success = false;
            // Wrong input length:
            let _binary_5 = rt::scoped({
                rt::temp!(t_20, String16);
                String16::ctor_i8_ptr(t_20.p(), c"Y".as_ptr());
                Binary::fromBase64(t_20.live(), &raw mut success)
            });
            rt::check!(!success, V8_Fatal, c"!success");
        }
        {
            let mut success = false;
            // Invalid space:
            let _binary_6 = rt::scoped({
                rt::temp!(t_21, String16);
                String16::ctor_i8_ptr(t_21.p(), c"=AAA".as_ptr());
                Binary::fromBase64(t_21.live(), &raw mut success)
            });
            rt::check!(!success, V8_Fatal, c"!success");
        }
        {
            let mut success = false;
            // Invalid space in a non-final block of four:
            let _binary_7 = rt::scoped({
                rt::temp!(t_22, String16);
                String16::ctor_i8_ptr(t_22.p(), c"AAA=AAAA".as_ptr());
                Binary::fromBase64(t_22.live(), &raw mut success)
            });
            rt::check!(!success, V8_Fatal, c"!success");
        }
        {
            let mut success = false;
            // Invalid invalid space in second to last position:
            let _binary_8 = rt::scoped({
                rt::temp!(t_23, String16);
                String16::ctor_i8_ptr(t_23.p(), c"AA=A".as_ptr());
                Binary::fromBase64(t_23.live(), &raw mut success)
            });
            rt::check!(!success, V8_Fatal, c"!success");
        }
        {
            let mut success = false;
            // Invalid character:
            let _binary_9 = rt::scoped({
                rt::temp!(t_24, String16);
                String16::ctor_i8_ptr(t_24.p(), c" ".as_ptr());
                Binary::fromBase64(t_24.live(), &raw mut success)
            });
            rt::check!(!success, V8_Fatal, c"!success");
        }
    }
}

pub static InspectorTest_BinaryFromBase64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_BinaryFromBase64_Test_test_info_() {
    *InspectorTest_BinaryFromBase64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_08aa);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinaryFromBase64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                226,
            ),
            unique_ptr_08aa::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<InspectorTest_BinaryFromBase64_Test>>(TestFactoryImpl::<
                        InspectorTest_BinaryFromBase64_Test,
                    >::internal_new_2615e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_BinaryFromBase64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_BinaryFromBase64_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl InspectorTest_BinaryFromBase64_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, binary: Binary, values: *const vector_JsType) {
        rt::local!(binary_vector, vector_JsType);
        vector_JsType::__Cr_ctor_T_T_211_ffbdf(binary_vector, binary.data(), binary.data().add(binary.size()));
        let _binary_vector = rt::guard(binary_vector);
        let _cmp = CmpEQImpl_vector_u8_ref_vector_u8_ref(binary_vector, values);
        rt::check!(_cmp, V8_Fatal, c"binary_vector == values");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewChannel {
    pub base: V8Inspector_Channel,
    pub responses_: unordered_map_i32_String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewChannel_vtable {
    pub destroy: unsafe fn(*mut CustomPreviewChannel),
    pub delete: unsafe fn(*mut CustomPreviewChannel),
    pub sendResponse: unsafe fn(*mut CustomPreviewChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut CustomPreviewChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut CustomPreviewChannel),
}

impl rt::Destroy for CustomPreviewChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut CustomPreviewChannel) { CustomPreviewChannel::dtor(this) }
}

pub static CustomPreviewChannel_VTABLE: rt::Const<(rt::VTable<CustomPreviewChannel_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomPreviewChannel_vtable {
            destroy: CustomPreviewChannel::dtor,
            delete: |p0| unsafe {
                CustomPreviewChannel::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe { CustomPreviewChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { CustomPreviewChannel::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: CustomPreviewChannel::flushProtocolNotifications,
        },
    },));

impl CustomPreviewChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8Inspector_Channel::new(), responses_: unordered_map_i32_String16::new() };
        this.base.vptr = &raw const CustomPreviewChannel_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CustomPreviewChannel_VTABLE.0.0.slots as *const rt::Table;
        unordered_map_i32_String16::__Cr_dtor_5d598(&raw mut (*this).responses_);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        {
            let mut t_4 = rt::room!(StringView);
            rt::temp!(t_1, String16);
            toString16(t_1.p(), {
                let this_2 = message.op_arrow() as *const StringBuffer;
                t_4 = ((**(this_2 as *const *const StringBuffer_vtable)).string)(this_2);
                &raw const t_4
            });
            let a_3 = t_1.live();
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                unordered_map_i32_String16::__Cr_op_index_i32_ref_5b452(&raw mut (*this).responses_, &raw const callId),
                a_3,
            );
        }
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_CrossContextCustomPreviewBody_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_CrossContextCustomPreviewBody_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_CrossContextCustomPreviewBody_Test),
    pub delete: unsafe fn(*mut InspectorTest_CrossContextCustomPreviewBody_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_CrossContextCustomPreviewBody_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_CrossContextCustomPreviewBody_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_CrossContextCustomPreviewBody_Test),
    pub Setup:
        unsafe fn(*mut InspectorTest_CrossContextCustomPreviewBody_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_CrossContextCustomPreviewBody_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_CrossContextCustomPreviewBody_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_CrossContextCustomPreviewBody_Test_vtable {
        destroy: InspectorTest_CrossContextCustomPreviewBody_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_CrossContextCustomPreviewBody_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_CrossContextCustomPreviewBody_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_CrossContextCustomPreviewBody_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_CrossContextCustomPreviewBody_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context_a =
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        let context_b = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let token = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"same-token".as_ptr(),
        );
        Context::SetSecurityToken(
            Local::<Context>::op_arrow(&raw const context_a),
            Local::<Value>::new_T_373::<String_>(token),
        );
        Context::SetSecurityToken(
            Local::<Context>::op_arrow(&raw const context_b),
            Local::<Value>::new_T_373::<String_>(token),
        );
        {
            rt::local!(scope_b, Context_Scope);
            Context_Scope::ctor(scope_b, context_b);
            let _scope_b = rt::guard(scope_b);
            let target_obj = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS_Local_Context_i8_ptr(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, context_b, c"globalThis.devtoolsFormatters = [{\n  header: (x) => x && x.isTarget ? ['span', {}, 'custom header'] : null,\n  hasBody: (x) => x && x.isTarget,\n  body: (x) => ['span', {}, 'custom body']\n}];\n({isTarget: true})".as_ptr());
            Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context_a))),
                context_a,
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"target".as_ptr(),
                    ),
                ),
                target_obj,
            ));
        }
        let mut default_client = V8InspectorClient::new();
        let p_1 = rt::operator_new(size_of::<V8InspectorImpl>()) as *mut V8InspectorImpl;
        V8InspectorImpl::ctor(p_1, isolate, &raw mut default_client);
        let mut inspector = unique_ptr_V8InspectorImpl::new_165(p_1);
        let _inspector = rt::guard(&raw mut inspector);
        let name_a = StringView::new_u8_ptr(
            InspectorTest_CrossContextCustomPreviewBody_Test_TestBody_kContextAName.p() as *const u8,
            8,
        );
        let context_info_a = V8ContextInfo::new(context_a, 1, name_a);
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2, &raw const context_info_a);
        let name_b = StringView::new_u8_ptr(
            InspectorTest_CrossContextCustomPreviewBody_Test_TestBody_kContextBName.p() as *const u8,
            8,
        );
        let context_info_b = V8ContextInfo::new(context_b, 1, name_b);
        let this_3 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_3, &raw const context_info_b);
        let mut channel = CustomPreviewChannel::new();
        let _channel = rt::guard(&raw mut channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_5, String16);
            let this_4 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_4,
                1,
                &raw mut channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{}".as_ptr());
                    t_5.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        {
            rt::temp!(t_7, String16);
            let this_6 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_6 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_7.p(), c"{\"id\": 1, \"method\": \"Runtime.enable\"}".as_ptr());
                    t_7.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_9, String16);
            let this_8 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_8 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_9.p(), c"{\"id\": 2, \"method\": \"Runtime.setCustomObjectFormatterEnabled\", \"params\": {\"enabled\": true}}".as_ptr());
                    t_9.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_11, String16);
            let this_10 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_10 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_11.p(), c"{\"id\": 3, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"target\", \"contextId\": 1, \"generatePreview\": true}}".as_ptr());
                    t_11.live()
                }),
                StringView::new(),
            );
        }
        rt::check!(
            !__Cr_op_eq_T_T_95895::<i32, String16>(
                unordered_map_i32_String16::__Cr_find_i32_ref_9cb8f(&raw mut channel.responses_, &3),
                unordered_map_i32_String16::end(&raw mut channel.responses_)
            ),
            V8_Fatal,
            c"channel.responses_.find(3) != channel.responses_.end()"
        );
        rt::local!(evaluate_response, String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(
            evaluate_response,
            unordered_map_i32_String16::__Cr_op_index_i32_ref_35a7e(&raw mut channel.responses_, &mut 3),
        );
        let _evaluate_response = rt::guard(evaluate_response);
        rt::local!(scope_a, Context_Scope);
        Context_Scope::ctor(scope_a, context_a);
        let _scope_a = rt::guard(scope_a);
        let eval_json: Local<Object> = {
            rt::temp!(t_12, string);
            String16::utf8(t_12.p(), evaluate_response);
            MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
                context_a,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    string::__Cr_c_str_const_e0295(t_12.live()),
                ),
                __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(
                    nullopt,
                ),
            ))
            .v8_As_const_432_fa655::<Object>()
        };
        let result_obj = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(
                &MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const eval_json),
                    context_a,
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"result".as_ptr(),
                        ),
                    ),
                ))
                .v8_As_const_432_fa655::<Object>(),
            ),
            context_a,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"result".as_ptr(),
                ),
            ),
        ))
        .v8_As_const_432_fa655::<Object>();
        let object_id = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const result_obj),
            context_a,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"objectId".as_ptr(),
                ),
            ),
        ))
        .v8_As_const_432_fa655::<String_>();
        let custom_preview = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const result_obj),
            context_a,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"customPreview".as_ptr(),
                ),
            ),
        ))
        .v8_As_const_432_fa655::<Object>();
        let body_getter_id = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const custom_preview),
            context_a,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"bodyGetterId".as_ptr(),
                ),
            ),
        ))
        .v8_As_const_432_fa655::<String_>();
        rt::local!(object_id_utf8, String__Utf8Value);
        String__Utf8Value::ctor(object_id_utf8, isolate, Local::<Value>::new_T_373::<String_>(object_id));
        let _object_id_utf8 = rt::guard(object_id_utf8);
        rt::local!(body_getter_id_utf8, String__Utf8Value);
        String__Utf8Value::ctor(body_getter_id_utf8, isolate, Local::<Value>::new_T_373::<String_>(body_getter_id));
        let _body_getter_id_utf8 = rt::guard(body_getter_id_utf8);
        let mut call_command = rt::room!(string);
        {
            rt::temp!(t_20, string);
            rt::temp!(t_19, string);
            rt::temp!(t_18, string);
            rt::temp!(t_17, string);
            rt::temp!(t_16, string);
            rt::temp!(t_15, string);
            rt::temp!(t_14, string);
            rt::temp!(t_13, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_13.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_14.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_15.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_16.p(), {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_17.p(), {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_18.p(), {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_19.p(), {
                                        string::ctor_0(t_20.p(), c"{\"id\": 4, \"method\": \"Runtime.callFunctionOn\", \"params\": {".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_20.live()
                                    }, c"\"objectId\": \"".as_ptr());
                                    t_19.live()
                                }, String__Utf8Value::op_deref(object_id_utf8));
                                t_18.live()
                            }, c"\", ".as_ptr());
                            t_17.live()
                        }, c"\"functionDeclaration\": \"function(bodyGetter) { return bodyGetter.call(this); }\", ".as_ptr());
                                    t_16.live()
                                },
                                c"\"arguments\": [{\"objectId\": \"".as_ptr(),
                            );
                            t_15.live()
                        },
                        String__Utf8Value::op_deref(body_getter_id_utf8),
                    );
                    t_14.live()
                },
                c"\"}], ".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut call_command,
                t_13.live(),
                c"\"returnByValue\": true}}".as_ptr(),
            );
        }
        let _call_command = rt::guard(&raw mut call_command);
        {
            rt::temp!(t_22, String16);
            let this_21 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_21 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_22.p(), string::__Cr_c_str_const_e0295(&raw const call_command));
                    t_22.live()
                }),
                StringView::new(),
            );
        }
        rt::check!(
            !__Cr_op_eq_T_T_95895::<i32, String16>(
                unordered_map_i32_String16::__Cr_find_i32_ref_9cb8f(&raw mut channel.responses_, &4),
                unordered_map_i32_String16::end(&raw mut channel.responses_)
            ),
            V8_Fatal,
            c"channel.responses_.find(4) != channel.responses_.end()"
        );
        rt::local!(call_response, String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(
            call_response,
            unordered_map_i32_String16::__Cr_op_index_i32_ref_35a7e(&raw mut channel.responses_, &mut 4),
        );
        let _call_response = rt::guard(call_response);
        let _cmp: bool = {
            rt::temp!(t_23, String16);
            String16::ctor_i8_ptr(t_23.p(), c"custom body".as_ptr());
            CmpNEImpl_usize_usize(String16::find_String16_ref(call_response, t_23.live(), 0), String16::kNotFound)
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"call_response.find(v8_inspector::String16(\"custom body\")) != v8_inspector::String16::kNotFound"
        );
    }
}

pub static InspectorTest_CrossContextCustomPreviewBody_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_CrossContextCustomPreviewBody_Test_test_info_() {
    *InspectorTest_CrossContextCustomPreviewBody_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7f0);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CrossContextCustomPreviewBody".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    310,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                310,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                310,
            ),
            unique_ptr_a7f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_CrossContextCustomPreviewBody_Test>>(
                    TestFactoryImpl::<InspectorTest_CrossContextCustomPreviewBody_Test>::internal_new_0e7de(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_CrossContextCustomPreviewBody_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static InspectorTest_CrossContextCustomPreviewBody_Test_TestBody_kContextAName: rt::Const<[i8; 9]> =
    rt::Const::new(rt::chars(b"contextA"));

pub static InspectorTest_CrossContextCustomPreviewBody_Test_TestBody_kContextBName: rt::Const<[i8; 9]> =
    rt::Const::new(rt::chars(b"contextB"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_BinaryToBase64_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_BinaryToBase64_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_BinaryToBase64_Test),
    pub delete: unsafe fn(*mut InspectorTest_BinaryToBase64_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_BinaryToBase64_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_BinaryToBase64_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_BinaryToBase64_Test),
    pub Setup: unsafe fn(*mut InspectorTest_BinaryToBase64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_BinaryToBase64_Test_VTABLE: rt::Const<
    (rt::VTable<InspectorTest_BinaryToBase64_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_BinaryToBase64_Test_vtable {
        destroy: InspectorTest_BinaryToBase64_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_BinaryToBase64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_BinaryToBase64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_BinaryToBase64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_BinaryToBase64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut input: [u8; 3] = [b'a', b'b', b'c'];
        {
            let mut binary = Binary::fromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_87c3f(
                &raw mut input as *mut u8,
                0,
            ));
            let _binary = rt::guard(&raw mut binary);
            rt::local!(base64, String16);
            Binary::toBase64(base64, &raw const binary);
            let _base64 = rt::guard(base64);
            let _cmp: bool = {
                rt::temp!(t_1, string);
                String16::utf8(t_1.p(), base64);
                CmpEQImpl_string_ref_const_i8_ptr(t_1.live(), rt::EMPTY.as_ptr())
            };
            rt::check!(_cmp, V8_Fatal, c"base64.utf8() == \"\"");
        }
        {
            let mut binary = Binary::fromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_87c3f(
                &raw mut input as *mut u8,
                1,
            ));
            let _binary_2 = rt::guard(&raw mut binary);
            rt::local!(base64, String16);
            Binary::toBase64(base64, &raw const binary);
            let _base64_2 = rt::guard(base64);
            let _cmp: bool = {
                rt::temp!(t_2, string);
                String16::utf8(t_2.p(), base64);
                CmpEQImpl_string_ref_const_i8_ptr(t_2.live(), c"YQ==".as_ptr())
            };
            rt::check!(_cmp, V8_Fatal, c"base64.utf8() == \"YQ==\"");
        }
        {
            let mut binary = Binary::fromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_87c3f(
                &raw mut input as *mut u8,
                2,
            ));
            let _binary_3 = rt::guard(&raw mut binary);
            rt::local!(base64, String16);
            Binary::toBase64(base64, &raw const binary);
            let _base64_3 = rt::guard(base64);
            let _cmp: bool = {
                rt::temp!(t_3, string);
                String16::utf8(t_3.p(), base64);
                CmpEQImpl_string_ref_const_i8_ptr(t_3.live(), c"YWI=".as_ptr())
            };
            rt::check!(_cmp, V8_Fatal, c"base64.utf8() == \"YWI=\"");
        }
        {
            let mut binary = Binary::fromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_87c3f(
                &raw mut input as *mut u8,
                3,
            ));
            let _binary_4 = rt::guard(&raw mut binary);
            rt::local!(base64, String16);
            Binary::toBase64(base64, &raw const binary);
            let _base64_4 = rt::guard(base64);
            let _cmp: bool = {
                rt::temp!(t_4, string);
                String16::utf8(t_4.p(), base64);
                CmpEQImpl_string_ref_const_i8_ptr(t_4.live(), c"YWJj".as_ptr())
            };
            rt::check!(_cmp, V8_Fatal, c"base64.utf8() == \"YWJj\"");
        }
    }
}

pub static InspectorTest_BinaryToBase64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_BinaryToBase64_Test_test_info_() {
    *InspectorTest_BinaryToBase64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4a91);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BinaryToBase64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                412,
            ),
            unique_ptr_4a91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_BinaryToBase64_Test>>(TestFactoryImpl::<
                    InspectorTest_BinaryToBase64_Test,
                >::internal_new_f61ae(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_BinaryToBase64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_BinaryBase64RoundTrip_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_BinaryBase64RoundTrip_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_BinaryBase64RoundTrip_Test),
    pub delete: unsafe fn(*mut InspectorTest_BinaryBase64RoundTrip_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_BinaryBase64RoundTrip_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_BinaryBase64RoundTrip_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_BinaryBase64RoundTrip_Test),
    pub Setup: unsafe fn(*mut InspectorTest_BinaryBase64RoundTrip_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_BinaryBase64RoundTrip_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_BinaryBase64RoundTrip_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_BinaryBase64RoundTrip_Test_vtable {
        destroy: InspectorTest_BinaryBase64RoundTrip_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_BinaryBase64RoundTrip_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_BinaryBase64RoundTrip_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_BinaryBase64RoundTrip_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_BinaryBase64RoundTrip_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(values, __Cr_array_b7f31<u8, 256>);
        let mut b: u16 = 0;
        while b <= 0xFF {
            *__Cr_array_b7f31::<u8, 256>::op_index(values, b as usize) = b as u8;
            b = b.wrapping_add(1);
        }
        let mut binary = Binary::fromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_456_96da9::<256>(values));
        let _binary = rt::guard(&raw mut binary);
        rt::local!(base64, String16);
        Binary::toBase64(base64, &raw const binary);
        let _base64 = rt::guard(base64);
        let mut success = false;
        let mut roundtrip_binary = Binary::fromBase64(base64, &raw mut success);
        let _roundtrip_binary = rt::guard(&raw mut roundtrip_binary);
        rt::check!(success, V8_Fatal, c"success");
        let _cmp =
            CmpEQImpl_usize_usize(__Cr_array_b7f31::<u8, 256>::__Cr_size_const_4e757(values), roundtrip_binary.size());
        rt::check!(_cmp, V8_Fatal, c"values.size() == roundtrip_binary.size()");
        for i in 0..__Cr_array_b7f31::<u8, 256>::__Cr_size_const_4e757(values) {
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                *__Cr_array_b7f31::<u8, 256>::op_index(values, i),
                *roundtrip_binary.data().add(i),
            );
            rt::check!(_cmp, V8_Fatal, c"values[i] == roundtrip_binary.data()[i]");
        }
    }
}

pub static InspectorTest_BinaryBase64RoundTrip_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_BinaryBase64RoundTrip_Test_test_info_() {
    *InspectorTest_BinaryBase64RoundTrip_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_abf7);
            string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BinaryBase64RoundTrip".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        440,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                    440,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                    440,
                ),
                unique_ptr_abf7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_BinaryBase64RoundTrip_Test>>(
                        TestFactoryImpl::<InspectorTest_BinaryBase64RoundTrip_Test>::internal_new_6dac3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl InspectorTest_BinaryBase64RoundTrip_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoInterruptOnGetAssociatedData_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoInterruptOnGetAssociatedData_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_NoInterruptOnGetAssociatedData_Test),
    pub delete: unsafe fn(*mut InspectorTest_NoInterruptOnGetAssociatedData_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_NoInterruptOnGetAssociatedData_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_NoInterruptOnGetAssociatedData_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_NoInterruptOnGetAssociatedData_Test),
    pub Setup:
        unsafe fn(*mut InspectorTest_NoInterruptOnGetAssociatedData_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_NoInterruptOnGetAssociatedData_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_NoInterruptOnGetAssociatedData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_NoInterruptOnGetAssociatedData_Test_vtable {
        destroy: InspectorTest_NoInterruptOnGetAssociatedData_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_NoInterruptOnGetAssociatedData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_NoInterruptOnGetAssociatedData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_NoInterruptOnGetAssociatedData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_NoInterruptOnGetAssociatedData_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let p_1 = rt::operator_new(size_of::<V8InspectorImpl>()) as *mut V8InspectorImpl;
        V8InspectorImpl::ctor(p_1, isolate, &raw mut default_client);
        let mut inspector = unique_ptr_V8InspectorImpl::new_165(p_1);
        let _inspector = rt::guard(&raw mut inspector);
        let error = Exception::Error(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"custom error".as_ptr(),
            ),
            Local::<Value>::new(),
        );
        let key =
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"key".as_ptr(),
            ));
        let value = Local::<Value>::new_T_373::<String_>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"value".as_ptr(),
            ),
        );
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::associateExceptionData(
            this_2,
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            error,
            key,
            value,
        );
        let mut recorder = InspectorTest_NoInterruptOnGetAssociatedData_Test_TestBody_InterruptRecorder::new();
        Isolate::RequestInterrupt(
            isolate,
            Some(InspectorTest_NoInterruptOnGetAssociatedData_Test_TestBody_InterruptRecorder::handler),
            &raw mut recorder as *mut rt::c_void,
        );
        let data = MaybeLocal::<Object>::ToLocalChecked(&mut V8InspectorImpl::getAssociatedExceptionData(
            inspector.op_arrow(),
            error,
        ));
        rt::check!(!recorder.WasInvoked, V8_Fatal, c"!recorder.WasInvoked");
        let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
            &MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const data),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<Name>(key),
            )),
            &raw const value,
        );
        rt::check!(_cmp, V8_Fatal, c"data->Get(v8_context(), key).ToLocalChecked() == value");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        );
        rt::check!(recorder.WasInvoked, V8_Fatal, c"recorder.WasInvoked");
    }
}

pub static InspectorTest_NoInterruptOnGetAssociatedData_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_NoInterruptOnGetAssociatedData_Test_test_info_() {
    *InspectorTest_NoInterruptOnGetAssociatedData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_578c_7578c);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoInterruptOnGetAssociatedData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    456,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                456,
            ),
            __Cr_unique_ptr_578c_7578c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_NoInterruptOnGetAssociatedData_Test>>(
                    TestFactoryImpl::<InspectorTest_NoInterruptOnGetAssociatedData_Test>::internal_new_54326(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_NoInterruptOnGetAssociatedData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoInterruptOnGetAssociatedData_Test_TestBody_InterruptRecorder {
    pub WasInvoked: bool,
}

impl InspectorTest_NoInterruptOnGetAssociatedData_Test_TestBody_InterruptRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { WasInvoked: false } }

    #[inline]
    pub unsafe fn handler(isolate: *mut Isolate, data: *mut rt::c_void) { (*(data as *mut Self)).WasInvoked = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestChannel {
    pub base: V8Inspector_Channel,
    pub expected_response_matcher_: String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestChannel_vtable {
    pub destroy: unsafe fn(*mut TestChannel),
    pub delete: unsafe fn(*mut TestChannel),
    pub sendResponse: unsafe fn(*mut TestChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut TestChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut TestChannel),
}

impl rt::Destroy for TestChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestChannel) { TestChannel::dtor(this) }
}

pub static TestChannel_VTABLE: rt::Const<(rt::VTable<TestChannel_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestChannel_vtable {
        destroy: TestChannel::dtor,
        delete: |p0| unsafe {
            TestChannel::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sendResponse: |p0, p1, p2| unsafe { TestChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
        sendNotification: |p0, p1| unsafe { TestChannel::sendNotification(p0, rt::same_bytes(p1)) },
        flushProtocolNotifications: TestChannel::flushProtocolNotifications,
    },
},));

impl TestChannel {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut V8Inspector_Channel) = V8Inspector_Channel::new();
        (*this).base.vptr = &raw const TestChannel_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).expected_response_matcher_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestChannel_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).expected_response_matcher_);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(callId, 1);
        rt::check!(_cmp, V8_Fatal, c"callId == 1");
        let _cmp: bool = {
            let mut t_3 = rt::room!(StringView);
            rt::temp!(t_1, String16);
            toString16(t_1.p(), {
                let this_2 = message.op_arrow() as *const StringBuffer;
                t_3 = ((**(this_2 as *const *const StringBuffer_vtable)).string)(this_2);
                &raw const t_3
            });
            CmpNEImpl_usize_usize(
                String16::find_String16_ref(t_1.live(), &raw const (*this).expected_response_matcher_, 0),
                String16::kNotFound,
            )
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"toString16(message->string()).find(expected_response_matcher_) != String16::kNotFound"
        );
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializeEmbedderClient {
    pub base: V8InspectorClient,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializeEmbedderClient_vtable {
    pub destroy: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub delete: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub runMessageLoopOnPause: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub runMessageLoopOnInstrumentationPause: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub runIfWaitingForDebugger: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub muteMetrics: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub unmuteMetrics: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub beginUserGesture: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub endUserGesture: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub deepSerialize:
        unsafe fn(*mut DeepSerializeEmbedderClient, usize, i32, usize) -> unique_ptr_DeepSerializationResult,
    pub valueSubtype: unsafe fn(*mut DeepSerializeEmbedderClient, usize) -> unique_ptr_StringBuffer,
    pub descriptionForValueSubtype:
        unsafe fn(*mut DeepSerializeEmbedderClient, usize, usize) -> unique_ptr_StringBuffer,
    pub isInspectableHeapObject: unsafe fn(*mut DeepSerializeEmbedderClient, usize) -> bool,
    pub ensureDefaultContextInGroup: unsafe fn(*mut DeepSerializeEmbedderClient, i32) -> Local<Context>,
    pub beginEnsureAllContextsInGroup: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub endEnsureAllContextsInGroup: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub installAdditionalCommandLineAPI: unsafe fn(*mut DeepSerializeEmbedderClient, usize, usize),
    pub consoleAPIMessage: unsafe fn(
        *mut DeepSerializeEmbedderClient,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub consoleAPIMessage_2: unsafe fn(
        *mut DeepSerializeEmbedderClient,
        i32,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memoryInfo: unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub consoleTime: unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize),
    pub consoleTimeEnd: unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize),
    pub consoleTimeStamp: unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize),
    pub consoleTimeStampWithArgs:
        unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub consoleClear: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub currentTimeMS: unsafe fn(*mut DeepSerializeEmbedderClient) -> f64,
    pub startRepeatingTimer:
        unsafe fn(*mut DeepSerializeEmbedderClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancelTimer: unsafe fn(*mut DeepSerializeEmbedderClient, *mut rt::c_void),
    pub canExecuteScripts: unsafe fn(*mut DeepSerializeEmbedderClient, i32) -> bool,
    pub maxAsyncCallStackDepthChanged: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub resourceNameToUrl: unsafe fn(*mut DeepSerializeEmbedderClient, *const StringView) -> unique_ptr_StringBuffer,
    pub generateUniqueId: unsafe fn(*mut DeepSerializeEmbedderClient) -> isize,
    pub dispatchError: unsafe fn(*mut DeepSerializeEmbedderClient, usize, usize, usize),
}

pub static DeepSerializeEmbedderClient_VTABLE: rt::Const<(rt::VTable<DeepSerializeEmbedderClient_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeepSerializeEmbedderClient_vtable {
            destroy: DeepSerializeEmbedderClient::dtor,
            delete: |p0| unsafe {
                DeepSerializeEmbedderClient::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            runMessageLoopOnPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnPause(p0 as *mut V8InspectorClient, p1)
            },
            runMessageLoopOnInstrumentationPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnInstrumentationPause(p0 as *mut V8InspectorClient, p1)
            },
            quitMessageLoopOnPause: |p0| unsafe {
                V8InspectorClient::quitMessageLoopOnPause(p0 as *mut V8InspectorClient)
            },
            runIfWaitingForDebugger: |p0, p1| unsafe {
                V8InspectorClient::runIfWaitingForDebugger(p0 as *mut V8InspectorClient, p1)
            },
            muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0 as *mut V8InspectorClient, p1) },
            unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0 as *mut V8InspectorClient, p1) },
            beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0 as *mut V8InspectorClient) },
            endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0 as *mut V8InspectorClient) },
            deepSerialize: |p0, p1, p2, p3| unsafe {
                DeepSerializeEmbedderClient::deepSerialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            valueSubtype: |p0, p1| unsafe {
                V8InspectorClient::valueSubtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                V8InspectorClient::descriptionForValueSubtype(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                V8InspectorClient::isInspectableHeapObject(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: |p0, p1| unsafe {
                V8InspectorClient::ensureDefaultContextInGroup(p0 as *mut V8InspectorClient, p1)
            },
            beginEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::beginEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            endEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::endEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                V8InspectorClient::installAdditionalCommandLineAPI(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::consoleAPIMessage(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            consoleAPIMessage_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::consoleAPIMessage_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memoryInfo: |p0, p1, p2| unsafe {
                V8InspectorClient::memoryInfo(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTime: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTime(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeEnd: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeEnd(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStamp: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeStamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0 as *mut V8InspectorClient, p1) },
            currentTimeMS: |p0| unsafe { V8InspectorClient::currentTimeMS(p0 as *mut V8InspectorClient) },
            startRepeatingTimer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::startRepeatingTimer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0 as *mut V8InspectorClient, p1) },
            canExecuteScripts: |p0, p1| unsafe {
                V8InspectorClient::canExecuteScripts(p0 as *mut V8InspectorClient, p1)
            },
            maxAsyncCallStackDepthChanged: |p0, p1| unsafe {
                V8InspectorClient::maxAsyncCallStackDepthChanged(p0 as *mut V8InspectorClient, p1)
            },
            resourceNameToUrl: |p0, p1| unsafe {
                V8InspectorClient::resourceNameToUrl(p0 as *mut V8InspectorClient, p1)
            },
            generateUniqueId: |p0| unsafe { V8InspectorClient::generateUniqueId(p0 as *mut V8InspectorClient) },
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

impl DeepSerializeEmbedderClient {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorClient::new() };
        this.base.vptr = &raw const DeepSerializeEmbedderClient_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { V8InspectorClient::dtor(this as *mut V8InspectorClient); }

    #[inline]
    pub unsafe fn deepSerialize(
        this: *mut Self,
        v8Value: Local<Value>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
    ) -> unique_ptr_DeepSerializationResult {
        let isolate = Isolate::GetCurrent();
        let context = Isolate::GetCurrentContext(isolate);
        if Value::IsObject(Local::<Value>::op_arrow(&raw const v8Value)) {
            let obj = v8Value.v8_As_const_432_fa655::<Object>();
            let mut marker = Local::<Value>::new();
            if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const obj),
                    context,
                    Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<16, 16>(
                        isolate,
                        c"embedder_marker".as_ptr() as *const [i8; 16],
                        new_string_type::kNormal,
                    )),
                ),
                &raw mut marker,
            ) && Value::IsTrue(Local::<Value>::op_arrow(&raw const marker))
            {
                let mut deep_val: __Cr_unique_ptr_DeepSerializedValue_a42c1 = {
                    rt::temp!(t_1, String16);
                    rt::temp!(t_2, unique_ptr_StringBuffer);
                    String16::ctor_i8_ptr(t_1.p(), c"embedder_node".as_ptr());
                    *t_2.p() = StringBuffer::create(toStringView(t_1.live()));
                    make_unique_unique_ptr_StringBuffer_ref::<String_>(
                        t_2.live(),
                        &mut String_::NewFromUtf8Literal_i8_array_ref::<2, 2>(
                            isolate,
                            c"a".as_ptr() as *const [i8; 2],
                            new_string_type::kNormal,
                        ),
                    )
                };
                let _deep_val = rt::guard(&raw mut deep_val);
                return make_unique_8b32(&raw mut deep_val);
            }
            if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const obj),
                    context,
                    Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<16, 16>(
                        isolate,
                        c"embedder_exceed".as_ptr() as *const [i8; 16],
                        new_string_type::kNormal,
                    )),
                ),
                &raw mut marker,
            ) && Value::IsTrue(Local::<Value>::op_arrow(&raw const marker))
            {
                let mut arr = Array::New(isolate, 2);
                let a1 = Array::New(isolate, 1);
                let a2 = Array::New(isolate, 10_000_000 - 3);
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                        Local::<Array>::op_arrow(&raw const arr) as *mut Object,
                        context,
                        0,
                        Local::<Value>::new_T_373::<Array>(a1)
                    )),
                    V8_Fatal,
                    c"arr->Set(context, 0, a1).FromJust()"
                );
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                        Local::<Array>::op_arrow(&raw const arr) as *mut Object,
                        context,
                        1,
                        Local::<Value>::new_T_373::<Array>(a2)
                    )),
                    V8_Fatal,
                    c"arr->Set(context, 1, a2).FromJust()"
                );
                let mut deep_val: __Cr_unique_ptr_DeepSerializedValue_a42c1 = {
                    rt::temp!(t_3, String16);
                    rt::temp!(t_4, unique_ptr_StringBuffer);
                    String16::ctor_i8_ptr(t_3.p(), c"embedder_node".as_ptr());
                    *t_4.p() = StringBuffer::create(toStringView(t_3.live()));
                    make_unique_unique_ptr_StringBuffer_ref::<Array>(t_4.live(), &raw mut arr)
                };
                let _deep_val_2 = rt::guard(&raw mut deep_val);
                return make_unique_8b32(&raw mut deep_val);
            }
            if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const obj),
                    context,
                    Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<13, 13>(
                        isolate,
                        c"embedder_one".as_ptr() as *const [i8; 13],
                        new_string_type::kNormal,
                    )),
                ),
                &raw mut marker,
            ) && Value::IsTrue(Local::<Value>::op_arrow(&raw const marker))
            {
                let mut arr = Array::New(isolate, 1);
                let mut deep_val: __Cr_unique_ptr_DeepSerializedValue_a42c1 = {
                    rt::temp!(t_5, String16);
                    rt::temp!(t_6, unique_ptr_StringBuffer);
                    String16::ctor_i8_ptr(t_5.p(), c"embedder_node".as_ptr());
                    *t_6.p() = StringBuffer::create(toStringView(t_5.live()));
                    make_unique_unique_ptr_StringBuffer_ref::<Array>(t_6.live(), &raw mut arr)
                };
                let _deep_val_3 = rt::guard(&raw mut deep_val);
                return make_unique_8b32(&raw mut deep_val);
            }
        }
        unique_ptr_DeepSerializationResult::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtypeDescriptionClient {
    pub base: V8InspectorClient,
    pub description_calls_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtypeDescriptionClient_vtable {
    pub destroy: unsafe fn(*mut SubtypeDescriptionClient),
    pub delete: unsafe fn(*mut SubtypeDescriptionClient),
    pub runMessageLoopOnPause: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub runMessageLoopOnInstrumentationPause: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut SubtypeDescriptionClient),
    pub runIfWaitingForDebugger: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub muteMetrics: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub unmuteMetrics: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub beginUserGesture: unsafe fn(*mut SubtypeDescriptionClient),
    pub endUserGesture: unsafe fn(*mut SubtypeDescriptionClient),
    pub deepSerialize:
        unsafe fn(*mut SubtypeDescriptionClient, usize, i32, usize) -> unique_ptr_DeepSerializationResult,
    pub valueSubtype: unsafe fn(*mut SubtypeDescriptionClient, usize) -> unique_ptr_StringBuffer,
    pub descriptionForValueSubtype: unsafe fn(*mut SubtypeDescriptionClient, usize, usize) -> unique_ptr_StringBuffer,
    pub isInspectableHeapObject: unsafe fn(*mut SubtypeDescriptionClient, usize) -> bool,
    pub ensureDefaultContextInGroup: unsafe fn(*mut SubtypeDescriptionClient, i32) -> Local<Context>,
    pub beginEnsureAllContextsInGroup: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub endEnsureAllContextsInGroup: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub installAdditionalCommandLineAPI: unsafe fn(*mut SubtypeDescriptionClient, usize, usize),
    pub consoleAPIMessage: unsafe fn(
        *mut SubtypeDescriptionClient,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub consoleAPIMessage_2: unsafe fn(
        *mut SubtypeDescriptionClient,
        i32,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memoryInfo: unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub consoleTime: unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize),
    pub consoleTimeEnd: unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize),
    pub consoleTimeStamp: unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize),
    pub consoleTimeStampWithArgs:
        unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub consoleClear: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub currentTimeMS: unsafe fn(*mut SubtypeDescriptionClient) -> f64,
    pub startRepeatingTimer:
        unsafe fn(*mut SubtypeDescriptionClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancelTimer: unsafe fn(*mut SubtypeDescriptionClient, *mut rt::c_void),
    pub canExecuteScripts: unsafe fn(*mut SubtypeDescriptionClient, i32) -> bool,
    pub maxAsyncCallStackDepthChanged: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub resourceNameToUrl: unsafe fn(*mut SubtypeDescriptionClient, *const StringView) -> unique_ptr_StringBuffer,
    pub generateUniqueId: unsafe fn(*mut SubtypeDescriptionClient) -> isize,
    pub dispatchError: unsafe fn(*mut SubtypeDescriptionClient, usize, usize, usize),
}

pub static SubtypeDescriptionClient_VTABLE: rt::Const<(rt::VTable<SubtypeDescriptionClient_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SubtypeDescriptionClient_vtable {
            destroy: SubtypeDescriptionClient::dtor,
            delete: |p0| unsafe {
                SubtypeDescriptionClient::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            runMessageLoopOnPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnPause(p0 as *mut V8InspectorClient, p1)
            },
            runMessageLoopOnInstrumentationPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnInstrumentationPause(p0 as *mut V8InspectorClient, p1)
            },
            quitMessageLoopOnPause: |p0| unsafe {
                V8InspectorClient::quitMessageLoopOnPause(p0 as *mut V8InspectorClient)
            },
            runIfWaitingForDebugger: |p0, p1| unsafe {
                V8InspectorClient::runIfWaitingForDebugger(p0 as *mut V8InspectorClient, p1)
            },
            muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0 as *mut V8InspectorClient, p1) },
            unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0 as *mut V8InspectorClient, p1) },
            beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0 as *mut V8InspectorClient) },
            endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0 as *mut V8InspectorClient) },
            deepSerialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deepSerialize(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            valueSubtype: |p0, p1| unsafe { SubtypeDescriptionClient::valueSubtype(p0, rt::same_bytes(p1)) },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                SubtypeDescriptionClient::descriptionForValueSubtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                V8InspectorClient::isInspectableHeapObject(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: |p0, p1| unsafe {
                V8InspectorClient::ensureDefaultContextInGroup(p0 as *mut V8InspectorClient, p1)
            },
            beginEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::beginEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            endEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::endEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                V8InspectorClient::installAdditionalCommandLineAPI(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::consoleAPIMessage(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            consoleAPIMessage_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::consoleAPIMessage_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memoryInfo: |p0, p1, p2| unsafe {
                V8InspectorClient::memoryInfo(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTime: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTime(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeEnd: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeEnd(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStamp: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeStamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0 as *mut V8InspectorClient, p1) },
            currentTimeMS: |p0| unsafe { V8InspectorClient::currentTimeMS(p0 as *mut V8InspectorClient) },
            startRepeatingTimer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::startRepeatingTimer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0 as *mut V8InspectorClient, p1) },
            canExecuteScripts: |p0, p1| unsafe {
                V8InspectorClient::canExecuteScripts(p0 as *mut V8InspectorClient, p1)
            },
            maxAsyncCallStackDepthChanged: |p0, p1| unsafe {
                V8InspectorClient::maxAsyncCallStackDepthChanged(p0 as *mut V8InspectorClient, p1)
            },
            resourceNameToUrl: |p0, p1| unsafe {
                V8InspectorClient::resourceNameToUrl(p0 as *mut V8InspectorClient, p1)
            },
            generateUniqueId: |p0| unsafe { V8InspectorClient::generateUniqueId(p0 as *mut V8InspectorClient) },
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

impl SubtypeDescriptionClient {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorClient::new(), description_calls_: 0 };
        this.base.vptr = &raw const SubtypeDescriptionClient_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { V8InspectorClient::dtor(this as *mut V8InspectorClient); }

    #[inline]
    pub unsafe fn valueSubtype(this: *mut Self, value: Local<Value>) -> unique_ptr_StringBuffer {
        if Value::IsObject(Local::<Value>::op_arrow(&raw const value))
            && !Value::IsArray(Local::<Value>::op_arrow(&raw const value))
            && !Value::IsMap(Local::<Value>::op_arrow(&raw const value))
        {
            return {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), c"node".as_ptr());
                StringBuffer::create(toStringView(t_1.live()))
            };
        }
        unique_ptr_StringBuffer::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn descriptionForValueSubtype(
        this: *mut Self,
        p1: Local<Context>,
        p2: Local<Value>,
    ) -> unique_ptr_StringBuffer {
        (*this).description_calls_ = (*this).description_calls_.wrapping_add(1);
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"node_desc".as_ptr());
            StringBuffer::create(toStringView(t_1.live()))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OOMTestChannel {
    pub base: V8Inspector_Channel,
    pub response_: String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OOMTestChannel_vtable {
    pub destroy: unsafe fn(*mut OOMTestChannel),
    pub delete: unsafe fn(*mut OOMTestChannel),
    pub sendResponse: unsafe fn(*mut OOMTestChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut OOMTestChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut OOMTestChannel),
}

impl rt::Destroy for OOMTestChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OOMTestChannel) { OOMTestChannel::dtor(this) }
}

pub static OOMTestChannel_VTABLE: rt::Const<(rt::VTable<OOMTestChannel_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OOMTestChannel_vtable {
        destroy: OOMTestChannel::dtor,
        delete: |p0| unsafe {
            OOMTestChannel::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sendResponse: |p0, p1, p2| unsafe { OOMTestChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
        sendNotification: |p0, p1| unsafe { OOMTestChannel::sendNotification(p0, rt::same_bytes(p1)) },
        flushProtocolNotifications: OOMTestChannel::flushProtocolNotifications,
    },
},));

impl OOMTestChannel {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut V8Inspector_Channel) = V8Inspector_Channel::new();
        (*this).base.vptr = &raw const OOMTestChannel_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).response_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const OOMTestChannel_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).response_);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        {
            let mut t_3 = rt::room!(StringView);
            rt::temp!(t_1, String16);
            toString16(t_1.p(), {
                let this_2 = message.op_arrow() as *const StringBuffer;
                t_3 = ((**(this_2 as *const *const StringBuffer_vtable)).string)(this_2);
                &raw const t_3
            });
            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).response_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_RegressDeepSerializeBudget_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_RegressDeepSerializeBudget_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_RegressDeepSerializeBudget_Test),
    pub delete: unsafe fn(*mut InspectorTest_RegressDeepSerializeBudget_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_RegressDeepSerializeBudget_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_RegressDeepSerializeBudget_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_RegressDeepSerializeBudget_Test),
    pub Setup: unsafe fn(*mut InspectorTest_RegressDeepSerializeBudget_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_RegressDeepSerializeBudget_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_RegressDeepSerializeBudget_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_RegressDeepSerializeBudget_Test_vtable {
        destroy: InspectorTest_RegressDeepSerializeBudget_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_RegressDeepSerializeBudget_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_RegressDeepSerializeBudget_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_RegressDeepSerializeBudget_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_RegressDeepSerializeBudget_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = DeepSerializeEmbedderClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, OOMTestChannel);
        OOMTestChannel::ctor(channel);
        let _channel = rt::guard(channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        let mut command = rt::room!(string);
        {
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_5.p(), c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"[{embedder_marker: true}, 'x'.repeat(".as_ptr(), {
                to_string_i32(t_6.p(), String_::kMaxLength);
                t_6.live()
            });
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut command, t_5.live(), c")]\", \"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".as_ptr());
        }
        let _command = rt::guard(&raw mut command);
        {
            rt::temp!(t_8, String16);
            let this_7 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_7 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_8.p(), string::__Cr_c_str_const_e0295(&raw const command));
                    t_8.live()
                }),
                StringView::new(),
            );
        }
        let _cmp: bool = {
            rt::temp!(t_10, String16);
            let mut t_11 = rt::room!(StringView);
            rt::temp!(t_9, String16);
            toString16(t_9.p(), {
                String16::ctor_i8_ptr(t_10.p(), c"Object is too large".as_ptr());
                t_11 = toStringView(t_10.live());
                &raw const t_11
            });
            CmpNEImpl_usize_usize(
                String16::find_String16_ref(&raw const (*channel).response_, t_9.live(), 0),
                String16::kNotFound,
            )
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"channel.response_.find(toString16(toStringView(\"Object is too large\"))) != String16::kNotFound"
        );
    }
}

pub static InspectorTest_RegressDeepSerializeBudget_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_RegressDeepSerializeBudget_Test_test_info_() {
    *InspectorTest_RegressDeepSerializeBudget_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_076e);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegressDeepSerializeBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    588,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                588,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                588,
            ),
            unique_ptr_076e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_RegressDeepSerializeBudget_Test>>(
                    TestFactoryImpl::<InspectorTest_RegressDeepSerializeBudget_Test>::internal_new_5e8dd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_RegressDeepSerializeBudget_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_RegressDeepSerializeValuesBudget_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_RegressDeepSerializeValuesBudget_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_RegressDeepSerializeValuesBudget_Test),
    pub delete: unsafe fn(*mut InspectorTest_RegressDeepSerializeValuesBudget_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_RegressDeepSerializeValuesBudget_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_RegressDeepSerializeValuesBudget_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_RegressDeepSerializeValuesBudget_Test),
    pub Setup:
        unsafe fn(*mut InspectorTest_RegressDeepSerializeValuesBudget_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_RegressDeepSerializeValuesBudget_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_RegressDeepSerializeValuesBudget_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_RegressDeepSerializeValuesBudget_Test_vtable {
        destroy: InspectorTest_RegressDeepSerializeValuesBudget_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_RegressDeepSerializeValuesBudget_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_RegressDeepSerializeValuesBudget_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_RegressDeepSerializeValuesBudget_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_RegressDeepSerializeValuesBudget_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = DeepSerializeEmbedderClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(expressions, vector_string);
        {
            rt::temp!(t_3, [string; 4]);
            let a_4 = t_3.p() as *mut string;
            string::ctor_0(a_4, c"[new Array(1), {embedder_exceed: true}]".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_4.add(1), c"[{a: 1}, {embedder_exceed: true}]".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(
                a_4.add(2),
                c"[new Map([[1, 1]]), {embedder_exceed: true}]".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            string::ctor_0(
                a_4.add(3),
                c"[{embedder_one: true}, new Array(10000000)]".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                expressions,
                initializer_list::<string> { __begin_: t_3.live() as *const string, __size_: 4 },
            );
        }
        let _expressions = rt::guard(expressions);
        for expr in rt::each(vector_string::begin(expressions).__i_, vector_string::end(expressions).__i_) {
            rt::local!(channel, OOMTestChannel);
            OOMTestChannel::ctor(channel);
            let _channel = rt::guard(channel);
            let mut session: unique_ptr_V8InspectorSession = {
                rt::temp!(t_6, String16);
                let this_5 = inspector.op_arrow();
                V8InspectorImpl::connect(
                    this_5 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8Inspector_Channel,
                    toStringView({
                        String16::ctor_i8_ptr(t_6.p(), c"{}".as_ptr());
                        t_6.live()
                    }),
                    V8Inspector::kFullyTrusted,
                    V8Inspector::kNotWaitingForDebugger,
                )
            };
            let _session = rt::guard(&raw mut session);
            let mut command = rt::room!(string);
            {
                rt::temp!(t_7, string);
                op_add_i8_char_traits_i8_allocator_i8(
                    t_7.p(),
                    c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"".as_ptr(),
                    expr,
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut command, t_7.live(), c"\", \"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".as_ptr());
            }
            let _command = rt::guard(&raw mut command);
            {
                rt::temp!(t_9, String16);
                let this_8 = session.op_arrow();
                V8InspectorSessionImpl::dispatchProtocolMessage(
                    this_8 as *mut V8InspectorSessionImpl,
                    toStringView({
                        String16::ctor_i8_ptr(t_9.p(), string::__Cr_c_str_const_e0295(&raw const command));
                        t_9.live()
                    }),
                    StringView::new(),
                );
            }
            let _cmp: bool = {
                rt::temp!(t_11, String16);
                let mut t_12 = rt::room!(StringView);
                rt::temp!(t_10, String16);
                toString16(t_10.p(), {
                    String16::ctor_i8_ptr(t_11.p(), c"Object is too large".as_ptr());
                    t_12 = toStringView(t_11.live());
                    &raw const t_12
                });
                CmpNEImpl_usize_usize(
                    String16::find_String16_ref(&raw const (*channel).response_, t_10.live(), 0),
                    String16::kNotFound,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"channel.response_.find(toString16(toStringView(\"Object is too large\"))) != String16::kNotFound"
            );
        }
    }
}

pub static InspectorTest_RegressDeepSerializeValuesBudget_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_RegressDeepSerializeValuesBudget_Test_test_info_() {
    *InspectorTest_RegressDeepSerializeValuesBudget_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b91a);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegressDeepSerializeValuesBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    619,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                619,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                619,
            ),
            unique_ptr_b91a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_RegressDeepSerializeValuesBudget_Test>>(
                    TestFactoryImpl::<InspectorTest_RegressDeepSerializeValuesBudget_Test>::internal_new_57d22(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_RegressDeepSerializeValuesBudget_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test),
    pub delete: unsafe fn(*mut InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test_vtable {
        destroy: InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = SubtypeDescriptionClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, OOMTestChannel);
        OOMTestChannel::ctor(channel);
        let _channel = rt::guard(channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        rt::local!(command, string);
        string::ctor_0(command, c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"const x = {}; [x, x, {a: x}, new Map([[x, x]])]\",\"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _command = rt::guard(command);
        {
            rt::temp!(t_6, String16);
            let this_5 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_5 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_6.p(), string::__Cr_c_str_const_e0295(command));
                    t_6.live()
                }),
                StringView::new(),
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(client.description_calls_, 0);
        rt::check!(_cmp, V8_Fatal, c"client.description_calls_ == 0");
    }
}

pub static InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test_test_info_() {
    *InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe0a);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeepSerializeDoesNotDescribeChildObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    657,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                657,
            ),
            unique_ptr_fe0a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test,
                >::internal_new_229e0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_DeepSerializeDoesNotDescribeChildObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoConsoleAPIForUntrustedClient_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoConsoleAPIForUntrustedClient_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_NoConsoleAPIForUntrustedClient_Test),
    pub delete: unsafe fn(*mut InspectorTest_NoConsoleAPIForUntrustedClient_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_NoConsoleAPIForUntrustedClient_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_NoConsoleAPIForUntrustedClient_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_NoConsoleAPIForUntrustedClient_Test),
    pub Setup:
        unsafe fn(*mut InspectorTest_NoConsoleAPIForUntrustedClient_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_NoConsoleAPIForUntrustedClient_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_NoConsoleAPIForUntrustedClient_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_NoConsoleAPIForUntrustedClient_Test_vtable {
        destroy: InspectorTest_NoConsoleAPIForUntrustedClient_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_NoConsoleAPIForUntrustedClient_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_NoConsoleAPIForUntrustedClient_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_NoConsoleAPIForUntrustedClient_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_NoConsoleAPIForUntrustedClient_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, TestChannel);
        TestChannel::ctor(channel);
        let _channel = rt::guard(channel);
        let mut trusted_session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _trusted_session = rt::guard(&raw mut trusted_session);
        {
            rt::temp!(t_5, String16);
            String16::ctor_i8_ptr(t_5.p(), c"\"value\":42".as_ptr());
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                &raw mut (*channel).expected_response_matcher_,
                t_5.live(),
            );
        }
        {
            rt::temp!(t_7, String16);
            let this_6 = trusted_session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_6 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_7.p(),
                        InspectorTest_NoConsoleAPIForUntrustedClient_Test_TestBody_kCommand.p() as *const i8,
                    );
                    t_7.live()
                }),
                StringView::new(),
            );
        }
        let mut untrusted_session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_9, String16);
            let this_8 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_8 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_9.p(), c"{}".as_ptr());
                    t_9.live()
                }),
                V8Inspector::kUntrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _untrusted_session = rt::guard(&raw mut untrusted_session);
        {
            rt::temp!(t_10, String16);
            String16::ctor_i8_ptr(t_10.p(), c"\"className\":\"ReferenceError\"".as_ptr());
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                &raw mut (*channel).expected_response_matcher_,
                t_10.live(),
            );
        }
        {
            rt::temp!(t_12, String16);
            let this_11 = untrusted_session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_11 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_12.p(),
                        InspectorTest_NoConsoleAPIForUntrustedClient_Test_TestBody_kCommand.p() as *const i8,
                    );
                    t_12.live()
                }),
                StringView::new(),
            );
        }
    }
}

pub static InspectorTest_NoConsoleAPIForUntrustedClient_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_NoConsoleAPIForUntrustedClient_Test_test_info_() {
    *InspectorTest_NoConsoleAPIForUntrustedClient_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_eb08_feb08);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoConsoleAPIForUntrustedClient".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    683,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                683,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                683,
            ),
            __Cr_unique_ptr_eb08_feb08::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_NoConsoleAPIForUntrustedClient_Test>>(
                    TestFactoryImpl::<InspectorTest_NoConsoleAPIForUntrustedClient_Test>::internal_new_64288(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_NoConsoleAPIForUntrustedClient_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static InspectorTest_NoConsoleAPIForUntrustedClient_Test_TestBody_kCommand: rt::Const<[i8; 165]> = rt::Const::new(rt::chars(b"{\n    \"id\": 1,\n    \"method\": \"Runtime.evaluate\",\n    \"params\": {\n      \"expression\": \"$0 || 42\",\n      \"contextId\": 1,\n      \"includeCommandLineAPI\": true\n    }\n  }"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_CanHandleMalformedCborMessage_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_CanHandleMalformedCborMessage_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_CanHandleMalformedCborMessage_Test),
    pub delete: unsafe fn(*mut InspectorTest_CanHandleMalformedCborMessage_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_CanHandleMalformedCborMessage_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_CanHandleMalformedCborMessage_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_CanHandleMalformedCborMessage_Test),
    pub Setup:
        unsafe fn(*mut InspectorTest_CanHandleMalformedCborMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_CanHandleMalformedCborMessage_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_CanHandleMalformedCborMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_CanHandleMalformedCborMessage_Test_vtable {
        destroy: InspectorTest_CanHandleMalformedCborMessage_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_CanHandleMalformedCborMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_CanHandleMalformedCborMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_CanHandleMalformedCborMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_CanHandleMalformedCborMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, TestChannel);
        TestChannel::ctor(channel);
        let _channel = rt::guard(channel);
        let mut trusted_session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _trusted_session = rt::guard(&raw mut trusted_session);
        {
            rt::temp!(t_5, String16);
            String16::ctor_i8_ptr(t_5.p(), c"\"value\":42".as_ptr());
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                &raw mut (*channel).expected_response_matcher_,
                t_5.live(),
            );
        }
        let this_6 = trusted_session.op_arrow();
        V8InspectorSessionImpl::dispatchProtocolMessage(
            this_6 as *mut V8InspectorSessionImpl,
            StringView::new_u8_ptr(
                InspectorTest_CanHandleMalformedCborMessage_Test_TestBody_kCommand.p() as *const u8,
                size_of::<[u8; 7]>(),
            ),
            StringView::new(),
        );
    }
}

pub static InspectorTest_CanHandleMalformedCborMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_CanHandleMalformedCborMessage_Test_test_info_() {
    *InspectorTest_CanHandleMalformedCborMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6475);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CanHandleMalformedCborMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    715,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                715,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                715,
            ),
            unique_ptr_6475::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_CanHandleMalformedCborMessage_Test>>(
                    TestFactoryImpl::<InspectorTest_CanHandleMalformedCborMessage_Test>::internal_new_7985b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_CanHandleMalformedCborMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static InspectorTest_CanHandleMalformedCborMessage_Test_TestBody_kCommand: rt::Const<[u8; 7]> =
    rt::Const::new([0xD8, 0x5A, 0, 0xBA, 0xDB, 0xEE, 0xF0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_Evaluate_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_Evaluate_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_Evaluate_Test),
    pub delete: unsafe fn(*mut InspectorTest_Evaluate_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_Evaluate_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_Evaluate_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_Evaluate_Test),
    pub Setup: unsafe fn(*mut InspectorTest_Evaluate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_Evaluate_Test_VTABLE: rt::Const<(rt::VTable<InspectorTest_Evaluate_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectorTest_Evaluate_Test_vtable {
            destroy: InspectorTest_Evaluate_Test::dtor,
            delete: |p0| unsafe {
                InspectorTest_Evaluate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: InspectorTest_Evaluate_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl InspectorTest_Evaluate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const InspectorTest_Evaluate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, TestChannel);
        TestChannel::ctor(channel);
        let _channel = rt::guard(channel);
        let mut trusted_session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _trusted_session = rt::guard(&raw mut trusted_session);
        let result: V8InspectorSession_EvaluateResult = {
            rt::temp!(t_6, String16);
            let this_5 = trusted_session.op_arrow();
            V8InspectorSessionImpl::evaluate(
                this_5 as *mut V8InspectorSessionImpl,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                toStringView({
                    String16::ctor_i8_ptr(t_6.p(), c"21 + 21".as_ptr());
                    t_6.live()
                }),
                false,
            )
        };
        let _cmp =
            CmpEQImpl_ResultType_ResultType(result.type_, v8_inspector_session_evaluate_result_result_type::kSuccess);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kSuccess"
        );
        let _cmp = CmpEQImpl_isize_i32(
            Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
                Local::<Value>::op_arrow(&raw const result.value),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
            42,
        );
        rt::check!(_cmp, V8_Fatal, c"result.value->IntegerValue(v8_context()).FromJust() == 42");
        let result: V8InspectorSession_EvaluateResult = {
            rt::temp!(t_8, String16);
            let this_7 = trusted_session.op_arrow();
            V8InspectorSessionImpl::evaluate(
                this_7 as *mut V8InspectorSessionImpl,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                toStringView({
                    String16::ctor_i8_ptr(t_8.p(), c"throw new Error('foo')".as_ptr());
                    t_8.live()
                }),
                false,
            )
        };
        let _cmp =
            CmpEQImpl_ResultType_ResultType(result.type_, v8_inspector_session_evaluate_result_result_type::kException);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult:: ResultType::kException"
        );
        rt::check!(
            Value::IsNativeError(Local::<Value>::op_arrow(&raw const result.value)),
            V8_Fatal,
            c"result.value->IsNativeError()"
        );
        // Unknown context.
        let ctx = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let result: V8InspectorSession_EvaluateResult = {
            rt::temp!(t_10, String16);
            let this_9 = trusted_session.op_arrow();
            V8InspectorSessionImpl::evaluate(
                this_9 as *mut V8InspectorSessionImpl,
                ctx,
                toStringView({
                    String16::ctor_i8_ptr(t_10.p(), c"21 + 21".as_ptr());
                    t_10.live()
                }),
                false,
            )
        };
        let _cmp =
            CmpEQImpl_ResultType_ResultType(result.type_, v8_inspector_session_evaluate_result_result_type::kNotRun);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kNotRun"
        );
        // CommandLine API
        let result: V8InspectorSession_EvaluateResult = {
            rt::temp!(t_12, String16);
            let this_11 = trusted_session.op_arrow();
            V8InspectorSessionImpl::evaluate(
                this_11 as *mut V8InspectorSessionImpl,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                toStringView({
                    String16::ctor_i8_ptr(t_12.p(), c"debug(console.log)".as_ptr());
                    t_12.live()
                }),
                /* includeCommandLineAPI= */ true,
            )
        };
        let _cmp =
            CmpEQImpl_ResultType_ResultType(result.type_, v8_inspector_session_evaluate_result_result_type::kSuccess);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kSuccess"
        );
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(&raw const result.value)),
            V8_Fatal,
            c"result.value->IsUndefined()"
        );
    }
}

pub static InspectorTest_Evaluate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_Evaluate_Test_test_info_() {
    *InspectorTest_Evaluate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c770);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Evaluate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    735,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                735,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                735,
            ),
            unique_ptr_c770::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_Evaluate_Test>>(TestFactoryImpl::<
                    InspectorTest_Evaluate_Test,
                >::internal_new_096d6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_Evaluate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Regression test for crbug.com/323813642.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test),
    pub delete: unsafe fn(*mut InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_vtable {
        destroy: InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for crbug.com/323813642.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let p_1 = rt::operator_new(size_of::<V8InspectorImpl>()) as *mut V8InspectorImpl;
        V8InspectorImpl::ctor(p_1, isolate, &raw mut default_client);
        let mut inspector = unique_ptr_V8InspectorImpl::new_165(p_1);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_2, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_2.p(), rt::EMPTY.as_ptr());
                    t_2.live()
                }),
            )
        };
        let this_3 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_3, &raw const context_info);
        rt::local!(channel, TestChannel);
        TestChannel::ctor(channel);
        let _channel = rt::guard(channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_5, String16);
            let this_4 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_4,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{}".as_ptr());
                    t_5.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        {
            rt::temp!(t_6, DispatchResponse);
            let this_7 = V8InspectorSessionImpl::runtimeAgent(session.get() as *mut V8InspectorSessionImpl);
            V8RuntimeAgentImpl::enable(t_6.p(), this_7);
            t_6.live();
        }
        let mut recorder = InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_TestBody_InterruptRecorder::new();
        Isolate::RequestInterrupt(
            isolate,
            Some(InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_TestBody_InterruptRecorder::handler),
            &raw mut recorder as *mut rt::c_void,
        );
        let error = Exception::Error(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"custom error".as_ptr(),
            ),
            Local::<Value>::new(),
        );
        {
            rt::temp!(t_9, String16);
            rt::temp!(t_10, String16);
            rt::temp!(t_11, String16);
            let this_8 = inspector.op_arrow();
            V8InspectorImpl::exceptionThrown(
                this_8,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                toStringView({
                    String16::ctor_i8_ptr(t_9.p(), c"message".as_ptr());
                    t_9.live()
                }),
                error,
                toStringView({
                    String16::ctor_i8_ptr(t_10.p(), c"detailed message".as_ptr());
                    t_10.live()
                }),
                toStringView({
                    String16::ctor_i8_ptr(t_11.p(), c"https://example.com/script.js".as_ptr());
                    t_11.live()
                }),
                42,
                21,
                unique_ptr_V8StackTrace::new_157(),
                0,
            );
        }
        rt::check!(!recorder.WasInvoked, V8_Fatal, c"!recorder.WasInvoked");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"0".as_ptr(),
        );
        rt::check!(recorder.WasInvoked, V8_Fatal, c"recorder.WasInvoked");
    }
}

pub static InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_test_info_() {
    *InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f19);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoInterruptWhileBuildingConsoleMessages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    786,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                786,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                786,
            ),
            unique_ptr_4f19::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test,
                >::internal_new_9f516());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_TestBody_InterruptRecorder {
    pub WasInvoked: bool,
}

impl InspectorTest_NoInterruptWhileBuildingConsoleMessages_Test_TestBody_InterruptRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { WasInvoked: false } }

    #[inline]
    pub unsafe fn handler(isolate: *mut Isolate, data: *mut rt::c_void) { (*(data as *mut Self)).WasInvoked = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UAFTriggerChannel {
    pub base: V8Inspector_Channel,
    pub m_isolate: *mut Isolate,
    pub m_inspector: *mut V8Inspector,
    pub m_contextGroupId: i32,
    pub m_context: Global<Context>,
    pub m_targetNotification: string,
    pub m_triggerCount: i32,
    pub m_consoleAPICalled: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UAFTriggerChannel_vtable {
    pub destroy: unsafe fn(*mut UAFTriggerChannel),
    pub delete: unsafe fn(*mut UAFTriggerChannel),
    pub sendResponse: unsafe fn(*mut UAFTriggerChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut UAFTriggerChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut UAFTriggerChannel),
}

impl rt::Destroy for UAFTriggerChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UAFTriggerChannel) { UAFTriggerChannel::dtor(this) }
}

pub static UAFTriggerChannel_VTABLE: rt::Const<(rt::VTable<UAFTriggerChannel_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UAFTriggerChannel_vtable {
            destroy: UAFTriggerChannel::dtor,
            delete: |p0| unsafe {
                UAFTriggerChannel::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe { UAFTriggerChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { UAFTriggerChannel::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: UAFTriggerChannel::flushProtocolNotifications,
        },
    },));

impl UAFTriggerChannel {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        inspector: *mut V8Inspector,
        contextGroupId: i32,
        context: Local<Context>,
        targetNotification: *const string,
    ) {
        *(this as *mut V8Inspector_Channel) = V8Inspector_Channel::new();
        (*this).base.vptr = &raw const UAFTriggerChannel_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_isolate = isolate;
        (*this).m_inspector = inspector;
        (*this).m_contextGroupId = contextGroupId;
        (*this).m_context = Global::<Context>::new_Isolate_ptr_T_367(isolate, context);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).m_targetNotification, targetNotification);
        (*this).m_triggerCount = 0;
        (*this).m_consoleAPICalled = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const UAFTriggerChannel_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_dtor_8796b(&raw mut (*this).m_targetNotification);
        Global::<Context>::dtor(&raw mut (*this).m_context);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        rt::local!(message_str, String16);
        let this_1 = message.op_arrow() as *const StringBuffer;
        toString16(message_str, &((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1));
        let _message_str = rt::guard(message_str);
        if {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"Runtime.consoleAPICalled".as_ptr());
            String16::find_String16_ref(message_str, t_2.live(), 0) != String16::kNotFound
        } {
            (*this).m_consoleAPICalled = true;
        }
        if {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), string::__Cr_c_str_const_e0295(&raw const (*this).m_targetNotification));
            String16::find_String16_ref(message_str, t_3.live(), 0) != String16::kNotFound
        } {
            (*this).m_triggerCount = (*this).m_triggerCount.wrapping_add(1);
            V8InspectorImpl::resetContextGroup((*this).m_inspector as *mut V8InspectorImpl, (*this).m_contextGroupId);
            // Recreate storage using public exceptionThrown API.
            // This avoids depending on internal non-exported V8InspectorImpl methods.
            let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
            let context = PersistentBase::<Context>::Get(&raw const (*this).m_context.base, (*this).m_isolate);
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            let error = Exception::Error(
                MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    (*this).m_isolate,
                    c"dummy".as_ptr(),
                    new_string_type::kNormal,
                    -1,
                )),
                Local::<Value>::new(),
            );
            let dummy_str: *const i8 = c"dummy".as_ptr();
            let dummy_view = StringView::new_u8_ptr(dummy_str as *const u8, rt::strlen(dummy_str));
            V8InspectorImpl::exceptionThrown(
                (*this).m_inspector as *mut V8InspectorImpl,
                context,
                dummy_view,
                error,
                dummy_view,
                dummy_view,
                0,
                0,
                unique_ptr_V8StackTrace::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                0,
            );
        }
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}

    /// triggerCount() tracks how many times the target notification was
    /// intercepted. Asserting that triggerCount() == 1 in the tests serves a dual
    /// purpose:
    /// 1. Verifies Activation: Confirms the UAF sequence (reset and recreate)
    ///    successfully ran, preventing false positives.
    /// 2. Verifies Early Termination: In loop tests (Test 1 & 2), confirms that
    ///    the loop successfully aborted after the first message and did not
    ///    process subsequent queued messages (which would trigger a second count).
    #[inline]
    pub unsafe fn triggerCount(this: *const Self) -> i32 { (*this).m_triggerCount }

    #[inline]
    pub unsafe fn consoleAPICalled(this: *const Self) -> bool { (*this).m_consoleAPICalled }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test),
    pub delete: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_vtable {
        destroy: InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, UAFTriggerChannel);
        {
            rt::temp!(t_3, string);
            UAFTriggerChannel::ctor(
                channel,
                isolate,
                inspector.get(),
                1,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                {
                    string::ctor_0(t_3.p(), c"Runtime.consoleAPICalled".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        let _channel = rt::guard(channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_5, String16);
            let this_4 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_4 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{}".as_ptr());
                    t_5.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        // Log messages to accumulate them in storage while Runtime agent is disabled.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"console.log(1); console.log(2);".as_ptr(),
        );
        // Enable Runtime agent, which will trigger reporting of accumulated messages.
        // The first message will trigger UAFTriggerChannel::sendNotification,
        // which will reset the context group and destroy the storage.
        // The loop in V8RuntimeAgentImpl::enable should safely break.
        {
            rt::temp!(t_7, String16);
            let this_6 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_6 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_7.p(),
                        InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_TestBody_kEnableCommand
                            .p() as *const i8,
                    );
                    t_7.live()
                }),
                StringView::new(),
            );
        }
        // Verify that we only received one notification (for the first message)
        // and did not crash due to UAF on the second message.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(UAFTriggerChannel::triggerCount(channel), 1);
        rt::check!(_cmp, V8_Fatal, c"channel.triggerCount() == 1");
    }
}

pub static InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_test_info_() {
    *InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cdcb);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoUAFWhenResettingContextGroupDuringMessageReporting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    891,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                891,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                891,
            ),
            unique_ptr_cdcb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test,
                >::internal_new_4bb34());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Enable Runtime agent, which will trigger reporting of accumulated messages.
/// The first message will trigger UAFTriggerChannel::sendNotification,
/// which will reset the context group and destroy the storage.
/// The loop in V8RuntimeAgentImpl::enable should safely break.
pub static InspectorTest_NoUAFWhenResettingContextGroupDuringMessageReporting_Test_TestBody_kEnableCommand: rt::Const<
    [i8; 50],
> = rt::Const::new(rt::chars(b"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test),
    pub delete: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_vtable {
        destroy: InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, UAFTriggerChannel);
        {
            rt::temp!(t_3, string);
            UAFTriggerChannel::ctor(
                channel,
                isolate,
                inspector.get(),
                1,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                {
                    string::ctor_0(t_3.p(), c"Console.messageAdded".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        let _channel = rt::guard(channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_5, String16);
            let this_4 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_4 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{}".as_ptr());
                    t_5.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        // Log messages to accumulate them in storage while Console agent is disabled.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"console.log(1); console.log(2);".as_ptr(),
        );
        // Enable Console agent, which will trigger reporting of accumulated messages.
        // The first message will trigger UAFTriggerChannel::sendNotification, which
        // will reset the context group and destroy the storage. The loop in
        // V8ConsoleAgentImpl::reportAllMessages should safely break.
        {
            rt::temp!(t_7, String16);
            let this_6 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_6 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_7.p(), InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_TestBody_kEnableCommand.p() as *const i8);
                    t_7.live()
                }),
                StringView::new(),
            );
        }
        // Verify that we only received one notification (for the first message)
        // and did not crash due to UAF on the second message.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(UAFTriggerChannel::triggerCount(channel), 1);
        rt::check!(_cmp, V8_Fatal, c"channel.triggerCount() == 1");
    }
}

pub static InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_test_info_() {
    *InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_29ec);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoUAFWhenResettingContextGroupDuringConsoleMessageReporting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    926,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                926,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                926,
            ),
            unique_ptr_29ec::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test,
                >::internal_new_0df56());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Enable Console agent, which will trigger reporting of accumulated messages.
/// The first message will trigger UAFTriggerChannel::sendNotification, which
/// will reset the context group and destroy the storage. The loop in
/// V8ConsoleAgentImpl::reportAllMessages should safely break.
pub static InspectorTest_NoUAFWhenResettingContextGroupDuringConsoleMessageReporting_Test_TestBody_kEnableCommand:
    rt::Const<[i8; 50]> = rt::Const::new(rt::chars(b"{\n    \"id\": 1,\n    \"method\": \"Console.enable\"\n  }"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test),
    pub delete: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test_vtable {
        destroy: InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, UAFTriggerChannel);
        {
            rt::temp!(t_3, string);
            UAFTriggerChannel::ctor(
                channel,
                isolate,
                inspector.get(),
                1,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                {
                    string::ctor_0(t_3.p(), c"Debugger.paused".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        let _channel = rt::guard(channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_5, String16);
            let this_4 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_4 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{}".as_ptr());
                    t_5.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        // Enable Runtime and Debugger agents.
        {
            rt::temp!(t_7, String16);
            let this_6 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_6 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_7.p(),
                        c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".as_ptr(),
                    );
                    t_7.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_9, String16);
            let this_8 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_8 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_9.p(),
                        c"{\n    \"id\": 2,\n    \"method\": \"Debugger.enable\"\n  }".as_ptr(),
                    );
                    t_9.live()
                }),
                StringView::new(),
            );
        }
        // Run JS that overrides Error.prepareStackTrace and logs an Error object.
        // This will trigger wrapArguments -> wrapObject -> reads 'stack' ->
        // Error.prepareStackTrace -> debugger; Debugger.paused will be sent
        // synchronously during wrapping, and our channel will reset the context
        // group. reportToFrontend and addMessage should detect the changed storage
        // and abort early.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"\n    Error.prepareStackTrace = function(error, stack) {\n      debugger;\n      return stack;\n    };\n    const err = new Error(\"Trigger UAF\");\n    console.log(err);\n  ".as_ptr());
        // Verify that we paused once and did not crash.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(UAFTriggerChannel::triggerCount(channel), 1);
        rt::check!(_cmp, V8_Fatal, c"channel.triggerCount() == 1");
        // Verify that reportToFrontend was aborted and did not send the notification.
        rt::check!(!UAFTriggerChannel::consoleAPICalled(channel), V8_Fatal, c"!channel.consoleAPICalled()");
    }
}

pub static InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test_test_info_() {
    *InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f81d_cf81d);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoUAFWhenResettingContextGroupDuringArgumentWrapping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    960,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                960,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                960,
            ),
            __Cr_unique_ptr_f81d_cf81d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test,
                >::internal_new_87a5b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_NoUAFWhenResettingContextGroupDuringArgumentWrapping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test),
    pub delete: unsafe fn(*mut InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test_vtable {
        destroy: InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, UAFTriggerChannel);
        {
            rt::temp!(t_3, string);
            UAFTriggerChannel::ctor(
                channel,
                isolate,
                inspector.get(),
                1,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                {
                    string::ctor_0(t_3.p(), c"Runtime.consoleAPICalled".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        let _channel = rt::guard(channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_5, String16);
            let this_4 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_4 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{}".as_ptr());
                    t_5.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        // Enable Runtime agent.
        {
            rt::temp!(t_7, String16);
            let this_6 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_6 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_7.p(),
                        c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".as_ptr(),
                    );
                    t_7.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_9, String16);
            let this_8 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_8 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_9.p(), c"{\n    \"id\": 2,\n    \"method\": \"Runtime.setCustomObjectFormatterEnabled\",\n    \"params\": {\n      \"enabled\": true\n    }\n  }".as_ptr());
                    t_9.live()
                }),
                StringView::new(),
            );
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"\n    this.devtoolsFormatters = [{\n      header: (x) => {\n        console.log(new Error(\"FAILED: custom preview logic executed\"));\n        return ['span', {}, 'custom_preview_header'];\n      },\n      hasBody: (x) => false,\n    }];\n    this.obj = { a: 1 };\n  ".as_ptr());
        let obj = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"obj".as_ptr(),
                ),
            ),
        ));
        let mut remote_object_api: __Cr_unique_ptr_RemoteObject_1e809 = {
            rt::temp!(t_11, String16);
            let this_10 = session.op_arrow();
            V8InspectorSessionImpl::wrapObject(
                this_10 as *mut V8InspectorSessionImpl,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                obj,
                toStringView({
                    String16::ctor_i8_ptr(t_11.p(), c"testGroup".as_ptr());
                    t_11.live()
                }),
                /* generatePreview= */ false,
            )
        };
        let _remote_object_api = rt::guard(&raw mut remote_object_api);
        rt::check!(remote_object_api.to_bool(), V8_Fatal, c"remote_object_api");
        let p_12 = remote_object_api.get();
        let remote_object: *mut RemoteObject = if p_12.is_null() {
            std::ptr::null_mut::<RemoteObject>()
        } else {
            (p_12 as *mut u8).sub(8) as *mut RemoteObject
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RemoteObject::hasPreview(remote_object)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1062,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remote_object->hasPreview()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RemoteObject::hasCustomPreview(remote_object)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1063,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remote_object->hasCustomPreview()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"channel.triggerCount()".as_ptr(),
                c"0".as_ptr(),
                &UAFTriggerChannel::triggerCount(channel),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1064,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test_test_info_() {
    *InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b1f);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapObjectWithCustomPreviewNoPreview".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1007,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1007,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1007,
            ),
            unique_ptr_8b1f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test>>(
                    TestFactoryImpl::<InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test>::internal_new_b3640(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_WrapObjectWithCustomPreviewNoPreview_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn TerminateExecutionCallback(info: *const FunctionCallbackInfo<Value>) {
    Isolate::TerminateExecution(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
}

/// Regression test for the dangling termination exception left behind by
/// generateCustomPreview() when it runs at call depth zero without an outer
/// v8::TryCatch (e.g. an embedder calling V8InspectorSession::wrapObject with
/// generatePreview=true from C++).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test),
    pub delete: unsafe fn(*mut InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test_vtable {
        destroy: InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for the dangling termination exception left behind by
        // generateCustomPreview() when it runs at call depth zero without an outer
        // v8::TryCatch (e.g. an embedder calling V8InspectorSession::wrapObject with
        // generatePreview=true from C++).
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = NoopChannel::new();
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        {
            rt::temp!(t_6, String16);
            let this_5 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_5 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_6.p(),
                        c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".as_ptr(),
                    );
                    t_6.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_8, String16);
            let this_7 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_7 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_8.p(), c"{\n    \"id\": 2,\n    \"method\": \"Runtime.setCustomObjectFormatterEnabled\",\n    \"params\": {\"enabled\": true}\n  }".as_ptr());
                    t_8.live()
                }),
                StringView::new(),
            );
        }
        let terminate = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Some(TerminateExecutionCallback),
            Local::<Data>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"terminate".as_ptr()
                    )
                ),
                Local::<Value>::new_T_373::<Function>(terminate)
            )),
            V8_Fatal,
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"terminate\"), terminate) .FromJust()"
        );
        // The custom formatter terminates execution while generateCustomPreview()
        // calls into it.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"\n    this.devtoolsFormatters = [{\n      header: (x) => { terminate(); return ['span', 'header']; },\n      hasBody: (x) => false,\n    }];\n    this.obj = {a: 1};\n  ".as_ptr());
        rt::check!(!Isolate::IsExecutionTerminating(isolate), V8_Fatal, c"!isolate->IsExecutionTerminating()");
        let obj = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"obj".as_ptr(),
                ),
            ),
        ));
        // No enclosing v8::TryCatch and no JavaScript on the stack: call depth is
        // zero here.
        {
            rt::temp!(t_10, String16);
            rt::temp!(t_11, __Cr_unique_ptr_RemoteObject_1e809);
            let this_9 = session.op_arrow();
            *t_11.p() = V8InspectorSessionImpl::wrapObject(
                this_9 as *mut V8InspectorSessionImpl,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                obj,
                toStringView({
                    String16::ctor_i8_ptr(t_10.p(), c"testGroup".as_ptr());
                    t_10.live()
                }),
                /* generatePreview= */ true,
            );
            t_11.live();
        }
        // The termination must not be left pending on the isolate after the API
        // call returned at call depth zero: the next V8 API call would hit
        // DCHECK(!is_execution_terminating()) in EnterV8InternalScope.
        rt::check!(!Isolate::IsExecutionTerminating(isolate), V8_Fatal, c"!isolate->IsExecutionTerminating()");
    }
}

pub static InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test_test_info_() {
    *InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e092);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminationInCustomPreviewAtCallDepthZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1080,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1080,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1080,
            ),
            unique_ptr_e092::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test,
                >::internal_new_707da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_TerminationInCustomPreviewAtCallDepthZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultContextClient {
    pub base: V8InspectorClient,
    pub m_isolate: *mut Isolate,
    pub m_context: Global<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultContextClient_vtable {
    pub destroy: unsafe fn(*mut DefaultContextClient),
    pub delete: unsafe fn(*mut DefaultContextClient),
    pub runMessageLoopOnPause: unsafe fn(*mut DefaultContextClient, i32),
    pub runMessageLoopOnInstrumentationPause: unsafe fn(*mut DefaultContextClient, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut DefaultContextClient),
    pub runIfWaitingForDebugger: unsafe fn(*mut DefaultContextClient, i32),
    pub muteMetrics: unsafe fn(*mut DefaultContextClient, i32),
    pub unmuteMetrics: unsafe fn(*mut DefaultContextClient, i32),
    pub beginUserGesture: unsafe fn(*mut DefaultContextClient),
    pub endUserGesture: unsafe fn(*mut DefaultContextClient),
    pub deepSerialize: unsafe fn(*mut DefaultContextClient, usize, i32, usize) -> unique_ptr_DeepSerializationResult,
    pub valueSubtype: unsafe fn(*mut DefaultContextClient, usize) -> unique_ptr_StringBuffer,
    pub descriptionForValueSubtype: unsafe fn(*mut DefaultContextClient, usize, usize) -> unique_ptr_StringBuffer,
    pub isInspectableHeapObject: unsafe fn(*mut DefaultContextClient, usize) -> bool,
    pub ensureDefaultContextInGroup: unsafe fn(*mut DefaultContextClient, i32) -> Local<Context>,
    pub beginEnsureAllContextsInGroup: unsafe fn(*mut DefaultContextClient, i32),
    pub endEnsureAllContextsInGroup: unsafe fn(*mut DefaultContextClient, i32),
    pub installAdditionalCommandLineAPI: unsafe fn(*mut DefaultContextClient, usize, usize),
    pub consoleAPIMessage: unsafe fn(
        *mut DefaultContextClient,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub consoleAPIMessage_2: unsafe fn(
        *mut DefaultContextClient,
        i32,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memoryInfo: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub consoleTime: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize),
    pub consoleTimeEnd: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize),
    pub consoleTimeStamp: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize),
    pub consoleTimeStampWithArgs: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub consoleClear: unsafe fn(*mut DefaultContextClient, i32),
    pub currentTimeMS: unsafe fn(*mut DefaultContextClient) -> f64,
    pub startRepeatingTimer:
        unsafe fn(*mut DefaultContextClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancelTimer: unsafe fn(*mut DefaultContextClient, *mut rt::c_void),
    pub canExecuteScripts: unsafe fn(*mut DefaultContextClient, i32) -> bool,
    pub maxAsyncCallStackDepthChanged: unsafe fn(*mut DefaultContextClient, i32),
    pub resourceNameToUrl: unsafe fn(*mut DefaultContextClient, *const StringView) -> unique_ptr_StringBuffer,
    pub generateUniqueId: unsafe fn(*mut DefaultContextClient) -> isize,
    pub dispatchError: unsafe fn(*mut DefaultContextClient, usize, usize, usize),
}

impl rt::Destroy for DefaultContextClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultContextClient) { DefaultContextClient::dtor(this) }
}

pub static DefaultContextClient_VTABLE: rt::Const<(rt::VTable<DefaultContextClient_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultContextClient_vtable {
            destroy: DefaultContextClient::dtor,
            delete: |p0| unsafe {
                DefaultContextClient::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            runMessageLoopOnPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnPause(p0 as *mut V8InspectorClient, p1)
            },
            runMessageLoopOnInstrumentationPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnInstrumentationPause(p0 as *mut V8InspectorClient, p1)
            },
            quitMessageLoopOnPause: |p0| unsafe {
                V8InspectorClient::quitMessageLoopOnPause(p0 as *mut V8InspectorClient)
            },
            runIfWaitingForDebugger: |p0, p1| unsafe {
                V8InspectorClient::runIfWaitingForDebugger(p0 as *mut V8InspectorClient, p1)
            },
            muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0 as *mut V8InspectorClient, p1) },
            unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0 as *mut V8InspectorClient, p1) },
            beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0 as *mut V8InspectorClient) },
            endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0 as *mut V8InspectorClient) },
            deepSerialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deepSerialize(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            valueSubtype: |p0, p1| unsafe {
                V8InspectorClient::valueSubtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                V8InspectorClient::descriptionForValueSubtype(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                V8InspectorClient::isInspectableHeapObject(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: DefaultContextClient::ensureDefaultContextInGroup,
            beginEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::beginEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            endEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::endEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                V8InspectorClient::installAdditionalCommandLineAPI(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::consoleAPIMessage(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            consoleAPIMessage_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::consoleAPIMessage_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memoryInfo: |p0, p1, p2| unsafe {
                V8InspectorClient::memoryInfo(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTime: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTime(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeEnd: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeEnd(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStamp: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeStamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0 as *mut V8InspectorClient, p1) },
            currentTimeMS: |p0| unsafe { V8InspectorClient::currentTimeMS(p0 as *mut V8InspectorClient) },
            startRepeatingTimer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::startRepeatingTimer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0 as *mut V8InspectorClient, p1) },
            canExecuteScripts: |p0, p1| unsafe {
                V8InspectorClient::canExecuteScripts(p0 as *mut V8InspectorClient, p1)
            },
            maxAsyncCallStackDepthChanged: |p0, p1| unsafe {
                V8InspectorClient::maxAsyncCallStackDepthChanged(p0 as *mut V8InspectorClient, p1)
            },
            resourceNameToUrl: |p0, p1| unsafe {
                V8InspectorClient::resourceNameToUrl(p0 as *mut V8InspectorClient, p1)
            },
            generateUniqueId: |p0| unsafe { V8InspectorClient::generateUniqueId(p0 as *mut V8InspectorClient) },
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

impl DefaultContextClient {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultContextClient_VTABLE.0.0.slots as *const rt::Table;
        Global::<Context>::dtor(&raw mut (*this).m_context);
        V8InspectorClient::dtor(this as *mut V8InspectorClient);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: Local<Context>) -> Self {
        let mut this = Self {
            base: V8InspectorClient::new(),
            m_isolate: isolate,
            m_context: Global::<Context>::new_Isolate_ptr_T_367(isolate, context),
        };
        this.base.vptr = &raw const DefaultContextClient_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ensureDefaultContextInGroup(this: *mut Self, contextGroupId: i32) -> Local<Context> {
        PersistentBase::<Context>::Get(&raw const (*this).m_context.base, (*this).m_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test),
    pub delete: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test_vtable {
        destroy: InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut client = DefaultContextClient::new(isolate, context);
        let _client = rt::guard(&raw mut client);
        let mut inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
            V8ContextInfo::new(context, 1, toStringView(t_1.live()))
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = NoopChannel::new();
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        // 1. Detach default context while terminateExecution callback is registered.
        {
            rt::temp!(t_6, String16);
            let this_5 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_5 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_6.p(),
                        c"{\n    \"id\": 1,\n    \"method\": \"Runtime.terminateExecution\"\n  }".as_ptr(),
                    );
                    t_6.live()
                }),
                StringView::new(),
            );
        }
        Context::DetachGlobal(Local::<Context>::op_arrow(&raw const context));
        // Destroying session and inspector should not crash when removing the
        // callback from the detached context's microtask queue.
        unique_ptr_V8InspectorSession::reset_V8InspectorSession_ptr(
            &raw mut session,
            std::ptr::null_mut::<V8InspectorSession>(),
        );
        unique_ptr_V8Inspector::reset_V8Inspector_ptr(&raw mut inspector, std::ptr::null_mut::<V8Inspector>());
        // 2. Calling Runtime.terminateExecution when the default context is already
        // detached.
        let mut inspector2 = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient);
        let _inspector2 = rt::guard(&raw mut inspector2);
        let mut session2: unique_ptr_V8InspectorSession = {
            rt::temp!(t_8, String16);
            let this_7 = inspector2.op_arrow();
            V8InspectorImpl::connect(
                this_7 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_8.p(), c"{}".as_ptr());
                    t_8.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session2 = rt::guard(&raw mut session2);
        {
            rt::temp!(t_10, String16);
            let this_9 = session2.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_9 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(
                        t_10.p(),
                        c"{\n    \"id\": 2,\n    \"method\": \"Runtime.terminateExecution\"\n  }".as_ptr(),
                    );
                    t_10.live()
                }),
                StringView::new(),
            );
        }
        unique_ptr_V8InspectorSession::reset_V8InspectorSession_ptr(
            &raw mut session2,
            std::ptr::null_mut::<V8InspectorSession>(),
        );
        unique_ptr_V8Inspector::reset_V8Inspector_ptr(&raw mut inspector2, std::ptr::null_mut::<V8Inspector>());
    }
}

pub static InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test_test_info_() {
    *InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_36d8);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateExecutionWithDetachedDefaultContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1157,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1157,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1157,
            ),
            unique_ptr_36d8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test,
                >::internal_new_51edf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_TerminateExecutionWithDetachedDefaultContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test),
    pub delete: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test_vtable {
        destroy: InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        // 1. Destroying session and inspector after DetachGlobal + GC.
        {
            let microtask_queue = MicrotaskQueue::New(isolate, microtasks_policy::kAuto);
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                microtask_queue,
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let mut client = DefaultContextClient::new(isolate, context);
            let _client = rt::guard(&raw mut client);
            let mut inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient);
            let _inspector = rt::guard(&raw mut inspector);
            let context_info: V8ContextInfo = {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                V8ContextInfo::new(context, 1, toStringView(t_1.live()))
            };
            let this_2 = inspector.op_arrow();
            V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
            let mut channel = NoopChannel::new();
            let mut session: unique_ptr_V8InspectorSession = {
                rt::temp!(t_4, String16);
                let this_3 = inspector.op_arrow();
                V8InspectorImpl::connect(
                    this_3 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8Inspector_Channel,
                    toStringView({
                        String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                        t_4.live()
                    }),
                    V8Inspector::kFullyTrusted,
                    V8Inspector::kNotWaitingForDebugger,
                )
            };
            let _session = rt::guard(&raw mut session);
            {
                rt::temp!(t_6, String16);
                let this_5 = session.op_arrow();
                V8InspectorSessionImpl::dispatchProtocolMessage(
                    this_5 as *mut V8InspectorSessionImpl,
                    toStringView({
                        String16::ctor_i8_ptr(
                            t_6.p(),
                            c"{\n      \"id\": 1,\n      \"method\": \"Runtime.terminateExecution\"\n    }".as_ptr(),
                        );
                        t_6.live()
                    }),
                    StringView::new(),
                );
            }
            Context::DetachGlobal(Local::<Context>::op_arrow(&raw const context));
            {
                rt::local!(stack_scope, EmbedderStackStateScope);
                EmbedderStackStateScope::ctor(
                    stack_scope,
                    crate::src::execution::isolate::Isolate::heap(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )),
                    embedder_stack_state_origin::kExplicitInvocation,
                    embedder_stack_state::kNoHeapPointers,
                );
                let _stack_scope = rt::guard(stack_scope);
                InvokeMajorGC_GCFlag(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    gc_flag::kForced,
                );
            }
            unique_ptr_V8InspectorSession::reset_V8InspectorSession_ptr(
                &raw mut session,
                std::ptr::null_mut::<V8InspectorSession>(),
            );
            unique_ptr_V8Inspector::reset_V8Inspector_ptr(&raw mut inspector, std::ptr::null_mut::<V8Inspector>());
        }
        // 2. Running JS to trigger reportTermination after DetachGlobal + GC.
        {
            let microtask_queue = MicrotaskQueue::New(isolate, microtasks_policy::kAuto);
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                microtask_queue,
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let mut client = DefaultContextClient::new(isolate, context);
            let _client_2 = rt::guard(&raw mut client);
            let mut inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient);
            let _inspector_2 = rt::guard(&raw mut inspector);
            let context_info: V8ContextInfo = {
                rt::temp!(t_7, String16);
                String16::ctor_i8_ptr(t_7.p(), rt::EMPTY.as_ptr());
                V8ContextInfo::new(context, 1, toStringView(t_7.live()))
            };
            let this_8 = inspector.op_arrow();
            V8InspectorImpl::contextCreated(this_8 as *mut V8InspectorImpl, &raw const context_info);
            let mut channel = NoopChannel::new();
            let mut session: unique_ptr_V8InspectorSession = {
                rt::temp!(t_10, String16);
                let this_9 = inspector.op_arrow();
                V8InspectorImpl::connect(
                    this_9 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8Inspector_Channel,
                    toStringView({
                        String16::ctor_i8_ptr(t_10.p(), c"{}".as_ptr());
                        t_10.live()
                    }),
                    V8Inspector::kFullyTrusted,
                    V8Inspector::kNotWaitingForDebugger,
                )
            };
            let _session_2 = rt::guard(&raw mut session);
            {
                rt::temp!(t_12, String16);
                let this_11 = session.op_arrow();
                V8InspectorSessionImpl::dispatchProtocolMessage(
                    this_11 as *mut V8InspectorSessionImpl,
                    toStringView({
                        String16::ctor_i8_ptr(
                            t_12.p(),
                            c"{\n      \"id\": 1,\n      \"method\": \"Runtime.terminateExecution\"\n    }".as_ptr(),
                        );
                        t_12.live()
                    }),
                    StringView::new(),
                );
            }
            Context::DetachGlobal(Local::<Context>::op_arrow(&raw const context));
            {
                rt::local!(stack_scope, EmbedderStackStateScope);
                EmbedderStackStateScope::ctor(
                    stack_scope,
                    crate::src::execution::isolate::Isolate::heap(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )),
                    embedder_stack_state_origin::kExplicitInvocation,
                    embedder_stack_state::kNoHeapPointers,
                );
                let _stack_scope_2 = rt::guard(stack_scope);
                InvokeMajorGC_GCFlag(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    gc_flag::kForced,
                );
            }
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"1".as_ptr(),
            );
            unique_ptr_V8InspectorSession::reset_V8InspectorSession_ptr(
                &raw mut session,
                std::ptr::null_mut::<V8InspectorSession>(),
            );
            unique_ptr_V8Inspector::reset_V8Inspector_ptr(&raw mut inspector, std::ptr::null_mut::<V8Inspector>());
        }
    }
}

pub static InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test_test_info_() {
    *InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b97b);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateExecutionWithDetachedCustomMicrotaskQueue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1199,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1199,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1199,
            ),
            unique_ptr_b97b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test,
                >::internal_new_8e205());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_TerminateExecutionWithDetachedCustomMicrotaskQueue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Calls into JavaScript for every Debugger.paused and Debugger.resumed
/// notification, like an embedder that exposes an in-process session to JS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallbackChannel {
    pub base: V8Inspector_Channel,
    pub m_isolate: *mut Isolate,
    pub m_context: Global<Context>,
    pub m_callback: Global<Function>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallbackChannel_vtable {
    pub destroy: unsafe fn(*mut JSCallbackChannel),
    pub delete: unsafe fn(*mut JSCallbackChannel),
    pub sendResponse: unsafe fn(*mut JSCallbackChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut JSCallbackChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut JSCallbackChannel),
}

impl rt::Destroy for JSCallbackChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallbackChannel) { JSCallbackChannel::dtor(this) }
}

pub static JSCallbackChannel_VTABLE: rt::Const<(rt::VTable<JSCallbackChannel_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallbackChannel_vtable {
            destroy: JSCallbackChannel::dtor,
            delete: |p0| unsafe {
                JSCallbackChannel::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe { JSCallbackChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { JSCallbackChannel::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: JSCallbackChannel::flushProtocolNotifications,
        },
    },));

impl JSCallbackChannel {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: Local<Context>, callback: Local<Function>) -> Self {
        let mut this = Self {
            base: V8Inspector_Channel::new(),
            m_isolate: isolate,
            m_context: Global::<Context>::new_Isolate_ptr_T_367(isolate, context),
            m_callback: Global::<Function>::new_Isolate_ptr_T_367(isolate, callback),
        };
        this.base.vptr = &raw const JSCallbackChannel_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const JSCallbackChannel_VTABLE.0.0.slots as *const rt::Table;
        Global::<Function>::dtor(&raw mut (*this).m_callback);
        Global::<Context>::dtor(&raw mut (*this).m_context);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        rt::local!(message_str, String16);
        let this_1 = message.op_arrow() as *const StringBuffer;
        toString16(message_str, &((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1));
        let _message_str = rt::guard(message_str);
        if {
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_2.p(), c"Debugger.paused".as_ptr());
            String16::find_String16_ref(message_str, t_2.live(), 0) == String16::kNotFound
                && String16::find_String16_ref(
                    message_str,
                    {
                        String16::ctor_i8_ptr(t_3.p(), c"Debugger.resumed".as_ptr());
                        t_3.live()
                    },
                    0,
                ) == String16::kNotFound
        } {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let context = PersistentBase::<Context>::Get(&raw const (*this).m_context.base, (*this).m_isolate);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&PersistentBase::<Function>::Get(
                &raw const (*this).m_callback.base,
                (*this).m_isolate,
            )),
            context,
            Local::<Value>::new_T_373::<Primitive>(Undefined((*this).m_isolate)),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}
}

pub unsafe fn DispatchPause(info: *const FunctionCallbackInfo<Value>) {
    {
        rt::temp!(t_2, String16);
        let t_3 = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
        .v8_As_const_432_fa655::<External>();
        let this_1 = External::Value(Local::<External>::op_arrow(&raw const t_3), kExternalPointerTypeTagDefault)
            as *mut V8InspectorSession;
        V8InspectorSessionImpl::dispatchProtocolMessage(
            this_1 as *mut V8InspectorSessionImpl,
            toStringView({
                String16::ctor_i8_ptr(t_2.p(), c"{\"id\": 2, \"method\": \"Debugger.pause\"}".as_ptr());
                t_2.live()
            }),
            StringView::new(),
        );
    }
}

pub unsafe fn CaptureIsTopScriptOpaque(info: *const FunctionCallbackInfo<Value>) {
    let inspector = External::Value(
        Local::<External>::op_arrow(
            &FunctionCallbackInfo::<Value>::DataV2::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<External>(),
        ),
        kExternalPointerTypeTagDefault,
    ) as *mut V8Inspector;
    let mut stack_trace: unique_ptr_V8StackTrace =
        V8InspectorImpl::captureStackTrace(inspector as *mut V8InspectorImpl, /* fullStack= */ false);
    let _stack_trace = rt::guard(&raw mut stack_trace);
    rt::check!(stack_trace.to_bool(), V8_Fatal, c"stack_trace");
    let this_1 = stack_trace.op_arrow() as *const V8StackTrace;
    rt::check!(!V8StackTraceImpl::isEmpty(this_1 as *const V8StackTraceImpl), V8_Fatal, c"!stack_trace->isEmpty()");
    ReturnValue::<Value>::Set_bool(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        {
            let this_2 = stack_trace.op_arrow() as *const V8StackTrace;
            V8StackTraceImpl::isTopScriptOpaque(this_2 as *const V8StackTraceImpl)
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test),
    pub delete: unsafe fn(*mut InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test_vtable {
        destroy: InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        let callback = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"globalThis.notifications = 0; () => notifications++".as_ptr(),
        )
        .v8_As_const_432_fa655::<Function>();
        let mut channel = JSCallbackChannel::new(
            isolate,
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            callback,
        );
        let _channel = rt::guard(&raw mut channel);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        {
            rt::temp!(t_6, String16);
            let this_5 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_5 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_6.p(), c"{\"id\": 1, \"method\": \"Debugger.enable\"}".as_ptr());
                    t_6.live()
                }),
                StringView::new(),
            );
        }
        let pause = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Some(DispatchPause),
            Local::<Data>::new_T_373::<External>(External::New(
                isolate,
                session.get() as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            )),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"pause".as_ptr()
                    )
                ),
                Local::<Value>::new_T_373::<Function>(pause)
            )),
            V8_Fatal,
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"pause\"), pause) .FromJust()"
        );
        // Debugger.pause while JavaScript runs schedules the break through an API
        // interrupt, where JavaScript execution is disallowed. The loop spins until
        // it takes that interrupt on a back edge. Taken on function entry instead,
        // V8 would step in and pause at the next statement, outside the interrupt,
        // so the count is read in the same script.
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"pause();for (let i = 0; i < 1e7 && notifications === 0; i++) {}notifications".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"result->Int32Value(v8_context()).FromJust() == 2");
    }
}

pub static InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test_test_info_() {
    *InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa8f);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChannelCanRunJSWhenPausedOnInterrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1327,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1327,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1327,
            ),
            unique_ptr_fa8f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test>>(
                    TestFactoryImpl::<InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test>::internal_new_02917(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_ChannelCanRunJSWhenPausedOnInterrupt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReentrantReportTerminationChannel {
    pub base_Channel: V8Inspector_Channel,
    pub base_V8InspectorClient: V8InspectorClient,
    pub isolate_: *mut Isolate,
    pub context_: Global<Context>,
    pub session_: *mut V8InspectorSession,
    pub first_terminate_responses_: i32,
    pub second_terminate_responses_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReentrantReportTerminationChannel_vtable {
    pub destroy: unsafe fn(*mut ReentrantReportTerminationChannel),
    pub delete: unsafe fn(*mut ReentrantReportTerminationChannel),
    pub sendResponse: unsafe fn(*mut ReentrantReportTerminationChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut ReentrantReportTerminationChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut ReentrantReportTerminationChannel),
    pub ensureDefaultContextInGroup: unsafe fn(*mut ReentrantReportTerminationChannel, i32) -> Local<Context>,
}

impl rt::Destroy for ReentrantReportTerminationChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReentrantReportTerminationChannel) { ReentrantReportTerminationChannel::dtor(this) }
}

pub static ReentrantReportTerminationChannel_VTABLE: rt::Const<(
    rt::VTable<ReentrantReportTerminationChannel_vtable>,
    rt::VTable<V8InspectorClient_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReentrantReportTerminationChannel_vtable {
            destroy: ReentrantReportTerminationChannel::dtor,
            delete: |p0| unsafe {
                ReentrantReportTerminationChannel::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe {
                ReentrantReportTerminationChannel::sendResponse(p0, p1, rt::same_bytes(p2))
            },
            sendNotification: |p0, p1| unsafe {
                ReentrantReportTerminationChannel::sendNotification(p0, rt::same_bytes(p1))
            },
            flushProtocolNotifications: ReentrantReportTerminationChannel::flushProtocolNotifications,
            ensureDefaultContextInGroup: ReentrantReportTerminationChannel::ensureDefaultContextInGroup,
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: V8InspectorClient_vtable {
            destroy: |p0| unsafe {
                ReentrantReportTerminationChannel::dtor((p0 as *mut u8).sub(8) as *mut ReentrantReportTerminationChannel)
            },
            delete: |p0| unsafe {
                ReentrantReportTerminationChannel::dtor(
                    (p0 as *mut u8).sub(8) as *mut ReentrantReportTerminationChannel
                );
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
            runMessageLoopOnPause: |p0, p1| unsafe { V8InspectorClient::runMessageLoopOnPause(p0, p1) },
            runMessageLoopOnInstrumentationPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnInstrumentationPause(p0, p1)
            },
            quitMessageLoopOnPause: |p0| unsafe { V8InspectorClient::quitMessageLoopOnPause(p0) },
            runIfWaitingForDebugger: |p0, p1| unsafe { V8InspectorClient::runIfWaitingForDebugger(p0, p1) },
            muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0, p1) },
            unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0, p1) },
            beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0) },
            endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0) },
            deepSerialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deepSerialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            valueSubtype: |p0, p1| unsafe { V8InspectorClient::valueSubtype(p0, rt::same_bytes(p1)) },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                V8InspectorClient::descriptionForValueSubtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                V8InspectorClient::isInspectableHeapObject(p0, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: |p0, p1| unsafe {
                ReentrantReportTerminationChannel::ensureDefaultContextInGroup(
                    (p0 as *mut u8).sub(8) as *mut ReentrantReportTerminationChannel,
                    p1,
                )
            },
            beginEnsureAllContextsInGroup: |p0, p1| unsafe { V8InspectorClient::beginEnsureAllContextsInGroup(p0, p1) },
            endEnsureAllContextsInGroup: |p0, p1| unsafe { V8InspectorClient::endEnsureAllContextsInGroup(p0, p1) },
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                V8InspectorClient::installAdditionalCommandLineAPI(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::consoleAPIMessage(p0, p1, p2, p3, p4, p5, p6, p7)
            },
            consoleAPIMessage_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::consoleAPIMessage_i32(p0, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memoryInfo: |p0, p1, p2| unsafe { V8InspectorClient::memoryInfo(p0, p1, rt::same_bytes(p2)) },
            consoleTime: |p0, p1, p2| unsafe { V8InspectorClient::consoleTime(p0, p1, rt::same_bytes(p2)) },
            consoleTimeEnd: |p0, p1, p2| unsafe { V8InspectorClient::consoleTimeEnd(p0, p1, rt::same_bytes(p2)) },
            consoleTimeStamp: |p0, p1, p2| unsafe { V8InspectorClient::consoleTimeStamp(p0, p1, rt::same_bytes(p2)) },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0, p1) },
            currentTimeMS: |p0| unsafe { V8InspectorClient::currentTimeMS(p0) },
            startRepeatingTimer: |p0, p1, p2, p3| unsafe { V8InspectorClient::startRepeatingTimer(p0, p1, p2, p3) },
            cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0, p1) },
            canExecuteScripts: |p0, p1| unsafe { V8InspectorClient::canExecuteScripts(p0, p1) },
            maxAsyncCallStackDepthChanged: |p0, p1| unsafe { V8InspectorClient::maxAsyncCallStackDepthChanged(p0, p1) },
            resourceNameToUrl: |p0, p1| unsafe { V8InspectorClient::resourceNameToUrl(p0, p1) },
            generateUniqueId: |p0| unsafe { V8InspectorClient::generateUniqueId(p0) },
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

impl ReentrantReportTerminationChannel {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: Local<Context>) -> Self {
        let mut this = Self {
            base_Channel: V8Inspector_Channel::new(),
            base_V8InspectorClient: V8InspectorClient::new(),
            isolate_: isolate,
            context_: Global::<Context>::new_Isolate_ptr_T_367(isolate, context),
            session_: std::ptr::null_mut::<V8InspectorSession>(),
            first_terminate_responses_: 0,
            second_terminate_responses_: 0,
        };
        this.base_Channel.vptr = &raw const ReentrantReportTerminationChannel_VTABLE.0.0.slots as *const rt::Table;
        this.base_V8InspectorClient.vptr =
            &raw const ReentrantReportTerminationChannel_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_Channel.vptr = &raw const ReentrantReportTerminationChannel_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_V8InspectorClient.vptr =
            &raw const ReentrantReportTerminationChannel_VTABLE.0.1.slots as *const rt::Table;
        Global::<Context>::dtor(&raw mut (*this).context_);
        V8InspectorClient::dtor(&raw mut (*this).base_V8InspectorClient);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn set_session(this: *mut Self, session: *mut V8InspectorSession) { (*this).session_ = session; }

    #[inline]
    pub unsafe fn ensureDefaultContextInGroup(this: *mut Self, p1: i32) -> Local<Context> {
        PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        if callId == 1 {
            (*this).first_terminate_responses_ = (*this).first_terminate_responses_.wrapping_add(1);
            if (*this).first_terminate_responses_ == 1 {
                {
                    rt::temp!(t_1, String16);
                    V8InspectorSessionImpl::dispatchProtocolMessage(
                        (*this).session_ as *mut V8InspectorSessionImpl,
                        toStringView({
                            String16::ctor_i8_ptr(t_1.p(), c"{\"id\": 2, \"method\": \"Debugger.enable\"}".as_ptr());
                            t_1.live()
                        }),
                        StringView::new(),
                    );
                }
                {
                    rt::temp!(t_2, String16);
                    V8InspectorSessionImpl::dispatchProtocolMessage(
                        (*this).session_ as *mut V8InspectorSessionImpl,
                        toStringView({
                            String16::ctor_i8_ptr(t_2.p(), c"{\"id\": 3, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"debugger; for (;;){}\"}}".as_ptr());
                            t_2.live()
                        }),
                        StringView::new(),
                    );
                }
                {
                    rt::temp!(t_3, String16);
                    V8InspectorSessionImpl::dispatchProtocolMessage(
                        (*this).session_ as *mut V8InspectorSessionImpl,
                        toStringView({
                            String16::ctor_i8_ptr(
                                t_3.p(),
                                c"{\"id\": 5, \"method\": \"Runtime.terminateExecution\"}".as_ptr(),
                            );
                            t_3.live()
                        }),
                        StringView::new(),
                    );
                }
            }
        } else if callId == 5 {
            rt::local!(message_str, String16);
            let this_4 = message.op_arrow() as *const StringBuffer;
            toString16(message_str, &((**(this_4 as *const *const StringBuffer_vtable)).string)(this_4));
            let _message_str = rt::guard(message_str);
            if {
                rt::temp!(t_5, String16);
                String16::ctor_i8_ptr(t_5.p(), c"\"result\":{}".as_ptr());
                String16::find_String16_ref(message_str, t_5.live(), 0) != String16::kNotFound
            } {
                (*this).second_terminate_responses_ = (*this).second_terminate_responses_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        rt::local!(message_str, String16);
        let this_1 = message.op_arrow() as *const StringBuffer;
        toString16(message_str, &((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1));
        let _message_str = rt::guard(message_str);
        if {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"Debugger.paused".as_ptr());
            String16::find_String16_ref(message_str, t_2.live(), 0) != String16::kNotFound
        } {
            {
                rt::temp!(t_3, String16);
                V8InspectorSessionImpl::dispatchProtocolMessage(
                    (*this).session_ as *mut V8InspectorSessionImpl,
                    toStringView({
                        String16::ctor_i8_ptr(
                            t_3.p(),
                            c"{\"id\": 4, \"method\": \"Debugger.resume\", \"params\": {\"terminateOnResume\": true}}"
                                .as_ptr(),
                        );
                        t_3.live()
                    }),
                    StringView::new(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn first_terminate_responses(this: *const Self) -> i32 { (*this).first_terminate_responses_ }

    #[inline]
    pub unsafe fn second_terminate_responses(this: *const Self) -> i32 { (*this).second_terminate_responses_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_ReentrantReportTermination_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_ReentrantReportTermination_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_ReentrantReportTermination_Test),
    pub delete: unsafe fn(*mut InspectorTest_ReentrantReportTermination_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_ReentrantReportTermination_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_ReentrantReportTermination_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_ReentrantReportTermination_Test),
    pub Setup: unsafe fn(*mut InspectorTest_ReentrantReportTermination_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_ReentrantReportTermination_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_ReentrantReportTermination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_ReentrantReportTermination_Test_vtable {
        destroy: InspectorTest_ReentrantReportTermination_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_ReentrantReportTermination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_ReentrantReportTermination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_ReentrantReportTermination_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_ReentrantReportTermination_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut channel = ReentrantReportTerminationChannel::new(
            isolate,
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        );
        let _channel = rt::guard(&raw mut channel);
        let mut inspector = V8Inspector::create(isolate, &raw mut channel.base_V8InspectorClient);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info = V8ContextInfo::new(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            1,
            StringView::new(),
        );
        let this_1 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_1 as *mut V8InspectorImpl, &raw const context_info);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_3, String16);
            let this_2 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_2 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_3.p(), c"{}".as_ptr());
                    t_3.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        ReentrantReportTerminationChannel::set_session(&raw mut channel, session.get());
        {
            rt::temp!(t_5, String16);
            let this_4 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_4 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{\"id\": 1, \"method\": \"Runtime.terminateExecution\"}".as_ptr());
                    t_5.live()
                }),
                StringView::new(),
            );
        }
        rt::check!(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"for (;;){}".as_ptr()
            )
            .IsEmpty(),
            V8_Fatal,
            c"TryRunJS(\"for (;;){}\").IsEmpty()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            ReentrantReportTerminationChannel::first_terminate_responses(&raw const channel),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == channel.first_terminate_responses()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            ReentrantReportTerminationChannel::second_terminate_responses(&raw const channel),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == channel.second_terminate_responses()");
    }
}

pub static InspectorTest_ReentrantReportTermination_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_ReentrantReportTermination_Test_test_info_() {
    *InspectorTest_ReentrantReportTermination_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_43a5_643a5);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReentrantReportTermination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1429,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1429,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1429,
            ),
            __Cr_unique_ptr_43a5_643a5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_ReentrantReportTermination_Test>>(
                    TestFactoryImpl::<InspectorTest_ReentrantReportTermination_Test>::internal_new_46be5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_ReentrantReportTermination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptOnRestartFrameChannel {
    pub base_Channel: V8Inspector_Channel,
    pub base_V8InspectorClient: V8InspectorClient,
    pub isolate_: *mut Isolate,
    pub context_: Global<Context>,
    pub session_: *mut V8InspectorSession,
    pub call_frame_id_: string,
    pub restarted_: bool,
    pub response_received_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptOnRestartFrameChannel_vtable {
    pub destroy: unsafe fn(*mut DeoptOnRestartFrameChannel),
    pub delete: unsafe fn(*mut DeoptOnRestartFrameChannel),
    pub sendResponse: unsafe fn(*mut DeoptOnRestartFrameChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut DeoptOnRestartFrameChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut DeoptOnRestartFrameChannel),
    pub runMessageLoopOnPause: unsafe fn(*mut DeoptOnRestartFrameChannel, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut DeoptOnRestartFrameChannel),
}

impl rt::Destroy for DeoptOnRestartFrameChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptOnRestartFrameChannel) { DeoptOnRestartFrameChannel::dtor(this) }
}

pub static DeoptOnRestartFrameChannel_VTABLE: rt::Const<(
    rt::VTable<DeoptOnRestartFrameChannel_vtable>,
    rt::VTable<V8InspectorClient_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeoptOnRestartFrameChannel_vtable {
            destroy: DeoptOnRestartFrameChannel::dtor,
            delete: |p0| unsafe {
                DeoptOnRestartFrameChannel::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe { DeoptOnRestartFrameChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { DeoptOnRestartFrameChannel::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: DeoptOnRestartFrameChannel::flushProtocolNotifications,
            runMessageLoopOnPause: DeoptOnRestartFrameChannel::runMessageLoopOnPause,
            quitMessageLoopOnPause: DeoptOnRestartFrameChannel::quitMessageLoopOnPause,
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: V8InspectorClient_vtable {
            destroy: |p0| unsafe {
                DeoptOnRestartFrameChannel::dtor((p0 as *mut u8).sub(8) as *mut DeoptOnRestartFrameChannel)
            },
            delete: |p0| unsafe {
                DeoptOnRestartFrameChannel::dtor((p0 as *mut u8).sub(8) as *mut DeoptOnRestartFrameChannel);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
            runMessageLoopOnPause: |p0, p1| unsafe {
                DeoptOnRestartFrameChannel::runMessageLoopOnPause(
                    (p0 as *mut u8).sub(8) as *mut DeoptOnRestartFrameChannel,
                    p1,
                )
            },
            runMessageLoopOnInstrumentationPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnInstrumentationPause(p0, p1)
            },
            quitMessageLoopOnPause: |p0| unsafe {
                DeoptOnRestartFrameChannel::quitMessageLoopOnPause(
                    (p0 as *mut u8).sub(8) as *mut DeoptOnRestartFrameChannel
                )
            },
            runIfWaitingForDebugger: |p0, p1| unsafe { V8InspectorClient::runIfWaitingForDebugger(p0, p1) },
            muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0, p1) },
            unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0, p1) },
            beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0) },
            endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0) },
            deepSerialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deepSerialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            valueSubtype: |p0, p1| unsafe { V8InspectorClient::valueSubtype(p0, rt::same_bytes(p1)) },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                V8InspectorClient::descriptionForValueSubtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                V8InspectorClient::isInspectableHeapObject(p0, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: |p0, p1| unsafe { V8InspectorClient::ensureDefaultContextInGroup(p0, p1) },
            beginEnsureAllContextsInGroup: |p0, p1| unsafe { V8InspectorClient::beginEnsureAllContextsInGroup(p0, p1) },
            endEnsureAllContextsInGroup: |p0, p1| unsafe { V8InspectorClient::endEnsureAllContextsInGroup(p0, p1) },
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                V8InspectorClient::installAdditionalCommandLineAPI(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::consoleAPIMessage(p0, p1, p2, p3, p4, p5, p6, p7)
            },
            consoleAPIMessage_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::consoleAPIMessage_i32(p0, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memoryInfo: |p0, p1, p2| unsafe { V8InspectorClient::memoryInfo(p0, p1, rt::same_bytes(p2)) },
            consoleTime: |p0, p1, p2| unsafe { V8InspectorClient::consoleTime(p0, p1, rt::same_bytes(p2)) },
            consoleTimeEnd: |p0, p1, p2| unsafe { V8InspectorClient::consoleTimeEnd(p0, p1, rt::same_bytes(p2)) },
            consoleTimeStamp: |p0, p1, p2| unsafe { V8InspectorClient::consoleTimeStamp(p0, p1, rt::same_bytes(p2)) },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0, p1) },
            currentTimeMS: |p0| unsafe { V8InspectorClient::currentTimeMS(p0) },
            startRepeatingTimer: |p0, p1, p2, p3| unsafe { V8InspectorClient::startRepeatingTimer(p0, p1, p2, p3) },
            cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0, p1) },
            canExecuteScripts: |p0, p1| unsafe { V8InspectorClient::canExecuteScripts(p0, p1) },
            maxAsyncCallStackDepthChanged: |p0, p1| unsafe { V8InspectorClient::maxAsyncCallStackDepthChanged(p0, p1) },
            resourceNameToUrl: |p0, p1| unsafe { V8InspectorClient::resourceNameToUrl(p0, p1) },
            generateUniqueId: |p0| unsafe { V8InspectorClient::generateUniqueId(p0) },
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

impl DeoptOnRestartFrameChannel {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        *(this as *mut V8Inspector_Channel) = V8Inspector_Channel::new();
        (*this).base_V8InspectorClient = V8InspectorClient::new();
        (*this).base_Channel.vptr = &raw const DeoptOnRestartFrameChannel_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_V8InspectorClient.vptr =
            &raw const DeoptOnRestartFrameChannel_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Global::<Context>::new_Isolate_ptr_T_367(isolate, context);
        (*this).session_ = std::ptr::null_mut::<V8InspectorSession>();
        string::ctor(&raw mut (*this).call_frame_id_);
        (*this).restarted_ = false;
        (*this).response_received_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_Channel.vptr = &raw const DeoptOnRestartFrameChannel_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_V8InspectorClient.vptr =
            &raw const DeoptOnRestartFrameChannel_VTABLE.0.1.slots as *const rt::Table;
        string::__Cr_dtor_8796b(&raw mut (*this).call_frame_id_);
        Global::<Context>::dtor(&raw mut (*this).context_);
        V8InspectorClient::dtor(&raw mut (*this).base_V8InspectorClient);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn set_session(this: *mut Self, session: *mut V8InspectorSession) { (*this).session_ = session; }

    #[inline]
    pub unsafe fn DispatchRestartFrame(this: *mut Self) {
        if !string::__Cr_empty_const_672c8(&raw const (*this).call_frame_id_) && !(*this).session_.is_null() {
            let mut msg = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8(
                    t_1.p(),
                    c"{\"id\": 2, \"method\": \"Debugger.restartFrame\", \"params\": {\"callFrameId\": \"".as_ptr(),
                    &raw const (*this).call_frame_id_,
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut msg,
                    t_1.live(),
                    c"\", \"mode\": \"StepInto\"}}".as_ptr(),
                );
            }
            let _msg = rt::guard(&raw mut msg);
            let msg_view = StringView::new_u8_ptr(
                string::__Cr_data_2ff9e(&raw mut msg) as *const u8,
                string::__Cr_size_const_a6eef(&raw const msg),
            );
            V8InspectorSessionImpl::dispatchProtocolMessage(
                (*this).session_ as *mut V8InspectorSessionImpl,
                msg_view,
                StringView::new(),
            );
        }
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        if callId == 2 {
            let i_isolate = (*this).isolate_ as *mut crate::src::execution::isolate::Isolate;
            rt::check!(
                !Debug::IsRestartFrameScheduled(crate::src::execution::isolate::Isolate::debug(i_isolate)),
                V8_Fatal,
                c"!i_isolate->debug()->IsRestartFrameScheduled()"
            );
            (*this).response_received_ = true;
        }
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        let this_1 = message.op_arrow() as *const StringBuffer;
        let str_view: StringView = ((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1);
        rt::local!(message_str, string);
        string::ctor(message_str);
        let _message_str = rt::guard(message_str);
        if StringView::is8Bit(&raw const str_view) {
            {
                rt::temp!(t_2, string);
                string::ctor_i8_ptr(
                    t_2.p(),
                    StringView::characters8(&raw const str_view) as *const i8,
                    StringView::length(&raw const str_view),
                    rt::zeroed!(allocator<i8>),
                );
                string::__Cr_op_assign_string_ref_7549b(message_str, t_2.live());
            }
        } else {
            let mut i: usize = 0;
            while i < StringView::length(&raw const str_view) {
                string::op_add_assign(message_str, *StringView::characters16(&raw const str_view).add(i) as i8);
                i = i.wrapping_add(1);
            }
        }
        if string::find_i8_ptr_usize_const(message_str, c"Debugger.paused".as_ptr(), 0) != usize::MAX {
            let pos = string::find_i8_ptr_usize_const(
                message_str,
                DeoptOnRestartFrameChannel_sendNotification_kTarget.p() as *const i8,
                0,
            );
            if pos != usize::MAX {
                let start = pos.wrapping_add(15);
                let end = string::find_i8_ptr_usize_const(message_str, c"\"".as_ptr(), start);
                if end != usize::MAX {
                    {
                        rt::temp!(t_3, string);
                        string::__Cr_substr_usize_usize_const_bd081(
                            t_3.p(),
                            message_str,
                            start,
                            end.wrapping_sub(start),
                        );
                        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).call_frame_id_, t_3.live());
                    }
                }
            }
        }
    }
}

pub static DeoptOnRestartFrameChannel_sendNotification_kTarget: rt::Const<[i8; 16]> =
    rt::Const::new(rt::chars(b"\"callFrameId\":\""));

impl DeoptOnRestartFrameChannel {
    #[inline]
    pub unsafe fn runMessageLoopOnPause(this: *mut Self, contextGroupId: i32) {
        if !(*this).restarted_
            && !string::__Cr_empty_const_672c8(&raw const (*this).call_frame_id_)
            && !(*this).session_.is_null()
        {
            (*this).restarted_ = true;
            Self::DispatchRestartFrame(this);
        }
    }

    #[inline]
    pub unsafe fn quitMessageLoopOnPause(this: *mut Self) {}

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn response_received(this: *const Self) -> bool { (*this).response_received_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test),
    pub delete: unsafe fn(*mut InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test_vtable {
        destroy: InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allow_natives_syntax, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            allow_natives_syntax,
            &raw mut (*v8_flags.p()).allow_natives_syntax,
            true,
        );
        let _allow_natives_syntax = rt::guard(allow_natives_syntax);
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(channel, DeoptOnRestartFrameChannel);
        DeoptOnRestartFrameChannel::ctor(
            channel,
            isolate,
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        );
        let _channel = rt::guard(channel);
        let mut inspector = V8Inspector::create(isolate, &raw mut (*channel).base_V8InspectorClient);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_4, String16);
            let this_3 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_3 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_4.p(), c"{}".as_ptr());
                    t_4.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        DeoptOnRestartFrameChannel::set_session(channel, session.get());
        {
            rt::temp!(t_6, String16);
            let this_5 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_5 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_6.p(), c"{\"id\": 1, \"method\": \"Debugger.enable\"}".as_ptr());
                    t_6.live()
                }),
                StringView::new(),
            );
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"\n    function target() { debugger; return 42; }\n  ".as_ptr(),
        );
        let result = MaybeLocal::<Value>::ToLocalChecked(
            &mut WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"target()".as_ptr(),
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
            42,
        );
        rt::check!(_cmp, V8_Fatal, c"result->Int32Value(v8_context()).FromJust() == 42");
        rt::check!(DeoptOnRestartFrameChannel::response_received(channel), V8_Fatal, c"channel.response_received()");
    }
}

pub static InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test_test_info_() {
    *InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21e3);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChannelCanDeoptWhenRestartingFrame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1533,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1533,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1533,
            ),
            unique_ptr_21e3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test>>(
                    TestFactoryImpl::<InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test>::internal_new_40b6e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_ChannelCanDeoptWhenRestartingFrame_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_IsTopScriptOpaque_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_IsTopScriptOpaque_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_IsTopScriptOpaque_Test),
    pub delete: unsafe fn(*mut InspectorTest_IsTopScriptOpaque_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_IsTopScriptOpaque_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_IsTopScriptOpaque_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_IsTopScriptOpaque_Test),
    pub Setup: unsafe fn(*mut InspectorTest_IsTopScriptOpaque_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_IsTopScriptOpaque_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_IsTopScriptOpaque_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_IsTopScriptOpaque_Test_vtable {
        destroy: InspectorTest_IsTopScriptOpaque_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_IsTopScriptOpaque_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_IsTopScriptOpaque_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_IsTopScriptOpaque_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_IsTopScriptOpaque_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info: V8ContextInfo = {
            rt::temp!(t_1, String16);
            V8ContextInfo::new(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                toStringView({
                    String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                    t_1.live()
                }),
            )
        };
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_2 as *mut V8InspectorImpl, &raw const context_info);
        let capture = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Some(CaptureIsTopScriptOpaque),
            Local::<Data>::new_T_373::<External>(External::New(
                isolate,
                inspector.get() as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            )),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ));
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>)))), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Local::<Value>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"captureIsTopScriptOpaque".as_ptr())), Local::<Value>::new_T_373::<Function>(capture))), V8_Fatal, c"v8_context() ->Global() ->Set(v8_context(), NewString(\"captureIsTopScriptOpaque\"), capture) .FromJust()");
        let compile_and_run = InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda { this_: this };
        InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda::call(&raw const compile_and_run, c"function nonOpaqueFn() { return captureIsTopScriptOpaque(); }function nonOpaqueEvalFn() { return eval('captureIsTopScriptOpaque()'); }".as_ptr(), c"https://example.com/non-opaque.js".as_ptr(), /* is_opaque= */ false);
        InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda::call(&raw const compile_and_run, c"function opaqueFn() { return captureIsTopScriptOpaque(); }function opaqueEvalFn() { return eval('captureIsTopScriptOpaque()'); }".as_ptr(), c"https://other.example/opaque.js".as_ptr(), /* is_opaque= */ true);
        // Exercise both scripts (including repeated calls that hit
        // V8Debugger::symbolize()'s m_cachedStackFrames cache) and eval inside each.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                    Local::<Value>::op_arrow(&InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda::call(
                        &raw const compile_and_run,
                        c"nonOpaqueFn()".as_ptr(),
                        c"https://example.com/caller1.js".as_ptr(),
                        false,
                    )),
                    isolate,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1610,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"nonOpaqueFn()\", \"https://example.com/caller1.js\", false) ->BooleanValue(isolate)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                    Local::<Value>::op_arrow(&InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda::call(
                        &raw const compile_and_run,
                        c"nonOpaqueFn()".as_ptr(),
                        c"https://other.example/caller2.js".as_ptr(),
                        true,
                    )),
                    isolate,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1614,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_10.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"nonOpaqueFn()\", \"https://other.example/caller2.js\", true) ->BooleanValue(isolate)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                    Local::<Value>::op_arrow(&InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda::call(
                        &raw const compile_and_run,
                        c"opaqueFn()".as_ptr(),
                        c"https://example.com/caller3.js".as_ptr(),
                        false,
                    )),
                    isolate,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1617,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"opaqueFn()\", \"https://example.com/caller3.js\", false) ->BooleanValue(isolate)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                    Local::<Value>::op_arrow(&InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda::call(
                        &raw const compile_and_run,
                        c"opaqueFn()".as_ptr(),
                        c"https://other.example/caller4.js".as_ptr(),
                        true,
                    )),
                    isolate,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1620,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_18.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"opaqueFn()\", \"https://other.example/caller4.js\", true) ->BooleanValue(isolate)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                    Local::<Value>::op_arrow(&InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda::call(
                        &raw const compile_and_run,
                        c"nonOpaqueEvalFn()".as_ptr(),
                        c"https://other.example/caller5.js".as_ptr(),
                        true,
                    )),
                    isolate,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1624,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_22.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"nonOpaqueEvalFn()\", \"https://other.example/caller5.js\", true) ->BooleanValue(isolate)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::BooleanValue(
                    Local::<Value>::op_arrow(&InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda::call(
                        &raw const compile_and_run,
                        c"opaqueEvalFn()".as_ptr(),
                        c"https://example.com/caller6.js".as_ptr(),
                        false,
                    )),
                    isolate,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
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
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1628,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_26.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"opaqueEvalFn()\", \"https://example.com/caller6.js\", false) ->BooleanValue(isolate)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }
}

pub static InspectorTest_IsTopScriptOpaque_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_IsTopScriptOpaque_Test_test_info_() {
    *InspectorTest_IsTopScriptOpaque_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9e9d_09e9d);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsTopScriptOpaque".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1562,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1562,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1562,
            ),
            __Cr_unique_ptr_9e9d_09e9d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<InspectorTest_IsTopScriptOpaque_Test>>(TestFactoryImpl::<
                        InspectorTest_IsTopScriptOpaque_Test,
                    >::internal_new_6112c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_IsTopScriptOpaque_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda {
    pub this_: *mut InspectorTest_IsTopScriptOpaque_Test,
}

impl InspectorTest_IsTopScriptOpaque_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, source: *const i8, url: *const i8, is_opaque: bool) -> Local<Value> {
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            /* resource_line_offset= */ 0,
            /* resource_column_offset= */ 0,
            /* resource_is_shared_cross_origin= */ false,
            /* script_id= */ -1,
            /* source_map_url= */ Local::<Value>::new(),
            /* resource_is_opaque= */ is_opaque,
            false,
            false,
            Local::<Data>::new(),
        );
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(
                (*this).this_ as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                source,
            ),
            origin,
        ));
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(
                (*this).this_ as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateOnPauseChannel {
    pub base_Channel: V8Inspector_Channel,
    pub base_V8InspectorClient: V8InspectorClient,
    pub isolate_: *mut Isolate,
    pub context_: Global<Context>,
    pub session_: *mut V8InspectorSession,
    pub terminated_: bool,
    pub responses_: map_i32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateOnPauseChannel_vtable {
    pub destroy: unsafe fn(*mut TerminateOnPauseChannel),
    pub delete: unsafe fn(*mut TerminateOnPauseChannel),
    pub sendResponse: unsafe fn(*mut TerminateOnPauseChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut TerminateOnPauseChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut TerminateOnPauseChannel),
    pub ensureDefaultContextInGroup: unsafe fn(*mut TerminateOnPauseChannel, i32) -> Local<Context>,
    pub runMessageLoopOnPause: unsafe fn(*mut TerminateOnPauseChannel, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut TerminateOnPauseChannel),
}

impl rt::Destroy for TerminateOnPauseChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut TerminateOnPauseChannel) { TerminateOnPauseChannel::dtor(this) }
}

pub static TerminateOnPauseChannel_VTABLE: rt::Const<(
    rt::VTable<TerminateOnPauseChannel_vtable>,
    rt::VTable<V8InspectorClient_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TerminateOnPauseChannel_vtable {
            destroy: TerminateOnPauseChannel::dtor,
            delete: |p0| unsafe {
                TerminateOnPauseChannel::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe { TerminateOnPauseChannel::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { TerminateOnPauseChannel::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: TerminateOnPauseChannel::flushProtocolNotifications,
            ensureDefaultContextInGroup: TerminateOnPauseChannel::ensureDefaultContextInGroup,
            runMessageLoopOnPause: TerminateOnPauseChannel::runMessageLoopOnPause,
            quitMessageLoopOnPause: TerminateOnPauseChannel::quitMessageLoopOnPause,
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: V8InspectorClient_vtable {
            destroy: |p0| unsafe {
                TerminateOnPauseChannel::dtor((p0 as *mut u8).sub(8) as *mut TerminateOnPauseChannel)
            },
            delete: |p0| unsafe {
                TerminateOnPauseChannel::dtor((p0 as *mut u8).sub(8) as *mut TerminateOnPauseChannel);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
            runMessageLoopOnPause: |p0, p1| unsafe {
                TerminateOnPauseChannel::runMessageLoopOnPause(
                    (p0 as *mut u8).sub(8) as *mut TerminateOnPauseChannel,
                    p1,
                )
            },
            runMessageLoopOnInstrumentationPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnInstrumentationPause(p0, p1)
            },
            quitMessageLoopOnPause: |p0| unsafe {
                TerminateOnPauseChannel::quitMessageLoopOnPause((p0 as *mut u8).sub(8) as *mut TerminateOnPauseChannel)
            },
            runIfWaitingForDebugger: |p0, p1| unsafe { V8InspectorClient::runIfWaitingForDebugger(p0, p1) },
            muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0, p1) },
            unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0, p1) },
            beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0) },
            endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0) },
            deepSerialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deepSerialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            valueSubtype: |p0, p1| unsafe { V8InspectorClient::valueSubtype(p0, rt::same_bytes(p1)) },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                V8InspectorClient::descriptionForValueSubtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                V8InspectorClient::isInspectableHeapObject(p0, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: |p0, p1| unsafe {
                TerminateOnPauseChannel::ensureDefaultContextInGroup(
                    (p0 as *mut u8).sub(8) as *mut TerminateOnPauseChannel,
                    p1,
                )
            },
            beginEnsureAllContextsInGroup: |p0, p1| unsafe { V8InspectorClient::beginEnsureAllContextsInGroup(p0, p1) },
            endEnsureAllContextsInGroup: |p0, p1| unsafe { V8InspectorClient::endEnsureAllContextsInGroup(p0, p1) },
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                V8InspectorClient::installAdditionalCommandLineAPI(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::consoleAPIMessage(p0, p1, p2, p3, p4, p5, p6, p7)
            },
            consoleAPIMessage_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::consoleAPIMessage_i32(p0, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memoryInfo: |p0, p1, p2| unsafe { V8InspectorClient::memoryInfo(p0, p1, rt::same_bytes(p2)) },
            consoleTime: |p0, p1, p2| unsafe { V8InspectorClient::consoleTime(p0, p1, rt::same_bytes(p2)) },
            consoleTimeEnd: |p0, p1, p2| unsafe { V8InspectorClient::consoleTimeEnd(p0, p1, rt::same_bytes(p2)) },
            consoleTimeStamp: |p0, p1, p2| unsafe { V8InspectorClient::consoleTimeStamp(p0, p1, rt::same_bytes(p2)) },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0, p1) },
            currentTimeMS: |p0| unsafe { V8InspectorClient::currentTimeMS(p0) },
            startRepeatingTimer: |p0, p1, p2, p3| unsafe { V8InspectorClient::startRepeatingTimer(p0, p1, p2, p3) },
            cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0, p1) },
            canExecuteScripts: |p0, p1| unsafe { V8InspectorClient::canExecuteScripts(p0, p1) },
            maxAsyncCallStackDepthChanged: |p0, p1| unsafe { V8InspectorClient::maxAsyncCallStackDepthChanged(p0, p1) },
            resourceNameToUrl: |p0, p1| unsafe { V8InspectorClient::resourceNameToUrl(p0, p1) },
            generateUniqueId: |p0| unsafe { V8InspectorClient::generateUniqueId(p0) },
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

impl TerminateOnPauseChannel {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        *(this as *mut V8Inspector_Channel) = V8Inspector_Channel::new();
        (*this).base_V8InspectorClient = V8InspectorClient::new();
        (*this).base_Channel.vptr = &raw const TerminateOnPauseChannel_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_V8InspectorClient.vptr = &raw const TerminateOnPauseChannel_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Global::<Context>::new_Isolate_ptr_T_367(isolate, context);
        (*this).session_ = std::ptr::null_mut::<V8InspectorSession>();
        (*this).terminated_ = false;
        map_i32_string::ctor(&raw mut (*this).responses_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_Channel.vptr = &raw const TerminateOnPauseChannel_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_V8InspectorClient.vptr = &raw const TerminateOnPauseChannel_VTABLE.0.1.slots as *const rt::Table;
        map_i32_string::__Cr_dtor_36a41(&raw mut (*this).responses_);
        Global::<Context>::dtor(&raw mut (*this).context_);
        V8InspectorClient::dtor(&raw mut (*this).base_V8InspectorClient);
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn set_session(this: *mut Self, session: *mut V8InspectorSession) { (*this).session_ = session; }

    #[inline]
    pub unsafe fn ResetPauseState(this: *mut Self) { (*this).terminated_ = false; }

    #[inline]
    pub unsafe fn ensureDefaultContextInGroup(this: *mut Self, contextGroupId: i32) -> Local<Context> {
        PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        rt::local!(str16, String16);
        let this_1 = message.op_arrow() as *const StringBuffer;
        toString16(str16, &((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1));
        let _str16 = rt::guard(str16);
        {
            rt::temp!(t_2, string);
            String16::utf8(t_2.p(), str16);
            let a_3 = t_2.live();
            string::__Cr_op_assign_string_ref_7549b(
                map_i32_string::__Cr_op_index_i32_ref_4b6b4(&raw mut (*this).responses_, &raw const callId),
                a_3,
            );
        }
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn runMessageLoopOnPause(this: *mut Self, contextGroupId: i32) {
        if !(*this).terminated_ && !(*this).session_.is_null() {
            (*this).terminated_ = true;
            {
                rt::temp!(t_1, String16);
                V8InspectorSessionImpl::dispatchProtocolMessage(
                    (*this).session_ as *mut V8InspectorSessionImpl,
                    toStringView({
                        String16::ctor_i8_ptr(
                            t_1.p(),
                            c"{\"id\": 100, \"method\": \"Runtime.terminateExecution\"}".as_ptr(),
                        );
                        t_1.live()
                    }),
                    StringView::new(),
                );
            }
            {
                rt::temp!(t_2, String16);
                V8InspectorSessionImpl::dispatchProtocolMessage(
                    (*this).session_ as *mut V8InspectorSessionImpl,
                    toStringView({
                        String16::ctor_i8_ptr(t_2.p(), c"{\"id\": 101, \"method\": \"Debugger.resume\"}".as_ptr());
                        t_2.live()
                    }),
                    StringView::new(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn quitMessageLoopOnPause(this: *mut Self) {}

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn response(this: *mut Self, callId: i32) -> *const string {
        map_i32_string::__Cr_op_index_i32_ref_4b6b4(&raw mut (*this).responses_, &raw const callId)
    }
}

pub unsafe fn QueryCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    QueryCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn QueryCallback(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    ReturnValue::<Integer>::Set_i32(
        &mut PropertyCallbackInfo::<Integer>::GetReturnValue::<
            { PropertyCallbackInfo::<Integer>::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex },
        >(info),
        None_ as i32,
    );
    intercepted::kYes
}

pub unsafe fn ThrowingDescriptorCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ThrowingDescriptorCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn ThrowingDescriptorCallback(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let mut thrown_val = Local::<Value>::new();
    if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<10, 10>(
                isolate,
                c"thrownObj".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            )),
        ),
        &raw mut thrown_val,
    ) {
        Isolate::ThrowException(isolate, thrown_val);
    }
    intercepted::kYes
}

pub unsafe fn EnumeratorCallback(info: *const PropertyCallbackInfo<Array>) {
    let isolate = PropertyCallbackInfo::<Array>::GetIsolate::<
        { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let arr = Array::New(isolate, 1);
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
            Local::<Array>::op_arrow(&raw const arr) as *mut Object,
            context,
            0,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<5, 5>(
                isolate,
                c"prop".as_ptr() as *const [i8; 5],
                new_string_type::kNormal
            ))
        )),
        V8_Fatal,
        c"arr->Set(context, 0, v8::String::NewFromUtf8Literal(isolate, \"prop\")) .FromJust()"
    );
    ReturnValue::<Array>::Set_T::<Array>(
        &mut PropertyCallbackInfo::<Array>::GetReturnValue::<
            { PropertyCallbackInfo::<Array>::PropertyCallbackInfo_Array_Enum_kReturnValueIndex },
        >(info),
        arr,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_GetPropertiesTerminationInAccessorPreview_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_GetPropertiesTerminationInAccessorPreview_Test),
    pub delete: unsafe fn(*mut InspectorTest_GetPropertiesTerminationInAccessorPreview_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_GetPropertiesTerminationInAccessorPreview_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_GetPropertiesTerminationInAccessorPreview_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_GetPropertiesTerminationInAccessorPreview_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_GetPropertiesTerminationInAccessorPreview_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_vtable {
        destroy: InspectorTest_GetPropertiesTerminationInAccessorPreview_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_GetPropertiesTerminationInAccessorPreview_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_GetPropertiesTerminationInAccessorPreview_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_GetPropertiesTerminationInAccessorPreview_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(channel, TerminateOnPauseChannel);
        TerminateOnPauseChannel::ctor(
            channel,
            isolate,
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        );
        let _channel = rt::guard(channel);
        let mut inspector = V8Inspector::create(isolate, &raw mut (*channel).base_V8InspectorClient);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info = V8ContextInfo::new(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            1,
            StringView::new(),
        );
        let this_1 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_1 as *mut V8InspectorImpl, &raw const context_info);
        let mut session: unique_ptr_V8InspectorSession = {
            rt::temp!(t_3, String16);
            let this_2 = inspector.op_arrow();
            V8InspectorImpl::connect(
                this_2 as *mut V8InspectorImpl,
                1,
                channel as *mut V8Inspector_Channel,
                toStringView({
                    String16::ctor_i8_ptr(t_3.p(), c"{}".as_ptr());
                    t_3.live()
                }),
                V8Inspector::kFullyTrusted,
                V8Inspector::kNotWaitingForDebugger,
            )
        };
        let _session = rt::guard(&raw mut session);
        TerminateOnPauseChannel::set_session(channel, session.get());
        {
            rt::temp!(t_5, String16);
            let this_4 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_4 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_5.p(), c"{\"id\": 1, \"method\": \"Runtime.enable\"}".as_ptr());
                    t_5.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_7, String16);
            let this_6 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_6 as *mut V8InspectorSessionImpl,
                toStringView({
                    String16::ctor_i8_ptr(t_7.p(), c"{\"id\": 2, \"method\": \"Debugger.enable\"}".as_ptr());
                    t_7.live()
                }),
                StringView::new(),
            );
        }
        let tmpl = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const tmpl),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                /* getter= */ None,
                /* setter= */ None,
                /* query= */ Some(QueryCallback_plain),
                /* deleter= */ None,
                /* enumerator= */ Some(EnumeratorCallback),
                /* definer= */ None,
                /* descriptor= */ Some(ThrowingDescriptorCallback_plain),
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
        );
        let interceptor_obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const tmpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"interceptorObj".as_ptr()
                    )
                ),
                Local::<Value>::new_T_373::<Object>(interceptor_obj)
            )),
            V8_Fatal,
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"interceptorObj\"), interceptor_obj) .FromJust()"
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"\n    var log = [];\n    var pausing = false;\n    function makeError(tag, terminate) {\n      const err = new Error();\n      Object.setPrototypeOf(err, {\n        get name() {\n          if (pausing && terminate) return 'Error';\n          log.push(tag);\n          if (terminate) {\n            pausing = true;\n            Promise.resolve().then(() => log.push('microtask'));\n            debugger;\n            for (;;) {}\n          }\n          return tag;\n        },\n      });\n      return err;\n    }\n    globalThis.err1 = makeError('err1', true);\n    globalThis.err2 = makeError('err2', false);\n\n    const targetFn = () => {};\n    targetFn.e = globalThis.err1;\n\n    globalThis.getterTarget = Promise.resolve(globalThis.err2);\n    Object.defineProperty(globalThis.getterTarget, 'prop', {\n      get: new Proxy(targetFn, {}),\n      enumerable: true,\n      configurable: true,\n    });\n\n    globalThis.setterTarget = Promise.resolve(globalThis.err2);\n    Object.defineProperty(globalThis.setterTarget, 'prop', {\n      set: new Proxy(targetFn, {}),\n      enumerable: true,\n      configurable: true,\n    });\n\n    globalThis.thrownObj = { e: globalThis.err1 };\n\n    globalThis.exceptionTarget = Promise.resolve(globalThis.err2);\n    Object.setPrototypeOf(globalThis.exceptionTarget, globalThis.interceptorObj);\n  ".as_ptr());
        let mut kTestCases: [InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_TestBody_TestCase; 3] = [
            InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_TestBody_TestCase {
                expr: c"globalThis.getterTarget".as_ptr(),
                own_properties: true,
            },
            InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_TestBody_TestCase {
                expr: c"globalThis.setterTarget".as_ptr(),
                own_properties: true,
            },
            InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_TestBody_TestCase {
                expr: c"globalThis.exceptionTarget".as_ptr(),
                own_properties: false,
            },
        ];
        let mut next_id: i32 = 3;
        for test_case in rt::each_in(&raw mut kTestCases) {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"log = []; pausing = false;".as_ptr(),
            );
            TerminateOnPauseChannel::ResetPauseState(channel);
            let eval_id = next_id;
            next_id = next_id.wrapping_add(1);
            let mut eval_msg = rt::room!(string);
            {
                rt::temp!(t_11, string);
                rt::temp!(t_10, string);
                rt::temp!(t_9, string);
                rt::temp!(t_12, string);
                rt::temp!(t_8, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_8.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_9.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_10.p(), c"{\"id\": ".as_ptr(), {
                                    to_string_i32(t_11.p(), eval_id);
                                    t_11.live()
                                });
                                t_10.live()
                            },
                            c", \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"".as_ptr(),
                        );
                        t_9.live()
                    },
                    {
                        string::ctor_0(t_12.p(), (*test_case).expr, rt::zeroed!(allocator<i8>));
                        t_12.live()
                    },
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut eval_msg,
                    t_8.live(),
                    c"\"}}".as_ptr(),
                );
            }
            let _eval_msg = rt::guard(&raw mut eval_msg);
            let eval_view = StringView::new_u8_ptr(
                string::__Cr_data_2ff9e(&raw mut eval_msg) as *const u8,
                string::__Cr_size_const_a6eef(&raw const eval_msg),
            );
            let this_13 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_13 as *mut V8InspectorSessionImpl,
                eval_view,
                StringView::new(),
            );
            let eval_response = TerminateOnPauseChannel::response(channel, eval_id);
            let mut start = string::find_i8_ptr_usize_const(
                eval_response,
                InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_TestBody_kObjectIdKey.p() as *const i8,
                0,
            );
            let _cmp = CmpNEImpl_usize_usize(start, usize::MAX);
            rt::check!(_cmp, V8_Fatal, c"start != std::string::npos");
            start = start.wrapping_add(12);
            let end = string::find_i8_ptr_usize_const(eval_response, c"\"".as_ptr(), start);
            let _cmp = CmpNEImpl_usize_usize(end, usize::MAX);
            rt::check!(_cmp, V8_Fatal, c"end != std::string::npos");
            let mut object_id = rt::room!(string);
            string::__Cr_substr_usize_usize_const_bd081(
                &raw mut object_id,
                eval_response,
                start,
                end.wrapping_sub(start),
            );
            let _object_id = rt::guard(&raw mut object_id);
            let get_props_id = next_id;
            next_id = next_id.wrapping_add(1);
            let mut get_props_msg = rt::room!(string);
            {
                rt::temp!(t_19, string);
                rt::temp!(t_18, string);
                rt::temp!(t_17, string);
                rt::temp!(t_16, string);
                rt::temp!(t_15, string);
                rt::temp!(t_14, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_14.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_15.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                    t_16.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_17.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                                    t_18.p(),
                                                    c"{\"id\": ".as_ptr(),
                                                    {
                                                        to_string_i32(t_19.p(), get_props_id);
                                                        t_19.live()
                                                    },
                                                );
                                                t_18.live()
                                            },
                                            c", \"method\": \"Runtime.getProperties\", \"params\": {\"objectId\": \""
                                                .as_ptr(),
                                        );
                                        t_17.live()
                                    },
                                    &raw const object_id,
                                );
                                t_16.live()
                            },
                            c"\", \"ownProperties\": ".as_ptr(),
                        );
                        t_15.live()
                    },
                    if (*test_case).own_properties { c"true".as_ptr() } else { c"false".as_ptr() },
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut get_props_msg,
                    t_14.live(),
                    c", \"generatePreview\": true}}".as_ptr(),
                );
            }
            let _get_props_msg = rt::guard(&raw mut get_props_msg);
            let get_props_view = StringView::new_u8_ptr(
                string::__Cr_data_2ff9e(&raw mut get_props_msg) as *const u8,
                string::__Cr_size_const_a6eef(&raw const get_props_msg),
            );
            let this_20 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_20 as *mut V8InspectorSessionImpl,
                get_props_view,
                StringView::new(),
            );
            let get_props_response = TerminateOnPauseChannel::response(channel, get_props_id);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                    &raw mut gtest_ar,
                    c"get_props_response.find(\"\\\"error\\\":\")".as_ptr(),
                    c"std::string::npos".as_ptr(),
                    &string::find_i8_ptr_usize_const(get_props_response, c"\"error\":".as_ptr(), 0),
                    string_npos_.p(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            1838,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                    &raw mut gtest_ar,
                    c"get_props_response.find(\"\\\"message\\\":\\\"Execution was terminated\\\"\")".as_ptr(),
                    c"std::string::npos".as_ptr(),
                    &string::find_i8_ptr_usize_const(
                        get_props_response,
                        c"\"message\":\"Execution was terminated\"".as_ptr(),
                        0,
                    ),
                    string_npos_.p(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            1841,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"get_props_response.find(\"\\\"result\\\":[\")".as_ptr(),
                    c"std::string::npos".as_ptr(),
                    &string::find_i8_ptr_usize_const(get_props_response, c"\"result\":[".as_ptr(), 0),
                    string_npos_.p(),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            1842,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                }
            }
            let log_json = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"JSON.stringify(log)".as_ptr(),
            );
            rt::local!(log_utf8, String__Utf8Value);
            String__Utf8Value::ctor(log_utf8, isolate, log_json);
            let _log_utf8 = rt::guard(log_utf8);
            let _cmp: bool = {
                rt::temp!(t_30, string);
                rt::temp!(t_31, string);
                string::ctor_0(t_30.p(), String__Utf8Value::op_deref(log_utf8), rt::zeroed!(allocator<i8>));
                CmpEQImpl_string_ref_string_ref(t_30.live(), {
                    string::ctor_0(t_31.p(), c"[\"err1\"]".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_31.live()
                })
            };
            rt::check!(_cmp, V8_Fatal, c"std::string(*log_utf8) == std::string(\"[\\\"err1\\\"]\")");
        }
    }
}

pub static InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_test_info_() {
    *InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_614c);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetPropertiesTerminationInAccessorPreview".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1711,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1711,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1711,
            ),
            unique_ptr_614c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_GetPropertiesTerminationInAccessorPreview_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_GetPropertiesTerminationInAccessorPreview_Test,
                >::internal_new_2eeeb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_GetPropertiesTerminationInAccessorPreview_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_TestBody_TestCase {
    pub expr: *const i8,
    pub own_properties: bool,
}

pub static InspectorTest_GetPropertiesTerminationInAccessorPreview_Test_TestBody_kObjectIdKey: rt::Const<[i8; 13]> =
    rt::Const::new(rt::chars(b"\"objectId\":\""));

pub unsafe fn Utf8View(str_: *const string) -> StringView {
    StringView::new_u8_ptr(string::__Cr_data_const_40dc9(str_) as *const u8, string::__Cr_size_const_a6eef(str_))
}

pub unsafe fn ViewToUtf8(ret: *mut string, isolate: *mut Isolate, view: *const StringView) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let str_: Local<String_> = if StringView::is8Bit(view) {
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromOneByte(
            isolate,
            StringView::characters8(view),
            new_string_type::kNormal,
            StringView::length(view) as i32,
        ))
    } else {
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromTwoByte(
            isolate,
            StringView::characters16(view),
            new_string_type::kNormal,
            StringView::length(view) as i32,
        ))
    };
    rt::local!(utf8, String__Utf8Value);
    String__Utf8Value::ctor(utf8, isolate, Local::<Value>::new_T_373::<String_>(str_));
    let _utf8 = rt::guard(utf8);
    string::ctor_i8_ptr(
        ret,
        String__Utf8Value::op_deref(utf8),
        String__Utf8Value::length(utf8),
        rt::zeroed!(allocator<i8>),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstrumentationPauseClient {
    pub base_V8InspectorClient: V8InspectorClient,
    pub base_Channel: V8Inspector_Channel,
    pub isolate_: *mut Isolate,
    pub on_pause_: __Cr_function_fn_d0930,
    pub entered_count_: i32,
    pub quit_count_: i32,
    pub last_response_has_error_: bool,
    pub last_script_id_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstrumentationPauseClient_vtable {
    pub destroy: unsafe fn(*mut InstrumentationPauseClient),
    pub delete: unsafe fn(*mut InstrumentationPauseClient),
    pub runMessageLoopOnPause: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub runMessageLoopOnInstrumentationPause: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut InstrumentationPauseClient),
    pub runIfWaitingForDebugger: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub muteMetrics: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub unmuteMetrics: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub beginUserGesture: unsafe fn(*mut InstrumentationPauseClient),
    pub endUserGesture: unsafe fn(*mut InstrumentationPauseClient),
    pub deepSerialize:
        unsafe fn(*mut InstrumentationPauseClient, usize, i32, usize) -> unique_ptr_DeepSerializationResult,
    pub valueSubtype: unsafe fn(*mut InstrumentationPauseClient, usize) -> unique_ptr_StringBuffer,
    pub descriptionForValueSubtype: unsafe fn(*mut InstrumentationPauseClient, usize, usize) -> unique_ptr_StringBuffer,
    pub isInspectableHeapObject: unsafe fn(*mut InstrumentationPauseClient, usize) -> bool,
    pub ensureDefaultContextInGroup: unsafe fn(*mut InstrumentationPauseClient, i32) -> Local<Context>,
    pub beginEnsureAllContextsInGroup: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub endEnsureAllContextsInGroup: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub installAdditionalCommandLineAPI: unsafe fn(*mut InstrumentationPauseClient, usize, usize),
    pub consoleAPIMessage: unsafe fn(
        *mut InstrumentationPauseClient,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub consoleAPIMessage_2: unsafe fn(
        *mut InstrumentationPauseClient,
        i32,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memoryInfo: unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub consoleTime: unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize),
    pub consoleTimeEnd: unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize),
    pub consoleTimeStamp: unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize),
    pub consoleTimeStampWithArgs:
        unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub consoleClear: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub currentTimeMS: unsafe fn(*mut InstrumentationPauseClient) -> f64,
    pub startRepeatingTimer:
        unsafe fn(*mut InstrumentationPauseClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancelTimer: unsafe fn(*mut InstrumentationPauseClient, *mut rt::c_void),
    pub canExecuteScripts: unsafe fn(*mut InstrumentationPauseClient, i32) -> bool,
    pub maxAsyncCallStackDepthChanged: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub resourceNameToUrl: unsafe fn(*mut InstrumentationPauseClient, *const StringView) -> unique_ptr_StringBuffer,
    pub generateUniqueId: unsafe fn(*mut InstrumentationPauseClient) -> isize,
    pub dispatchError: unsafe fn(*mut InstrumentationPauseClient, usize, usize, usize),
    pub sendResponse: unsafe fn(*mut InstrumentationPauseClient, i32, usize),
    pub sendNotification: unsafe fn(*mut InstrumentationPauseClient, usize),
    pub flushProtocolNotifications: unsafe fn(*mut InstrumentationPauseClient),
}

impl rt::Destroy for InstrumentationPauseClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstrumentationPauseClient) { InstrumentationPauseClient::dtor(this) }
}

pub static InstrumentationPauseClient_VTABLE: rt::Const<(
    rt::VTable<InstrumentationPauseClient_vtable>,
    rt::VTable<V8Inspector_Channel_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstrumentationPauseClient_vtable {
            destroy: InstrumentationPauseClient::dtor,
            delete: |p0| unsafe {
                InstrumentationPauseClient::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            runMessageLoopOnPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnPause(p0 as *mut V8InspectorClient, p1)
            },
            runMessageLoopOnInstrumentationPause: InstrumentationPauseClient::runMessageLoopOnInstrumentationPause,
            quitMessageLoopOnPause: InstrumentationPauseClient::quitMessageLoopOnPause,
            runIfWaitingForDebugger: |p0, p1| unsafe {
                V8InspectorClient::runIfWaitingForDebugger(p0 as *mut V8InspectorClient, p1)
            },
            muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0 as *mut V8InspectorClient, p1) },
            unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0 as *mut V8InspectorClient, p1) },
            beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0 as *mut V8InspectorClient) },
            endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0 as *mut V8InspectorClient) },
            deepSerialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deepSerialize(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            valueSubtype: |p0, p1| unsafe {
                V8InspectorClient::valueSubtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                V8InspectorClient::descriptionForValueSubtype(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                V8InspectorClient::isInspectableHeapObject(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: |p0, p1| unsafe {
                V8InspectorClient::ensureDefaultContextInGroup(p0 as *mut V8InspectorClient, p1)
            },
            beginEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::beginEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            endEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::endEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                V8InspectorClient::installAdditionalCommandLineAPI(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::consoleAPIMessage(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            consoleAPIMessage_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::consoleAPIMessage_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memoryInfo: |p0, p1, p2| unsafe {
                V8InspectorClient::memoryInfo(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTime: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTime(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeEnd: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeEnd(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStamp: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeStamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0 as *mut V8InspectorClient, p1) },
            currentTimeMS: |p0| unsafe { V8InspectorClient::currentTimeMS(p0 as *mut V8InspectorClient) },
            startRepeatingTimer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::startRepeatingTimer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0 as *mut V8InspectorClient, p1) },
            canExecuteScripts: |p0, p1| unsafe {
                V8InspectorClient::canExecuteScripts(p0 as *mut V8InspectorClient, p1)
            },
            maxAsyncCallStackDepthChanged: |p0, p1| unsafe {
                V8InspectorClient::maxAsyncCallStackDepthChanged(p0 as *mut V8InspectorClient, p1)
            },
            resourceNameToUrl: |p0, p1| unsafe {
                V8InspectorClient::resourceNameToUrl(p0 as *mut V8InspectorClient, p1)
            },
            generateUniqueId: |p0| unsafe { V8InspectorClient::generateUniqueId(p0 as *mut V8InspectorClient) },
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            sendResponse: |p0, p1, p2| unsafe { InstrumentationPauseClient::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { InstrumentationPauseClient::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: InstrumentationPauseClient::flushProtocolNotifications,
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: V8Inspector_Channel_vtable {
            destroy: |p0| unsafe {
                InstrumentationPauseClient::dtor((p0 as *mut u8).sub(8) as *mut InstrumentationPauseClient)
            },
            delete: |p0| unsafe {
                InstrumentationPauseClient::dtor((p0 as *mut u8).sub(8) as *mut InstrumentationPauseClient);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe {
                InstrumentationPauseClient::sendResponse(
                    (p0 as *mut u8).sub(8) as *mut InstrumentationPauseClient,
                    p1,
                    rt::same_bytes(p2),
                )
            },
            sendNotification: |p0, p1| unsafe {
                InstrumentationPauseClient::sendNotification(
                    (p0 as *mut u8).sub(8) as *mut InstrumentationPauseClient,
                    rt::same_bytes(p1),
                )
            },
            flushProtocolNotifications: |p0| unsafe {
                InstrumentationPauseClient::flushProtocolNotifications(
                    (p0 as *mut u8).sub(8) as *mut InstrumentationPauseClient
                )
            },
        },
    },
));

impl InstrumentationPauseClient {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_V8InspectorClient.vptr =
            &raw const InstrumentationPauseClient_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Channel.vptr = &raw const InstrumentationPauseClient_VTABLE.0.1.slots as *const rt::Table;
        string::__Cr_dtor_8796b(&raw mut (*this).last_script_id_);
        __Cr_function_fn_d0930::dtor(&raw mut (*this).on_pause_);
        V8Inspector_Channel::dtor(&raw mut (*this).base_Channel);
        V8InspectorClient::dtor(this as *mut V8InspectorClient);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut V8InspectorClient) = V8InspectorClient::new();
        (*this).base_Channel = V8Inspector_Channel::new();
        (*this).base_V8InspectorClient.vptr =
            &raw const InstrumentationPauseClient_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Channel.vptr = &raw const InstrumentationPauseClient_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).on_pause_ = __Cr_function_fn_d0930::new();
        (*this).entered_count_ = 0;
        (*this).quit_count_ = 0;
        (*this).last_response_has_error_ = false;
        string::ctor(&raw mut (*this).last_script_id_);
    }

    #[inline]
    pub unsafe fn runMessageLoopOnInstrumentationPause(this: *mut Self, contextGroupId: i32) {
        (*this).entered_count_ = (*this).entered_count_.wrapping_add(1);
        if __Cr_function_fn_d0930::to_bool(&raw const (*this).on_pause_) {
            let mut callback = __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(&raw mut (*this).on_pause_);
            let _callback = rt::guard(&raw mut callback);
            __Cr_function_fn_d0930::call(&raw const callback);
        }
    }

    #[inline]
    pub unsafe fn quitMessageLoopOnPause(this: *mut Self) { (*this).quit_count_ = (*this).quit_count_.wrapping_add(1); }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        if message.to_bool() {
            rt::local!(s, string);
            ViewToUtf8(s, (*this).isolate_, &{
                let this_1 = message.op_arrow() as *const StringBuffer;
                ((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1)
            });
            let _s = rt::guard(s);
            (*this).last_response_has_error_ =
                string::find_i8_ptr_usize_const(s, c"\"error\"".as_ptr(), 0) != usize::MAX;
        }
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        if !message.to_bool() {
            return;
        }
        rt::local!(s, string);
        ViewToUtf8(s, (*this).isolate_, &{
            let this_1 = message.op_arrow() as *const StringBuffer;
            ((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1)
        });
        let _s = rt::guard(s);
        if string::find_i8_ptr_usize_const(s, c"Debugger.scriptParsed".as_ptr(), 0) == usize::MAX {
            return;
        }
        rt::local!(key, string);
        string::ctor_0(key, c"\"scriptId\":\"".as_ptr(), rt::zeroed!(allocator<i8>));
        let _key = rt::guard(key);
        let pos = string::find_string_ref(s, key, 0);
        if pos == usize::MAX {
            return;
        }
        let start = pos.wrapping_add(string::__Cr_size_const_a6eef(key));
        let end = string::find(s, b'"' as i8, start);
        if end != usize::MAX {
            {
                rt::temp!(t_2, string);
                string::__Cr_substr_usize_usize_const_bd081(t_2.p(), s, start, end.wrapping_sub(start));
                string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).last_script_id_, t_2.live());
            }
        }
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn set_on_pause(this: *mut Self, callback: *mut __Cr_function_fn_d0930) {
        __Cr_function_fn_d0930::__Cr_op_assign_function_fn_ref_9815b(&raw mut (*this).on_pause_, callback);
    }

    #[inline]
    pub unsafe fn entered_count(this: *const Self) -> i32 { (*this).entered_count_ }

    #[inline]
    pub unsafe fn quit_count(this: *const Self) -> i32 { (*this).quit_count_ }

    #[inline]
    pub unsafe fn last_response_has_error(this: *const Self) -> bool { (*this).last_response_has_error_ }

    #[inline]
    pub unsafe fn last_script_id(this: *const Self) -> *const string { &raw const (*this).last_script_id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test),
    pub delete: unsafe fn(*mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_vtable {
        destroy: InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context =
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        rt::local!(client, InstrumentationPauseClient);
        InstrumentationPauseClient::ctor(client, isolate);
        let _client = rt::guard(client);
        let mut inspector = V8Inspector::create(isolate, client as *mut V8InspectorClient);
        let _inspector = rt::guard(&raw mut inspector);
        let this_1 = inspector.op_arrow();
        let mut session: unique_ptr_V8InspectorSession = V8InspectorImpl::connect(
            this_1 as *mut V8InspectorImpl,
            1,
            &raw mut (*client).base_Channel,
            StringView::new(),
            V8Inspector::kFullyTrusted,
            V8Inspector::kNotWaitingForDebugger,
        );
        let _session = rt::guard(&raw mut session);
        let this_2 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(
            this_2 as *mut V8InspectorImpl,
            &V8ContextInfo::new(context, 1, StringView::new()),
        );
        {
            rt::temp!(t_4, string);
            let this_3 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_3 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(
                        t_4.p(),
                        c"{\"id\":1,\"method\":\"Runtime.enable\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_4.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_6, string);
            let this_5 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_5 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(
                        t_6.p(),
                        c"{\"id\":2,\"method\":\"Debugger.enable\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_6.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_8, string);
            let this_7 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_7 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(t_8.p(), c"{\"id\":3,\"method\":\"Debugger.setInstrumentationBreakpoint\",\"params\":{\"instrumentation\":\"beforeScriptExecution\"}}".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_8.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_9, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_d02b2(
                t_9.p(),
                InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1953 {
                    session: &raw mut session,
                },
            );
            InstrumentationPauseClient::set_on_pause(client, t_9.live());
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f1() { return 1; } f1();".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"client.entered_count()".as_ptr(),
                &1,
                &InstrumentationPauseClient::entered_count(client),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1958,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &1,
                &InstrumentationPauseClient::quit_count(client),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1959,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            rt::temp!(t_17, string);
            let this_16 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_16 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(
                        t_17.p(),
                        c"{\"id\":11,\"method\":\"Debugger.resume\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_17.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_18, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_7dd30(
                t_18.p(),
                InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1963 {
                    session: &raw mut session,
                },
            );
            InstrumentationPauseClient::set_on_pause(client, t_18.live());
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f2() { return 2; } f2();".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"client.entered_count()".as_ptr(),
                &2,
                &InstrumentationPauseClient::entered_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1968,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &2,
                &InstrumentationPauseClient::quit_count(client),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1969,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            rt::temp!(t_26, string);
            let this_25 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_25 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(
                        t_26.p(),
                        c"{\"id\":13,\"method\":\"Debugger.resume\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_26.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_27, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_b2091(
                t_27.p(),
                InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1973 {
                    session: &raw mut session,
                },
            );
            InstrumentationPauseClient::set_on_pause(client, t_27.live());
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f3() { return 3; } f3();".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"client.entered_count()".as_ptr(),
                &3,
                &InstrumentationPauseClient::entered_count(client),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1978,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &3,
                &InstrumentationPauseClient::quit_count(client),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1979,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            rt::temp!(t_35, string);
            let this_34 = session.op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_34 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(
                        t_35.p(),
                        c"{\"id\":15,\"method\":\"Debugger.resume\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_35.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t_36, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_08d08(
                t_36.p(),
                InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1983 {
                    session: &raw mut session,
                    client,
                },
            );
            InstrumentationPauseClient::set_on_pause(client, t_36.live());
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f4() { return 4; } f4();".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"client.entered_count()".as_ptr(),
                &4,
                &InstrumentationPauseClient::entered_count(client),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1996,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &4,
                &InstrumentationPauseClient::quit_count(client),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1997,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
    }
}

pub static InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_test_info_() {
    *InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_495c);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SteppingAndContinueToLocationExitInstrumentationPause".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1933,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1933,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1933,
            ),
            unique_ptr_495c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test,
                >::internal_new_ab120());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1953 {
    pub session: *mut unique_ptr_V8InspectorSession,
}

impl InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1953 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t_2, string);
            let this_1 = (*(*this).session).op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_1 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(
                        t_2.p(),
                        c"{\"id\":10,\"method\":\"Debugger.stepInto\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                StringView::new(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1963 {
    pub session: *mut unique_ptr_V8InspectorSession,
}

impl InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1963 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t_2, string);
            let this_1 = (*(*this).session).op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_1 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(
                        t_2.p(),
                        c"{\"id\":12,\"method\":\"Debugger.stepOver\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                StringView::new(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1973 {
    pub session: *mut unique_ptr_V8InspectorSession,
}

impl InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1973 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t_2, string);
            let this_1 = (*(*this).session).op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_1 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(
                        t_2.p(),
                        c"{\"id\":14,\"method\":\"Debugger.stepOut\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                StringView::new(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1983 {
    pub session: *mut unique_ptr_V8InspectorSession,
    pub client: *mut InstrumentationPauseClient,
}

impl InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1983 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t_2, string);
            let this_1 = (*(*this).session).op_arrow();
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_1 as *mut V8InspectorSessionImpl,
                Utf8View({
                    string::ctor_0(t_2.p(), c"{\"id\":16,\"method\":\"Debugger.continueToLocation\",\"params\":{\"location\":{\"scriptId\":\"invalid\",\"lineNumber\":0,\"columnNumber\":0}}}".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                StringView::new(),
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstrumentationPauseClient::last_response_has_error(
                    (*this).client,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1986,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"client.last_response_has_error()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &3,
                &InstrumentationPauseClient::quit_count((*this).client),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1987,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let mut cmd = rt::room!(string);
        {
            rt::temp!(t_10, string);
            op_add_i8_char_traits_i8_allocator_i8(
                t_10.p(),
                c"{\"id\":17,\"method\":\"Debugger.continueToLocation\",\"params\":{\"location\":{\"scriptId\":\""
                    .as_ptr(),
                InstrumentationPauseClient::last_script_id((*this).client),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut cmd,
                t_10.live(),
                c"\",\"lineNumber\":0,\"columnNumber\":14}}}".as_ptr(),
            );
        }
        let _cmd = rt::guard(&raw mut cmd);
        let this_11 = (*(*this).session).op_arrow();
        V8InspectorSessionImpl::dispatchProtocolMessage(
            this_11 as *mut V8InspectorSessionImpl,
            Utf8View(&raw const cmd),
            StringView::new(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstrumentationPauseClient::last_response_has_error(
                    (*this).client,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        1993,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"client.last_response_has_error()".as_ptr(),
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
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_vtable {
    pub destroy: unsafe fn(*mut InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test),
    pub delete: unsafe fn(*mut InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test),
    pub SetUp: unsafe fn(*mut InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test),
    pub TearDown: unsafe fn(*mut InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test),
    pub TestBody: unsafe fn(*mut InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test),
    pub Setup: unsafe fn(
        *mut InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_VTABLE: rt::Const<(
    rt::VTable<InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_vtable {
        destroy: InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test::dtor,
        delete: |p0| unsafe {
            InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let mut inspector = V8Inspector::create(isolate, &raw mut default_client);
        let _inspector = rt::guard(&raw mut inspector);
        let context_info = V8ContextInfo::new(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            1,
            StringView::new(),
        );
        let this_1 = inspector.op_arrow();
        V8InspectorImpl::contextCreated(this_1 as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = NoopChannel::new();
        let this_2 = inspector.op_arrow();
        let mut session: unique_ptr_V8InspectorSession = V8InspectorImpl::connect(
            this_2 as *mut V8InspectorImpl,
            1,
            &raw mut channel as *mut V8Inspector_Channel,
            StringView::new(),
            V8Inspector::kFullyTrusted,
            V8Inspector::kNotWaitingForDebugger,
        );
        let _session = rt::guard(&raw mut session);
        let this_3 = session.op_arrow();
        V8InspectorSessionImpl::dispatchProtocolMessage(
            this_3 as *mut V8InspectorSessionImpl,
            StringView::new_u8_ptr(
                InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_TestBody_enable_message.p()
                    as *const u8,
                size_of::<[u8; 39]>() - 1,
            ),
            StringView::new(),
        );
        Heap::CollectAllAvailableGarbage(
            crate::src::execution::isolate::Isolate::heap(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            ),
            garbage_collection_reason::kLastResort,
        );
        unique_ptr_V8InspectorSession::reset_V8InspectorSession_ptr(
            &raw mut session,
            std::ptr::null_mut::<V8InspectorSession>(),
        );
        unique_ptr_V8Inspector::reset_V8Inspector_ptr(&raw mut inspector, std::ptr::null_mut::<V8Inspector>());
        let kDebuggerSize: usize = size_of::<V8Debugger>();
        let mut allocations = vector_unique_ptr_u8_array::new();
        let _allocations = rt::guard(&raw mut allocations);
        for _ in 0..8i32 {
            let mut buf = make_unique_usize::<u8>(kDebuggerSize);
            let _buf = rt::guard(&raw mut buf);
            rt::memset_inline(buf.get() as *mut rt::c_void, 1i32, kDebuggerSize);
            vector_unique_ptr_u8_array::__Cr_push_back_T_e921d(&raw mut allocations, &raw mut buf);
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"1".as_ptr(),
        );
        for buf in rt::each(
            vector_unique_ptr_u8_array::begin(&raw mut allocations).__i_,
            vector_unique_ptr_u8_array::end(&raw mut allocations).__i_,
        ) {
            for i in 0..kDebuggerSize {
                let _cmp = CmpEQImpl_u8_i32(*(*buf).__Cr_op_index_usize_const_49957(i), 1);
                rt::check!(_cmp, V8_Fatal, c"buf[i] == 0x01");
            }
        }
    }
}

pub static InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_test_info_() {
    *InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a01);
        string::ctor_0(t_1.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DestroyInspectorBeforeNearHeapLimitInterrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2000,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                2000,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                2000,
            ),
            unique_ptr_5a01::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test>,
                >(TestFactoryImpl::<
                    InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test,
                >::internal_new_ff312());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static InspectorTest_DestroyInspectorBeforeNearHeapLimitInterrupt_Test_TestBody_enable_message: rt::Const<
    [u8; 39],
> = rt::Const::new(rt::filled(
    [
        123u8, 34, 105, 100, 34, 58, 32, 49, 44, 32, 34, 109, 101, 116, 104, 111, 100, 34, 58, 32, 34, 68, 101, 98,
        117, 103, 103, 101, 114, 46, 101, 110, 97, 98, 108, 101, 34, 125,
    ],
    0u8,
));
