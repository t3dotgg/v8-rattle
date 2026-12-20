// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/inspector/inspector-unittest.cc

use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::gen_::src::inspector::protocol::Runtime::RemoteObject;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::Exception;
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{
    ClientTrustLevel, DeepSerializationResult, EvaluateResult, EvaluateResultResultType, SessionPauseState,
    StringBuffer, StringBufferVtable, StringView, V8ContextInfo, V8Inspector, V8InspectorChannel,
    V8InspectorChannelVtable, V8InspectorClient, V8InspectorClientVtable, V8InspectorSession, V8StackTrace,
};
use crate::include::v8_isolate::{Isolate, MessageErrorLevel};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Integer, Name, NewStringType, String, Utf8Value, null, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate,
    property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::functional::function_6;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::MapStringBasicStringI32;
use crate::lib::memory::{
    UniquePtrDeepSerializationResult, UniquePtrDeepSerializedValue,
    UniquePtrInspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest,
    UniquePtrInspectorTestBinaryBase64RoundTripTest, UniquePtrInspectorTestBinaryFromBase64Test,
    UniquePtrInspectorTestBinaryToBase64Test, UniquePtrInspectorTestCanHandleMalformedCborMessageTest,
    UniquePtrInspectorTestChannelCanDeoptWhenRestartingFrameTest,
    UniquePtrInspectorTestChannelCanRunJSWhenPausedOnInterruptTest,
    UniquePtrInspectorTestCrossContextCustomPreviewBodyTest,
    UniquePtrInspectorTestDeepSerializeDoesNotDescribeChildObjectsTest,
    UniquePtrInspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest, UniquePtrInspectorTestEvaluateTest,
    UniquePtrInspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest,
    UniquePtrInspectorTestGetPropertiesTerminationInAccessorPreviewTest, UniquePtrInspectorTestIsTopScriptOpaqueTest,
    UniquePtrInspectorTestNoConsoleAPIForUntrustedClientTest, UniquePtrInspectorTestNoInterruptOnGetAssociatedDataTest,
    UniquePtrInspectorTestNoInterruptWhileBuildingConsoleMessagesTest,
    UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest,
    UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest,
    UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest,
    UniquePtrInspectorTestReentrantReportTerminationTest, UniquePtrInspectorTestRegressDeepSerializeBudgetTest,
    UniquePtrInspectorTestRegressDeepSerializeValuesBudgetTest,
    UniquePtrInspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest,
    UniquePtrInspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest,
    UniquePtrInspectorTestTerminateExecutionWithDetachedDefaultContextTest,
    UniquePtrInspectorTestTerminationInCustomPreviewAtCallDepthZeroTest,
    UniquePtrInspectorTestWrapInsideWrapOnInterruptTest,
    UniquePtrInspectorTestWrapObjectWithCustomPreviewNoPreviewTest, UniquePtrRemoteObject, UniquePtrStringBuffer,
    UniquePtrU8ArrayU8, UniquePtrV8Inspector, UniquePtrV8InspectorImpl, UniquePtrV8InspectorSession,
    UniquePtrV8StackTrace, allocator, make_unique, make_unique_with_args_2, make_unique_with_args_string_buffer,
    make_unique_with_n,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseScriptOrigin, optional_2};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, add_move, add_move_move, add_move_str, add_str, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::__tree_node;
use crate::lib::unordered_map::{UnorderedMapString16, eq};
use crate::lib::utility::PairI32ConstString;
use crate::lib::vector::{VectorString16Allocator, VectorStringAllocator, VectorU8ArrayUniquePtrAllocator, VectorWasmType};
use crate::opaque::ValueTypeStringBasicStringI32;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_ne_2, cmp_eq_impl_2, cmp_eq_impl_usize_2, cmp_ne_impl_usize, v8_fatal,
};
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::copies::base::logging::cmp_eq_impl_i32;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, GCFlag, Heap};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, to_string16, to_string_view};
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::lib::string::NPOS_STATIC;
use crate::test_::unittests::copies::src::base::logging;
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_result_type, cmp_eq_impl_u8_2, cmp_eq_impl_u8_3, cmp_eq_impl_value,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_shadow_realm_with_context, get_type_id_test_with_context,
};
use crate::test_::unittests::heap::heap_utils::invoke_major_gc_with_gc_flag;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin, WithIsolateScopeMixinVtable,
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
    CodeLocation, SuiteApiResolverTestShadowRealmWithContext, SuiteApiResolverTestWithContext, TestFactoryBase,
    TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopChannel {
    pub base: V8InspectorChannel,
}

impl NoopChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorChannel::new() };
        this.base.vptr = &raw const NOOP_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { V8InspectorChannel::destroy(this as *mut V8InspectorChannel); }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopChannelVtable {
    pub destroy: unsafe fn(*mut NoopChannel),
    pub delete: unsafe fn(*mut NoopChannel),
    pub send_response: unsafe fn(*mut NoopChannel, i32, usize),
    pub send_notification: unsafe fn(*mut NoopChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut NoopChannel),
}

pub static NOOP_CHANNEL_VTABLE: rt::Const<(rt::VTable<NoopChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoopChannelVtable {
        destroy: NoopChannel::destroy,
        delete: |p0| unsafe {
            NoopChannel::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_response: |p0, p1, p2| unsafe { NoopChannel::send_response(p0, p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { NoopChannel::send_notification(p0, rt::same_bytes(p1)) },
        flush_protocol_notifications: NoopChannel::flush_protocol_notifications,
    },
},));

pub unsafe fn wrap_on_interrupt(isolate: *mut Isolate, data: *mut rt::c_void) {
    let object_group: *const i8 = rt::EMPTY.as_ptr();
    let object_group_view = StringView::with_characters(object_group as *const u8, rt::strlen(object_group));
    &mut rt::scoped(V8InspectorSessionImpl::wrap_object(
        data as *mut V8InspectorSessionImpl,
        Isolate::get_current_context(isolate),
        Local::<Value>::from_local_primitive(null(isolate)),
        object_group_view,
        false,
    ))
    .0 as *mut UniquePtrRemoteObject;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestWrapInsideWrapOnInterruptTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestWrapInsideWrapOnInterruptTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let name: *const i8 = rt::EMPTY.as_ptr();
        let name_view = StringView::with_characters(name as *const u8, rt::strlen(name));
        let context_info = V8ContextInfo::new(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            name_view,
        );
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = NoopChannel::new();
        let state: *const i8 = c"{}".as_ptr();
        let state_view = StringView::with_characters(state as *const u8, rt::strlen(state));
        let object_2 = inspector.arrow();
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = V8InspectorImpl::connect(
                object_2 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8InspectorChannel,
                state_view,
                ClientTrustLevel::FullyTrusted,
                SessionPauseState::NotWaitingForDebugger
            )
        );
        let object_group: *const i8 = rt::EMPTY.as_ptr();
        let object_group_view = StringView::with_characters(object_group as *const u8, rt::strlen(object_group));
        Isolate::request_interrupt(isolate, Some(wrap_on_interrupt), session.get() as *mut rt::c_void);
        let object_3 = session.arrow();
        &mut rt::scoped(V8InspectorSessionImpl::wrap_object(
            object_3 as *mut V8InspectorSessionImpl,
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local_primitive(null(isolate)),
            object_group_view,
            false,
        ))
        .0 as *mut UniquePtrRemoteObject;
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestWrapInsideWrapOnInterruptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrapInsideWrapOnInterrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrInspectorTestWrapInsideWrapOnInterruptTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestWrapInsideWrapOnInterruptTest>>(TestFactoryImplVtable::<InspectorTestWrapInsideWrapOnInterruptTest>::new_inspector_test_wrap_inside_wrap_on_interrupt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestWrapInsideWrapOnInterruptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_WRAP_INSIDE_WRAP_ON_INTERRUPT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestWrapInsideWrapOnInterruptTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestWrapInsideWrapOnInterruptTest),
    pub delete: unsafe fn(*mut InspectorTestWrapInsideWrapOnInterruptTest),
    pub set_up: unsafe fn(*mut InspectorTestWrapInsideWrapOnInterruptTest),
    pub tear_down: unsafe fn(*mut InspectorTestWrapInsideWrapOnInterruptTest),
    pub test_body: unsafe fn(*mut InspectorTestWrapInsideWrapOnInterruptTest),
    pub setup: unsafe fn(*mut InspectorTestWrapInsideWrapOnInterruptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_WRAP_INSIDE_WRAP_ON_INTERRUPT_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestWrapInsideWrapOnInterruptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestWrapInsideWrapOnInterruptTestVtable {
        destroy: InspectorTestWrapInsideWrapOnInterruptTest::destroy,
        delete: |p0| unsafe {
            InspectorTestWrapInsideWrapOnInterruptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestWrapInsideWrapOnInterruptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_shadow_realm_context(initiator_context: Local<Context>) -> MaybeLocal<Context> {
    MaybeLocal::from_local(Context::make(
        Isolate::get_current(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    ))
}

pub unsafe fn create_shadow_realm_context_plain(p0: usize) -> MaybeLocal<Context> {
    create_shadow_realm_context(rt::same_bytes(p0))
}

/// Collects every protocol response so the test can inspect the JSON.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectingChannel {
    pub base: V8InspectorChannel,
    pub m_responses: VectorString16Allocator,
}

impl CollectingChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorChannel::new(), m_responses: VectorString16Allocator::new() };
        this.base.vptr = &raw const COLLECTING_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const COLLECTING_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        VectorString16Allocator::destroy_2(&raw mut (*this).m_responses);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            to_string16(t_2.p(), {
                let object = message.arrow() as *const StringBuffer;
                t = ((**(object as *const *const StringBufferVtable)).string)(object);
                &raw const t
            });
            VectorString16Allocator::push_back_move_move_3(&raw mut (*this).m_responses, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn last_response(this: *const Self) -> *const String16 {
        VectorString16Allocator::back_const(&raw const (*this).m_responses)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectingChannelVtable {
    pub destroy: unsafe fn(*mut CollectingChannel),
    pub delete: unsafe fn(*mut CollectingChannel),
    pub send_response: unsafe fn(*mut CollectingChannel, i32, usize),
    pub send_notification: unsafe fn(*mut CollectingChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut CollectingChannel),
}

impl rt::Destroy for CollectingChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectingChannel) { CollectingChannel::destroy(this) }
}

pub static COLLECTING_CHANNEL_VTABLE: rt::Const<(rt::VTable<CollectingChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectingChannelVtable {
            destroy: CollectingChannel::destroy,
            delete: |p0| unsafe {
                CollectingChannel::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe { CollectingChannel::send_response(p0, p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { CollectingChannel::send_notification(p0, rt::same_bytes(p1)) },
            flush_protocol_notifications: CollectingChannel::flush_protocol_notifications,
        },
    },));

/// Runtime.getProperties must not invoke a getter that is a ShadowRealm wrapped
/// function: such a getter runs user JavaScript in the shadow realm.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
    >,
}

impl InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
            this as *const WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Isolate::set_host_create_shadow_realm_context_callback(isolate, Some(create_shadow_realm_context_plain));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info = V8ContextInfo::new(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            >::v8_context_test(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                    >,
                >,
            ),
            1,
            StringView::new(),
        );
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::scoped!(CollectingChannel, channel = CollectingChannel::new());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        // The holder is itself callable so that the wrapped getter's receiver can
        // be wrapped for the shadow realm (get_wrapped_value requires a callable or a
        // primitive).
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>, c"globalThis.realm = new ShadowRealm();realm.evaluate('globalThis.calls = 0');globalThis.obj = function holder() {};Object.defineProperty(obj, 'x', {  configurable: true, enumerable: true,  get: realm.evaluate('() => { globalThis.calls++; return 42; }')});".as_ptr());
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"obj\", \"contextId\": 1}}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        rt::object!(basic_string<i8>, response = String16::utf8(CollectingChannel::last_response(&raw const channel)));
        let mut object_id_start = <basic_string<i8>>::find_str(response, OBJECT_ID_KEY.p() as *const i8, 0);
        check_ne_2!(object_id_start, c"object_id_start != std::string::npos");
        object_id_start = object_id_start.wrapping_add(12);
        let object_id_end = <basic_string<i8>>::find_str(response, c"\"".as_ptr(), object_id_start);
        check_ne_2!(object_id_end, c"object_id_end != std::string::npos");
        let mut object_id = rt::room!(basic_string<i8>);
        <basic_string<i8>>::substr(
            &raw mut object_id,
            response,
            object_id_start,
            object_id_end.wrapping_sub(object_id_start),
        );
        let _object_id = rt::guard(&raw mut object_id);
        let mut command = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"{\"id\": 2, \"method\": \"Runtime.getProperties\", \"params\": {\"ownProperties\": true, \"objectId\": \"".as_ptr(), &raw const object_id);
            add_move_str(&raw mut command, t.live(), c"\"}}".as_ptr());
        }
        let _command = rt::guard(&raw mut command);
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), <basic_string<i8>>::c_str(&raw const command));
                    t.live()
                }),
                StringView::new(),
            );
        }
        // The property must be reported as an accessor, not as an eagerly evaluated
        // value: the inspector must not run the wrapped getter.
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            String16::utf8(t.p(), CollectingChannel::last_response(&raw const channel));
            cmp_eq_impl_usize_2(
                <basic_string<i8>>::find_str(
                    t.live(),
                    c"\"name\":\"x\",\"value\":{\"type\":\"number\",\"value\":42".as_ptr(),
                    0,
                ),
                usize::MAX,
            )
        };
        rt::check!(_cmp, v8_fatal, c"channel.lastResponse().utf8().find( \"\\\"name\\\":\\\"x\\\",\\\"value\\\":{\\\"type\\\":\\\"number\\\",\\\"value\\\":42\") == std::string::npos");
        // And the wrapped function must not have run.
        let calls = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
        >::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
            >,
            c"realm.evaluate('String(calls)')".as_ptr(),
        );
        rt::object!(calls_utf8 = Utf8Value::construct(isolate, calls));
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(calls_utf8), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
        };
        rt::check!(_cmp, v8_fatal, c"std::string(*calls_utf8) == std::string(\"0\")");
    }
}

pub static INSPECTOR_SHADOW_REALM_TEST_GET_PROPERTIES_DOES_NOT_CALL_WRAPPED_FUNCTION_GETTER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_shadow_realm_test_get_properties_does_not_call_wrapped_function_getter_test_test_info() {
    *INSPECTOR_SHADOW_REALM_TEST_GET_PROPERTIES_DOES_NOT_CALL_WRAPPED_FUNCTION_GETTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorShadowRealmTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetPropertiesDoesNotCallWrappedFunctionGetter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_shadow_realm_with_context(),
            SuiteApiResolverTestShadowRealmWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolverTestShadowRealmWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrInspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest,
                        >::new_inspector_shadow_realm_test_get_properties_does_not_call_wrapped_function_getter_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static OBJECT_ID_KEY: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"\"objectId\":\""));

impl InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_SHADOW_REALM_TEST_GET_PROPERTIES_DOES_NOT_CALL_WRAPPED_FUNCTION_GETTER_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Runtime.getProperties must not invoke a getter that is a ShadowRealm wrapped
        // function: such a getter runs user JavaScript in the shadow realm.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTestVtable {
    pub destroy: unsafe fn(*mut InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest),
    pub delete: unsafe fn(*mut InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest),
    pub set_up: unsafe fn(*mut InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest),
    pub tear_down: unsafe fn(*mut InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest),
    pub test_body: unsafe fn(*mut InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest),
    pub setup: unsafe fn(
        *mut InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_SHADOW_REALM_TEST_GET_PROPERTIES_DOES_NOT_CALL_WRAPPED_FUNCTION_GETTER_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTestVtable {
        destroy: InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest::destroy,
        delete: |p0| unsafe {
            InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Runtime.getProperties still eagerly evaluates builtin getters (e.g.
/// Map.prototype.size).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info = V8ContextInfo::new(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            StringView::new(),
        );
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::scoped!(CollectingChannel, channel = CollectingChannel::new());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"globalThis.map = new Map([['a', 1], ['b', 2]]);".as_ptr(),
        );
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"map\", \"contextId\": 1}}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        rt::object!(basic_string<i8>, response = String16::utf8(CollectingChannel::last_response(&raw const channel)));
        let mut object_id_start = <basic_string<i8>>::find_str(response, TEST_BODY_OBJECT_ID_KEY.p() as *const i8, 0);
        check_ne_2!(object_id_start, c"object_id_start != std::string::npos");
        object_id_start = object_id_start.wrapping_add(12);
        let object_id_end = <basic_string<i8>>::find_str(response, c"\"".as_ptr(), object_id_start);
        check_ne_2!(object_id_end, c"object_id_end != std::string::npos");
        let mut object_id = rt::room!(basic_string<i8>);
        <basic_string<i8>>::substr(
            &raw mut object_id,
            response,
            object_id_start,
            object_id_end.wrapping_sub(object_id_start),
        );
        let _object_id = rt::guard(&raw mut object_id);
        let mut command = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"{\"id\": 2, \"method\": \"Runtime.getProperties\", \"params\": {\"ownProperties\": false, \"accessorPropertiesOnly\": false, \"objectId\": \"".as_ptr(), &raw const object_id);
            add_move_str(&raw mut command, t.live(), c"\"}}".as_ptr());
        }
        let _command = rt::guard(&raw mut command);
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), <basic_string<i8>>::c_str(&raw const command));
                    t.live()
                }),
                StringView::new(),
            );
        }
        // Map.prototype.size is a builtin getter, so it must be eagerly evaluated to
        // value: 2.
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            String16::utf8(t.p(), CollectingChannel::last_response(&raw const channel));
            cmp_ne_impl_usize(
                <basic_string<i8>>::find_str(
                    t.live(),
                    c"\"name\":\"size\",\"value\":{\"type\":\"number\",\"value\":2".as_ptr(),
                    0,
                ),
                usize::MAX,
            )
        };
        rt::check!(_cmp, v8_fatal, c"channel.lastResponse().utf8().find( \"\\\"name\\\":\\\"size\\\",\\\"value\\\":{\\\"type\\\":\\\"number\\\",\\\"value\\\":2\") != std::string::npos");
    }
}

pub static INSPECTOR_TEST_GET_PROPERTIES_EAGERLY_EVALUATES_BUILTIN_GETTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_get_properties_eagerly_evaluates_builtin_getter_test_test_info() {
    *INSPECTOR_TEST_GET_PROPERTIES_EAGERLY_EVALUATES_BUILTIN_GETTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetPropertiesEagerlyEvaluatesBuiltinGetter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                182,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                182,
            ),
            UniquePtrInspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest>,
                >(TestFactoryImplVtable::<
                    InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest,
                >::new_inspector_test_get_properties_eagerly_evaluates_builtin_getter_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_OBJECT_ID_KEY: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"\"objectId\":\""));

impl InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_GET_PROPERTIES_EAGERLY_EVALUATES_BUILTIN_GETTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Runtime.getProperties still eagerly evaluates builtin getters (e.g.
        // Map.prototype.size).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest),
    pub delete: unsafe fn(*mut InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest),
    pub set_up: unsafe fn(*mut InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest),
    pub tear_down: unsafe fn(*mut InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest),
    pub test_body: unsafe fn(*mut InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest),
    pub setup: unsafe fn(
        *mut InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_GET_PROPERTIES_EAGERLY_EVALUATES_BUILTIN_GETTER_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTestVtable {
        destroy: InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest::destroy,
        delete: |p0| unsafe {
            InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestBinaryFromBase64Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestBinaryFromBase64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let check_binary = InspectorTestBinaryFromBase64TestTestBodyClosure { _empty: 0 };
        {
            let mut success = false;
            rt::scoped!(
                Binary,
                binary = {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    Binary::from_base64(t.live(), &raw mut success)
                }
            );
            check!(success, c"success");
            {
                rt::temp!(t, VectorWasmType);
                *t.p() = VectorWasmType::new();
                let a_2 = t.live() as *const VectorWasmType;
                InspectorTestBinaryFromBase64TestTestBodyClosure::call(&raw const check_binary, binary, a_2);
            }
        }
        {
            let mut success = false;
            rt::scoped!(
                Binary,
                binary = {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"YQ==".as_ptr());
                    Binary::from_base64(t.live(), &raw mut success)
                }
            );
            check!(success, c"success");
            {
                let mut t = rt::room!([u8; 1]);
                rt::temp!(t_2, VectorWasmType);
                VectorWasmType::construct_from_initializer_list_initializer_list_2(
                    t_2.p(),
                    initializer_list::<u8> {
                        __begin: {
                            t = [b'a'];
                            &raw const t
                        } as *const u8,
                        __size: 1,
                    },
                );
                let a_2 = t_2.live() as *const VectorWasmType;
                InspectorTestBinaryFromBase64TestTestBodyClosure::call(&raw const check_binary, binary, a_2);
            }
        }
        {
            let mut success = false;
            rt::scoped!(
                Binary,
                binary = {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"YWI=".as_ptr());
                    Binary::from_base64(t.live(), &raw mut success)
                }
            );
            check!(success, c"success");
            {
                let mut t = rt::room!([u8; 2]);
                rt::temp!(t_2, VectorWasmType);
                VectorWasmType::construct_from_initializer_list_initializer_list_2(
                    t_2.p(),
                    initializer_list::<u8> {
                        __begin: {
                            t = [b'a', b'b'];
                            &raw const t
                        } as *const u8,
                        __size: 2,
                    },
                );
                let a_2 = t_2.live() as *const VectorWasmType;
                InspectorTestBinaryFromBase64TestTestBodyClosure::call(&raw const check_binary, binary, a_2);
            }
        }
        {
            let mut success = false;
            rt::scoped!(
                Binary,
                binary = {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"YWJj".as_ptr());
                    Binary::from_base64(t.live(), &raw mut success)
                }
            );
            check!(success, c"success");
            {
                let mut t = rt::room!([u8; 3]);
                rt::temp!(t_2, VectorWasmType);
                VectorWasmType::construct_from_initializer_list_initializer_list_2(
                    t_2.p(),
                    initializer_list::<u8> {
                        __begin: {
                            t = [b'a', b'b', b'c'];
                            &raw const t
                        } as *const u8,
                        __size: 3,
                    },
                );
                let a_2 = t_2.live() as *const VectorWasmType;
                InspectorTestBinaryFromBase64TestTestBodyClosure::call(&raw const check_binary, binary, a_2);
            }
        }
        {
            let mut success = false;
            // Wrong input length:
            let _binary = rt::scoped({
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"Y".as_ptr());
                Binary::from_base64(t.live(), &raw mut success)
            });
            check!(!success, c"!success");
        }
        {
            let mut success = false;
            // Invalid space:
            let _binary = rt::scoped({
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"=AAA".as_ptr());
                Binary::from_base64(t.live(), &raw mut success)
            });
            check!(!success, c"!success");
        }
        {
            let mut success = false;
            // Invalid space in a non-final block of four:
            let _binary = rt::scoped({
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"AAA=AAAA".as_ptr());
                Binary::from_base64(t.live(), &raw mut success)
            });
            check!(!success, c"!success");
        }
        {
            let mut success = false;
            // Invalid invalid space in second to last position:
            let _binary = rt::scoped({
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"AA=A".as_ptr());
                Binary::from_base64(t.live(), &raw mut success)
            });
            check!(!success, c"!success");
        }
        {
            let mut success = false;
            // Invalid character:
            let _binary = rt::scoped({
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c" ".as_ptr());
                Binary::from_base64(t.live(), &raw mut success)
            });
            check!(!success, c"!success");
        }
    }
}

pub static INSPECTOR_TEST_BINARY_FROM_BASE64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_binary_from_base64_test_test_info() {
    *INSPECTOR_TEST_BINARY_FROM_BASE64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestBinaryFromBase64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BinaryFromBase64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                226,
            ),
            UniquePtrInspectorTestBinaryFromBase64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestBinaryFromBase64Test>>(TestFactoryImplVtable::<InspectorTestBinaryFromBase64Test>::new_inspector_test_binary_from_base64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestBinaryFromBase64TestTestBodyClosure {
    pub _empty: u8,
}

impl InspectorTestBinaryFromBase64TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, binary: Binary, values: *const VectorWasmType) {
        rt::object!(
            VectorWasmType,
            binary_vector = VectorWasmType::construct_with_first_first_5::<*const u8>(
                binary.data(),
                binary.data().add(binary.size())
            )
        );
        let _cmp = cmp_eq_impl_u8_2(binary_vector, values);
        rt::check!(_cmp, v8_fatal, c"binary_vector == values");
    }
}

impl InspectorTestBinaryFromBase64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_BINARY_FROM_BASE64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestBinaryFromBase64TestVtable {
    pub destroy: unsafe fn(*mut InspectorTestBinaryFromBase64Test),
    pub delete: unsafe fn(*mut InspectorTestBinaryFromBase64Test),
    pub set_up: unsafe fn(*mut InspectorTestBinaryFromBase64Test),
    pub tear_down: unsafe fn(*mut InspectorTestBinaryFromBase64Test),
    pub test_body: unsafe fn(*mut InspectorTestBinaryFromBase64Test),
    pub setup: unsafe fn(*mut InspectorTestBinaryFromBase64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_BINARY_FROM_BASE64_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestBinaryFromBase64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestBinaryFromBase64TestVtable {
        destroy: InspectorTestBinaryFromBase64Test::destroy,
        delete: |p0| unsafe {
            InspectorTestBinaryFromBase64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestBinaryFromBase64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewChannel {
    pub base: V8InspectorChannel,
    pub responses: UnorderedMapString16,
}

impl CustomPreviewChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorChannel::new(), responses: UnorderedMapString16::new() };
        this.base.vptr = &raw const CUSTOM_PREVIEW_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CUSTOM_PREVIEW_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        UnorderedMapString16::destroy_2(&raw mut (*this).responses);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            to_string16(t_2.p(), {
                let object = message.arrow() as *const StringBuffer;
                t = ((**(object as *const *const StringBufferVtable)).string)(object);
                &raw const t
            });
            let a = t_2.live();
            String16::assign_move(UnorderedMapString16::index(&raw mut (*this).responses, &raw const call_id), a);
        }
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewChannelVtable {
    pub destroy: unsafe fn(*mut CustomPreviewChannel),
    pub delete: unsafe fn(*mut CustomPreviewChannel),
    pub send_response: unsafe fn(*mut CustomPreviewChannel, i32, usize),
    pub send_notification: unsafe fn(*mut CustomPreviewChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut CustomPreviewChannel),
}

impl rt::Destroy for CustomPreviewChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut CustomPreviewChannel) { CustomPreviewChannel::destroy(this) }
}

pub static CUSTOM_PREVIEW_CHANNEL_VTABLE: rt::Const<(rt::VTable<CustomPreviewChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomPreviewChannelVtable {
            destroy: CustomPreviewChannel::destroy,
            delete: |p0| unsafe {
                CustomPreviewChannel::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe { CustomPreviewChannel::send_response(p0, p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { CustomPreviewChannel::send_notification(p0, rt::same_bytes(p1)) },
            flush_protocol_notifications: CustomPreviewChannel::flush_protocol_notifications,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestCrossContextCustomPreviewBodyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestCrossContextCustomPreviewBodyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context_a = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        let context_b = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let token = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"same-token".as_ptr());
        Context::set_security_token(Local::<Context>::arrow(&raw const context_a), Local::<Value>::from_local(token));
        Context::set_security_token(Local::<Context>::arrow(&raw const context_b), Local::<Value>::from_local(token));
        {
            rt::object!(scope_b = ContextScope::construct(context_b));
            let target_obj = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js_context(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, context_b, c"globalThis.devtoolsFormatters = [{\n  header: (x) => x && x.isTarget ? ['span', {}, 'custom header'] : null,\n  hasBody: (x) => x && x.isTarget,\n  body: (x) => ['span', {}, 'custom body']\n}];\n({isTarget: true})".as_ptr());
            Maybe::<bool>::to_checked(&Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context_a))),
                context_a,
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"target".as_ptr(),
                )),
                target_obj,
            ));
        }
        let mut default_client = V8InspectorClient::new();
        let p = rt::operator_new(size_of::<V8InspectorImpl>()) as *mut V8InspectorImpl;
        V8InspectorImpl::construct(p, isolate, &raw mut default_client);
        rt::scoped!(UniquePtrV8InspectorImpl, inspector = UniquePtrV8InspectorImpl::with_p(p));
        let name_a = StringView::with_characters(CONTEXT_A_NAME.p() as *const u8, 8);
        let context_info_a = V8ContextInfo::new(context_a, 1, name_a);
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object, &raw const context_info_a);
        let name_b = StringView::with_characters(CONTEXT_B_NAME.p() as *const u8, 8);
        let context_info_b = V8ContextInfo::new(context_b, 1, name_b);
        let object_2 = inspector.arrow();
        V8InspectorImpl::context_created(object_2, &raw const context_info_b);
        rt::scoped!(CustomPreviewChannel, channel = CustomPreviewChannel::new());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_3 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_3,
                    1,
                    &raw mut channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        {
            rt::temp!(t, String16);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 1, \"method\": \"Runtime.enable\"}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, String16);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 2, \"method\": \"Runtime.setCustomObjectFormatterEnabled\", \"params\": {\"enabled\": true}}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, String16);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 3, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"target\", \"contextId\": 1, \"generatePreview\": true}}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        check!(
            !eq::<i32, String16>(
                UnorderedMapString16::find(&raw mut channel.responses, &3),
                UnorderedMapString16::end(&raw mut channel.responses)
            ),
            c"channel.responses_.find(3) != channel.responses_.end()"
        );
        rt::object!(
            evaluate_response =
                String16::construct_copy(UnorderedMapString16::index_move(&raw mut channel.responses, &mut 3))
        );
        rt::object!(scope_a = ContextScope::construct(context_a));
        let eval_json: Local<Object> = {
            rt::temp!(t, basic_string<i8>);
            String16::utf8(t.p(), evaluate_response);
            MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(context_a, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, <basic_string<i8>>::c_str(t.live())), optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT))).as_()
        };
        let result_obj = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(
                &MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                    Local::<Object>::arrow(&raw const eval_json),
                    context_a,
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"result".as_ptr(),
                    )),
                ))
                .as_(),
            ),
            context_a,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"result".as_ptr(),
            )),
        ))
        .as_();
        let object_id = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const result_obj),
            context_a,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"objectId".as_ptr(),
            )),
        ))
        .as_string();
        let custom_preview = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const result_obj),
            context_a,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"customPreview".as_ptr(),
            )),
        ))
        .as_();
        let body_getter_id = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const custom_preview),
            context_a,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"bodyGetterId".as_ptr(),
            )),
        ))
        .as_string();
        rt::object!(object_id_utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(object_id)));
        rt::object!(body_getter_id_utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(body_getter_id)));
        let mut call_command = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            add_move_str(
                t_8.p(),
                {
                    add_move_str(
                        t_7.p(),
                        {
                            add_move_str(
                                t_6.p(),
                                {
                                    add_move_str(t_5.p(), {
                            add_move_str(t_4.p(), {
                                add_move_str(t_3.p(), {
                                    add_move_str(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"{\"id\": 4, \"method\": \"Runtime.callFunctionOn\", \"params\": {".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"\"objectId\": \"".as_ptr());
                                    t_2.live()
                                }, Utf8Value::deref(object_id_utf8));
                                t_3.live()
                            }, c"\", ".as_ptr());
                            t_4.live()
                        }, c"\"functionDeclaration\": \"function(bodyGetter) { return bodyGetter.call(this); }\", ".as_ptr());
                                    t_5.live()
                                },
                                c"\"arguments\": [{\"objectId\": \"".as_ptr(),
                            );
                            t_6.live()
                        },
                        Utf8Value::deref(body_getter_id_utf8),
                    );
                    t_7.live()
                },
                c"\"}], ".as_ptr(),
            );
            add_move_str(&raw mut call_command, t_8.live(), c"\"returnByValue\": true}}".as_ptr());
        }
        let _call_command = rt::guard(&raw mut call_command);
        {
            rt::temp!(t, String16);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), <basic_string<i8>>::c_str(&raw const call_command));
                    t.live()
                }),
                StringView::new(),
            );
        }
        check!(
            !eq::<i32, String16>(
                UnorderedMapString16::find(&raw mut channel.responses, &4),
                UnorderedMapString16::end(&raw mut channel.responses)
            ),
            c"channel.responses_.find(4) != channel.responses_.end()"
        );
        rt::object!(
            call_response =
                String16::construct_copy(UnorderedMapString16::index_move(&raw mut channel.responses, &mut 4))
        );
        let _cmp: bool = {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"custom body".as_ptr());
            cmp_ne_impl_usize(String16::find(call_response, t.live(), 0), String16::NOT_FOUND)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"call_response.find(v8_inspector::String16(\"custom body\")) != v8_inspector::String16::kNotFound"
        );
    }
}

pub static INSPECTOR_TEST_CROSS_CONTEXT_CUSTOM_PREVIEW_BODY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_cross_context_custom_preview_body_test_test_info() {
    *INSPECTOR_TEST_CROSS_CONTEXT_CUSTOM_PREVIEW_BODY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestCrossContextCustomPreviewBodyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossContextCustomPreviewBody".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                310,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                310,
            ),
            UniquePtrInspectorTestCrossContextCustomPreviewBodyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestCrossContextCustomPreviewBodyTest>>(TestFactoryImplVtable::<InspectorTestCrossContextCustomPreviewBodyTest>::new_inspector_test_cross_context_custom_preview_body_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static CONTEXT_A_NAME: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"contextA"));

pub static CONTEXT_B_NAME: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"contextB"));

impl InspectorTestCrossContextCustomPreviewBodyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_CROSS_CONTEXT_CUSTOM_PREVIEW_BODY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestCrossContextCustomPreviewBodyTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestCrossContextCustomPreviewBodyTest),
    pub delete: unsafe fn(*mut InspectorTestCrossContextCustomPreviewBodyTest),
    pub set_up: unsafe fn(*mut InspectorTestCrossContextCustomPreviewBodyTest),
    pub tear_down: unsafe fn(*mut InspectorTestCrossContextCustomPreviewBodyTest),
    pub test_body: unsafe fn(*mut InspectorTestCrossContextCustomPreviewBodyTest),
    pub setup: unsafe fn(*mut InspectorTestCrossContextCustomPreviewBodyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_CROSS_CONTEXT_CUSTOM_PREVIEW_BODY_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestCrossContextCustomPreviewBodyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestCrossContextCustomPreviewBodyTestVtable {
        destroy: InspectorTestCrossContextCustomPreviewBodyTest::destroy,
        delete: |p0| unsafe {
            InspectorTestCrossContextCustomPreviewBodyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestCrossContextCustomPreviewBodyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestBinaryToBase64Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestBinaryToBase64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut input: [u8; 3] = [b'a', b'b', b'c'];
        {
            rt::scoped!(
                Binary,
                binary = Binary::from_span(span::<u8, *const u8>::with_first_ptr_2(&raw mut input as *mut u8, 0))
            );
            rt::object!(String16, base64 = Binary::to_base64(&raw const binary));
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                String16::utf8(t.p(), base64);
                logging::cmp_eq_impl_string_2(t.live(), rt::EMPTY.as_ptr())
            };
            rt::check!(_cmp, v8_fatal, c"base64.utf8() == \"\"");
        }
        {
            rt::scoped!(
                Binary,
                binary = Binary::from_span(span::<u8, *const u8>::with_first_ptr_2(&raw mut input as *mut u8, 1))
            );
            rt::object!(String16, base64 = Binary::to_base64(&raw const binary));
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                String16::utf8(t.p(), base64);
                logging::cmp_eq_impl_string_2(t.live(), c"YQ==".as_ptr())
            };
            rt::check!(_cmp, v8_fatal, c"base64.utf8() == \"YQ==\"");
        }
        {
            rt::scoped!(
                Binary,
                binary = Binary::from_span(span::<u8, *const u8>::with_first_ptr_2(&raw mut input as *mut u8, 2))
            );
            rt::object!(String16, base64 = Binary::to_base64(&raw const binary));
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                String16::utf8(t.p(), base64);
                logging::cmp_eq_impl_string_2(t.live(), c"YWI=".as_ptr())
            };
            rt::check!(_cmp, v8_fatal, c"base64.utf8() == \"YWI=\"");
        }
        {
            rt::scoped!(
                Binary,
                binary = Binary::from_span(span::<u8, *const u8>::with_first_ptr_2(&raw mut input as *mut u8, 3))
            );
            rt::object!(String16, base64 = Binary::to_base64(&raw const binary));
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                String16::utf8(t.p(), base64);
                logging::cmp_eq_impl_string_2(t.live(), c"YWJj".as_ptr())
            };
            rt::check!(_cmp, v8_fatal, c"base64.utf8() == \"YWJj\"");
        }
    }
}

pub static INSPECTOR_TEST_BINARY_TO_BASE64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_binary_to_base64_test_test_info() {
    *INSPECTOR_TEST_BINARY_TO_BASE64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestBinaryToBase64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BinaryToBase64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                412,
            ),
            UniquePtrInspectorTestBinaryToBase64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestBinaryToBase64Test>>(
                    TestFactoryImplVtable::<InspectorTestBinaryToBase64Test>::new_inspector_test_binary_to_base64_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestBinaryToBase64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_BINARY_TO_BASE64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestBinaryToBase64TestVtable {
    pub destroy: unsafe fn(*mut InspectorTestBinaryToBase64Test),
    pub delete: unsafe fn(*mut InspectorTestBinaryToBase64Test),
    pub set_up: unsafe fn(*mut InspectorTestBinaryToBase64Test),
    pub tear_down: unsafe fn(*mut InspectorTestBinaryToBase64Test),
    pub test_body: unsafe fn(*mut InspectorTestBinaryToBase64Test),
    pub setup: unsafe fn(*mut InspectorTestBinaryToBase64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_BINARY_TO_BASE64_TEST_VTABLE: rt::Const<
    (rt::VTable<InspectorTestBinaryToBase64TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestBinaryToBase64TestVtable {
        destroy: InspectorTestBinaryToBase64Test::destroy,
        delete: |p0| unsafe {
            InspectorTestBinaryToBase64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestBinaryToBase64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestBinaryBase64RoundTripTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestBinaryBase64RoundTripTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, array<u8, 256>);
        let mut b: u16 = 0;
        while b <= 0xFF {
            *array::<u8, 256>::index(values, b as usize) = b as u8;
            b += 1;
        }
        rt::scoped!(Binary, binary = Binary::from_span(span::<u8, *const u8>::from_array_2::<256>(values)));
        rt::object!(String16, base64 = Binary::to_base64(&raw const binary));
        let mut success = false;
        rt::scoped!(Binary, roundtrip_binary = Binary::from_base64(base64, &raw mut success));
        check!(success, c"success");
        check_eq_3!(
            array::<u8, 256>::size_2(values),
            roundtrip_binary.size(),
            c"values.size() == roundtrip_binary.size()"
        );
        for i in 0..array::<u8, 256>::size_2(values) {
            let _cmp = cmp_eq_impl_2(*array::<u8, 256>::index(values, i), *roundtrip_binary.data().add(i));
            rt::check!(_cmp, v8_fatal, c"values[i] == roundtrip_binary.data()[i]");
        }
    }
}

pub static INSPECTOR_TEST_BINARY_BASE64_ROUND_TRIP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_binary_base64_round_trip_test_test_info() {
    *INSPECTOR_TEST_BINARY_BASE64_ROUND_TRIP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestBinaryBase64RoundTripTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BinaryBase64RoundTrip".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                440,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                440,
            ),
            UniquePtrInspectorTestBinaryBase64RoundTripTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestBinaryBase64RoundTripTest>>(TestFactoryImplVtable::<InspectorTestBinaryBase64RoundTripTest>::new_inspector_test_binary_base64_round_trip_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestBinaryBase64RoundTripTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_BINARY_BASE64_ROUND_TRIP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestBinaryBase64RoundTripTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestBinaryBase64RoundTripTest),
    pub delete: unsafe fn(*mut InspectorTestBinaryBase64RoundTripTest),
    pub set_up: unsafe fn(*mut InspectorTestBinaryBase64RoundTripTest),
    pub tear_down: unsafe fn(*mut InspectorTestBinaryBase64RoundTripTest),
    pub test_body: unsafe fn(*mut InspectorTestBinaryBase64RoundTripTest),
    pub setup: unsafe fn(*mut InspectorTestBinaryBase64RoundTripTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_BINARY_BASE64_ROUND_TRIP_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestBinaryBase64RoundTripTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestBinaryBase64RoundTripTestVtable {
        destroy: InspectorTestBinaryBase64RoundTripTest::destroy,
        delete: |p0| unsafe {
            InspectorTestBinaryBase64RoundTripTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestBinaryBase64RoundTripTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoInterruptOnGetAssociatedDataTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestNoInterruptOnGetAssociatedDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let p = rt::operator_new(size_of::<V8InspectorImpl>()) as *mut V8InspectorImpl;
        V8InspectorImpl::construct(p, isolate, &raw mut default_client);
        rt::scoped!(UniquePtrV8InspectorImpl, inspector = UniquePtrV8InspectorImpl::with_p(p));
        let error = Exception::error(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"custom error".as_ptr()), Local::<Value>::new());
        let key = Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"key".as_ptr(),
        ));
        let value = Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"value".as_ptr(),
        ));
        let object = inspector.arrow();
        V8InspectorImpl::associate_exception_data(
            object,
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            error,
            key,
            value,
        );
        let mut recorder = InspectorTestNoInterruptOnGetAssociatedDataTestTestBodyInterruptRecorder::new();
        Isolate::request_interrupt(
            isolate,
            Some(InspectorTestNoInterruptOnGetAssociatedDataTestTestBodyInterruptRecorder::handler),
            &raw mut recorder as *mut rt::c_void,
        );
        let data = MaybeLocal::<Object>::to_local_checked(&mut V8InspectorImpl::get_associated_exception_data(
            inspector.arrow(),
            error,
        ));
        check!(!recorder.was_invoked, c"!recorder.WasInvoked");
        let _cmp = cmp_eq_impl_value(
            &MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&raw const data),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local_name(key),
            )),
            &raw const value,
        );
        rt::check!(_cmp, v8_fatal, c"data->Get(v8_context(), key).ToLocalChecked() == value");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"0".as_ptr(),
        );
        check!(recorder.was_invoked, c"recorder.WasInvoked");
    }
}

pub static INSPECTOR_TEST_NO_INTERRUPT_ON_GET_ASSOCIATED_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_interrupt_on_get_associated_data_test_test_info() {
    *INSPECTOR_TEST_NO_INTERRUPT_ON_GET_ASSOCIATED_DATA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestNoInterruptOnGetAssociatedDataTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoInterruptOnGetAssociatedData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                456,
            ),
            UniquePtrInspectorTestNoInterruptOnGetAssociatedDataTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestNoInterruptOnGetAssociatedDataTest>>(TestFactoryImplVtable::<InspectorTestNoInterruptOnGetAssociatedDataTest>::new_inspector_test_no_interrupt_on_get_associated_data_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoInterruptOnGetAssociatedDataTestTestBodyInterruptRecorder {
    pub was_invoked: bool,
}

impl InspectorTestNoInterruptOnGetAssociatedDataTestTestBodyInterruptRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { was_invoked: false } }

    #[inline]
    pub unsafe fn handler(isolate: *mut Isolate, data: *mut rt::c_void) { (*(data as *mut Self)).was_invoked = true; }
}

impl InspectorTestNoInterruptOnGetAssociatedDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_NO_INTERRUPT_ON_GET_ASSOCIATED_DATA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoInterruptOnGetAssociatedDataTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestNoInterruptOnGetAssociatedDataTest),
    pub delete: unsafe fn(*mut InspectorTestNoInterruptOnGetAssociatedDataTest),
    pub set_up: unsafe fn(*mut InspectorTestNoInterruptOnGetAssociatedDataTest),
    pub tear_down: unsafe fn(*mut InspectorTestNoInterruptOnGetAssociatedDataTest),
    pub test_body: unsafe fn(*mut InspectorTestNoInterruptOnGetAssociatedDataTest),
    pub setup: unsafe fn(*mut InspectorTestNoInterruptOnGetAssociatedDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_NO_INTERRUPT_ON_GET_ASSOCIATED_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestNoInterruptOnGetAssociatedDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestNoInterruptOnGetAssociatedDataTestVtable {
        destroy: InspectorTestNoInterruptOnGetAssociatedDataTest::destroy,
        delete: |p0| unsafe {
            InspectorTestNoInterruptOnGetAssociatedDataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestNoInterruptOnGetAssociatedDataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestChannel {
    pub base: V8InspectorChannel,
    pub expected_response_matcher: String16,
}

impl TestChannel {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut V8InspectorChannel) = V8InspectorChannel::new();
        (*this).base.vptr = &raw const TEST_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).expected_response_matcher);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        String16::destroy(&raw mut (*this).expected_response_matcher);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        check_eq!(call_id, 1, c"callId == 1");
        let _cmp: bool = {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            to_string16(t_2.p(), {
                let object = message.arrow() as *const StringBuffer;
                t = ((**(object as *const *const StringBufferVtable)).string)(object);
                &raw const t
            });
            cmp_ne_impl_usize(
                String16::find(t_2.live(), &raw const (*this).expected_response_matcher, 0),
                String16::NOT_FOUND,
            )
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"toString16(message->string()).find(expected_response_matcher_) != String16::kNotFound"
        );
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestChannelVtable {
    pub destroy: unsafe fn(*mut TestChannel),
    pub delete: unsafe fn(*mut TestChannel),
    pub send_response: unsafe fn(*mut TestChannel, i32, usize),
    pub send_notification: unsafe fn(*mut TestChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut TestChannel),
}

impl rt::Destroy for TestChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestChannel) { TestChannel::destroy(this) }
}

pub static TEST_CHANNEL_VTABLE: rt::Const<(rt::VTable<TestChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestChannelVtable {
        destroy: TestChannel::destroy,
        delete: |p0| unsafe {
            TestChannel::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_response: |p0, p1, p2| unsafe { TestChannel::send_response(p0, p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { TestChannel::send_notification(p0, rt::same_bytes(p1)) },
        flush_protocol_notifications: TestChannel::flush_protocol_notifications,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializeEmbedderClient {
    pub base: V8InspectorClient,
}

impl DeepSerializeEmbedderClient {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorClient::new() };
        this.base.vptr = &raw const DEEP_SERIALIZE_EMBEDDER_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { V8InspectorClient::destroy(this as *mut V8InspectorClient); }

    #[inline]
    pub unsafe fn deep_serialize(
        this: *mut Self,
        v8_value: Local<Value>,
        max_depth: i32,
        additional_parameters: Local<Object>,
    ) -> UniquePtrDeepSerializationResult {
        let isolate = Isolate::get_current();
        let context = Isolate::get_current_context(isolate);
        if Value::is_object(Local::<Value>::arrow(&raw const v8_value)) {
            let obj = v8_value.as_();
            let mut marker = Local::<Value>::new();
            if MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const obj),
                    context,
                    Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<16, 16>(
                        isolate,
                        rt::literal(b"embedder_marker\0"),
                        NewStringType::Normal,
                    )),
                ),
                &raw mut marker,
            ) && Value::is_true(Local::<Value>::arrow(&raw const marker))
            {
                rt::scoped!(
                    UniquePtrDeepSerializedValue,
                    deep_val = {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, UniquePtrStringBuffer);
                        String16::construct_from_str(t.p(), c"embedder_node".as_ptr());
                        *t_2.p() = StringBuffer::create(to_string_view(t.live()));
                        make_unique_with_args_string_buffer::<String>(
                            t_2.live(),
                            &mut String::new_from_utf8_literal_with_type::<2, 2>(
                                isolate,
                                rt::literal(b"a\0"),
                                NewStringType::Normal,
                            ),
                        )
                    }
                );
                return make_unique_with_args_2::<
                    *mut UniquePtrDeepSerializedValue,
                    DeepSerializationResult,
                    UniquePtrDeepSerializedValue,
                >(&raw mut deep_val);
            }
            if MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const obj),
                    context,
                    Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<16, 16>(
                        isolate,
                        rt::literal(b"embedder_exceed\0"),
                        NewStringType::Normal,
                    )),
                ),
                &raw mut marker,
            ) && Value::is_true(Local::<Value>::arrow(&raw const marker))
            {
                let mut arr = Array::make(isolate, 2);
                let a1 = Array::make(isolate, 1);
                let a2 = Array::make(isolate, 10_000_000 - 3);
                check!(
                    Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                        Local::<Array>::arrow(&raw const arr) as *mut Object,
                        context,
                        0,
                        Local::<Value>::from_local_array(a1)
                    )),
                    c"arr->Set(context, 0, a1).FromJust()"
                );
                check!(
                    Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                        Local::<Array>::arrow(&raw const arr) as *mut Object,
                        context,
                        1,
                        Local::<Value>::from_local_array(a2)
                    )),
                    c"arr->Set(context, 1, a2).FromJust()"
                );
                rt::scoped!(
                    UniquePtrDeepSerializedValue,
                    deep_val = {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, UniquePtrStringBuffer);
                        String16::construct_from_str(t.p(), c"embedder_node".as_ptr());
                        *t_2.p() = StringBuffer::create(to_string_view(t.live()));
                        make_unique_with_args_string_buffer::<Array>(t_2.live(), &raw mut arr)
                    }
                );
                return make_unique_with_args_2::<
                    *mut UniquePtrDeepSerializedValue,
                    DeepSerializationResult,
                    UniquePtrDeepSerializedValue,
                >(&raw mut deep_val);
            }
            if MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const obj),
                    context,
                    Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<13, 13>(
                        isolate,
                        rt::literal(b"embedder_one\0"),
                        NewStringType::Normal,
                    )),
                ),
                &raw mut marker,
            ) && Value::is_true(Local::<Value>::arrow(&raw const marker))
            {
                let mut arr = Array::make(isolate, 1);
                rt::scoped!(
                    UniquePtrDeepSerializedValue,
                    deep_val = {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, UniquePtrStringBuffer);
                        String16::construct_from_str(t.p(), c"embedder_node".as_ptr());
                        *t_2.p() = StringBuffer::create(to_string_view(t.live()));
                        make_unique_with_args_string_buffer::<Array>(t_2.live(), &raw mut arr)
                    }
                );
                return make_unique_with_args_2::<
                    *mut UniquePtrDeepSerializedValue,
                    DeepSerializationResult,
                    UniquePtrDeepSerializedValue,
                >(&raw mut deep_val);
            }
        }
        UniquePtrDeepSerializationResult::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializeEmbedderClientVtable {
    pub destroy: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub delete: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub run_message_loop_on_pause: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub run_message_loop_on_instrumentation_pause: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub run_if_waiting_for_debugger: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub mute_metrics: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub unmute_metrics: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub begin_user_gesture: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub end_user_gesture: unsafe fn(*mut DeepSerializeEmbedderClient),
    pub deep_serialize:
        unsafe fn(*mut DeepSerializeEmbedderClient, usize, i32, usize) -> UniquePtrDeepSerializationResult,
    pub value_subtype: unsafe fn(*mut DeepSerializeEmbedderClient, usize) -> UniquePtrStringBuffer,
    pub description_for_value_subtype:
        unsafe fn(*mut DeepSerializeEmbedderClient, usize, usize) -> UniquePtrStringBuffer,
    pub is_inspectable_heap_object: unsafe fn(*mut DeepSerializeEmbedderClient, usize) -> bool,
    pub ensure_default_context_in_group: unsafe fn(*mut DeepSerializeEmbedderClient, i32) -> Local<Context>,
    pub begin_ensure_all_contexts_in_group: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub end_ensure_all_contexts_in_group: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub install_additional_command_line_api: unsafe fn(*mut DeepSerializeEmbedderClient, usize, usize),
    pub console_api_message: unsafe fn(
        *mut DeepSerializeEmbedderClient,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub console_api_message_2: unsafe fn(
        *mut DeepSerializeEmbedderClient,
        i32,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memory_info: unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub console_time: unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize),
    pub console_time_end: unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize),
    pub console_time_stamp: unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize),
    pub console_time_stamp_with_args:
        unsafe fn(*mut DeepSerializeEmbedderClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub console_clear: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub current_time_ms: unsafe fn(*mut DeepSerializeEmbedderClient) -> f64,
    pub start_repeating_timer:
        unsafe fn(*mut DeepSerializeEmbedderClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancel_timer: unsafe fn(*mut DeepSerializeEmbedderClient, *mut rt::c_void),
    pub can_execute_scripts: unsafe fn(*mut DeepSerializeEmbedderClient, i32) -> bool,
    pub max_async_call_stack_depth_changed: unsafe fn(*mut DeepSerializeEmbedderClient, i32),
    pub resource_name_to_url: unsafe fn(*mut DeepSerializeEmbedderClient, *const StringView) -> UniquePtrStringBuffer,
    pub generate_unique_id: unsafe fn(*mut DeepSerializeEmbedderClient) -> isize,
    pub dispatch_error: unsafe fn(*mut DeepSerializeEmbedderClient, usize, usize, usize),
}

pub static DEEP_SERIALIZE_EMBEDDER_CLIENT_VTABLE: rt::Const<(rt::VTable<DeepSerializeEmbedderClientVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeepSerializeEmbedderClientVtable {
            destroy: DeepSerializeEmbedderClient::destroy,
            delete: |p0| unsafe {
                DeepSerializeEmbedderClient::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_pause(p0 as *mut V8InspectorClient, p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_instrumentation_pause(p0 as *mut V8InspectorClient, p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                V8InspectorClient::quit_message_loop_on_pause(p0 as *mut V8InspectorClient)
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe {
                V8InspectorClient::run_if_waiting_for_debugger(p0 as *mut V8InspectorClient, p1)
            },
            mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0 as *mut V8InspectorClient, p1) },
            unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0 as *mut V8InspectorClient, p1) },
            begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0 as *mut V8InspectorClient) },
            end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0 as *mut V8InspectorClient) },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                DeepSerializeEmbedderClient::deep_serialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe {
                V8InspectorClient::value_subtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                V8InspectorClient::description_for_value_subtype(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                V8InspectorClient::is_inspectable_heap_object(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                V8InspectorClient::ensure_default_context_in_group(p0 as *mut V8InspectorClient, p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::begin_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::end_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                V8InspectorClient::install_additional_command_line_api(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::console_api_message(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::console_api_message_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memory_info: |p0, p1, p2| unsafe {
                V8InspectorClient::memory_info(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_end(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(
                    p0 as *mut V8InspectorClient,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                )
            },
            console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0 as *mut V8InspectorClient, p1) },
            current_time_ms: |p0| unsafe { V8InspectorClient::current_time_ms(p0 as *mut V8InspectorClient) },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::start_repeating_timer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0 as *mut V8InspectorClient, p1) },
            can_execute_scripts: |p0, p1| unsafe {
                V8InspectorClient::can_execute_scripts(p0 as *mut V8InspectorClient, p1)
            },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                V8InspectorClient::max_async_call_stack_depth_changed(p0 as *mut V8InspectorClient, p1)
            },
            resource_name_to_url: |p0, p1| unsafe {
                V8InspectorClient::resource_name_to_url(p0 as *mut V8InspectorClient, p1)
            },
            generate_unique_id: |p0| unsafe { V8InspectorClient::generate_unique_id(p0 as *mut V8InspectorClient) },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtypeDescriptionClient {
    pub base: V8InspectorClient,
    pub description_calls: i32,
}

impl SubtypeDescriptionClient {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorClient::new(), description_calls: 0 };
        this.base.vptr = &raw const SUBTYPE_DESCRIPTION_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { V8InspectorClient::destroy(this as *mut V8InspectorClient); }

    #[inline]
    pub unsafe fn value_subtype(this: *mut Self, value: Local<Value>) -> UniquePtrStringBuffer {
        if Value::is_object(Local::<Value>::arrow(&raw const value))
            && !Value::is_array(Local::<Value>::arrow(&raw const value))
            && !Value::is_map(Local::<Value>::arrow(&raw const value))
        {
            return {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"node".as_ptr());
                StringBuffer::create(to_string_view(t.live()))
            };
        }
        UniquePtrStringBuffer::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn description_for_value_subtype(
        this: *mut Self,
        p1: Local<Context>,
        p2: Local<Value>,
    ) -> UniquePtrStringBuffer {
        (*this).description_calls = (*this).description_calls.wrapping_add(1);
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"node_desc".as_ptr());
            StringBuffer::create(to_string_view(t.live()))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtypeDescriptionClientVtable {
    pub destroy: unsafe fn(*mut SubtypeDescriptionClient),
    pub delete: unsafe fn(*mut SubtypeDescriptionClient),
    pub run_message_loop_on_pause: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub run_message_loop_on_instrumentation_pause: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut SubtypeDescriptionClient),
    pub run_if_waiting_for_debugger: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub mute_metrics: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub unmute_metrics: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub begin_user_gesture: unsafe fn(*mut SubtypeDescriptionClient),
    pub end_user_gesture: unsafe fn(*mut SubtypeDescriptionClient),
    pub deep_serialize: unsafe fn(*mut SubtypeDescriptionClient, usize, i32, usize) -> UniquePtrDeepSerializationResult,
    pub value_subtype: unsafe fn(*mut SubtypeDescriptionClient, usize) -> UniquePtrStringBuffer,
    pub description_for_value_subtype: unsafe fn(*mut SubtypeDescriptionClient, usize, usize) -> UniquePtrStringBuffer,
    pub is_inspectable_heap_object: unsafe fn(*mut SubtypeDescriptionClient, usize) -> bool,
    pub ensure_default_context_in_group: unsafe fn(*mut SubtypeDescriptionClient, i32) -> Local<Context>,
    pub begin_ensure_all_contexts_in_group: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub end_ensure_all_contexts_in_group: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub install_additional_command_line_api: unsafe fn(*mut SubtypeDescriptionClient, usize, usize),
    pub console_api_message: unsafe fn(
        *mut SubtypeDescriptionClient,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub console_api_message_2: unsafe fn(
        *mut SubtypeDescriptionClient,
        i32,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memory_info: unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub console_time: unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize),
    pub console_time_end: unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize),
    pub console_time_stamp: unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize),
    pub console_time_stamp_with_args:
        unsafe fn(*mut SubtypeDescriptionClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub console_clear: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub current_time_ms: unsafe fn(*mut SubtypeDescriptionClient) -> f64,
    pub start_repeating_timer:
        unsafe fn(*mut SubtypeDescriptionClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancel_timer: unsafe fn(*mut SubtypeDescriptionClient, *mut rt::c_void),
    pub can_execute_scripts: unsafe fn(*mut SubtypeDescriptionClient, i32) -> bool,
    pub max_async_call_stack_depth_changed: unsafe fn(*mut SubtypeDescriptionClient, i32),
    pub resource_name_to_url: unsafe fn(*mut SubtypeDescriptionClient, *const StringView) -> UniquePtrStringBuffer,
    pub generate_unique_id: unsafe fn(*mut SubtypeDescriptionClient) -> isize,
    pub dispatch_error: unsafe fn(*mut SubtypeDescriptionClient, usize, usize, usize),
}

pub static SUBTYPE_DESCRIPTION_CLIENT_VTABLE: rt::Const<(rt::VTable<SubtypeDescriptionClientVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SubtypeDescriptionClientVtable {
            destroy: SubtypeDescriptionClient::destroy,
            delete: |p0| unsafe {
                SubtypeDescriptionClient::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_pause(p0 as *mut V8InspectorClient, p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_instrumentation_pause(p0 as *mut V8InspectorClient, p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                V8InspectorClient::quit_message_loop_on_pause(p0 as *mut V8InspectorClient)
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe {
                V8InspectorClient::run_if_waiting_for_debugger(p0 as *mut V8InspectorClient, p1)
            },
            mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0 as *mut V8InspectorClient, p1) },
            unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0 as *mut V8InspectorClient, p1) },
            begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0 as *mut V8InspectorClient) },
            end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0 as *mut V8InspectorClient) },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deep_serialize(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            value_subtype: |p0, p1| unsafe { SubtypeDescriptionClient::value_subtype(p0, rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                SubtypeDescriptionClient::description_for_value_subtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                V8InspectorClient::is_inspectable_heap_object(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                V8InspectorClient::ensure_default_context_in_group(p0 as *mut V8InspectorClient, p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::begin_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::end_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                V8InspectorClient::install_additional_command_line_api(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::console_api_message(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::console_api_message_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memory_info: |p0, p1, p2| unsafe {
                V8InspectorClient::memory_info(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_end(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(
                    p0 as *mut V8InspectorClient,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                )
            },
            console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0 as *mut V8InspectorClient, p1) },
            current_time_ms: |p0| unsafe { V8InspectorClient::current_time_ms(p0 as *mut V8InspectorClient) },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::start_repeating_timer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0 as *mut V8InspectorClient, p1) },
            can_execute_scripts: |p0, p1| unsafe {
                V8InspectorClient::can_execute_scripts(p0 as *mut V8InspectorClient, p1)
            },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                V8InspectorClient::max_async_call_stack_depth_changed(p0 as *mut V8InspectorClient, p1)
            },
            resource_name_to_url: |p0, p1| unsafe {
                V8InspectorClient::resource_name_to_url(p0 as *mut V8InspectorClient, p1)
            },
            generate_unique_id: |p0| unsafe { V8InspectorClient::generate_unique_id(p0 as *mut V8InspectorClient) },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OOMTestChannel {
    pub base: V8InspectorChannel,
    pub response: String16,
}

impl OOMTestChannel {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut V8InspectorChannel) = V8InspectorChannel::new();
        (*this).base.vptr = &raw const OOM_TEST_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).response);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const OOM_TEST_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        String16::destroy(&raw mut (*this).response);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        {
            let mut t = rt::room!(StringView);
            rt::temp!(t_2, String16);
            to_string16(t_2.p(), {
                let object = message.arrow() as *const StringBuffer;
                t = ((**(object as *const *const StringBufferVtable)).string)(object);
                &raw const t
            });
            String16::assign_move(&raw mut (*this).response, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OOMTestChannelVtable {
    pub destroy: unsafe fn(*mut OOMTestChannel),
    pub delete: unsafe fn(*mut OOMTestChannel),
    pub send_response: unsafe fn(*mut OOMTestChannel, i32, usize),
    pub send_notification: unsafe fn(*mut OOMTestChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut OOMTestChannel),
}

impl rt::Destroy for OOMTestChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut OOMTestChannel) { OOMTestChannel::destroy(this) }
}

pub static OOM_TEST_CHANNEL_VTABLE: rt::Const<(rt::VTable<OOMTestChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OOMTestChannelVtable {
        destroy: OOMTestChannel::destroy,
        delete: |p0| unsafe {
            OOMTestChannel::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_response: |p0, p1, p2| unsafe { OOMTestChannel::send_response(p0, p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { OOMTestChannel::send_notification(p0, rt::same_bytes(p1)) },
        flush_protocol_notifications: OOMTestChannel::flush_protocol_notifications,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestRegressDeepSerializeBudgetTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestRegressDeepSerializeBudgetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = DeepSerializeEmbedderClient::new();
        rt::scoped!(
            UniquePtrV8Inspector,
            inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient)
        );
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::object!(channel = OOMTestChannel::construct());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        let mut command = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"[{embedder_marker: true}, 'x'.repeat(".as_ptr(), {
                to_string(t.p(), String::MAX_LENGTH);
                t.live()
            });
            add_move_str(&raw mut command, t_2.live(), c")]\", \"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".as_ptr());
        }
        let _command = rt::guard(&raw mut command);
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), <basic_string<i8>>::c_str(&raw const command));
                    t.live()
                }),
                StringView::new(),
            );
        }
        let _cmp: bool = {
            rt::temp!(t, String16);
            let mut t_2 = rt::room!(StringView);
            rt::temp!(t_3, String16);
            to_string16(t_3.p(), {
                String16::construct_from_str(t.p(), c"Object is too large".as_ptr());
                t_2 = to_string_view(t.live());
                &raw const t_2
            });
            cmp_ne_impl_usize(String16::find(&raw const (*channel).response, t_3.live(), 0), String16::NOT_FOUND)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"channel.response_.find(toString16(toStringView(\"Object is too large\"))) != String16::kNotFound"
        );
    }
}

pub static INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_BUDGET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_regress_deep_serialize_budget_test_test_info() {
    *INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_BUDGET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestRegressDeepSerializeBudgetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegressDeepSerializeBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                588,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                588,
            ),
            UniquePtrInspectorTestRegressDeepSerializeBudgetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestRegressDeepSerializeBudgetTest>>(TestFactoryImplVtable::<InspectorTestRegressDeepSerializeBudgetTest>::new_inspector_test_regress_deep_serialize_budget_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestRegressDeepSerializeBudgetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_BUDGET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestRegressDeepSerializeBudgetTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestRegressDeepSerializeBudgetTest),
    pub delete: unsafe fn(*mut InspectorTestRegressDeepSerializeBudgetTest),
    pub set_up: unsafe fn(*mut InspectorTestRegressDeepSerializeBudgetTest),
    pub tear_down: unsafe fn(*mut InspectorTestRegressDeepSerializeBudgetTest),
    pub test_body: unsafe fn(*mut InspectorTestRegressDeepSerializeBudgetTest),
    pub setup: unsafe fn(*mut InspectorTestRegressDeepSerializeBudgetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_BUDGET_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestRegressDeepSerializeBudgetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestRegressDeepSerializeBudgetTestVtable {
        destroy: InspectorTestRegressDeepSerializeBudgetTest::destroy,
        delete: |p0| unsafe {
            InspectorTestRegressDeepSerializeBudgetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestRegressDeepSerializeBudgetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestRegressDeepSerializeValuesBudgetTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestRegressDeepSerializeValuesBudgetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = DeepSerializeEmbedderClient::new();
        rt::scoped!(
            UniquePtrV8Inspector,
            inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient)
        );
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(expressions, VectorStringAllocator);
        {
            rt::temp!(t, [basic_string<i8>; 4]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(
                a,
                c"[new Array(1), {embedder_exceed: true}]".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_with_s(
                a.add(1),
                c"[{a: 1}, {embedder_exceed: true}]".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_with_s(
                a.add(2),
                c"[new Map([[1, 1]]), {embedder_exceed: true}]".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_with_s(
                a.add(3),
                c"[{embedder_one: true}, new Array(10000000)]".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                expressions,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 4 },
            );
        }
        let _expressions = rt::guard(expressions);
        for expr in rt::each(VectorStringAllocator::begin(expressions).__i, VectorStringAllocator::end(expressions).__i)
        {
            rt::object!(channel = OOMTestChannel::construct());
            rt::scoped!(
                UniquePtrV8InspectorSession,
                session = {
                    rt::temp!(t, String16);
                    let object_2 = inspector.arrow();
                    V8InspectorImpl::connect(
                        object_2 as *mut V8InspectorImpl,
                        1,
                        channel as *mut V8InspectorChannel,
                        to_string_view({
                            String16::construct_from_str(t.p(), c"{}".as_ptr());
                            t.live()
                        }),
                        ClientTrustLevel::FullyTrusted,
                        SessionPauseState::NotWaitingForDebugger,
                    )
                }
            );
            let mut command = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str(
                    t.p(),
                    c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"".as_ptr(),
                    expr,
                );
                add_move_str(&raw mut command, t.live(), c"\", \"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".as_ptr());
            }
            let _command = rt::guard(&raw mut command);
            {
                rt::temp!(t, String16);
                let object_2 = session.arrow();
                V8InspectorSessionImpl::dispatch_protocol_message(
                    object_2 as *mut V8InspectorSessionImpl,
                    to_string_view({
                        String16::construct_from_str(t.p(), <basic_string<i8>>::c_str(&raw const command));
                        t.live()
                    }),
                    StringView::new(),
                );
            }
            let _cmp: bool = {
                rt::temp!(t, String16);
                let mut t_2 = rt::room!(StringView);
                rt::temp!(t_3, String16);
                to_string16(t_3.p(), {
                    String16::construct_from_str(t.p(), c"Object is too large".as_ptr());
                    t_2 = to_string_view(t.live());
                    &raw const t_2
                });
                cmp_ne_impl_usize(String16::find(&raw const (*channel).response, t_3.live(), 0), String16::NOT_FOUND)
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"channel.response_.find(toString16(toStringView(\"Object is too large\"))) != String16::kNotFound"
            );
        }
    }
}

pub static INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_VALUES_BUDGET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_regress_deep_serialize_values_budget_test_test_info() {
    *INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_VALUES_BUDGET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestRegressDeepSerializeValuesBudgetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegressDeepSerializeValuesBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                619,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                619,
            ),
            UniquePtrInspectorTestRegressDeepSerializeValuesBudgetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestRegressDeepSerializeValuesBudgetTest>>(TestFactoryImplVtable::<InspectorTestRegressDeepSerializeValuesBudgetTest>::new_inspector_test_regress_deep_serialize_values_budget_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestRegressDeepSerializeValuesBudgetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_VALUES_BUDGET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestRegressDeepSerializeValuesBudgetTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestRegressDeepSerializeValuesBudgetTest),
    pub delete: unsafe fn(*mut InspectorTestRegressDeepSerializeValuesBudgetTest),
    pub set_up: unsafe fn(*mut InspectorTestRegressDeepSerializeValuesBudgetTest),
    pub tear_down: unsafe fn(*mut InspectorTestRegressDeepSerializeValuesBudgetTest),
    pub test_body: unsafe fn(*mut InspectorTestRegressDeepSerializeValuesBudgetTest),
    pub setup: unsafe fn(*mut InspectorTestRegressDeepSerializeValuesBudgetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_VALUES_BUDGET_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestRegressDeepSerializeValuesBudgetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestRegressDeepSerializeValuesBudgetTestVtable {
        destroy: InspectorTestRegressDeepSerializeValuesBudgetTest::destroy,
        delete: |p0| unsafe {
            InspectorTestRegressDeepSerializeValuesBudgetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestRegressDeepSerializeValuesBudgetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = SubtypeDescriptionClient::new();
        rt::scoped!(
            UniquePtrV8Inspector,
            inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient)
        );
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::object!(channel = OOMTestChannel::construct());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        rt::object!(basic_string<i8>, command = <basic_string<i8>>::construct_with_s(c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"const x = {}; [x, x, {a: x}, new Map([[x, x]])]\",\"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".as_ptr(), rt::zeroed!(allocator<i8>)));
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), <basic_string<i8>>::c_str(command));
                    t.live()
                }),
                StringView::new(),
            );
        }
        check_eq!(client.description_calls, 0, c"client.description_calls_ == 0");
    }
}

pub static INSPECTOR_TEST_DEEP_SERIALIZE_DOES_NOT_DESCRIBE_CHILD_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_deep_serialize_does_not_describe_child_objects_test_test_info() {
    *INSPECTOR_TEST_DEEP_SERIALIZE_DOES_NOT_DESCRIBE_CHILD_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestDeepSerializeDoesNotDescribeChildObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeepSerializeDoesNotDescribeChildObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                657,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                657,
            ),
            UniquePtrInspectorTestDeepSerializeDoesNotDescribeChildObjectsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest>,
                >(TestFactoryImplVtable::<
                    InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest,
                >::new_inspector_test_deep_serialize_does_not_describe_child_objects_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_DEEP_SERIALIZE_DOES_NOT_DESCRIBE_CHILD_OBJECTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestDeepSerializeDoesNotDescribeChildObjectsTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest),
    pub delete: unsafe fn(*mut InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest),
    pub set_up: unsafe fn(*mut InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest),
    pub tear_down: unsafe fn(*mut InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest),
    pub test_body: unsafe fn(*mut InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest),
    pub setup:
        unsafe fn(*mut InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_DEEP_SERIALIZE_DOES_NOT_DESCRIBE_CHILD_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestDeepSerializeDoesNotDescribeChildObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestDeepSerializeDoesNotDescribeChildObjectsTestVtable {
        destroy: InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest::destroy,
        delete: |p0| unsafe {
            InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoConsoleAPIForUntrustedClientTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestNoConsoleAPIForUntrustedClientTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::object!(channel = TestChannel::construct());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            trusted_session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"\"value\":42".as_ptr());
            String16::assign_move(&raw mut (*channel).expected_response_matcher, t.live());
        }
        {
            rt::temp!(t, String16);
            let object_2 = trusted_session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), TEST_BODY_COMMAND.p() as *const i8);
                    t.live()
                }),
                StringView::new(),
            );
        }
        rt::scoped!(
            UniquePtrV8InspectorSession,
            untrusted_session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::Untrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"\"className\":\"ReferenceError\"".as_ptr());
            String16::assign_move(&raw mut (*channel).expected_response_matcher, t.live());
        }
        {
            rt::temp!(t, String16);
            let object_2 = untrusted_session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), TEST_BODY_COMMAND.p() as *const i8);
                    t.live()
                }),
                StringView::new(),
            );
        }
    }
}

pub static INSPECTOR_TEST_NO_CONSOLE_API_FOR_UNTRUSTED_CLIENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_console_api_for_untrusted_client_test_test_info() {
    *INSPECTOR_TEST_NO_CONSOLE_API_FOR_UNTRUSTED_CLIENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestNoConsoleAPIForUntrustedClientTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoConsoleAPIForUntrustedClient".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                683,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                683,
            ),
            UniquePtrInspectorTestNoConsoleAPIForUntrustedClientTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestNoConsoleAPIForUntrustedClientTest>>(TestFactoryImplVtable::<InspectorTestNoConsoleAPIForUntrustedClientTest>::new_inspector_test_no_console_api_for_untrusted_client_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_COMMAND: rt::Const<[i8; 165]> = rt::Const::new(rt::chars(b"{\n    \"id\": 1,\n    \"method\": \"Runtime.evaluate\",\n    \"params\": {\n      \"expression\": \"$0 || 42\",\n      \"contextId\": 1,\n      \"includeCommandLineAPI\": true\n    }\n  }"));

impl InspectorTestNoConsoleAPIForUntrustedClientTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_NO_CONSOLE_API_FOR_UNTRUSTED_CLIENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoConsoleAPIForUntrustedClientTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestNoConsoleAPIForUntrustedClientTest),
    pub delete: unsafe fn(*mut InspectorTestNoConsoleAPIForUntrustedClientTest),
    pub set_up: unsafe fn(*mut InspectorTestNoConsoleAPIForUntrustedClientTest),
    pub tear_down: unsafe fn(*mut InspectorTestNoConsoleAPIForUntrustedClientTest),
    pub test_body: unsafe fn(*mut InspectorTestNoConsoleAPIForUntrustedClientTest),
    pub setup: unsafe fn(*mut InspectorTestNoConsoleAPIForUntrustedClientTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_NO_CONSOLE_API_FOR_UNTRUSTED_CLIENT_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestNoConsoleAPIForUntrustedClientTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestNoConsoleAPIForUntrustedClientTestVtable {
        destroy: InspectorTestNoConsoleAPIForUntrustedClientTest::destroy,
        delete: |p0| unsafe {
            InspectorTestNoConsoleAPIForUntrustedClientTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestNoConsoleAPIForUntrustedClientTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestCanHandleMalformedCborMessageTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestCanHandleMalformedCborMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::object!(channel = TestChannel::construct());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            trusted_session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"\"value\":42".as_ptr());
            String16::assign_move(&raw mut (*channel).expected_response_matcher, t.live());
        }
        let object_2 = trusted_session.arrow();
        V8InspectorSessionImpl::dispatch_protocol_message(
            object_2 as *mut V8InspectorSessionImpl,
            StringView::with_characters(
                INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_BODY_COMMAND.p() as *const u8,
                size_of::<[u8; 7]>(),
            ),
            StringView::new(),
        );
    }
}

pub static INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_can_handle_malformed_cbor_message_test_test_info() {
    *INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestCanHandleMalformedCborMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanHandleMalformedCborMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                715,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                715,
            ),
            UniquePtrInspectorTestCanHandleMalformedCborMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestCanHandleMalformedCborMessageTest>>(TestFactoryImplVtable::<InspectorTestCanHandleMalformedCborMessageTest>::new_inspector_test_can_handle_malformed_cbor_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_BODY_COMMAND: rt::Const<[u8; 7]> =
    rt::Const::new([0xD8, 0x5A, 0, 0xBA, 0xDB, 0xEE, 0xF0]);

impl InspectorTestCanHandleMalformedCborMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestCanHandleMalformedCborMessageTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestCanHandleMalformedCborMessageTest),
    pub delete: unsafe fn(*mut InspectorTestCanHandleMalformedCborMessageTest),
    pub set_up: unsafe fn(*mut InspectorTestCanHandleMalformedCborMessageTest),
    pub tear_down: unsafe fn(*mut InspectorTestCanHandleMalformedCborMessageTest),
    pub test_body: unsafe fn(*mut InspectorTestCanHandleMalformedCborMessageTest),
    pub setup: unsafe fn(*mut InspectorTestCanHandleMalformedCborMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestCanHandleMalformedCborMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestCanHandleMalformedCborMessageTestVtable {
        destroy: InspectorTestCanHandleMalformedCborMessageTest::destroy,
        delete: |p0| unsafe {
            InspectorTestCanHandleMalformedCborMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestCanHandleMalformedCborMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestEvaluateTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestEvaluateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::object!(channel = TestChannel::construct());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            trusted_session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        let result: EvaluateResult = {
            rt::temp!(t, String16);
            let object_2 = trusted_session.arrow();
            V8InspectorSessionImpl::evaluate(
                object_2 as *mut V8InspectorSessionImpl,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                to_string_view({
                    String16::construct_from_str(t.p(), c"21 + 21".as_ptr());
                    t.live()
                }),
                false,
            )
        };
        let _cmp = cmp_eq_impl_result_type(result.type_, EvaluateResultResultType::Success);
        rt::check!(
            _cmp,
            v8_fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kSuccess"
        );
        let _cmp = cmp_eq_impl_i32(
            Maybe::<isize>::from_just_mut(&mut Value::integer_value(
                Local::<Value>::arrow(&raw const result.value),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )),
            42,
        );
        rt::check!(_cmp, v8_fatal, c"result.value->IntegerValue(v8_context()).FromJust() == 42");
        let result: EvaluateResult = {
            rt::temp!(t, String16);
            let object_2 = trusted_session.arrow();
            V8InspectorSessionImpl::evaluate(
                object_2 as *mut V8InspectorSessionImpl,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                to_string_view({
                    String16::construct_from_str(t.p(), c"throw new Error('foo')".as_ptr());
                    t.live()
                }),
                false,
            )
        };
        let _cmp = cmp_eq_impl_result_type(result.type_, EvaluateResultResultType::Exception);
        rt::check!(
            _cmp,
            v8_fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult:: ResultType::kException"
        );
        check!(
            Value::is_native_error(Local::<Value>::arrow(&raw const result.value)),
            c"result.value->IsNativeError()"
        );
        // Unknown context.
        let ctx = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let result: EvaluateResult = {
            rt::temp!(t, String16);
            let object_2 = trusted_session.arrow();
            V8InspectorSessionImpl::evaluate(
                object_2 as *mut V8InspectorSessionImpl,
                ctx,
                to_string_view({
                    String16::construct_from_str(t.p(), c"21 + 21".as_ptr());
                    t.live()
                }),
                false,
            )
        };
        let _cmp = cmp_eq_impl_result_type(result.type_, EvaluateResultResultType::NotRun);
        rt::check!(
            _cmp,
            v8_fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kNotRun"
        );
        // command_line API
        let result: EvaluateResult = {
            rt::temp!(t, String16);
            let object_2 = trusted_session.arrow();
            V8InspectorSessionImpl::evaluate(
                object_2 as *mut V8InspectorSessionImpl,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                to_string_view({
                    String16::construct_from_str(t.p(), c"debug(console.log)".as_ptr());
                    t.live()
                }),
                /* includeCommandLineAPI= */ true,
            )
        };
        let _cmp = cmp_eq_impl_result_type(result.type_, EvaluateResultResultType::Success);
        rt::check!(
            _cmp,
            v8_fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kSuccess"
        );
        check!(Value::is_undefined(Local::<Value>::arrow(&raw const result.value)), c"result.value->IsUndefined()");
    }
}

pub static INSPECTOR_TEST_EVALUATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_evaluate_test_test_info() {
    *INSPECTOR_TEST_EVALUATE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrInspectorTestEvaluateTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Evaluate".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_test_with_context(),
                SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                    c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                    735,
                ),
                SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                    c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                    735,
                ),
                UniquePtrInspectorTestEvaluateTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestEvaluateTest>>(
                        TestFactoryImplVtable::<InspectorTestEvaluateTest>::new_inspector_test_evaluate_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl InspectorTestEvaluateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const INSPECTOR_TEST_EVALUATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestEvaluateTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestEvaluateTest),
    pub delete: unsafe fn(*mut InspectorTestEvaluateTest),
    pub set_up: unsafe fn(*mut InspectorTestEvaluateTest),
    pub tear_down: unsafe fn(*mut InspectorTestEvaluateTest),
    pub test_body: unsafe fn(*mut InspectorTestEvaluateTest),
    pub setup: unsafe fn(*mut InspectorTestEvaluateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_EVALUATE_TEST_VTABLE: rt::Const<(rt::VTable<InspectorTestEvaluateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectorTestEvaluateTestVtable {
            destroy: InspectorTestEvaluateTest::destroy,
            delete: |p0| unsafe {
                InspectorTestEvaluateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: InspectorTestEvaluateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Regression test for crbug.com/323813642.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoInterruptWhileBuildingConsoleMessagesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestNoInterruptWhileBuildingConsoleMessagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let p = rt::operator_new(size_of::<V8InspectorImpl>()) as *mut V8InspectorImpl;
        V8InspectorImpl::construct(p, isolate, &raw mut default_client);
        rt::scoped!(UniquePtrV8InspectorImpl, inspector = UniquePtrV8InspectorImpl::with_p(p));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object, &raw const context_info);
        rt::object!(channel = TestChannel::construct());
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        {
            rt::temp!(t, DispatchResponse);
            let object_2 = V8InspectorSessionImpl::runtime_agent(session.get() as *mut V8InspectorSessionImpl);
            V8RuntimeAgentImpl::enable(t.p(), object_2);
            t.live();
        }
        let mut recorder = InspectorTestNoInterruptWhileBuildingConsoleMessagesTestTestBodyInterruptRecorder::new();
        Isolate::request_interrupt(
            isolate,
            Some(InspectorTestNoInterruptWhileBuildingConsoleMessagesTestTestBodyInterruptRecorder::handler),
            &raw mut recorder as *mut rt::c_void,
        );
        let error = Exception::error(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"custom error".as_ptr()), Local::<Value>::new());
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            let object_2 = inspector.arrow();
            V8InspectorImpl::exception_thrown(
                object_2,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                to_string_view({
                    String16::construct_from_str(t.p(), c"message".as_ptr());
                    t.live()
                }),
                error,
                to_string_view({
                    String16::construct_from_str(t_2.p(), c"detailed message".as_ptr());
                    t_2.live()
                }),
                to_string_view({
                    String16::construct_from_str(t_3.p(), c"https://example.com/script.js".as_ptr());
                    t_3.live()
                }),
                42,
                21,
                UniquePtrV8StackTrace::new(),
                0,
            );
        }
        check!(!recorder.was_invoked, c"!recorder.WasInvoked");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"0".as_ptr(),
        );
        check!(recorder.was_invoked, c"recorder.WasInvoked");
    }
}

pub static INSPECTOR_TEST_NO_INTERRUPT_WHILE_BUILDING_CONSOLE_MESSAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_interrupt_while_building_console_messages_test_test_info() {
    *INSPECTOR_TEST_NO_INTERRUPT_WHILE_BUILDING_CONSOLE_MESSAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestNoInterruptWhileBuildingConsoleMessagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoInterruptWhileBuildingConsoleMessages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                786,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                786,
            ),
            UniquePtrInspectorTestNoInterruptWhileBuildingConsoleMessagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestNoInterruptWhileBuildingConsoleMessagesTest>>(TestFactoryImplVtable::<InspectorTestNoInterruptWhileBuildingConsoleMessagesTest>::new_inspector_test_no_interrupt_while_building_console_messages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoInterruptWhileBuildingConsoleMessagesTestTestBodyInterruptRecorder {
    pub was_invoked: bool,
}

impl InspectorTestNoInterruptWhileBuildingConsoleMessagesTestTestBodyInterruptRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { was_invoked: false } }

    #[inline]
    pub unsafe fn handler(isolate: *mut Isolate, data: *mut rt::c_void) { (*(data as *mut Self)).was_invoked = true; }
}

impl InspectorTestNoInterruptWhileBuildingConsoleMessagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_NO_INTERRUPT_WHILE_BUILDING_CONSOLE_MESSAGES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for crbug.com/323813642.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoInterruptWhileBuildingConsoleMessagesTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestNoInterruptWhileBuildingConsoleMessagesTest),
    pub delete: unsafe fn(*mut InspectorTestNoInterruptWhileBuildingConsoleMessagesTest),
    pub set_up: unsafe fn(*mut InspectorTestNoInterruptWhileBuildingConsoleMessagesTest),
    pub tear_down: unsafe fn(*mut InspectorTestNoInterruptWhileBuildingConsoleMessagesTest),
    pub test_body: unsafe fn(*mut InspectorTestNoInterruptWhileBuildingConsoleMessagesTest),
    pub setup:
        unsafe fn(*mut InspectorTestNoInterruptWhileBuildingConsoleMessagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_NO_INTERRUPT_WHILE_BUILDING_CONSOLE_MESSAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestNoInterruptWhileBuildingConsoleMessagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestNoInterruptWhileBuildingConsoleMessagesTestVtable {
        destroy: InspectorTestNoInterruptWhileBuildingConsoleMessagesTest::destroy,
        delete: |p0| unsafe {
            InspectorTestNoInterruptWhileBuildingConsoleMessagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestNoInterruptWhileBuildingConsoleMessagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UAFTriggerChannel {
    pub base: V8InspectorChannel,
    pub m_isolate: *mut Isolate,
    pub m_inspector: *mut V8Inspector,
    pub m_context_group_id: i32,
    pub m_context: Global<Context>,
    pub m_target_notification: basic_string<i8>,
    pub m_trigger_count: i32,
    pub m_console_api_called: bool,
}

impl UAFTriggerChannel {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        inspector: *mut V8Inspector,
        context_group_id: i32,
        context: Local<Context>,
        target_notification: *const basic_string<i8>,
    ) {
        *(this as *mut V8InspectorChannel) = V8InspectorChannel::new();
        (*this).base.vptr = &raw const UAF_TRIGGER_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_isolate = isolate;
        (*this).m_inspector = inspector;
        (*this).m_context_group_id = context_group_id;
        (*this).m_context = Global::<Context>::with_isolate(isolate, context);
        <basic_string<i8>>::construct_copy(&raw mut (*this).m_target_notification, target_notification);
        (*this).m_trigger_count = 0;
        (*this).m_console_api_called = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const UAF_TRIGGER_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).m_target_notification);
        Global::<Context>::destroy(&raw mut (*this).m_context);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        rt::local!(message_str, String16);
        let object = message.arrow() as *const StringBuffer;
        to_string16(message_str, &((**(object as *const *const StringBufferVtable)).string)(object));
        let _message_str = rt::guard(message_str);
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"Runtime.consoleAPICalled".as_ptr());
            String16::find(message_str, t.live(), 0) != String16::NOT_FOUND
        } {
            (*this).m_console_api_called = true;
        }
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), <basic_string<i8>>::c_str(&raw const (*this).m_target_notification));
            String16::find(message_str, t.live(), 0) != String16::NOT_FOUND
        } {
            (*this).m_trigger_count = (*this).m_trigger_count.wrapping_add(1);
            V8InspectorImpl::reset_context_group(
                (*this).m_inspector as *mut V8InspectorImpl,
                (*this).m_context_group_id,
            );
            // Recreate storage using public exceptionThrown API.
            // This avoids depending on internal non-exported V8InspectorImpl methods.
            let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
            let context = PersistentBase::<Context>::get(&raw const (*this).m_context.base, (*this).m_isolate);
            rt::object!(context_scope = ContextScope::construct(context));
            let error = Exception::error(
                MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    (*this).m_isolate,
                    c"dummy".as_ptr(),
                    NewStringType::Normal,
                    -1,
                )),
                Local::<Value>::new(),
            );
            let dummy_str: *const i8 = c"dummy".as_ptr();
            let dummy_view = StringView::with_characters(dummy_str as *const u8, rt::strlen(dummy_str));
            V8InspectorImpl::exception_thrown(
                (*this).m_inspector as *mut V8InspectorImpl,
                context,
                dummy_view,
                error,
                dummy_view,
                dummy_view,
                0,
                0,
                UniquePtrV8StackTrace::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                0,
            );
        }
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}

    /// triggerCount() tracks how many times the target notification was
    /// intercepted. Asserting that triggerCount() == 1 in the tests serves a dual
    /// purpose:
    /// 1. Verifies Activation: Confirms the UAF sequence (reset and recreate)
    ///    successfully ran, preventing false positives.
    /// 2. Verifies Early Termination: In loop tests (Test 1 & 2), confirms that
    ///    the loop successfully aborted after the first message and did not
    ///    process subsequent queued messages (which would trigger a second count).
    #[inline]
    pub unsafe fn trigger_count(this: *const Self) -> i32 { (*this).m_trigger_count }

    #[inline]
    pub unsafe fn console_api_called(this: *const Self) -> bool { (*this).m_console_api_called }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UAFTriggerChannelVtable {
    pub destroy: unsafe fn(*mut UAFTriggerChannel),
    pub delete: unsafe fn(*mut UAFTriggerChannel),
    pub send_response: unsafe fn(*mut UAFTriggerChannel, i32, usize),
    pub send_notification: unsafe fn(*mut UAFTriggerChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut UAFTriggerChannel),
}

impl rt::Destroy for UAFTriggerChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UAFTriggerChannel) { UAFTriggerChannel::destroy(this) }
}

pub static UAF_TRIGGER_CHANNEL_VTABLE: rt::Const<(rt::VTable<UAFTriggerChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UAFTriggerChannelVtable {
            destroy: UAFTriggerChannel::destroy,
            delete: |p0| unsafe {
                UAFTriggerChannel::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe { UAFTriggerChannel::send_response(p0, p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { UAFTriggerChannel::send_notification(p0, rt::same_bytes(p1)) },
            flush_protocol_notifications: UAFTriggerChannel::flush_protocol_notifications,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, UAFTriggerChannel);
        {
            rt::temp!(t, basic_string<i8>);
            UAFTriggerChannel::construct(
                channel,
                isolate,
                inspector.get(),
                1,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Runtime.consoleAPICalled".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        let _channel = rt::guard(channel);
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        // Log messages to accumulate them in storage while Runtime agent is disabled.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"console.log(1); console.log(2);".as_ptr(),
        );
        // Enable Runtime agent, which will trigger reporting of accumulated messages.
        // The first message will trigger UAFTriggerChannel::sendNotification,
        // which will reset the context group and destroy the storage.
        // The loop in V8RuntimeAgentImpl::enable should safely break.
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), ENABLE_COMMAND.p() as *const i8);
                    t.live()
                }),
                StringView::new(),
            );
        }
        // Verify that we only received one notification (for the first message)
        // and did not crash due to UAF on the second message.
        check_eq!(UAFTriggerChannel::trigger_count(channel), 1, c"channel.triggerCount() == 1");
    }
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_MESSAGE_REPORTING_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_uaf_when_resetting_context_group_during_message_reporting_test_test_info() {
    *INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_MESSAGE_REPORTING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoUAFWhenResettingContextGroupDuringMessageReporting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                891,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                891,
            ),
            UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest>>(TestFactoryImplVtable::<InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest>::new_inspector_test_no_uaf_when_resetting_context_group_during_message_reporting_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Enable Runtime agent, which will trigger reporting of accumulated messages.
/// The first message will trigger UAFTriggerChannel::sendNotification,
/// which will reset the context group and destroy the storage.
/// The loop in V8RuntimeAgentImpl::enable should safely break.
pub static ENABLE_COMMAND: rt::Const<[i8; 50]> =
    rt::Const::new(rt::chars(b"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }"));

impl InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_MESSAGE_REPORTING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest),
    pub delete: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest),
    pub set_up: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest),
    pub tear_down: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest),
    pub test_body: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest),
    pub setup: unsafe fn(
        *mut InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_MESSAGE_REPORTING_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTestVtable {
        destroy: InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest::destroy,
        delete: |p0| unsafe {
            InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, UAFTriggerChannel);
        {
            rt::temp!(t, basic_string<i8>);
            UAFTriggerChannel::construct(
                channel,
                isolate,
                inspector.get(),
                1,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Console.messageAdded".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        let _channel = rt::guard(channel);
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        // Log messages to accumulate them in storage while Console agent is disabled.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"console.log(1); console.log(2);".as_ptr(),
        );
        // Enable Console agent, which will trigger reporting of accumulated messages.
        // The first message will trigger UAFTriggerChannel::sendNotification, which
        // will reset the context group and destroy the storage. The loop in
        // V8ConsoleAgentImpl::reportAllMessages should safely break.
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), TEST_BODY_ENABLE_COMMAND.p() as *const i8);
                    t.live()
                }),
                StringView::new(),
            );
        }
        // Verify that we only received one notification (for the first message)
        // and did not crash due to UAF on the second message.
        check_eq!(UAFTriggerChannel::trigger_count(channel), 1, c"channel.triggerCount() == 1");
    }
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_CONSOLE_MESSAGE_REPORTING_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_uaf_when_resetting_context_group_during_console_message_reporting_test_test_info()
{
    *INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_CONSOLE_MESSAGE_REPORTING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoUAFWhenResettingContextGroupDuringConsoleMessageReporting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                926,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                926,
            ),
            UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest,
                        >::new_inspector_test_no_uaf_when_resetting_context_group_during_console_message_reporting_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Enable Console agent, which will trigger reporting of accumulated messages.
/// The first message will trigger UAFTriggerChannel::sendNotification, which
/// will reset the context group and destroy the storage. The loop in
/// V8ConsoleAgentImpl::reportAllMessages should safely break.
pub static TEST_BODY_ENABLE_COMMAND: rt::Const<[i8; 50]> =
    rt::Const::new(rt::chars(b"{\n    \"id\": 1,\n    \"method\": \"Console.enable\"\n  }"));

impl InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_CONSOLE_MESSAGE_REPORTING_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest),
    pub delete: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest),
    pub set_up: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest),
    pub tear_down: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest),
    pub test_body: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest),
    pub setup: unsafe fn(
        *mut InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_CONSOLE_MESSAGE_REPORTING_TEST_VTABLE: rt::Const<
    (rt::VTable<InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTestVtable {
        destroy: InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest::destroy,
        delete: |p0| unsafe {
            InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, UAFTriggerChannel);
        {
            rt::temp!(t, basic_string<i8>);
            UAFTriggerChannel::construct(
                channel,
                isolate,
                inspector.get(),
                1,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Debugger.paused".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        let _channel = rt::guard(channel);
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        // Enable Runtime and Debugger agents.
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(
                        t.p(),
                        c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".as_ptr(),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(
                        t.p(),
                        c"{\n    \"id\": 2,\n    \"method\": \"Debugger.enable\"\n  }".as_ptr(),
                    );
                    t.live()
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
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\n    Error.prepareStackTrace = function(error, stack) {\n      debugger;\n      return stack;\n    };\n    const err = new Error(\"Trigger UAF\");\n    console.log(err);\n  ".as_ptr());
        // Verify that we paused once and did not crash.
        check_eq!(UAFTriggerChannel::trigger_count(channel), 1, c"channel.triggerCount() == 1");
        // Verify that reportToFrontend was aborted and did not send the notification.
        check!(!UAFTriggerChannel::console_api_called(channel), c"!channel.consoleAPICalled()");
    }
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_ARGUMENT_WRAPPING_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_uaf_when_resetting_context_group_during_argument_wrapping_test_test_info() {
    *INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_ARGUMENT_WRAPPING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoUAFWhenResettingContextGroupDuringArgumentWrapping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                960,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                960,
            ),
            UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest>>(TestFactoryImplVtable::<InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest>::new_inspector_test_no_uaf_when_resetting_context_group_during_argument_wrapping_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_ARGUMENT_WRAPPING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest),
    pub delete: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest),
    pub set_up: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest),
    pub tear_down: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest),
    pub test_body: unsafe fn(*mut InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest),
    pub setup: unsafe fn(
        *mut InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_ARGUMENT_WRAPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTestVtable {
        destroy: InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest::destroy,
        delete: |p0| unsafe {
            InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestWrapObjectWithCustomPreviewNoPreviewTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestWrapObjectWithCustomPreviewNoPreviewTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::local!(channel, UAFTriggerChannel);
        {
            rt::temp!(t, basic_string<i8>);
            UAFTriggerChannel::construct(
                channel,
                isolate,
                inspector.get(),
                1,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Runtime.consoleAPICalled".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        let _channel = rt::guard(channel);
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        // Enable Runtime agent.
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(
                        t.p(),
                        c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".as_ptr(),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\n    \"id\": 2,\n    \"method\": \"Runtime.setCustomObjectFormatterEnabled\",\n    \"params\": {\n      \"enabled\": true\n    }\n  }".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\n    this.devtoolsFormatters = [{\n      header: (x) => {\n        console.log(new Error(\"FAILED: custom preview logic executed\"));\n        return ['span', {}, 'custom_preview_header'];\n      },\n      hasBody: (x) => false,\n    }];\n    this.obj = { a: 1 };\n  ".as_ptr());
        let obj = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"obj".as_ptr(),
            )),
        ));
        rt::scoped!(
            UniquePtrRemoteObject,
            remote_object_api = {
                rt::temp!(t, String16);
                let object_2 = session.arrow();
                V8InspectorSessionImpl::wrap_object(
                    object_2 as *mut V8InspectorSessionImpl,
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::v8_context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    obj,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"testGroup".as_ptr());
                        t.live()
                    }),
                    /* generatePreview= */ false,
                )
            }
        );
        {
            rt::check!(remote_object_api.to_bool(), v8_fatal, c"remote_object_api");
        }
        let p = remote_object_api.get();
        let remote_object: *mut RemoteObject = if p.is_null() {
            std::ptr::null_mut::<RemoteObject>()
        } else {
            (p as *mut u8).sub(offset_of!(RemoteObject, base_remote_object)) as *mut RemoteObject
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RemoteObject::has_preview(remote_object)),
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1062,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remote_object->hasPreview()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RemoteObject::has_custom_preview(remote_object)),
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1063,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remote_object->hasCustomPreview()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"channel.triggerCount()".as_ptr(),
                c"0".as_ptr(),
                &UAFTriggerChannel::trigger_count(channel),
                &0,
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1064,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INSPECTOR_TEST_WRAP_OBJECT_WITH_CUSTOM_PREVIEW_NO_PREVIEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_wrap_object_with_custom_preview_no_preview_test_test_info() {
    *INSPECTOR_TEST_WRAP_OBJECT_WITH_CUSTOM_PREVIEW_NO_PREVIEW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestWrapObjectWithCustomPreviewNoPreviewTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrapObjectWithCustomPreviewNoPreview".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1007,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1007,
            ),
            UniquePtrInspectorTestWrapObjectWithCustomPreviewNoPreviewTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestWrapObjectWithCustomPreviewNoPreviewTest>>(TestFactoryImplVtable::<InspectorTestWrapObjectWithCustomPreviewNoPreviewTest>::new_inspector_test_wrap_object_with_custom_preview_no_preview_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestWrapObjectWithCustomPreviewNoPreviewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_WRAP_OBJECT_WITH_CUSTOM_PREVIEW_NO_PREVIEW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestWrapObjectWithCustomPreviewNoPreviewTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestWrapObjectWithCustomPreviewNoPreviewTest),
    pub delete: unsafe fn(*mut InspectorTestWrapObjectWithCustomPreviewNoPreviewTest),
    pub set_up: unsafe fn(*mut InspectorTestWrapObjectWithCustomPreviewNoPreviewTest),
    pub tear_down: unsafe fn(*mut InspectorTestWrapObjectWithCustomPreviewNoPreviewTest),
    pub test_body: unsafe fn(*mut InspectorTestWrapObjectWithCustomPreviewNoPreviewTest),
    pub setup:
        unsafe fn(*mut InspectorTestWrapObjectWithCustomPreviewNoPreviewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_WRAP_OBJECT_WITH_CUSTOM_PREVIEW_NO_PREVIEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestWrapObjectWithCustomPreviewNoPreviewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestWrapObjectWithCustomPreviewNoPreviewTestVtable {
        destroy: InspectorTestWrapObjectWithCustomPreviewNoPreviewTest::destroy,
        delete: |p0| unsafe {
            InspectorTestWrapObjectWithCustomPreviewNoPreviewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestWrapObjectWithCustomPreviewNoPreviewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn terminate_execution_callback(info: *const FunctionCallbackInfo<Value>) {
    Isolate::terminate_execution(FunctionCallbackInfo::<Value>::get_isolate(info));
}

/// Regression test for the dangling termination exception left behind by
/// generateCustomPreview() when it runs at call depth zero without an outer
/// v8::TryCatch (e.g. an embedder calling V8InspectorSession::wrapObject with
/// generatePreview=true from C++).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = NoopChannel::new();
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(
                        t.p(),
                        c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".as_ptr(),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\n    \"id\": 2,\n    \"method\": \"Runtime.setCustomObjectFormatterEnabled\",\n    \"params\": {\"enabled\": true}\n  }".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        let terminate = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Some(terminate_execution_callback),
            Local::<Data>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"terminate".as_ptr()
                )),
                Local::<Value>::from_local_function(terminate)
            )),
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"terminate\"), terminate) .FromJust()"
        );
        // The custom formatter terminates execution while generateCustomPreview()
        // calls into it.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\n    this.devtoolsFormatters = [{\n      header: (x) => { terminate(); return ['span', 'header']; },\n      hasBody: (x) => false,\n    }];\n    this.obj = {a: 1};\n  ".as_ptr());
        check!(!Isolate::is_execution_terminating(isolate), c"!isolate->IsExecutionTerminating()");
        let obj = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"obj".as_ptr(),
            )),
        ));
        // No enclosing v8::TryCatch and no JavaScript on the stack: call depth is
        // zero here.
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, UniquePtrRemoteObject);
            let object_2 = session.arrow();
            *t_2.p() = V8InspectorSessionImpl::wrap_object(
                object_2 as *mut V8InspectorSessionImpl,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                obj,
                to_string_view({
                    String16::construct_from_str(t.p(), c"testGroup".as_ptr());
                    t.live()
                }),
                /* generatePreview= */ true,
            );
            t_2.live();
        }
        // The termination must not be left pending on the isolate after the API
        // call returned at call depth zero: the next V8 API call would hit
        // DCHECK(!is_execution_terminating()) in EnterV8InternalScope.
        check!(!Isolate::is_execution_terminating(isolate), c"!isolate->IsExecutionTerminating()");
    }
}

pub static INSPECTOR_TEST_TERMINATION_IN_CUSTOM_PREVIEW_AT_CALL_DEPTH_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_termination_in_custom_preview_at_call_depth_zero_test_test_info() {
    *INSPECTOR_TEST_TERMINATION_IN_CUSTOM_PREVIEW_AT_CALL_DEPTH_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestTerminationInCustomPreviewAtCallDepthZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminationInCustomPreviewAtCallDepthZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1080,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1080,
            ),
            UniquePtrInspectorTestTerminationInCustomPreviewAtCallDepthZeroTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest>,
                >(TestFactoryImplVtable::<
                    InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest,
                >::new_inspector_test_termination_in_custom_preview_at_call_depth_zero_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_TERMINATION_IN_CUSTOM_PREVIEW_AT_CALL_DEPTH_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for the dangling termination exception left behind by
        // generateCustomPreview() when it runs at call depth zero without an outer
        // v8::TryCatch (e.g. an embedder calling V8InspectorSession::wrapObject with
        // generatePreview=true from C++).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestTerminationInCustomPreviewAtCallDepthZeroTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest),
    pub delete: unsafe fn(*mut InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest),
    pub set_up: unsafe fn(*mut InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest),
    pub tear_down: unsafe fn(*mut InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest),
    pub test_body: unsafe fn(*mut InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest),
    pub setup: unsafe fn(
        *mut InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_TERMINATION_IN_CUSTOM_PREVIEW_AT_CALL_DEPTH_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestTerminationInCustomPreviewAtCallDepthZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestTerminationInCustomPreviewAtCallDepthZeroTestVtable {
        destroy: InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest::destroy,
        delete: |p0| unsafe {
            InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultContextClient {
    pub base: V8InspectorClient,
    pub m_isolate: *mut Isolate,
    pub m_context: Global<Context>,
}

impl DefaultContextClient {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const DEFAULT_CONTEXT_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        Global::<Context>::destroy(&raw mut (*this).m_context);
        V8InspectorClient::destroy(this as *mut V8InspectorClient);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: Local<Context>) -> Self {
        let mut this = Self {
            base: V8InspectorClient::new(),
            m_isolate: isolate,
            m_context: Global::<Context>::with_isolate(isolate, context),
        };
        this.base.vptr = &raw const DEFAULT_CONTEXT_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ensure_default_context_in_group(this: *mut Self, context_group_id: i32) -> Local<Context> {
        PersistentBase::<Context>::get(&raw const (*this).m_context.base, (*this).m_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultContextClientVtable {
    pub destroy: unsafe fn(*mut DefaultContextClient),
    pub delete: unsafe fn(*mut DefaultContextClient),
    pub run_message_loop_on_pause: unsafe fn(*mut DefaultContextClient, i32),
    pub run_message_loop_on_instrumentation_pause: unsafe fn(*mut DefaultContextClient, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut DefaultContextClient),
    pub run_if_waiting_for_debugger: unsafe fn(*mut DefaultContextClient, i32),
    pub mute_metrics: unsafe fn(*mut DefaultContextClient, i32),
    pub unmute_metrics: unsafe fn(*mut DefaultContextClient, i32),
    pub begin_user_gesture: unsafe fn(*mut DefaultContextClient),
    pub end_user_gesture: unsafe fn(*mut DefaultContextClient),
    pub deep_serialize: unsafe fn(*mut DefaultContextClient, usize, i32, usize) -> UniquePtrDeepSerializationResult,
    pub value_subtype: unsafe fn(*mut DefaultContextClient, usize) -> UniquePtrStringBuffer,
    pub description_for_value_subtype: unsafe fn(*mut DefaultContextClient, usize, usize) -> UniquePtrStringBuffer,
    pub is_inspectable_heap_object: unsafe fn(*mut DefaultContextClient, usize) -> bool,
    pub ensure_default_context_in_group: unsafe fn(*mut DefaultContextClient, i32) -> Local<Context>,
    pub begin_ensure_all_contexts_in_group: unsafe fn(*mut DefaultContextClient, i32),
    pub end_ensure_all_contexts_in_group: unsafe fn(*mut DefaultContextClient, i32),
    pub install_additional_command_line_api: unsafe fn(*mut DefaultContextClient, usize, usize),
    pub console_api_message: unsafe fn(
        *mut DefaultContextClient,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub console_api_message_2: unsafe fn(
        *mut DefaultContextClient,
        i32,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memory_info: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub console_time: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize),
    pub console_time_end: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize),
    pub console_time_stamp: unsafe fn(*mut DefaultContextClient, *mut Isolate, usize),
    pub console_time_stamp_with_args:
        unsafe fn(*mut DefaultContextClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub console_clear: unsafe fn(*mut DefaultContextClient, i32),
    pub current_time_ms: unsafe fn(*mut DefaultContextClient) -> f64,
    pub start_repeating_timer:
        unsafe fn(*mut DefaultContextClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancel_timer: unsafe fn(*mut DefaultContextClient, *mut rt::c_void),
    pub can_execute_scripts: unsafe fn(*mut DefaultContextClient, i32) -> bool,
    pub max_async_call_stack_depth_changed: unsafe fn(*mut DefaultContextClient, i32),
    pub resource_name_to_url: unsafe fn(*mut DefaultContextClient, *const StringView) -> UniquePtrStringBuffer,
    pub generate_unique_id: unsafe fn(*mut DefaultContextClient) -> isize,
    pub dispatch_error: unsafe fn(*mut DefaultContextClient, usize, usize, usize),
}

impl rt::Destroy for DefaultContextClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultContextClient) { DefaultContextClient::destroy(this) }
}

pub static DEFAULT_CONTEXT_CLIENT_VTABLE: rt::Const<(rt::VTable<DefaultContextClientVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultContextClientVtable {
            destroy: DefaultContextClient::destroy,
            delete: |p0| unsafe {
                DefaultContextClient::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_pause(p0 as *mut V8InspectorClient, p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_instrumentation_pause(p0 as *mut V8InspectorClient, p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                V8InspectorClient::quit_message_loop_on_pause(p0 as *mut V8InspectorClient)
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe {
                V8InspectorClient::run_if_waiting_for_debugger(p0 as *mut V8InspectorClient, p1)
            },
            mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0 as *mut V8InspectorClient, p1) },
            unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0 as *mut V8InspectorClient, p1) },
            begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0 as *mut V8InspectorClient) },
            end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0 as *mut V8InspectorClient) },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deep_serialize(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            value_subtype: |p0, p1| unsafe {
                V8InspectorClient::value_subtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                V8InspectorClient::description_for_value_subtype(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                V8InspectorClient::is_inspectable_heap_object(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: DefaultContextClient::ensure_default_context_in_group,
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::begin_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::end_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                V8InspectorClient::install_additional_command_line_api(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::console_api_message(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::console_api_message_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memory_info: |p0, p1, p2| unsafe {
                V8InspectorClient::memory_info(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_end(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(
                    p0 as *mut V8InspectorClient,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                )
            },
            console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0 as *mut V8InspectorClient, p1) },
            current_time_ms: |p0| unsafe { V8InspectorClient::current_time_ms(p0 as *mut V8InspectorClient) },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::start_repeating_timer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0 as *mut V8InspectorClient, p1) },
            can_execute_scripts: |p0, p1| unsafe {
                V8InspectorClient::can_execute_scripts(p0 as *mut V8InspectorClient, p1)
            },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                V8InspectorClient::max_async_call_stack_depth_changed(p0 as *mut V8InspectorClient, p1)
            },
            resource_name_to_url: |p0, p1| unsafe {
                V8InspectorClient::resource_name_to_url(p0 as *mut V8InspectorClient, p1)
            },
            generate_unique_id: |p0| unsafe { V8InspectorClient::generate_unique_id(p0 as *mut V8InspectorClient) },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestTerminateExecutionWithDetachedDefaultContextTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestTerminateExecutionWithDetachedDefaultContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::scoped!(DefaultContextClient, client = DefaultContextClient::new(isolate, context));
        rt::scoped!(
            UniquePtrV8Inspector,
            inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient)
        );
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
            V8ContextInfo::new(context, 1, to_string_view(t.live()))
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = NoopChannel::new();
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        // 1. Detach default context while terminateExecution callback is registered.
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(
                        t.p(),
                        c"{\n    \"id\": 1,\n    \"method\": \"Runtime.terminateExecution\"\n  }".as_ptr(),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        Context::detach_global(Local::<Context>::arrow(&raw const context));
        // Destroying session and inspector should not crash when removing the
        // callback from the detached context's microtask queue.
        UniquePtrV8InspectorSession::reset_v8_inspector_session(
            &raw mut session,
            std::ptr::null_mut::<V8InspectorSession>(),
        );
        UniquePtrV8Inspector::reset_v8_inspector(&raw mut inspector, std::ptr::null_mut::<V8Inspector>());
        // 2. Calling Runtime.terminateExecution when the default context is already
        // detached.
        rt::scoped!(
            UniquePtrV8Inspector,
            inspector2 = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient)
        );
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session2 = {
                rt::temp!(t, String16);
                let object_2 = inspector2.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        {
            rt::temp!(t, String16);
            let object_2 = session2.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(
                        t.p(),
                        c"{\n    \"id\": 2,\n    \"method\": \"Runtime.terminateExecution\"\n  }".as_ptr(),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        UniquePtrV8InspectorSession::reset_v8_inspector_session(
            &raw mut session2,
            std::ptr::null_mut::<V8InspectorSession>(),
        );
        UniquePtrV8Inspector::reset_v8_inspector(&raw mut inspector2, std::ptr::null_mut::<V8Inspector>());
    }
}

pub static INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_DEFAULT_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_terminate_execution_with_detached_default_context_test_test_info() {
    *INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_DEFAULT_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestTerminateExecutionWithDetachedDefaultContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateExecutionWithDetachedDefaultContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1157,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1157,
            ),
            UniquePtrInspectorTestTerminateExecutionWithDetachedDefaultContextTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<InspectorTestTerminateExecutionWithDetachedDefaultContextTest>,
                >(TestFactoryImplVtable::<
                    InspectorTestTerminateExecutionWithDetachedDefaultContextTest,
                >::new_inspector_test_terminate_execution_with_detached_default_context_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestTerminateExecutionWithDetachedDefaultContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_DEFAULT_CONTEXT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestTerminateExecutionWithDetachedDefaultContextTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedDefaultContextTest),
    pub delete: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedDefaultContextTest),
    pub set_up: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedDefaultContextTest),
    pub tear_down: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedDefaultContextTest),
    pub test_body: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedDefaultContextTest),
    pub setup: unsafe fn(
        *mut InspectorTestTerminateExecutionWithDetachedDefaultContextTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_DEFAULT_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestTerminateExecutionWithDetachedDefaultContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestTerminateExecutionWithDetachedDefaultContextTestVtable {
        destroy: InspectorTestTerminateExecutionWithDetachedDefaultContextTest::destroy,
        delete: |p0| unsafe {
            InspectorTestTerminateExecutionWithDetachedDefaultContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestTerminateExecutionWithDetachedDefaultContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        // 1. Destroying session and inspector after DetachGlobal + GC.
        {
            let microtask_queue = MicrotaskQueue::make(isolate, MicrotasksPolicy::Auto);
            let context = Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                microtask_queue,
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::scoped!(DefaultContextClient, client = DefaultContextClient::new(isolate, context));
            rt::scoped!(
                UniquePtrV8Inspector,
                inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient)
            );
            let context_info: V8ContextInfo = {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                V8ContextInfo::new(context, 1, to_string_view(t.live()))
            };
            let object = inspector.arrow();
            V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
            let mut channel = NoopChannel::new();
            rt::scoped!(
                UniquePtrV8InspectorSession,
                session = {
                    rt::temp!(t, String16);
                    let object_2 = inspector.arrow();
                    V8InspectorImpl::connect(
                        object_2 as *mut V8InspectorImpl,
                        1,
                        &raw mut channel as *mut V8InspectorChannel,
                        to_string_view({
                            String16::construct_from_str(t.p(), c"{}".as_ptr());
                            t.live()
                        }),
                        ClientTrustLevel::FullyTrusted,
                        SessionPauseState::NotWaitingForDebugger,
                    )
                }
            );
            {
                rt::temp!(t, String16);
                let object_2 = session.arrow();
                V8InspectorSessionImpl::dispatch_protocol_message(
                    object_2 as *mut V8InspectorSessionImpl,
                    to_string_view({
                        String16::construct_from_str(
                            t.p(),
                            c"{\n      \"id\": 1,\n      \"method\": \"Runtime.terminateExecution\"\n    }".as_ptr(),
                        );
                        t.live()
                    }),
                    StringView::new(),
                );
            }
            Context::detach_global(Local::<Context>::arrow(&raw const context));
            {
                rt::object!(
                    stack_scope = EmbedderStackStateScope::construct(
                        isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )),
                        EmbedderStackStateOrigin::ExplicitInvocation,
                        EmbedderStackState::NoHeapPointers
                    )
                );
                invoke_major_gc_with_gc_flag(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), GCFlag::Forced);
            }
            UniquePtrV8InspectorSession::reset_v8_inspector_session(
                &raw mut session,
                std::ptr::null_mut::<V8InspectorSession>(),
            );
            UniquePtrV8Inspector::reset_v8_inspector(&raw mut inspector, std::ptr::null_mut::<V8Inspector>());
        }
        // 2. Running JS to trigger reportTermination after DetachGlobal + GC.
        {
            let microtask_queue = MicrotaskQueue::make(isolate, MicrotasksPolicy::Auto);
            let context = Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                microtask_queue,
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::scoped!(DefaultContextClient, client = DefaultContextClient::new(isolate, context));
            rt::scoped!(
                UniquePtrV8Inspector,
                inspector = V8Inspector::create(isolate, &raw mut client as *mut V8InspectorClient)
            );
            let context_info: V8ContextInfo = {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                V8ContextInfo::new(context, 1, to_string_view(t.live()))
            };
            let object = inspector.arrow();
            V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
            let mut channel = NoopChannel::new();
            rt::scoped!(
                UniquePtrV8InspectorSession,
                session = {
                    rt::temp!(t, String16);
                    let object_2 = inspector.arrow();
                    V8InspectorImpl::connect(
                        object_2 as *mut V8InspectorImpl,
                        1,
                        &raw mut channel as *mut V8InspectorChannel,
                        to_string_view({
                            String16::construct_from_str(t.p(), c"{}".as_ptr());
                            t.live()
                        }),
                        ClientTrustLevel::FullyTrusted,
                        SessionPauseState::NotWaitingForDebugger,
                    )
                }
            );
            {
                rt::temp!(t, String16);
                let object_2 = session.arrow();
                V8InspectorSessionImpl::dispatch_protocol_message(
                    object_2 as *mut V8InspectorSessionImpl,
                    to_string_view({
                        String16::construct_from_str(
                            t.p(),
                            c"{\n      \"id\": 1,\n      \"method\": \"Runtime.terminateExecution\"\n    }".as_ptr(),
                        );
                        t.live()
                    }),
                    StringView::new(),
                );
            }
            Context::detach_global(Local::<Context>::arrow(&raw const context));
            {
                rt::object!(
                    stack_scope = EmbedderStackStateScope::construct(
                        isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )),
                        EmbedderStackStateOrigin::ExplicitInvocation,
                        EmbedderStackState::NoHeapPointers
                    )
                );
                invoke_major_gc_with_gc_flag(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), GCFlag::Forced);
            }
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"1".as_ptr());
            UniquePtrV8InspectorSession::reset_v8_inspector_session(
                &raw mut session,
                std::ptr::null_mut::<V8InspectorSession>(),
            );
            UniquePtrV8Inspector::reset_v8_inspector(&raw mut inspector, std::ptr::null_mut::<V8Inspector>());
        }
    }
}

pub static INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_CUSTOM_MICROTASK_QUEUE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_terminate_execution_with_detached_custom_microtask_queue_test_test_info() {
    *INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_CUSTOM_MICROTASK_QUEUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateExecutionWithDetachedCustomMicrotaskQueue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1199,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1199,
            ),
            UniquePtrInspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest>>(TestFactoryImplVtable::<InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest>::new_inspector_test_terminate_execution_with_detached_custom_microtask_queue_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_CUSTOM_MICROTASK_QUEUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest),
    pub delete: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest),
    pub set_up: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest),
    pub tear_down: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest),
    pub test_body: unsafe fn(*mut InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest),
    pub setup: unsafe fn(
        *mut InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_CUSTOM_MICROTASK_QUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTestVtable {
        destroy: InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest::destroy,
        delete: |p0| unsafe {
            InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Calls into JavaScript for every Debugger.paused and Debugger.resumed
/// notification, like an embedder that exposes an in-process session to JS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallbackChannel {
    pub base: V8InspectorChannel,
    pub m_isolate: *mut Isolate,
    pub m_context: Global<Context>,
    pub m_callback: Global<Function>,
}

impl JSCallbackChannel {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: Local<Context>, callback: Local<Function>) -> Self {
        let mut this = Self {
            base: V8InspectorChannel::new(),
            m_isolate: isolate,
            m_context: Global::<Context>::with_isolate(isolate, context),
            m_callback: Global::<Function>::with_isolate(isolate, callback),
        };
        this.base.vptr = &raw const JS_CALLBACK_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const JS_CALLBACK_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        Global::<Function>::destroy(&raw mut (*this).m_callback);
        Global::<Context>::destroy(&raw mut (*this).m_context);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        rt::local!(message_str, String16);
        let object = message.arrow() as *const StringBuffer;
        to_string16(message_str, &((**(object as *const *const StringBufferVtable)).string)(object));
        let _message_str = rt::guard(message_str);
        if {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            String16::construct_from_str(t.p(), c"Debugger.paused".as_ptr());
            String16::find(message_str, t.live(), 0) == String16::NOT_FOUND
                && String16::find(
                    message_str,
                    {
                        String16::construct_from_str(t_2.p(), c"Debugger.resumed".as_ptr());
                        t_2.live()
                    },
                    0,
                ) == String16::NOT_FOUND
        } {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let context = PersistentBase::<Context>::get(&raw const (*this).m_context.base, (*this).m_isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&PersistentBase::<Function>::get(
                &raw const (*this).m_callback.base,
                (*this).m_isolate,
            )),
            context,
            Local::<Value>::from_local_primitive(undefined((*this).m_isolate)),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallbackChannelVtable {
    pub destroy: unsafe fn(*mut JSCallbackChannel),
    pub delete: unsafe fn(*mut JSCallbackChannel),
    pub send_response: unsafe fn(*mut JSCallbackChannel, i32, usize),
    pub send_notification: unsafe fn(*mut JSCallbackChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut JSCallbackChannel),
}

impl rt::Destroy for JSCallbackChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallbackChannel) { JSCallbackChannel::destroy(this) }
}

pub static JS_CALLBACK_CHANNEL_VTABLE: rt::Const<(rt::VTable<JSCallbackChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallbackChannelVtable {
            destroy: JSCallbackChannel::destroy,
            delete: |p0| unsafe {
                JSCallbackChannel::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe { JSCallbackChannel::send_response(p0, p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { JSCallbackChannel::send_notification(p0, rt::same_bytes(p1)) },
            flush_protocol_notifications: JSCallbackChannel::flush_protocol_notifications,
        },
    },));

pub unsafe fn dispatch_pause(info: *const FunctionCallbackInfo<Value>) {
    {
        rt::temp!(t, String16);
        let t_2 = FunctionCallbackInfo::<Value>::data_v2(info).as_external();
        let object = External::value(Local::<External>::arrow(&raw const t_2), EXTERNAL_POINTER_TYPE_TAG_DEFAULT)
            as *mut V8InspectorSession;
        V8InspectorSessionImpl::dispatch_protocol_message(
            object as *mut V8InspectorSessionImpl,
            to_string_view({
                String16::construct_from_str(t.p(), c"{\"id\": 2, \"method\": \"Debugger.pause\"}".as_ptr());
                t.live()
            }),
            StringView::new(),
        );
    }
}

pub unsafe fn capture_is_top_script_opaque(info: *const FunctionCallbackInfo<Value>) {
    let inspector = External::value(
        Local::<External>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_external()),
        EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
    ) as *mut V8Inspector;
    rt::scoped!(
        UniquePtrV8StackTrace,
        stack_trace =
            V8InspectorImpl::capture_stack_trace(inspector as *mut V8InspectorImpl, /* fullStack= */ false)
    );
    rt::check!(stack_trace.to_bool(), v8_fatal, c"stack_trace");
    let object = stack_trace.arrow() as *const V8StackTrace;
    rt::check!(!V8StackTraceImpl::is_empty(object as *const V8StackTraceImpl), v8_fatal, c"!stack_trace->isEmpty()");
    ReturnValue::<Value>::set_bool(&mut FunctionCallbackInfo::<Value>::get_return_value(info), {
        let object_2 = stack_trace.arrow() as *const V8StackTrace;
        V8StackTraceImpl::is_top_script_opaque(object_2 as *const V8StackTraceImpl)
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestChannelCanRunJSWhenPausedOnInterruptTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestChannelCanRunJSWhenPausedOnInterruptTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        let callback =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"globalThis.notifications = 0; () => notifications++".as_ptr(),
            )
            .as_function();
        rt::scoped!(
            JSCallbackChannel,
            channel = JSCallbackChannel::new(
                isolate,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                callback
            )
        );
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 1, \"method\": \"Debugger.enable\"}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        let pause = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Some(dispatch_pause),
            Local::<Data>::from_local_external(External::make(
                isolate,
                session.get() as *mut rt::c_void,
                EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
            )),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"pause".as_ptr()
                )),
                Local::<Value>::from_local_function(pause)
            )),
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"pause\"), pause) .FromJust()"
        );
        // Debugger.pause while JavaScript runs schedules the break through an API
        // interrupt, where JavaScript execution is disallowed. The loop spins until
        // it takes that interrupt on a back edge. Taken on function entry instead,
        // V8 would step in and pause at the next statement, outside the interrupt,
        // so the count is read in the same script.
        let result =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"pause();for (let i = 0; i < 1e7 && notifications === 0; i++) {}notifications".as_ptr(),
            );
        check_eq!(
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const result),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )),
            2,
            c"result->Int32Value(v8_context()).FromJust() == 2"
        );
    }
}

pub static INSPECTOR_TEST_CHANNEL_CAN_RUN_JS_WHEN_PAUSED_ON_INTERRUPT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_channel_can_run_js_when_paused_on_interrupt_test_test_info() {
    *INSPECTOR_TEST_CHANNEL_CAN_RUN_JS_WHEN_PAUSED_ON_INTERRUPT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestChannelCanRunJSWhenPausedOnInterruptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ChannelCanRunJSWhenPausedOnInterrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1327,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1327,
            ),
            UniquePtrInspectorTestChannelCanRunJSWhenPausedOnInterruptTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestChannelCanRunJSWhenPausedOnInterruptTest>>(TestFactoryImplVtable::<InspectorTestChannelCanRunJSWhenPausedOnInterruptTest>::new_inspector_test_channel_can_run_js_when_paused_on_interrupt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestChannelCanRunJSWhenPausedOnInterruptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_CHANNEL_CAN_RUN_JS_WHEN_PAUSED_ON_INTERRUPT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestChannelCanRunJSWhenPausedOnInterruptTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestChannelCanRunJSWhenPausedOnInterruptTest),
    pub delete: unsafe fn(*mut InspectorTestChannelCanRunJSWhenPausedOnInterruptTest),
    pub set_up: unsafe fn(*mut InspectorTestChannelCanRunJSWhenPausedOnInterruptTest),
    pub tear_down: unsafe fn(*mut InspectorTestChannelCanRunJSWhenPausedOnInterruptTest),
    pub test_body: unsafe fn(*mut InspectorTestChannelCanRunJSWhenPausedOnInterruptTest),
    pub setup:
        unsafe fn(*mut InspectorTestChannelCanRunJSWhenPausedOnInterruptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_CHANNEL_CAN_RUN_JS_WHEN_PAUSED_ON_INTERRUPT_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestChannelCanRunJSWhenPausedOnInterruptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestChannelCanRunJSWhenPausedOnInterruptTestVtable {
        destroy: InspectorTestChannelCanRunJSWhenPausedOnInterruptTest::destroy,
        delete: |p0| unsafe {
            InspectorTestChannelCanRunJSWhenPausedOnInterruptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestChannelCanRunJSWhenPausedOnInterruptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReentrantReportTerminationChannel {
    pub base_channel: V8InspectorChannel,
    pub base_v8_inspector_client: V8InspectorClient,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub session: *mut V8InspectorSession,
    pub first_terminate_responses: i32,
    pub second_terminate_responses: i32,
}

impl ReentrantReportTerminationChannel {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: Local<Context>) -> Self {
        let mut this = Self {
            base_channel: V8InspectorChannel::new(),
            base_v8_inspector_client: V8InspectorClient::new(),
            isolate,
            context: Global::<Context>::with_isolate(isolate, context),
            session: std::ptr::null_mut::<V8InspectorSession>(),
            first_terminate_responses: 0,
            second_terminate_responses: 0,
        };
        this.base_channel.vptr = &raw const REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        this.base_v8_inspector_client.vptr =
            &raw const REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_channel.vptr =
            &raw const REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_v8_inspector_client.vptr =
            &raw const REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE.0.1.slots as *const rt::Table;
        Global::<Context>::destroy(&raw mut (*this).context);
        V8InspectorClient::destroy(&raw mut (*this).base_v8_inspector_client);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn set_session(this: *mut Self, session: *mut V8InspectorSession) { (*this).session = session; }

    #[inline]
    pub unsafe fn ensure_default_context_in_group(this: *mut Self, p1: i32) -> Local<Context> {
        PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        if call_id == 1 {
            (*this).first_terminate_responses = (*this).first_terminate_responses.wrapping_add(1);
            if (*this).first_terminate_responses == 1 {
                {
                    rt::temp!(t, String16);
                    V8InspectorSessionImpl::dispatch_protocol_message(
                        (*this).session as *mut V8InspectorSessionImpl,
                        to_string_view({
                            String16::construct_from_str(
                                t.p(),
                                c"{\"id\": 2, \"method\": \"Debugger.enable\"}".as_ptr(),
                            );
                            t.live()
                        }),
                        StringView::new(),
                    );
                }
                {
                    rt::temp!(t, String16);
                    V8InspectorSessionImpl::dispatch_protocol_message(
                        (*this).session as *mut V8InspectorSessionImpl,
                        to_string_view({
                            String16::construct_from_str(t.p(), c"{\"id\": 3, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"debugger; for (;;){}\"}}".as_ptr());
                            t.live()
                        }),
                        StringView::new(),
                    );
                }
                {
                    rt::temp!(t, String16);
                    V8InspectorSessionImpl::dispatch_protocol_message(
                        (*this).session as *mut V8InspectorSessionImpl,
                        to_string_view({
                            String16::construct_from_str(
                                t.p(),
                                c"{\"id\": 5, \"method\": \"Runtime.terminateExecution\"}".as_ptr(),
                            );
                            t.live()
                        }),
                        StringView::new(),
                    );
                }
            }
        } else if call_id == 5 {
            rt::local!(message_str, String16);
            let object = message.arrow() as *const StringBuffer;
            to_string16(message_str, &((**(object as *const *const StringBufferVtable)).string)(object));
            let _message_str = rt::guard(message_str);
            if {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"\"result\":{}".as_ptr());
                String16::find(message_str, t.live(), 0) != String16::NOT_FOUND
            } {
                (*this).second_terminate_responses = (*this).second_terminate_responses.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        rt::local!(message_str, String16);
        let object = message.arrow() as *const StringBuffer;
        to_string16(message_str, &((**(object as *const *const StringBufferVtable)).string)(object));
        let _message_str = rt::guard(message_str);
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"Debugger.paused".as_ptr());
            String16::find(message_str, t.live(), 0) != String16::NOT_FOUND
        } {
            {
                rt::temp!(t, String16);
                V8InspectorSessionImpl::dispatch_protocol_message(
                    (*this).session as *mut V8InspectorSessionImpl,
                    to_string_view({
                        String16::construct_from_str(
                            t.p(),
                            c"{\"id\": 4, \"method\": \"Debugger.resume\", \"params\": {\"terminateOnResume\": true}}"
                                .as_ptr(),
                        );
                        t.live()
                    }),
                    StringView::new(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn first_terminate_responses(this: *const Self) -> i32 { (*this).first_terminate_responses }

    #[inline]
    pub unsafe fn second_terminate_responses(this: *const Self) -> i32 { (*this).second_terminate_responses }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReentrantReportTerminationChannelVtable {
    pub destroy: unsafe fn(*mut ReentrantReportTerminationChannel),
    pub delete: unsafe fn(*mut ReentrantReportTerminationChannel),
    pub send_response: unsafe fn(*mut ReentrantReportTerminationChannel, i32, usize),
    pub send_notification: unsafe fn(*mut ReentrantReportTerminationChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut ReentrantReportTerminationChannel),
    pub ensure_default_context_in_group: unsafe fn(*mut ReentrantReportTerminationChannel, i32) -> Local<Context>,
}

impl rt::Destroy for ReentrantReportTerminationChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReentrantReportTerminationChannel) { ReentrantReportTerminationChannel::destroy(this) }
}

pub static REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE: rt::Const<(
    rt::VTable<ReentrantReportTerminationChannelVtable>,
    rt::VTable<V8InspectorClientVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReentrantReportTerminationChannelVtable {
            destroy: ReentrantReportTerminationChannel::destroy,
            delete: |p0| unsafe {
                ReentrantReportTerminationChannel::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe {
                ReentrantReportTerminationChannel::send_response(p0, p1, rt::same_bytes(p2))
            },
            send_notification: |p0, p1| unsafe {
                ReentrantReportTerminationChannel::send_notification(p0, rt::same_bytes(p1))
            },
            flush_protocol_notifications: ReentrantReportTerminationChannel::flush_protocol_notifications,
            ensure_default_context_in_group: ReentrantReportTerminationChannel::ensure_default_context_in_group,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client) as isize),
        type_info: std::ptr::null(),
        slots: V8InspectorClientVtable {
            destroy: |p0| unsafe {
                ReentrantReportTerminationChannel::destroy(
                    (p0 as *mut u8).sub(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client))
                        as *mut ReentrantReportTerminationChannel,
                )
            },
            delete: |p0| unsafe {
                ReentrantReportTerminationChannel::destroy(
                    (p0 as *mut u8).sub(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client))
                        as *mut ReentrantReportTerminationChannel,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client))
                        as *mut rt::c_void,
                );
            },
            run_message_loop_on_pause: |p0, p1| unsafe { V8InspectorClient::run_message_loop_on_pause(p0, p1) },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_instrumentation_pause(p0, p1)
            },
            quit_message_loop_on_pause: |p0| unsafe { V8InspectorClient::quit_message_loop_on_pause(p0) },
            run_if_waiting_for_debugger: |p0, p1| unsafe { V8InspectorClient::run_if_waiting_for_debugger(p0, p1) },
            mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0, p1) },
            unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0, p1) },
            begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0) },
            end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0) },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deep_serialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { V8InspectorClient::value_subtype(p0, rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                V8InspectorClient::description_for_value_subtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                V8InspectorClient::is_inspectable_heap_object(p0, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                ReentrantReportTerminationChannel::ensure_default_context_in_group(
                    (p0 as *mut u8).sub(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client))
                        as *mut ReentrantReportTerminationChannel,
                    p1,
                )
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::begin_ensure_all_contexts_in_group(p0, p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::end_ensure_all_contexts_in_group(p0, p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                V8InspectorClient::install_additional_command_line_api(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::console_api_message(p0, p1, p2, p3, p4, p5, p6, p7)
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::console_api_message_i32(p0, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memory_info: |p0, p1, p2| unsafe { V8InspectorClient::memory_info(p0, p1, rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe { V8InspectorClient::console_time(p0, p1, rt::same_bytes(p2)) },
            console_time_end: |p0, p1, p2| unsafe { V8InspectorClient::console_time_end(p0, p1, rt::same_bytes(p2)) },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(p0, p1, rt::same_bytes(p2), p3)
            },
            console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0, p1) },
            current_time_ms: |p0| unsafe { V8InspectorClient::current_time_ms(p0) },
            start_repeating_timer: |p0, p1, p2, p3| unsafe { V8InspectorClient::start_repeating_timer(p0, p1, p2, p3) },
            cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0, p1) },
            can_execute_scripts: |p0, p1| unsafe { V8InspectorClient::can_execute_scripts(p0, p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                V8InspectorClient::max_async_call_stack_depth_changed(p0, p1)
            },
            resource_name_to_url: |p0, p1| unsafe { V8InspectorClient::resource_name_to_url(p0, p1) },
            generate_unique_id: |p0| unsafe { V8InspectorClient::generate_unique_id(p0) },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestReentrantReportTerminationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestReentrantReportTerminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            ReentrantReportTerminationChannel,
            channel = ReentrantReportTerminationChannel::new(
                isolate,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )
        );
        rt::scoped!(
            UniquePtrV8Inspector,
            inspector = V8Inspector::create(isolate, &raw mut channel.base_v8_inspector_client)
        );
        let context_info = V8ContextInfo::new(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            StringView::new(),
        );
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    &raw mut channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        ReentrantReportTerminationChannel::set_session(&raw mut channel, session.get());
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(
                        t.p(),
                        c"{\"id\": 1, \"method\": \"Runtime.terminateExecution\"}".as_ptr(),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"for (;;){}".as_ptr()).is_empty(), c"TryRunJS(\"for (;;){}\").IsEmpty()");
        check_eq!(
            1,
            ReentrantReportTerminationChannel::first_terminate_responses(&raw const channel),
            c"1 == channel.first_terminate_responses()"
        );
        check_eq!(
            1,
            ReentrantReportTerminationChannel::second_terminate_responses(&raw const channel),
            c"1 == channel.second_terminate_responses()"
        );
    }
}

pub static INSPECTOR_TEST_REENTRANT_REPORT_TERMINATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_reentrant_report_termination_test_test_info() {
    *INSPECTOR_TEST_REENTRANT_REPORT_TERMINATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestReentrantReportTerminationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReentrantReportTermination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1429,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1429,
            ),
            UniquePtrInspectorTestReentrantReportTerminationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestReentrantReportTerminationTest>>(TestFactoryImplVtable::<InspectorTestReentrantReportTerminationTest>::new_inspector_test_reentrant_report_termination_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestReentrantReportTerminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_REENTRANT_REPORT_TERMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestReentrantReportTerminationTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestReentrantReportTerminationTest),
    pub delete: unsafe fn(*mut InspectorTestReentrantReportTerminationTest),
    pub set_up: unsafe fn(*mut InspectorTestReentrantReportTerminationTest),
    pub tear_down: unsafe fn(*mut InspectorTestReentrantReportTerminationTest),
    pub test_body: unsafe fn(*mut InspectorTestReentrantReportTerminationTest),
    pub setup: unsafe fn(*mut InspectorTestReentrantReportTerminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_REENTRANT_REPORT_TERMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestReentrantReportTerminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestReentrantReportTerminationTestVtable {
        destroy: InspectorTestReentrantReportTerminationTest::destroy,
        delete: |p0| unsafe {
            InspectorTestReentrantReportTerminationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestReentrantReportTerminationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptOnRestartFrameChannel {
    pub base_channel: V8InspectorChannel,
    pub base_v8_inspector_client: V8InspectorClient,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub session: *mut V8InspectorSession,
    pub call_frame_id: basic_string<i8>,
    pub restarted: bool,
    pub response_received: bool,
}

impl DeoptOnRestartFrameChannel {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        *(this as *mut V8InspectorChannel) = V8InspectorChannel::new();
        (*this).base_v8_inspector_client = V8InspectorClient::new();
        (*this).base_channel.vptr = &raw const DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_v8_inspector_client.vptr =
            &raw const DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).context = Global::<Context>::with_isolate(isolate, context);
        (*this).session = std::ptr::null_mut::<V8InspectorSession>();
        <basic_string<i8>>::construct(&raw mut (*this).call_frame_id);
        (*this).restarted = false;
        (*this).response_received = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_channel.vptr = &raw const DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_v8_inspector_client.vptr =
            &raw const DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE.0.1.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).call_frame_id);
        Global::<Context>::destroy(&raw mut (*this).context);
        V8InspectorClient::destroy(&raw mut (*this).base_v8_inspector_client);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn set_session(this: *mut Self, session: *mut V8InspectorSession) { (*this).session = session; }

    #[inline]
    pub unsafe fn dispatch_restart_frame(this: *mut Self) {
        if !<basic_string<i8>>::empty(&raw const (*this).call_frame_id) && !(*this).session.is_null() {
            let mut msg = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str(
                    t.p(),
                    c"{\"id\": 2, \"method\": \"Debugger.restartFrame\", \"params\": {\"callFrameId\": \"".as_ptr(),
                    &raw const (*this).call_frame_id,
                );
                add_move_str(&raw mut msg, t.live(), c"\", \"mode\": \"StepInto\"}}".as_ptr());
            }
            let _msg = rt::guard(&raw mut msg);
            let msg_view = StringView::with_characters(
                <basic_string<i8>>::data_mut(&raw mut msg) as *const u8,
                <basic_string<i8>>::size(&raw const msg),
            );
            V8InspectorSessionImpl::dispatch_protocol_message(
                (*this).session as *mut V8InspectorSessionImpl,
                msg_view,
                StringView::new(),
            );
        }
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        if call_id == 2 {
            let i_isolate = (*this).isolate as *mut isolate::Isolate;
            check!(
                !Debug::is_restart_frame_scheduled(isolate::Isolate::debug(i_isolate)),
                c"!i_isolate->debug()->IsRestartFrameScheduled()"
            );
            (*this).response_received = true;
        }
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        let object = message.arrow() as *const StringBuffer;
        let str_view: StringView = ((**(object as *const *const StringBufferVtable)).string)(object);
        rt::object!(basic_string<i8>, message_str = <basic_string<i8>>::construct());
        if StringView::is8_bit(&raw const str_view) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s_and_n(
                    t.p(),
                    StringView::characters8(&raw const str_view) as *const i8,
                    StringView::length(&raw const str_view),
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::assign_move(message_str, t.live());
            }
        } else {
            let mut i: usize = 0;
            while i < StringView::length(&raw const str_view) {
                <basic_string<i8>>::add_assign_i8(
                    message_str,
                    *StringView::characters16(&raw const str_view).add(i) as i8,
                );
                i += 1;
            }
        }
        if <basic_string<i8>>::find_str(message_str, c"Debugger.paused".as_ptr(), 0) != usize::MAX {
            let pos = <basic_string<i8>>::find_str(message_str, SEND_NOTIFICATION_TARGET.p() as *const i8, 0);
            if pos != usize::MAX {
                let start = pos.wrapping_add(15);
                let end = <basic_string<i8>>::find_str(message_str, c"\"".as_ptr(), start);
                if end != usize::MAX {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::substr(t.p(), message_str, start, end.wrapping_sub(start));
                        <basic_string<i8>>::assign_move(&raw mut (*this).call_frame_id, t.live());
                    }
                }
            }
        }
    }
}

pub static SEND_NOTIFICATION_TARGET: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"\"callFrameId\":\""));

impl DeoptOnRestartFrameChannel {
    #[inline]
    pub unsafe fn run_message_loop_on_pause(this: *mut Self, context_group_id: i32) {
        if !(*this).restarted
            && !<basic_string<i8>>::empty(&raw const (*this).call_frame_id)
            && !(*this).session.is_null()
        {
            (*this).restarted = true;
            Self::dispatch_restart_frame(this);
        }
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(this: *mut Self) {}

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn response_received(this: *const Self) -> bool { (*this).response_received }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptOnRestartFrameChannelVtable {
    pub destroy: unsafe fn(*mut DeoptOnRestartFrameChannel),
    pub delete: unsafe fn(*mut DeoptOnRestartFrameChannel),
    pub send_response: unsafe fn(*mut DeoptOnRestartFrameChannel, i32, usize),
    pub send_notification: unsafe fn(*mut DeoptOnRestartFrameChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut DeoptOnRestartFrameChannel),
    pub run_message_loop_on_pause: unsafe fn(*mut DeoptOnRestartFrameChannel, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut DeoptOnRestartFrameChannel),
}

impl rt::Destroy for DeoptOnRestartFrameChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptOnRestartFrameChannel) { DeoptOnRestartFrameChannel::destroy(this) }
}

pub static DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE: rt::Const<(
    rt::VTable<DeoptOnRestartFrameChannelVtable>,
    rt::VTable<V8InspectorClientVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeoptOnRestartFrameChannelVtable {
            destroy: DeoptOnRestartFrameChannel::destroy,
            delete: |p0| unsafe {
                DeoptOnRestartFrameChannel::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe {
                DeoptOnRestartFrameChannel::send_response(p0, p1, rt::same_bytes(p2))
            },
            send_notification: |p0, p1| unsafe {
                DeoptOnRestartFrameChannel::send_notification(p0, rt::same_bytes(p1))
            },
            flush_protocol_notifications: DeoptOnRestartFrameChannel::flush_protocol_notifications,
            run_message_loop_on_pause: DeoptOnRestartFrameChannel::run_message_loop_on_pause,
            quit_message_loop_on_pause: DeoptOnRestartFrameChannel::quit_message_loop_on_pause,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client) as isize),
        type_info: std::ptr::null(),
        slots: V8InspectorClientVtable {
            destroy: |p0| unsafe {
                DeoptOnRestartFrameChannel::destroy(
                    (p0 as *mut u8).sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                        as *mut DeoptOnRestartFrameChannel,
                )
            },
            delete: |p0| unsafe {
                DeoptOnRestartFrameChannel::destroy(
                    (p0 as *mut u8).sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                        as *mut DeoptOnRestartFrameChannel,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                        as *mut rt::c_void,
                );
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                DeoptOnRestartFrameChannel::run_message_loop_on_pause(
                    (p0 as *mut u8).sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                        as *mut DeoptOnRestartFrameChannel,
                    p1,
                )
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_instrumentation_pause(p0, p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                DeoptOnRestartFrameChannel::quit_message_loop_on_pause(
                    (p0 as *mut u8).sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                        as *mut DeoptOnRestartFrameChannel,
                )
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe { V8InspectorClient::run_if_waiting_for_debugger(p0, p1) },
            mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0, p1) },
            unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0, p1) },
            begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0) },
            end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0) },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deep_serialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { V8InspectorClient::value_subtype(p0, rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                V8InspectorClient::description_for_value_subtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                V8InspectorClient::is_inspectable_heap_object(p0, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                V8InspectorClient::ensure_default_context_in_group(p0, p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::begin_ensure_all_contexts_in_group(p0, p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::end_ensure_all_contexts_in_group(p0, p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                V8InspectorClient::install_additional_command_line_api(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::console_api_message(p0, p1, p2, p3, p4, p5, p6, p7)
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::console_api_message_i32(p0, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memory_info: |p0, p1, p2| unsafe { V8InspectorClient::memory_info(p0, p1, rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe { V8InspectorClient::console_time(p0, p1, rt::same_bytes(p2)) },
            console_time_end: |p0, p1, p2| unsafe { V8InspectorClient::console_time_end(p0, p1, rt::same_bytes(p2)) },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(p0, p1, rt::same_bytes(p2), p3)
            },
            console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0, p1) },
            current_time_ms: |p0| unsafe { V8InspectorClient::current_time_ms(p0) },
            start_repeating_timer: |p0, p1, p2, p3| unsafe { V8InspectorClient::start_repeating_timer(p0, p1, p2, p3) },
            cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0, p1) },
            can_execute_scripts: |p0, p1| unsafe { V8InspectorClient::can_execute_scripts(p0, p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                V8InspectorClient::max_async_call_stack_depth_changed(p0, p1)
            },
            resource_name_to_url: |p0, p1| unsafe { V8InspectorClient::resource_name_to_url(p0, p1) },
            generate_unique_id: |p0| unsafe { V8InspectorClient::generate_unique_id(p0) },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestChannelCanDeoptWhenRestartingFrameTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestChannelCanDeoptWhenRestartingFrameTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            channel = DeoptOnRestartFrameChannel::construct(
                isolate,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )
        );
        rt::scoped!(
            UniquePtrV8Inspector,
            inspector = V8Inspector::create(isolate, &raw mut (*channel).base_v8_inspector_client)
        );
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        DeoptOnRestartFrameChannel::set_session(channel, session.get());
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 1, \"method\": \"Debugger.enable\"}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"\n    function target() { debugger; return 42; }\n  ".as_ptr(),
        );
        let result = MaybeLocal::<Value>::to_local_checked(&mut WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"target()".as_ptr(),
        ));
        check_eq!(
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const result),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )),
            42,
            c"result->Int32Value(v8_context()).FromJust() == 42"
        );
        check!(DeoptOnRestartFrameChannel::response_received(channel), c"channel.response_received()");
    }
}

pub static INSPECTOR_TEST_CHANNEL_CAN_DEOPT_WHEN_RESTARTING_FRAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_channel_can_deopt_when_restarting_frame_test_test_info() {
    *INSPECTOR_TEST_CHANNEL_CAN_DEOPT_WHEN_RESTARTING_FRAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestChannelCanDeoptWhenRestartingFrameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ChannelCanDeoptWhenRestartingFrame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1533,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1533,
            ),
            UniquePtrInspectorTestChannelCanDeoptWhenRestartingFrameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestChannelCanDeoptWhenRestartingFrameTest>>(TestFactoryImplVtable::<InspectorTestChannelCanDeoptWhenRestartingFrameTest>::new_inspector_test_channel_can_deopt_when_restarting_frame_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InspectorTestChannelCanDeoptWhenRestartingFrameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_CHANNEL_CAN_DEOPT_WHEN_RESTARTING_FRAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestChannelCanDeoptWhenRestartingFrameTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestChannelCanDeoptWhenRestartingFrameTest),
    pub delete: unsafe fn(*mut InspectorTestChannelCanDeoptWhenRestartingFrameTest),
    pub set_up: unsafe fn(*mut InspectorTestChannelCanDeoptWhenRestartingFrameTest),
    pub tear_down: unsafe fn(*mut InspectorTestChannelCanDeoptWhenRestartingFrameTest),
    pub test_body: unsafe fn(*mut InspectorTestChannelCanDeoptWhenRestartingFrameTest),
    pub setup:
        unsafe fn(*mut InspectorTestChannelCanDeoptWhenRestartingFrameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_CHANNEL_CAN_DEOPT_WHEN_RESTARTING_FRAME_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestChannelCanDeoptWhenRestartingFrameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestChannelCanDeoptWhenRestartingFrameTestVtable {
        destroy: InspectorTestChannelCanDeoptWhenRestartingFrameTest::destroy,
        delete: |p0| unsafe {
            InspectorTestChannelCanDeoptWhenRestartingFrameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestChannelCanDeoptWhenRestartingFrameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestIsTopScriptOpaqueTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestIsTopScriptOpaqueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info: V8ContextInfo = {
            rt::temp!(t, String16);
            V8ContextInfo::new(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                to_string_view({
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                }),
            )
        };
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        let capture = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Some(capture_is_top_script_opaque),
            Local::<Data>::from_local_external(External::make(
                isolate,
                inspector.get() as *mut rt::c_void,
                EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
            )),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ));
        check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::v8_context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::v8_context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"captureIsTopScriptOpaque".as_ptr())), Local::<Value>::from_local_function(capture))), c"v8_context() ->Global() ->Set(v8_context(), NewString(\"captureIsTopScriptOpaque\"), capture) .FromJust()");
        let compile_and_run = InspectorTestIsTopScriptOpaqueTestTestBodyClosure { this_: this };
        InspectorTestIsTopScriptOpaqueTestTestBodyClosure::call(&raw const compile_and_run, c"function nonOpaqueFn() { return captureIsTopScriptOpaque(); }function nonOpaqueEvalFn() { return eval('captureIsTopScriptOpaque()'); }".as_ptr(), c"https://example.com/non-opaque.js".as_ptr(), /* is_opaque= */ false);
        InspectorTestIsTopScriptOpaqueTestTestBodyClosure::call(&raw const compile_and_run, c"function opaqueFn() { return captureIsTopScriptOpaque(); }function opaqueEvalFn() { return eval('captureIsTopScriptOpaque()'); }".as_ptr(), c"https://other.example/opaque.js".as_ptr(), /* is_opaque= */ true);
        // Exercise both scripts (including repeated calls that hit
        // V8Debugger::symbolize()'s m_cachedStackFrames cache) and eval inside each.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::boolean_value(
                        Local::<Value>::arrow(&InspectorTestIsTopScriptOpaqueTestTestBodyClosure::call(
                            &raw const compile_and_run,
                            c"nonOpaqueFn()".as_ptr(),
                            c"https://example.com/caller1.js".as_ptr(),
                            false
                        )),
                        isolate
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1610,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"nonOpaqueFn()\", \"https://example.com/caller1.js\", false) ->BooleanValue(isolate)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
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
                        Local::<Value>::arrow(&InspectorTestIsTopScriptOpaqueTestTestBodyClosure::call(
                            &raw const compile_and_run,
                            c"nonOpaqueFn()".as_ptr(),
                            c"https://other.example/caller2.js".as_ptr(),
                            true
                        )),
                        isolate
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1614,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"nonOpaqueFn()\", \"https://other.example/caller2.js\", true) ->BooleanValue(isolate)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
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
                        Local::<Value>::arrow(&InspectorTestIsTopScriptOpaqueTestTestBodyClosure::call(
                            &raw const compile_and_run,
                            c"opaqueFn()".as_ptr(),
                            c"https://example.com/caller3.js".as_ptr(),
                            false
                        )),
                        isolate
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1617,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"opaqueFn()\", \"https://example.com/caller3.js\", false) ->BooleanValue(isolate)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                        Local::<Value>::arrow(&InspectorTestIsTopScriptOpaqueTestTestBodyClosure::call(
                            &raw const compile_and_run,
                            c"opaqueFn()".as_ptr(),
                            c"https://other.example/caller4.js".as_ptr(),
                            true
                        )),
                        isolate
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1620,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"opaqueFn()\", \"https://other.example/caller4.js\", true) ->BooleanValue(isolate)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                        Local::<Value>::arrow(&InspectorTestIsTopScriptOpaqueTestTestBodyClosure::call(
                            &raw const compile_and_run,
                            c"nonOpaqueEvalFn()".as_ptr(),
                            c"https://other.example/caller5.js".as_ptr(),
                            true
                        )),
                        isolate
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1624,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"nonOpaqueEvalFn()\", \"https://other.example/caller5.js\", true) ->BooleanValue(isolate)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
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
                        Local::<Value>::arrow(&InspectorTestIsTopScriptOpaqueTestTestBodyClosure::call(
                            &raw const compile_and_run,
                            c"opaqueEvalFn()".as_ptr(),
                            c"https://example.com/caller6.js".as_ptr(),
                            false
                        )),
                        isolate
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // is_opaque=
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1628,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"compile_and_run(\"opaqueEvalFn()\", \"https://example.com/caller6.js\", false) ->BooleanValue(isolate)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static INSPECTOR_TEST_IS_TOP_SCRIPT_OPAQUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_is_top_script_opaque_test_test_info() {
    *INSPECTOR_TEST_IS_TOP_SCRIPT_OPAQUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestIsTopScriptOpaqueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsTopScriptOpaque".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1562,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1562,
            ),
            UniquePtrInspectorTestIsTopScriptOpaqueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestIsTopScriptOpaqueTest>>(TestFactoryImplVtable::<InspectorTestIsTopScriptOpaqueTest>::new_inspector_test_is_top_script_opaque_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestIsTopScriptOpaqueTestTestBodyClosure {
    pub this_: *mut InspectorTestIsTopScriptOpaqueTest,
}

impl InspectorTestIsTopScriptOpaqueTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, source: *const i8, url: *const i8, is_opaque: bool) -> Local<Value> {
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    (*this).this_
                        as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                    url
                )),
                /* resource_line_offset= */ 0,
                /* resource_column_offset= */ 0,
                /* resource_is_shared_cross_origin= */ false,
                /* script_id= */ -1,
                /* source_map_url= */ Local::<Value>::new(),
                /* resource_is_opaque= */ is_opaque,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::v8_context((*this).this_ as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string((*this).this_ as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, source), origin));
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                (*this).this_
                    as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
            ),
        ))
    }
}

impl InspectorTestIsTopScriptOpaqueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_IS_TOP_SCRIPT_OPAQUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestIsTopScriptOpaqueTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestIsTopScriptOpaqueTest),
    pub delete: unsafe fn(*mut InspectorTestIsTopScriptOpaqueTest),
    pub set_up: unsafe fn(*mut InspectorTestIsTopScriptOpaqueTest),
    pub tear_down: unsafe fn(*mut InspectorTestIsTopScriptOpaqueTest),
    pub test_body: unsafe fn(*mut InspectorTestIsTopScriptOpaqueTest),
    pub setup: unsafe fn(*mut InspectorTestIsTopScriptOpaqueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_IS_TOP_SCRIPT_OPAQUE_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestIsTopScriptOpaqueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestIsTopScriptOpaqueTestVtable {
        destroy: InspectorTestIsTopScriptOpaqueTest::destroy,
        delete: |p0| unsafe {
            InspectorTestIsTopScriptOpaqueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestIsTopScriptOpaqueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateOnPauseChannel {
    pub base_channel: V8InspectorChannel,
    pub base_v8_inspector_client: V8InspectorClient,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub session: *mut V8InspectorSession,
    pub terminated: bool,
    pub responses: MapStringBasicStringI32,
}

impl TerminateOnPauseChannel {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        *(this as *mut V8InspectorChannel) = V8InspectorChannel::new();
        (*this).base_v8_inspector_client = V8InspectorClient::new();
        (*this).base_channel.vptr = &raw const TERMINATE_ON_PAUSE_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_v8_inspector_client.vptr =
            &raw const TERMINATE_ON_PAUSE_CHANNEL_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).context = Global::<Context>::with_isolate(isolate, context);
        (*this).session = std::ptr::null_mut::<V8InspectorSession>();
        (*this).terminated = false;
        MapStringBasicStringI32::construct(&raw mut (*this).responses);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_channel.vptr = &raw const TERMINATE_ON_PAUSE_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_v8_inspector_client.vptr =
            &raw const TERMINATE_ON_PAUSE_CHANNEL_VTABLE.0.1.slots as *const rt::Table;
        MapStringBasicStringI32::destroy::<__tree_node<ValueTypeStringBasicStringI32, PairI32ConstString>, ()>(
            &raw mut (*this).responses,
        );
        Global::<Context>::destroy(&raw mut (*this).context);
        V8InspectorClient::destroy(&raw mut (*this).base_v8_inspector_client);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn set_session(this: *mut Self, session: *mut V8InspectorSession) { (*this).session = session; }

    #[inline]
    pub unsafe fn reset_pause_state(this: *mut Self) { (*this).terminated = false; }

    #[inline]
    pub unsafe fn ensure_default_context_in_group(this: *mut Self, context_group_id: i32) -> Local<Context> {
        PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        rt::local!(str16, String16);
        let object = message.arrow() as *const StringBuffer;
        to_string16(str16, &((**(object as *const *const StringBufferVtable)).string)(object));
        let _str16 = rt::guard(str16);
        {
            rt::temp!(t, basic_string<i8>);
            String16::utf8(t.p(), str16);
            let a = t.live();
            <basic_string<i8>>::assign_move(
                MapStringBasicStringI32::index(&raw mut (*this).responses, &raw const call_id),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
    }

    #[inline]
    pub unsafe fn run_message_loop_on_pause(this: *mut Self, context_group_id: i32) {
        if !(*this).terminated && !(*this).session.is_null() {
            (*this).terminated = true;
            {
                rt::temp!(t, String16);
                V8InspectorSessionImpl::dispatch_protocol_message(
                    (*this).session as *mut V8InspectorSessionImpl,
                    to_string_view({
                        String16::construct_from_str(
                            t.p(),
                            c"{\"id\": 100, \"method\": \"Runtime.terminateExecution\"}".as_ptr(),
                        );
                        t.live()
                    }),
                    StringView::new(),
                );
            }
            {
                rt::temp!(t, String16);
                V8InspectorSessionImpl::dispatch_protocol_message(
                    (*this).session as *mut V8InspectorSessionImpl,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{\"id\": 101, \"method\": \"Debugger.resume\"}".as_ptr());
                        t.live()
                    }),
                    StringView::new(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(this: *mut Self) {}

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn response(this: *mut Self, call_id: i32) -> *const basic_string<i8> {
        MapStringBasicStringI32::index(&raw mut (*this).responses, &raw const call_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateOnPauseChannelVtable {
    pub destroy: unsafe fn(*mut TerminateOnPauseChannel),
    pub delete: unsafe fn(*mut TerminateOnPauseChannel),
    pub send_response: unsafe fn(*mut TerminateOnPauseChannel, i32, usize),
    pub send_notification: unsafe fn(*mut TerminateOnPauseChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut TerminateOnPauseChannel),
    pub ensure_default_context_in_group: unsafe fn(*mut TerminateOnPauseChannel, i32) -> Local<Context>,
    pub run_message_loop_on_pause: unsafe fn(*mut TerminateOnPauseChannel, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut TerminateOnPauseChannel),
}

impl rt::Destroy for TerminateOnPauseChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut TerminateOnPauseChannel) { TerminateOnPauseChannel::destroy(this) }
}

pub static TERMINATE_ON_PAUSE_CHANNEL_VTABLE: rt::Const<(
    rt::VTable<TerminateOnPauseChannelVtable>,
    rt::VTable<V8InspectorClientVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TerminateOnPauseChannelVtable {
            destroy: TerminateOnPauseChannel::destroy,
            delete: |p0| unsafe {
                TerminateOnPauseChannel::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe { TerminateOnPauseChannel::send_response(p0, p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { TerminateOnPauseChannel::send_notification(p0, rt::same_bytes(p1)) },
            flush_protocol_notifications: TerminateOnPauseChannel::flush_protocol_notifications,
            ensure_default_context_in_group: TerminateOnPauseChannel::ensure_default_context_in_group,
            run_message_loop_on_pause: TerminateOnPauseChannel::run_message_loop_on_pause,
            quit_message_loop_on_pause: TerminateOnPauseChannel::quit_message_loop_on_pause,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client) as isize),
        type_info: std::ptr::null(),
        slots: V8InspectorClientVtable {
            destroy: |p0| unsafe {
                TerminateOnPauseChannel::destroy(
                    (p0 as *mut u8).sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                        as *mut TerminateOnPauseChannel,
                )
            },
            delete: |p0| unsafe {
                TerminateOnPauseChannel::destroy(
                    (p0 as *mut u8).sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                        as *mut TerminateOnPauseChannel,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                    as *mut rt::c_void);
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                TerminateOnPauseChannel::run_message_loop_on_pause(
                    (p0 as *mut u8).sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                        as *mut TerminateOnPauseChannel,
                    p1,
                )
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_instrumentation_pause(p0, p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                TerminateOnPauseChannel::quit_message_loop_on_pause(
                    (p0 as *mut u8).sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                        as *mut TerminateOnPauseChannel,
                )
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe { V8InspectorClient::run_if_waiting_for_debugger(p0, p1) },
            mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0, p1) },
            unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0, p1) },
            begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0) },
            end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0) },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deep_serialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { V8InspectorClient::value_subtype(p0, rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                V8InspectorClient::description_for_value_subtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                V8InspectorClient::is_inspectable_heap_object(p0, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                TerminateOnPauseChannel::ensure_default_context_in_group(
                    (p0 as *mut u8).sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                        as *mut TerminateOnPauseChannel,
                    p1,
                )
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::begin_ensure_all_contexts_in_group(p0, p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::end_ensure_all_contexts_in_group(p0, p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                V8InspectorClient::install_additional_command_line_api(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::console_api_message(p0, p1, p2, p3, p4, p5, p6, p7)
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::console_api_message_i32(p0, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memory_info: |p0, p1, p2| unsafe { V8InspectorClient::memory_info(p0, p1, rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe { V8InspectorClient::console_time(p0, p1, rt::same_bytes(p2)) },
            console_time_end: |p0, p1, p2| unsafe { V8InspectorClient::console_time_end(p0, p1, rt::same_bytes(p2)) },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(p0, p1, rt::same_bytes(p2), p3)
            },
            console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0, p1) },
            current_time_ms: |p0| unsafe { V8InspectorClient::current_time_ms(p0) },
            start_repeating_timer: |p0, p1, p2, p3| unsafe { V8InspectorClient::start_repeating_timer(p0, p1, p2, p3) },
            cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0, p1) },
            can_execute_scripts: |p0, p1| unsafe { V8InspectorClient::can_execute_scripts(p0, p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                V8InspectorClient::max_async_call_stack_depth_changed(p0, p1)
            },
            resource_name_to_url: |p0, p1| unsafe { V8InspectorClient::resource_name_to_url(p0, p1) },
            generate_unique_id: |p0| unsafe { V8InspectorClient::generate_unique_id(p0) },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

pub unsafe fn query_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    query_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn query_callback(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
    Intercepted::Yes
}

pub unsafe fn throwing_descriptor_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    throwing_descriptor_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn throwing_descriptor_callback(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let mut thrown_val = Local::<Value>::new();
    if MaybeLocal::<Value>::to_local(
        &Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                rt::literal(b"thrownObj\0"),
                NewStringType::Normal,
            )),
        ),
        &raw mut thrown_val,
    ) {
        Isolate::throw_exception(isolate, thrown_val);
    }
    Intercepted::Yes
}

pub unsafe fn enumerator_callback(info: *const PropertyCallbackInfo<Array>) {
    let isolate = PropertyCallbackInfo::<Array>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let arr = Array::make(isolate, 1);
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set_u32(
            Local::<Array>::arrow(&raw const arr) as *mut Object,
            context,
            0,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                rt::literal(b"prop\0"),
                NewStringType::Normal
            ))
        )),
        c"arr->Set(context, 0, v8::String::NewFromUtf8Literal(isolate, \"prop\")) .FromJust()"
    );
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), arr);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestGetPropertiesTerminationInAccessorPreviewTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestGetPropertiesTerminationInAccessorPreviewTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            channel = TerminateOnPauseChannel::construct(
                isolate,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )
        );
        rt::scoped!(
            UniquePtrV8Inspector,
            inspector = V8Inspector::create(isolate, &raw mut (*channel).base_v8_inspector_client)
        );
        let context_info = V8ContextInfo::new(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            StringView::new(),
        );
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = {
                rt::temp!(t, String16);
                let object_2 = inspector.arrow();
                V8InspectorImpl::connect(
                    object_2 as *mut V8InspectorImpl,
                    1,
                    channel as *mut V8InspectorChannel,
                    to_string_view({
                        String16::construct_from_str(t.p(), c"{}".as_ptr());
                        t.live()
                    }),
                    ClientTrustLevel::FullyTrusted,
                    SessionPauseState::NotWaitingForDebugger,
                )
            }
        );
        TerminateOnPauseChannel::set_session(channel, session.get());
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 1, \"method\": \"Runtime.enable\"}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, String16);
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                to_string_view({
                    String16::construct_from_str(t.p(), c"{\"id\": 2, \"method\": \"Debugger.enable\"}".as_ptr());
                    t.live()
                }),
                StringView::new(),
            );
        }
        let tmpl = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&raw const tmpl),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                /* getter= */ None,
                /* setter= */ None,
                /* query= */ Some(query_callback_plain),
                /* deleter= */ None,
                /* enumerator= */ Some(enumerator_callback),
                /* definer= */ None,
                /* descriptor= */ Some(throwing_descriptor_callback_plain),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        let interceptor_obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"interceptorObj".as_ptr()
                )),
                Local::<Value>::from_local_object(interceptor_obj)
            )),
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"interceptorObj\"), interceptor_obj) .FromJust()"
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\n    var log = [];\n    var pausing = false;\n    function makeError(tag, terminate) {\n      const err = new Error();\n      Object.setPrototypeOf(err, {\n        get name() {\n          if (pausing && terminate) return 'Error';\n          log.push(tag);\n          if (terminate) {\n            pausing = true;\n            Promise.resolve().then(() => log.push('microtask'));\n            debugger;\n            for (;;) {}\n          }\n          return tag;\n        },\n      });\n      return err;\n    }\n    globalThis.err1 = makeError('err1', true);\n    globalThis.err2 = makeError('err2', false);\n\n    const targetFn = () => {};\n    targetFn.e = globalThis.err1;\n\n    globalThis.getterTarget = Promise.resolve(globalThis.err2);\n    Object.defineProperty(globalThis.getterTarget, 'prop', {\n      get: new Proxy(targetFn, {}),\n      enumerable: true,\n      configurable: true,\n    });\n\n    globalThis.setterTarget = Promise.resolve(globalThis.err2);\n    Object.defineProperty(globalThis.setterTarget, 'prop', {\n      set: new Proxy(targetFn, {}),\n      enumerable: true,\n      configurable: true,\n    });\n\n    globalThis.thrownObj = { e: globalThis.err1 };\n\n    globalThis.exceptionTarget = Promise.resolve(globalThis.err2);\n    Object.setPrototypeOf(globalThis.exceptionTarget, globalThis.interceptorObj);\n  ".as_ptr());
        let mut test_cases: [InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase; 3] = [
            InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase {
                expr: c"globalThis.getterTarget".as_ptr(),
                own_properties: true,
            },
            InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase {
                expr: c"globalThis.setterTarget".as_ptr(),
                own_properties: true,
            },
            InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase {
                expr: c"globalThis.exceptionTarget".as_ptr(),
                own_properties: false,
            },
        ];
        let mut next_id: i32 = 3;
        for test_case in rt::each_in(&raw mut test_cases) {
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"log = []; pausing = false;".as_ptr(),
            );
            TerminateOnPauseChannel::reset_pause_state(channel);
            let eval_id = next_id;
            next_id = next_id.wrapping_add(1);
            let mut eval_msg = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                add_move_move(
                    t_5.p(),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_str_move(t_2.p(), c"{\"id\": ".as_ptr(), {
                                    to_string(t.p(), eval_id);
                                    t.live()
                                });
                                t_2.live()
                            },
                            c", \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t_4.p(), (*test_case).expr, rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                );
                add_move_str(&raw mut eval_msg, t_5.live(), c"\"}}".as_ptr());
            }
            let _eval_msg = rt::guard(&raw mut eval_msg);
            let eval_view = StringView::with_characters(
                <basic_string<i8>>::data_mut(&raw mut eval_msg) as *const u8,
                <basic_string<i8>>::size(&raw const eval_msg),
            );
            let object_2 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_2 as *mut V8InspectorSessionImpl,
                eval_view,
                StringView::new(),
            );
            let eval_response = TerminateOnPauseChannel::response(channel, eval_id);
            let mut start = <basic_string<i8>>::find_str(
                eval_response,
                INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_TEST_BODY_OBJECT_ID_KEY.p()
                    as *const i8,
                0,
            );
            check_ne_2!(start, c"start != std::string::npos");
            start = start.wrapping_add(12);
            let end = <basic_string<i8>>::find_str(eval_response, c"\"".as_ptr(), start);
            check_ne_2!(end, c"end != std::string::npos");
            let mut object_id = rt::room!(basic_string<i8>);
            <basic_string<i8>>::substr(&raw mut object_id, eval_response, start, end.wrapping_sub(start));
            let _object_id = rt::guard(&raw mut object_id);
            let get_props_id = next_id;
            next_id = next_id.wrapping_add(1);
            let mut get_props_msg = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                add_move_str(
                    t_6.p(),
                    {
                        add_move_str(
                            t_5.p(),
                            {
                                add_move(
                                    t_4.p(),
                                    {
                                        add_move_str(
                                            t_3.p(),
                                            {
                                                add_str_move(t_2.p(), c"{\"id\": ".as_ptr(), {
                                                    to_string(t.p(), get_props_id);
                                                    t.live()
                                                });
                                                t_2.live()
                                            },
                                            c", \"method\": \"Runtime.getProperties\", \"params\": {\"objectId\": \""
                                                .as_ptr(),
                                        );
                                        t_3.live()
                                    },
                                    &raw const object_id,
                                );
                                t_4.live()
                            },
                            c"\", \"ownProperties\": ".as_ptr(),
                        );
                        t_5.live()
                    },
                    if (*test_case).own_properties { c"true".as_ptr() } else { c"false".as_ptr() },
                );
                add_move_str(&raw mut get_props_msg, t_6.live(), c", \"generatePreview\": true}}".as_ptr());
            }
            let _get_props_msg = rt::guard(&raw mut get_props_msg);
            let get_props_view = StringView::with_characters(
                <basic_string<i8>>::data_mut(&raw mut get_props_msg) as *const u8,
                <basic_string<i8>>::size(&raw const get_props_msg),
            );
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                get_props_view,
                StringView::new(),
            );
            let get_props_response = TerminateOnPauseChannel::response(channel, get_props_id);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_usize(
                    &raw mut gtest_ar,
                    c"get_props_response.find(\"\\\"error\\\":\")".as_ptr(),
                    c"std::string::npos".as_ptr(),
                    &<basic_string<i8>>::find_str(get_props_response, c"\"error\":".as_ptr(), 0),
                    NPOS_STATIC.p(),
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
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            1838,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_usize(
                    &raw mut gtest_ar,
                    c"get_props_response.find(\"\\\"message\\\":\\\"Execution was terminated\\\"\")".as_ptr(),
                    c"std::string::npos".as_ptr(),
                    &<basic_string<i8>>::find_str(
                        get_props_response,
                        c"\"message\":\"Execution was terminated\"".as_ptr(),
                        0,
                    ),
                    NPOS_STATIC.p(),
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
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            1841,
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
                    c"get_props_response.find(\"\\\"result\\\":[\")".as_ptr(),
                    c"std::string::npos".as_ptr(),
                    &<basic_string<i8>>::find_str(get_props_response, c"\"result\":[".as_ptr(), 0),
                    NPOS_STATIC.p(),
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
                            c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            1842,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let log_json = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"JSON.stringify(log)".as_ptr(),
            );
            rt::object!(log_utf8 = Utf8Value::construct(isolate, log_json));
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(log_utf8), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_string_2(t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"[\"err1\"]".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            };
            rt::check!(_cmp, v8_fatal, c"std::string(*log_utf8) == std::string(\"[\\\"err1\\\"]\")");
        }
    }
}

pub static INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_get_properties_termination_in_accessor_preview_test_test_info() {
    *INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestGetPropertiesTerminationInAccessorPreviewTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetPropertiesTerminationInAccessorPreview".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1711,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1711,
            ),
            UniquePtrInspectorTestGetPropertiesTerminationInAccessorPreviewTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<InspectorTestGetPropertiesTerminationInAccessorPreviewTest>,
                >(TestFactoryImplVtable::<
                    InspectorTestGetPropertiesTerminationInAccessorPreviewTest,
                >::new_inspector_test_get_properties_termination_in_accessor_preview_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase {
    pub expr: *const i8,
    pub own_properties: bool,
}

pub static INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_TEST_BODY_OBJECT_ID_KEY: rt::Const<
    [i8; 13],
> = rt::Const::new(rt::chars(b"\"objectId\":\""));

impl InspectorTestGetPropertiesTerminationInAccessorPreviewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestGetPropertiesTerminationInAccessorPreviewTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestGetPropertiesTerminationInAccessorPreviewTest),
    pub delete: unsafe fn(*mut InspectorTestGetPropertiesTerminationInAccessorPreviewTest),
    pub set_up: unsafe fn(*mut InspectorTestGetPropertiesTerminationInAccessorPreviewTest),
    pub tear_down: unsafe fn(*mut InspectorTestGetPropertiesTerminationInAccessorPreviewTest),
    pub test_body: unsafe fn(*mut InspectorTestGetPropertiesTerminationInAccessorPreviewTest),
    pub setup: unsafe fn(
        *mut InspectorTestGetPropertiesTerminationInAccessorPreviewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestGetPropertiesTerminationInAccessorPreviewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestGetPropertiesTerminationInAccessorPreviewTestVtable {
        destroy: InspectorTestGetPropertiesTerminationInAccessorPreviewTest::destroy,
        delete: |p0| unsafe {
            InspectorTestGetPropertiesTerminationInAccessorPreviewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestGetPropertiesTerminationInAccessorPreviewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn utf8_view(str_: *const basic_string<i8>) -> StringView {
    StringView::with_characters(<basic_string<i8>>::data(str_) as *const u8, <basic_string<i8>>::size(str_))
}

pub unsafe fn view_to_utf8(ret: *mut basic_string<i8>, isolate: *mut Isolate, view: *const StringView) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let str_: Local<String> = if StringView::is8_bit(view) {
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_one_byte(
            isolate,
            StringView::characters8(view),
            NewStringType::Normal,
            StringView::length(view) as i32,
        ))
    } else {
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_two_byte(
            isolate,
            StringView::characters16(view),
            NewStringType::Normal,
            StringView::length(view) as i32,
        ))
    };
    rt::object!(utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(str_)));
    <basic_string<i8>>::construct_with_s_and_n(
        ret,
        Utf8Value::deref(utf8),
        Utf8Value::length(utf8),
        rt::zeroed!(allocator<i8>),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstrumentationPauseClient {
    pub base_v8_inspector_client: V8InspectorClient,
    pub base_channel: V8InspectorChannel,
    pub isolate: *mut Isolate,
    pub on_pause: function_6,
    pub entered_count: i32,
    pub quit_count: i32,
    pub last_response_has_error: bool,
    pub last_script_id: basic_string<i8>,
}

impl InstrumentationPauseClient {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_v8_inspector_client.vptr =
            &raw const INSTRUMENTATION_PAUSE_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_channel.vptr = &raw const INSTRUMENTATION_PAUSE_CLIENT_VTABLE.0.1.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).last_script_id);
        function_6::destroy(&raw mut (*this).on_pause);
        V8InspectorChannel::destroy(&raw mut (*this).base_channel);
        V8InspectorClient::destroy(this as *mut V8InspectorClient);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut V8InspectorClient) = V8InspectorClient::new();
        (*this).base_channel = V8InspectorChannel::new();
        (*this).base_v8_inspector_client.vptr =
            &raw const INSTRUMENTATION_PAUSE_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_channel.vptr = &raw const INSTRUMENTATION_PAUSE_CLIENT_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).on_pause = function_6::new();
        (*this).entered_count = 0;
        (*this).quit_count = 0;
        (*this).last_response_has_error = false;
        <basic_string<i8>>::construct(&raw mut (*this).last_script_id);
    }

    #[inline]
    pub unsafe fn run_message_loop_on_instrumentation_pause(this: *mut Self, context_group_id: i32) {
        (*this).entered_count = (*this).entered_count.wrapping_add(1);
        if function_6::to_bool(&raw const (*this).on_pause) {
            rt::scoped!(function_6, callback = function_6::new_move(&raw mut (*this).on_pause));
            function_6::call(&raw const callback);
        }
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(this: *mut Self) {
        (*this).quit_count = (*this).quit_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn send_response(this: *mut Self, call_id: i32, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        if message.to_bool() {
            rt::object!(
                basic_string<i8>,
                s = view_to_utf8((*this).isolate, &{
                    let object = message.arrow() as *const StringBuffer;
                    ((**(object as *const *const StringBufferVtable)).string)(object)
                })
            );
            (*this).last_response_has_error = <basic_string<i8>>::find_str(s, c"\"error\"".as_ptr(), 0) != usize::MAX;
        }
    }

    #[inline]
    pub unsafe fn send_notification(this: *mut Self, mut message: UniquePtrStringBuffer) {
        let _message = rt::guard(&raw mut message);
        if !message.to_bool() {
            return;
        }
        rt::object!(
            basic_string<i8>,
            s = view_to_utf8((*this).isolate, &{
                let object = message.arrow() as *const StringBuffer;
                ((**(object as *const *const StringBufferVtable)).string)(object)
            })
        );
        if <basic_string<i8>>::find_str(s, c"Debugger.scriptParsed".as_ptr(), 0) == usize::MAX {
            return;
        }
        rt::object!(
            basic_string<i8>,
            key = <basic_string<i8>>::construct_with_s(c"\"scriptId\":\"".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let pos = <basic_string<i8>>::find(s, key, 0);
        if pos == usize::MAX {
            return;
        }
        let start = pos.wrapping_add(<basic_string<i8>>::size(key));
        let end = <basic_string<i8>>::find_2(s, b'"' as i8, start);
        if end != usize::MAX {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), s, start, end.wrapping_sub(start));
                <basic_string<i8>>::assign_move(&raw mut (*this).last_script_id, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}

    #[inline]
    pub unsafe fn set_on_pause(this: *mut Self, callback: *mut function_6) {
        function_6::assign_move(&raw mut (*this).on_pause, callback);
    }

    #[inline]
    pub unsafe fn entered_count(this: *const Self) -> i32 { (*this).entered_count }

    #[inline]
    pub unsafe fn quit_count(this: *const Self) -> i32 { (*this).quit_count }

    #[inline]
    pub unsafe fn last_response_has_error(this: *const Self) -> bool { (*this).last_response_has_error }

    #[inline]
    pub unsafe fn last_script_id(this: *const Self) -> *const basic_string<i8> { &raw const (*this).last_script_id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstrumentationPauseClientVtable {
    pub destroy: unsafe fn(*mut InstrumentationPauseClient),
    pub delete: unsafe fn(*mut InstrumentationPauseClient),
    pub run_message_loop_on_pause: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub run_message_loop_on_instrumentation_pause: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut InstrumentationPauseClient),
    pub run_if_waiting_for_debugger: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub mute_metrics: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub unmute_metrics: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub begin_user_gesture: unsafe fn(*mut InstrumentationPauseClient),
    pub end_user_gesture: unsafe fn(*mut InstrumentationPauseClient),
    pub deep_serialize:
        unsafe fn(*mut InstrumentationPauseClient, usize, i32, usize) -> UniquePtrDeepSerializationResult,
    pub value_subtype: unsafe fn(*mut InstrumentationPauseClient, usize) -> UniquePtrStringBuffer,
    pub description_for_value_subtype:
        unsafe fn(*mut InstrumentationPauseClient, usize, usize) -> UniquePtrStringBuffer,
    pub is_inspectable_heap_object: unsafe fn(*mut InstrumentationPauseClient, usize) -> bool,
    pub ensure_default_context_in_group: unsafe fn(*mut InstrumentationPauseClient, i32) -> Local<Context>,
    pub begin_ensure_all_contexts_in_group: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub end_ensure_all_contexts_in_group: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub install_additional_command_line_api: unsafe fn(*mut InstrumentationPauseClient, usize, usize),
    pub console_api_message: unsafe fn(
        *mut InstrumentationPauseClient,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub console_api_message_2: unsafe fn(
        *mut InstrumentationPauseClient,
        i32,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memory_info: unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub console_time: unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize),
    pub console_time_end: unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize),
    pub console_time_stamp: unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize),
    pub console_time_stamp_with_args:
        unsafe fn(*mut InstrumentationPauseClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub console_clear: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub current_time_ms: unsafe fn(*mut InstrumentationPauseClient) -> f64,
    pub start_repeating_timer:
        unsafe fn(*mut InstrumentationPauseClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancel_timer: unsafe fn(*mut InstrumentationPauseClient, *mut rt::c_void),
    pub can_execute_scripts: unsafe fn(*mut InstrumentationPauseClient, i32) -> bool,
    pub max_async_call_stack_depth_changed: unsafe fn(*mut InstrumentationPauseClient, i32),
    pub resource_name_to_url: unsafe fn(*mut InstrumentationPauseClient, *const StringView) -> UniquePtrStringBuffer,
    pub generate_unique_id: unsafe fn(*mut InstrumentationPauseClient) -> isize,
    pub dispatch_error: unsafe fn(*mut InstrumentationPauseClient, usize, usize, usize),
    pub send_response: unsafe fn(*mut InstrumentationPauseClient, i32, usize),
    pub send_notification: unsafe fn(*mut InstrumentationPauseClient, usize),
    pub flush_protocol_notifications: unsafe fn(*mut InstrumentationPauseClient),
}

impl rt::Destroy for InstrumentationPauseClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstrumentationPauseClient) { InstrumentationPauseClient::destroy(this) }
}

pub static INSTRUMENTATION_PAUSE_CLIENT_VTABLE: rt::Const<(
    rt::VTable<InstrumentationPauseClientVtable>,
    rt::VTable<V8InspectorChannelVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstrumentationPauseClientVtable {
            destroy: InstrumentationPauseClient::destroy,
            delete: |p0| unsafe {
                InstrumentationPauseClient::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_pause(p0 as *mut V8InspectorClient, p1)
            },
            run_message_loop_on_instrumentation_pause:
                InstrumentationPauseClient::run_message_loop_on_instrumentation_pause,
            quit_message_loop_on_pause: InstrumentationPauseClient::quit_message_loop_on_pause,
            run_if_waiting_for_debugger: |p0, p1| unsafe {
                V8InspectorClient::run_if_waiting_for_debugger(p0 as *mut V8InspectorClient, p1)
            },
            mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0 as *mut V8InspectorClient, p1) },
            unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0 as *mut V8InspectorClient, p1) },
            begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0 as *mut V8InspectorClient) },
            end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0 as *mut V8InspectorClient) },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deep_serialize(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            value_subtype: |p0, p1| unsafe {
                V8InspectorClient::value_subtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                V8InspectorClient::description_for_value_subtype(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                V8InspectorClient::is_inspectable_heap_object(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                V8InspectorClient::ensure_default_context_in_group(p0 as *mut V8InspectorClient, p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::begin_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::end_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                V8InspectorClient::install_additional_command_line_api(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::console_api_message(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                V8InspectorClient::console_api_message_i32(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7, p8)
            },
            memory_info: |p0, p1, p2| unsafe {
                V8InspectorClient::memory_info(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_end(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(
                    p0 as *mut V8InspectorClient,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                )
            },
            console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0 as *mut V8InspectorClient, p1) },
            current_time_ms: |p0| unsafe { V8InspectorClient::current_time_ms(p0 as *mut V8InspectorClient) },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::start_repeating_timer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0 as *mut V8InspectorClient, p1) },
            can_execute_scripts: |p0, p1| unsafe {
                V8InspectorClient::can_execute_scripts(p0 as *mut V8InspectorClient, p1)
            },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                V8InspectorClient::max_async_call_stack_depth_changed(p0 as *mut V8InspectorClient, p1)
            },
            resource_name_to_url: |p0, p1| unsafe {
                V8InspectorClient::resource_name_to_url(p0 as *mut V8InspectorClient, p1)
            },
            generate_unique_id: |p0| unsafe { V8InspectorClient::generate_unique_id(p0 as *mut V8InspectorClient) },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            send_response: |p0, p1, p2| unsafe {
                InstrumentationPauseClient::send_response(p0, p1, rt::same_bytes(p2))
            },
            send_notification: |p0, p1| unsafe {
                InstrumentationPauseClient::send_notification(p0, rt::same_bytes(p1))
            },
            flush_protocol_notifications: InstrumentationPauseClient::flush_protocol_notifications,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(InstrumentationPauseClient, base_channel) as isize),
        type_info: std::ptr::null(),
        slots: V8InspectorChannelVtable {
            destroy: |p0| unsafe {
                InstrumentationPauseClient::destroy(
                    (p0 as *mut u8).sub(offset_of!(InstrumentationPauseClient, base_channel))
                        as *mut InstrumentationPauseClient,
                )
            },
            delete: |p0| unsafe {
                InstrumentationPauseClient::destroy(
                    (p0 as *mut u8).sub(offset_of!(InstrumentationPauseClient, base_channel))
                        as *mut InstrumentationPauseClient,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(InstrumentationPauseClient, base_channel)) as *mut rt::c_void
                );
            },
            send_response: |p0, p1, p2| unsafe {
                InstrumentationPauseClient::send_response(
                    (p0 as *mut u8).sub(offset_of!(InstrumentationPauseClient, base_channel))
                        as *mut InstrumentationPauseClient,
                    p1,
                    rt::same_bytes(p2),
                )
            },
            send_notification: |p0, p1| unsafe {
                InstrumentationPauseClient::send_notification(
                    (p0 as *mut u8).sub(offset_of!(InstrumentationPauseClient, base_channel))
                        as *mut InstrumentationPauseClient,
                    rt::same_bytes(p1),
                )
            },
            flush_protocol_notifications: |p0| unsafe {
                InstrumentationPauseClient::flush_protocol_notifications(
                    (p0 as *mut u8).sub(offset_of!(InstrumentationPauseClient, base_channel))
                        as *mut InstrumentationPauseClient,
                )
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        rt::object!(client = InstrumentationPauseClient::construct(isolate));
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, client as *mut V8InspectorClient));
        let object = inspector.arrow();
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = V8InspectorImpl::connect(
                object as *mut V8InspectorImpl,
                1,
                &raw mut (*client).base_channel,
                StringView::new(),
                ClientTrustLevel::FullyTrusted,
                SessionPauseState::NotWaitingForDebugger
            )
        );
        let object_2 = inspector.arrow();
        V8InspectorImpl::context_created(
            object_2 as *mut V8InspectorImpl,
            &V8ContextInfo::new(context, 1, StringView::new()),
        );
        {
            rt::temp!(t, basic_string<i8>);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"id\":1,\"method\":\"Runtime.enable\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"id\":2,\"method\":\"Debugger.enable\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(t.p(), c"{\"id\":3,\"method\":\"Debugger.setInstrumentationBreakpoint\",\"params\":{\"instrumentation\":\"beforeScriptExecution\"}}".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, function_6);
            function_6::construct::<
                InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure,
            >(
                t.p(),
                InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure {
                    session: &raw mut session,
                },
            );
            InstrumentationPauseClient::set_on_pause(client, t.live());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function f1() { return 1; } f1();".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"client.entered_count()".as_ptr(),
                &1,
                &InstrumentationPauseClient::entered_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1958,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &1,
                &InstrumentationPauseClient::quit_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1959,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"id\":11,\"method\":\"Debugger.resume\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, function_6);
            function_6::construct::<
                InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2,
            >(
                t.p(),
                InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2 {
                    session: &raw mut session,
                },
            );
            InstrumentationPauseClient::set_on_pause(client, t.live());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function f2() { return 2; } f2();".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"client.entered_count()".as_ptr(),
                &2,
                &InstrumentationPauseClient::entered_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1968,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &2,
                &InstrumentationPauseClient::quit_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1969,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"id\":13,\"method\":\"Debugger.resume\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, function_6);
            function_6::construct::<
                InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3,
            >(
                t.p(),
                InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3 {
                    session: &raw mut session,
                },
            );
            InstrumentationPauseClient::set_on_pause(client, t.live());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function f3() { return 3; } f3();".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"client.entered_count()".as_ptr(),
                &3,
                &InstrumentationPauseClient::entered_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1978,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &3,
                &InstrumentationPauseClient::quit_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1979,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            let object_3 = session.arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object_3 as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"id\":15,\"method\":\"Debugger.resume\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::temp!(t, function_6);
            function_6::construct::<
                InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4,
            >(
                t.p(),
                InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4 {
                    session: &raw mut session,
                    client,
                },
            );
            InstrumentationPauseClient::set_on_pause(client, t.live());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function f4() { return 4; } f4();".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"client.entered_count()".as_ptr(),
                &4,
                &InstrumentationPauseClient::entered_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1996,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &4,
                &InstrumentationPauseClient::quit_count(client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1997,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INSPECTOR_TEST_STEPPING_AND_CONTINUE_TO_LOCATION_EXIT_INSTRUMENTATION_PAUSE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_stepping_and_continue_to_location_exit_instrumentation_pause_test_test_info() {
    *INSPECTOR_TEST_STEPPING_AND_CONTINUE_TO_LOCATION_EXIT_INSTRUMENTATION_PAUSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SteppingAndContinueToLocationExitInstrumentationPause".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1933,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                1933,
            ),
            UniquePtrInspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest>>(TestFactoryImplVtable::<InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest>::new_inspector_test_stepping_and_continue_to_location_exit_instrumentation_pause_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure {
    pub session: *mut UniquePtrV8InspectorSession,
}

impl InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            let object = (*(*this).session).arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"id\":10,\"method\":\"Debugger.stepInto\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2 {
    pub session: *mut UniquePtrV8InspectorSession,
}

impl InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            let object = (*(*this).session).arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"id\":12,\"method\":\"Debugger.stepOver\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3 {
    pub session: *mut UniquePtrV8InspectorSession,
}

impl InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            let object = (*(*this).session).arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"{\"id\":14,\"method\":\"Debugger.stepOut\"}".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                StringView::new(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4 {
    pub session: *mut UniquePtrV8InspectorSession,
    pub client: *mut InstrumentationPauseClient,
}

impl InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            let object = (*(*this).session).arrow();
            V8InspectorSessionImpl::dispatch_protocol_message(
                object as *mut V8InspectorSessionImpl,
                utf8_view({
                    <basic_string<i8>>::construct_with_s(t.p(), c"{\"id\":16,\"method\":\"Debugger.continueToLocation\",\"params\":{\"location\":{\"scriptId\":\"invalid\",\"lineNumber\":0,\"columnNumber\":0}}}".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }),
                StringView::new(),
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstrumentationPauseClient::last_response_has_error(
                        (*this).client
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1986,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"client.last_response_has_error()".as_ptr(),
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
                c"3".as_ptr(),
                c"client.quit_count()".as_ptr(),
                &3,
                &InstrumentationPauseClient::quit_count((*this).client),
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
                        c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                        1987,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut cmd = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_str(
                t.p(),
                c"{\"id\":17,\"method\":\"Debugger.continueToLocation\",\"params\":{\"location\":{\"scriptId\":\""
                    .as_ptr(),
                InstrumentationPauseClient::last_script_id((*this).client),
            );
            add_move_str(&raw mut cmd, t.live(), c"\",\"lineNumber\":0,\"columnNumber\":14}}}".as_ptr());
        }
        let _cmd = rt::guard(&raw mut cmd);
        let object = (*(*this).session).arrow();
        V8InspectorSessionImpl::dispatch_protocol_message(
            object as *mut V8InspectorSessionImpl,
            utf8_view(&raw const cmd),
            StringView::new(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstrumentationPauseClient::last_response_has_error(
                        (*this).client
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
                            __data: c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        1993,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"client.last_response_has_error()".as_ptr(),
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

impl InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_STEPPING_AND_CONTINUE_TO_LOCATION_EXIT_INSTRUMENTATION_PAUSE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest),
    pub delete: unsafe fn(*mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest),
    pub set_up: unsafe fn(*mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest),
    pub tear_down: unsafe fn(*mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest),
    pub test_body: unsafe fn(*mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest),
    pub setup: unsafe fn(
        *mut InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_STEPPING_AND_CONTINUE_TO_LOCATION_EXIT_INSTRUMENTATION_PAUSE_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestVtable {
        destroy: InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest::destroy,
        delete: |p0| unsafe {
            InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure::call(this)
    }
}

impl Call for InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_2::call(this)
    }
}

impl Call for InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_3::call(this)
    }
}

impl Call for InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestTestBodyClosure_4::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(UniquePtrV8Inspector, inspector = V8Inspector::create(isolate, &raw mut default_client));
        let context_info = V8ContextInfo::new(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            StringView::new(),
        );
        let object = inspector.arrow();
        V8InspectorImpl::context_created(object as *mut V8InspectorImpl, &raw const context_info);
        let mut channel = NoopChannel::new();
        let object_2 = inspector.arrow();
        rt::scoped!(
            UniquePtrV8InspectorSession,
            session = V8InspectorImpl::connect(
                object_2 as *mut V8InspectorImpl,
                1,
                &raw mut channel as *mut V8InspectorChannel,
                StringView::new(),
                ClientTrustLevel::FullyTrusted,
                SessionPauseState::NotWaitingForDebugger
            )
        );
        let object_3 = session.arrow();
        V8InspectorSessionImpl::dispatch_protocol_message(
            object_3 as *mut V8InspectorSessionImpl,
            StringView::with_characters(ENABLE_MESSAGE.p() as *const u8, size_of::<[u8; 39]>() - 1),
            StringView::new(),
        );
        Heap::collect_all_available_garbage(
            isolate::Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollectionReason::LastResort,
        );
        UniquePtrV8InspectorSession::reset_v8_inspector_session(
            &raw mut session,
            std::ptr::null_mut::<V8InspectorSession>(),
        );
        UniquePtrV8Inspector::reset_v8_inspector(&raw mut inspector, std::ptr::null_mut::<V8Inspector>());
        let debugger_size: usize = size_of::<V8Debugger>();
        rt::scoped!(VectorU8ArrayUniquePtrAllocator, allocations = VectorU8ArrayUniquePtrAllocator::new());
        for _ in 0..8i32 {
            rt::scoped!(UniquePtrU8ArrayU8, buf = make_unique_with_n::<u8>(debugger_size));
            rt::memset_inline(buf.get() as *mut rt::c_void, 1i32, debugger_size);
            VectorU8ArrayUniquePtrAllocator::push_back_move(&raw mut allocations, &raw mut buf);
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"1".as_ptr(),
        );
        for buf in rt::each(
            VectorU8ArrayUniquePtrAllocator::begin(&raw mut allocations).__i,
            VectorU8ArrayUniquePtrAllocator::end(&raw mut allocations).__i,
        ) {
            for i in 0..debugger_size {
                let _cmp = cmp_eq_impl_u8_3(*(*buf).index(i), 1);
                rt::check!(_cmp, v8_fatal, c"buf[i] == 0x01");
            }
        }
    }
}

pub static INSPECTOR_TEST_DESTROY_INSPECTOR_BEFORE_NEAR_HEAP_LIMIT_INTERRUPT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_destroy_inspector_before_near_heap_limit_interrupt_test_test_info() {
    *INSPECTOR_TEST_DESTROY_INSPECTOR_BEFORE_NEAR_HEAP_LIMIT_INTERRUPT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InspectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DestroyInspectorBeforeNearHeapLimitInterrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                2000,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".as_ptr(),
                2000,
            ),
            UniquePtrInspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest>>(TestFactoryImplVtable::<InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest>::new_inspector_test_destroy_inspector_before_near_heap_limit_interrupt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static ENABLE_MESSAGE: rt::Const<[u8; 39]> = rt::Const::new(rt::filled(
    [
        123u8, 34, 105, 100, 34, 58, 32, 49, 44, 32, 34, 109, 101, 116, 104, 111, 100, 34, 58, 32, 34, 68, 101, 98,
        117, 103, 103, 101, 114, 46, 101, 110, 97, 98, 108, 101, 34, 125,
    ],
    0u8,
));

impl InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INSPECTOR_TEST_DESTROY_INSPECTOR_BEFORE_NEAR_HEAP_LIMIT_INTERRUPT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTestVtable {
    pub destroy: unsafe fn(*mut InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest),
    pub delete: unsafe fn(*mut InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest),
    pub set_up: unsafe fn(*mut InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest),
    pub tear_down: unsafe fn(*mut InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest),
    pub test_body: unsafe fn(*mut InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest),
    pub setup: unsafe fn(
        *mut InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSPECTOR_TEST_DESTROY_INSPECTOR_BEFORE_NEAR_HEAP_LIMIT_INTERRUPT_TEST_VTABLE: rt::Const<(
    rt::VTable<InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTestVtable {
        destroy: InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest::destroy,
        delete: |p0| unsafe {
            InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
