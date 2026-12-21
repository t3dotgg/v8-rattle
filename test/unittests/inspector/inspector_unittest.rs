// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/inspector/inspector-unittest.cc

use std::ptr;
use crate::gen_::include::inspector::Runtime::RemoteObject;
use crate::gen_::src::inspector::protocol::Runtime;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::Exception;
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_inspector::{
    ClientTrustLevel, DeepSerializationResult, DeepSerializedValue, EvaluateResult, EvaluateResultResultType,
    SessionPauseState, StringBuffer, StringView, V8ContextInfo, V8Inspector, V8InspectorChannel,
    V8InspectorChannelVtable, V8InspectorClient, V8InspectorClientVtable, V8InspectorSession, V8StackTrace,
};
use crate::include::v8_isolate::{Isolate, MessageErrorLevel};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Integer, Name, NewStringType, String, Utf8Value, null, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::functional::function_6;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::MapStringBasicStringI32;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray,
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
    UniquePtrInspectorTestWrapObjectWithCustomPreviewNoPreviewTest, allocator, default_delete, make_unique,
    make_unique_with_args_2, make_unique_with_args_string_buffer, make_unique_with_n, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin};
use crate::lib::span::span;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_string, add_string_string_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapString16, eq};
use crate::lib::vector::{VectorU8UniquePtr, vector};
use crate::src::base::logging::{check, check_5, check_eq, check_ne, v8_fatal};
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, GCFlag};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, to_string16, to_string_view};
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::lib::string::NPOS_STATIC;
use crate::test_::unittests::copies::src::base::logging;
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_u8_2, cmp_eq_impl_u8_3, cmp_eq_impl_value};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_shadow_realm_with_context, get_type_id_test_with_context,
};
use crate::test_::unittests::heap::heap_utils::invoke_major_gc_with_gc_flag;
use crate::test_::unittests::test_utils::{
    CountersMode, TestShadowRealmWithContext, TestWithContext, TestWithIsolate, TestWithPlatform,
    WithDefaultPlatformMixin, WithIsolateMixin, WithIsolateScopeMixin, WithShadowRealmFeatureFlagsMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2,
    expect_false_3, expect_ne_3, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopChannel {
    pub base: V8InspectorChannel,
}

rt::derives!(NoopChannel, base: V8InspectorChannel);

impl NoopChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorChannel::new() };
        this.vptr = Ptr::new(rt::table!(NOOP_CHANNEL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { V8InspectorChannel::destroy(self); }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}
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
    type_info: ptr::null(),
    slots: NoopChannelVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
        flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
    },
},));

pub unsafe fn wrap_on_interrupt(isolate: Ptr<Isolate>, data: Ptr<rt::c_void>) {
    let object_group = Ptr::new(rt::EMPTY.as_ptr());
    let object_group_view = StringView::with_characters(object_group.cast(), rt::strlen(object_group));
    Ptr::to(
        &mut rt::scoped(data.cast::<V8InspectorSession>().cast::<V8InspectorSessionImpl>().wrap_object(
            isolate.get_current_context(),
            Local::from_local_primitive(null(isolate)),
            object_group_view,
            false,
        ))
        .0,
    );
}

pub unsafe fn wrap_on_interrupt_plain(p0: *mut Isolate, p1: *mut rt::c_void) {
    wrap_on_interrupt(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestWrapInsideWrapOnInterruptTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestWrapInsideWrapOnInterruptTest, base: TestWithContext);

impl InspectorTestWrapInsideWrapOnInterruptTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let name = Ptr::new(rt::EMPTY.as_ptr());
        let name_view = StringView::with_characters(name.cast(), rt::strlen(name));
        let context_info = V8ContextInfo::new(self.v8_context(), 1, name_view);
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        let mut channel = NoopChannel::new();
        let state = c"{}".p();
        let state_view = StringView::with_characters(state.cast(), rt::strlen(state));
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = inspector.arrow().cast::<V8InspectorImpl>().connect(1, channel.p().cast(), state_view, ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger));
        let object_group = Ptr::new(rt::EMPTY.as_ptr());
        let object_group_view = StringView::with_characters(object_group.cast(), rt::strlen(object_group));
        isolate.request_interrupt(Some(wrap_on_interrupt_plain), session.get().cast());
        Ptr::to(
            &mut rt::scoped(session.arrow().cast::<V8InspectorSessionImpl>().wrap_object(
                self.v8_context(),
                Local::from_local_primitive(null(isolate)),
                object_group_view,
                false,
            ))
            .0,
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapInsideWrapOnInterrupt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 64), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestWrapInsideWrapOnInterruptTest>(TestFactoryImpl::<InspectorTestWrapInsideWrapOnInterruptTest>::new_inspector_test_wrap_inside_wrap_on_interrupt_test())).0).release().cast())
    };
}

impl InspectorTestWrapInsideWrapOnInterruptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_WRAP_INSIDE_WRAP_ON_INTERRUPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestWrapInsideWrapOnInterruptTestVtable {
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

pub unsafe fn create_shadow_realm_context(initiator_context: Local<Context>) -> MaybeLocal<Context> {
    MaybeLocal::from_local(Context::make(
        Isolate::get_current(),
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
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
    pub m_responses: vector<String16, allocator<String16>>,
}

rt::derives!(CollectingChannel, base: V8InspectorChannel);

impl CollectingChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorChannel::new(), m_responses: vector::new() };
        this.vptr = Ptr::new(rt::table!(COLLECTING_CHANNEL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(COLLECTING_CHANNEL_VTABLE));
        self.m_responses.destroy_2();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        let mut t = message.string();
        rt::object!(String16, t_2 = to_string16(t.p()));
        self.m_responses.push_back_move_2(t_2);
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}

    #[inline]
    pub unsafe fn last_response(&self) -> Ptr<String16> { self.m_responses.back() }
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
    unsafe fn destroy(this: *mut CollectingChannel) { CollectingChannel::destroy(&*this) }
}

pub static COLLECTING_CHANNEL_VTABLE: rt::Const<(rt::VTable<CollectingChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CollectingChannelVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },));

/// Runtime.getProperties must not invoke a getter that is a ShadowRealm wrapped
/// function: such a getter runs user JavaScript in the shadow realm.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest {
    pub base: TestShadowRealmWithContext,
}

rt::derives!(InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest, base: TestShadowRealmWithContext);

impl InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        isolate.set_host_create_shadow_realm_context_callback(Some(create_shadow_realm_context_plain));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info = V8ContextInfo::new(self.v8_context_test(), 1, StringView::new());
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(CollectingChannel, channel = CollectingChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        // The holder is itself callable so that the wrapped getter's receiver can
        // be wrapped for the shadow realm (get_wrapped_value requires a callable or a
        // primitive).
        WithIsolateScopeMixin::<WithIsolateMixin<WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>>::run_js(self, c"globalThis.realm = new ShadowRealm();realm.evaluate('globalThis.calls = 0');globalThis.obj = function holder() {};Object.defineProperty(obj, 'x', {  configurable: true, enumerable: true,  get: realm.evaluate('() => { globalThis.calls++; return 42; }')});".p());
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"obj\", \"contextId\": 1}}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        rt::object!(string, response = channel.last_response().utf8());
        let mut object_id_start = response.find_str(OBJECT_ID_KEY.p().cast(), 0);
        check_ne!(object_id_start, c"object_id_start != std::string::npos");
        object_id_start = object_id_start.wrapping_add(12);
        let object_id_end = response.find_str(c"\"".p(), object_id_start);
        check_ne!(object_id_end, c"object_id_end != std::string::npos");
        rt::object!(string, mut object_id = response.substr(object_id_start, object_id_end.wrapping_sub(object_id_start)));
        let mut command = rt::room!(string);
        {
            rt::object!(string, t = add_str_copy(c"{\"id\": 2, \"method\": \"Runtime.getProperties\", \"params\": {\"ownProperties\": true, \"objectId\": \"".p(), object_id.p()));
            add_string(command.p(), t, c"\"}}".p());
        }
        let _command = rt::guard(command.p());
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(command.c_str()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        // The property must be reported as an accessor, not as an eagerly evaluated
        // value: the inspector must not run the wrapped getter.
        let _cmp: bool = {
            rt::temp!(t, string);
            channel.last_response().utf8(t.p());
            t.live().find_str(c"\"name\":\"x\",\"value\":{\"type\":\"number\",\"value\":42".p(), 0) == usize::MAX
        };
        rt::check!(_cmp, v8_fatal, c"channel.lastResponse().utf8().find( \"\\\"name\\\":\\\"x\\\",\\\"value\\\":{\\\"type\\\":\\\"number\\\",\\\"value\\\":42\") == std::string::npos");
        // And the wrapped function must not have run.
        let calls = WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::run_js(self, c"realm.evaluate('String(calls)')".p());
        rt::object!(calls_utf8 = Utf8Value::construct(isolate, calls));
        let _cmp = cmp_eq_impl_string_2(
            Ptr::to(&mut rt::scoped(string::with_value((*calls_utf8).deref_mut(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"0".p(), rt::zeroed!(allocator<i8>))).0),
        );
        rt::check!(_cmp, v8_fatal, c"std::string(*calls_utf8) == std::string(\"0\")");
    }
}

pub static INSPECTOR_SHADOW_REALM_TEST_GET_PROPERTIES_DOES_NOT_CALL_WRAPPED_FUNCTION_GETTER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_shadow_realm_test_get_properties_does_not_call_wrapped_function_getter_test_test_info() {
    *INSPECTOR_SHADOW_REALM_TEST_GET_PROPERTIES_DOES_NOT_CALL_WRAPPED_FUNCTION_GETTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorShadowRealmTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetPropertiesDoesNotCallWrappedFunctionGetter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 121)).0), get_type_id_test_shadow_realm_with_context(), SuiteApiResolver::<TestShadowRealmWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 121), SuiteApiResolver::<TestShadowRealmWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest>(TestFactoryImpl::<InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest>::new_inspector_shadow_realm_test_get_properties_does_not_call_wrapped_function_getter_test())).0).release().cast())
    };
}

pub static OBJECT_ID_KEY: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"\"objectId\":\""));

impl InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestShadowRealmWithContext::construct_test(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INSPECTOR_SHADOW_REALM_TEST_GET_PROPERTIES_DOES_NOT_CALL_WRAPPED_FUNCTION_GETTER_TEST_VTABLE
        ));
        // Runtime.getProperties must not invoke a getter that is a ShadowRealm wrapped
        // function: such a getter runs user JavaScript in the shadow realm.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestShadowRealmWithContext::destroy_test(self); }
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
    type_info: ptr::null(),
    slots: InspectorShadowRealmTestGetPropertiesDoesNotCallWrappedFunctionGetterTestVtable {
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

/// Runtime.getProperties still eagerly evaluates builtin getters (e.g.
/// Map.prototype.size).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest, base: TestWithContext);

impl InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info = V8ContextInfo::new(self.v8_context(), 1, StringView::new());
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(CollectingChannel, channel = CollectingChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        TestWithIsolate::run_js(self, c"globalThis.map = new Map([['a', 1], ['b', 2]]);".p());
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"map\", \"contextId\": 1}}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        rt::object!(string, response = channel.last_response().utf8());
        let mut object_id_start = response.find_str(TEST_BODY_OBJECT_ID_KEY.p().cast(), 0);
        check_ne!(object_id_start, c"object_id_start != std::string::npos");
        object_id_start = object_id_start.wrapping_add(12);
        let object_id_end = response.find_str(c"\"".p(), object_id_start);
        check_ne!(object_id_end, c"object_id_end != std::string::npos");
        rt::object!(string, mut object_id = response.substr(object_id_start, object_id_end.wrapping_sub(object_id_start)));
        let mut command = rt::room!(string);
        {
            rt::object!(string, t = add_str_copy(c"{\"id\": 2, \"method\": \"Runtime.getProperties\", \"params\": {\"ownProperties\": false, \"accessorPropertiesOnly\": false, \"objectId\": \"".p(), object_id.p()));
            add_string(command.p(), t, c"\"}}".p());
        }
        let _command = rt::guard(command.p());
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(command.c_str()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        // Map.prototype.size is a builtin getter, so it must be eagerly evaluated to
        // value: 2.
        let _cmp: bool = {
            rt::temp!(t, string);
            channel.last_response().utf8(t.p());
            t.live().find_str(c"\"name\":\"size\",\"value\":{\"type\":\"number\",\"value\":2".p(), 0) != usize::MAX
        };
        rt::check!(_cmp, v8_fatal, c"channel.lastResponse().utf8().find( \"\\\"name\\\":\\\"size\\\",\\\"value\\\":{\\\"type\\\":\\\"number\\\",\\\"value\\\":2\") != std::string::npos");
    }
}

pub static INSPECTOR_TEST_GET_PROPERTIES_EAGERLY_EVALUATES_BUILTIN_GETTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_get_properties_eagerly_evaluates_builtin_getter_test_test_info() {
    *INSPECTOR_TEST_GET_PROPERTIES_EAGERLY_EVALUATES_BUILTIN_GETTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetPropertiesEagerlyEvaluatesBuiltinGetter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 182)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 182), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 182), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest>(TestFactoryImpl::<InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest>::new_inspector_test_get_properties_eagerly_evaluates_builtin_getter_test())).0).release().cast())
    };
}

pub static TEST_BODY_OBJECT_ID_KEY: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"\"objectId\":\""));

impl InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_GET_PROPERTIES_EAGERLY_EVALUATES_BUILTIN_GETTER_TEST_VTABLE));
        // Runtime.getProperties still eagerly evaluates builtin getters (e.g.
        // Map.prototype.size).
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestGetPropertiesEagerlyEvaluatesBuiltinGetterTestVtable {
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
pub struct InspectorTestBinaryFromBase64Test {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestBinaryFromBase64Test, base: TestWithContext);

impl InspectorTestBinaryFromBase64Test {
    pub unsafe fn test_body(&self) {
        let check_binary = |binary: Binary, values: Ptr<vector<u8, allocator<u8>>>| {
            rt::scoped!(vector<u8, allocator<u8>>, binary_vector = vector::with_first_first(binary.data(), binary.data().add(binary.size())));
            let _cmp = cmp_eq_impl_u8_2(binary_vector.p(), values);
            rt::check!(_cmp, v8_fatal, c"binary_vector == values");
        };
        {
            let mut success = false;
            rt::scoped!(
                Binary,
                binary = {
                    rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
                    Binary::from_base64(t, success.p())
                }
            );
            check!(success, c"success");
            rt::scoped!(vector<u8, allocator<u8>>, t = vector::<u8, allocator<u8>>::new());
            check_binary(binary, t.p());
        }
        {
            let mut success = false;
            rt::scoped!(
                Binary,
                binary = {
                    rt::object!(t = String16::construct_from_str(c"YQ==".p()));
                    Binary::from_base64(t, success.p())
                }
            );
            check!(success, c"success");
            let mut t: [u8; 1] = [b'a'];
            rt::scoped!(vector<u8, allocator<u8>>, t_2 = vector::from_initializer_list(initializer_list::<u8>::of(t.p().raw())));
            check_binary(binary, t_2.p());
        }
        {
            let mut success = false;
            rt::scoped!(
                Binary,
                binary = {
                    rt::object!(t = String16::construct_from_str(c"YWI=".p()));
                    Binary::from_base64(t, success.p())
                }
            );
            check!(success, c"success");
            let mut t: [u8; 2] = [b'a', b'b'];
            rt::scoped!(vector<u8, allocator<u8>>, t_2 = vector::from_initializer_list(initializer_list::<u8>::of(t.p().raw())));
            check_binary(binary, t_2.p());
        }
        {
            let mut success = false;
            rt::scoped!(
                Binary,
                binary = {
                    rt::object!(t = String16::construct_from_str(c"YWJj".p()));
                    Binary::from_base64(t, success.p())
                }
            );
            check!(success, c"success");
            let mut t: [u8; 3] = [b'a', b'b', b'c'];
            rt::scoped!(vector<u8, allocator<u8>>, t_2 = vector::from_initializer_list(initializer_list::<u8>::of(t.p().raw())));
            check_binary(binary, t_2.p());
        }
        {
            let mut success = false;
            // Wrong input length:
            let _binary = rt::scoped({
                rt::object!(t = String16::construct_from_str(c"Y".p()));
                Binary::from_base64(t, success.p())
            });
            check!(!success, c"!success");
        }
        {
            let mut success = false;
            // Invalid space:
            let _binary = rt::scoped({
                rt::object!(t = String16::construct_from_str(c"=AAA".p()));
                Binary::from_base64(t, success.p())
            });
            check!(!success, c"!success");
        }
        {
            let mut success = false;
            // Invalid space in a non-final block of four:
            let _binary = rt::scoped({
                rt::object!(t = String16::construct_from_str(c"AAA=AAAA".p()));
                Binary::from_base64(t, success.p())
            });
            check!(!success, c"!success");
        }
        {
            let mut success = false;
            // Invalid invalid space in second to last position:
            let _binary = rt::scoped({
                rt::object!(t = String16::construct_from_str(c"AA=A".p()));
                Binary::from_base64(t, success.p())
            });
            check!(!success, c"!success");
        }
        let mut success = false;
        // Invalid character:
        let _binary = rt::scoped({
            rt::object!(t = String16::construct_from_str(c" ".p()));
            Binary::from_base64(t, success.p())
        });
        check!(!success, c"!success");
    }
}

pub static INSPECTOR_TEST_BINARY_FROM_BASE64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_binary_from_base64_test_test_info() {
    *INSPECTOR_TEST_BINARY_FROM_BASE64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinaryFromBase64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    226,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                226,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                226,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInspectorTestBinaryFromBase64Test>(
                    TestFactoryImpl::<InspectorTestBinaryFromBase64Test>::new_inspector_test_binary_from_base64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InspectorTestBinaryFromBase64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INSPECTOR_TEST_BINARY_FROM_BASE64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestBinaryFromBase64TestVtable {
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
pub struct CustomPreviewChannel {
    pub base: V8InspectorChannel,
    pub responses: UnorderedMapString16,
}

rt::derives!(CustomPreviewChannel, base: V8InspectorChannel);

impl CustomPreviewChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorChannel::new(), responses: UnorderedMapString16::new() };
        this.vptr = Ptr::new(rt::table!(CUSTOM_PREVIEW_CHANNEL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CUSTOM_PREVIEW_CHANNEL_VTABLE));
        self.responses.destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        let mut t = message.string();
        rt::object!(String16, t_2 = to_string16(t.p()));
        self.responses.index_copy(call_id.p()).assign_move(t_2);
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}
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
    unsafe fn destroy(this: *mut CustomPreviewChannel) { CustomPreviewChannel::destroy(&*this) }
}

pub static CUSTOM_PREVIEW_CHANNEL_VTABLE: rt::Const<(rt::VTable<CustomPreviewChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomPreviewChannelVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestCrossContextCustomPreviewBodyTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestCrossContextCustomPreviewBodyTest, base: TestWithContext);

impl InspectorTestCrossContextCustomPreviewBodyTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context_a = self.v8_context();
        let context_b = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let token = TestWithIsolate::new_string(self, c"same-token".p());
        context_a.set_security_token(Local::from_local(token));
        context_b.set_security_token(Local::from_local(token));
        {
            rt::object!(scope_b = ContextScope::construct(context_b));
            let target_obj = TestWithIsolate::run_js_context(self, context_b, c"globalThis.devtoolsFormatters = [{\n  header: (x) => x && x.isTarget ? ['span', {}, 'custom header'] : null,\n  hasBody: (x) => x && x.isTarget,\n  body: (x) => ['span', {}, 'custom body']\n}];\n({isTarget: true})".p());
            context_a
                .global()
                .set(context_a, Local::from_local(TestWithIsolate::new_string(self, c"target".p())), target_obj)
                .to_checked();
        }
        let mut default_client = V8InspectorClient::new();
        let p = rt::operator_new(size_of::<V8InspectorImpl>()).cast::<V8InspectorImpl>();
        p.construct(isolate, default_client.p());
        rt::scoped!(unique_ptr<V8InspectorImpl, default_delete<V8InspectorImpl>>, inspector = unique_ptr::<V8InspectorImpl, default_delete<V8InspectorImpl>>::with_ptr(p));
        let name_a = StringView::with_characters(CONTEXT_A_NAME.p().cast(), 8);
        let context_info_a = V8ContextInfo::new(context_a, 1, name_a);
        inspector.context_created(context_info_a.p());
        let name_b = StringView::with_characters(CONTEXT_B_NAME.p().cast(), 8);
        let context_info_b = V8ContextInfo::new(context_b, 1, name_b);
        inspector.context_created(context_info_b.p());
        rt::scoped!(CustomPreviewChannel, channel = CustomPreviewChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 1, \"method\": \"Runtime.enable\"}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 2, \"method\": \"Runtime.setCustomObjectFormatterEnabled\", \"params\": {\"enabled\": true}}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 3, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"target\", \"contextId\": 1, \"generatePreview\": true}}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        check!(
            !eq(channel.responses.find_mut_3(Ptr::to(&mut 3)), channel.responses.end_mut()),
            c"channel.responses_.find(3) != channel.responses_.end()"
        );
        rt::scoped!(String16, evaluate_response = String16::new_copy(channel.responses.index(Ptr::to(&mut 3))));
        rt::object!(scope_a = ContextScope::construct(context_a));
        let eval_json: Local<Object> = {
            rt::object!(string, t = evaluate_response.utf8());
            JSON::parse(
                context_a,
                TestWithIsolate::new_string(self, t.c_str()),
                OptionalScriptOrigin::from_nullopt_t(NULLOPT),
            )
            .to_local_checked()
            .as_()
        };
        let result_obj = Ptr::to(
            &mut Ptr::to(
                &mut eval_json.get(context_a, Local::from_local(TestWithIsolate::new_string(self, c"result".p()))),
            )
            .to_local_checked()
            .as_()
            .get(context_a, Local::from_local(TestWithIsolate::new_string(self, c"result".p()))),
        )
        .to_local_checked()
        .as_();
        let object_id = Ptr::to(
            &mut result_obj.get(context_a, Local::from_local(TestWithIsolate::new_string(self, c"objectId".p()))),
        )
        .to_local_checked()
        .as_string();
        let custom_preview = Ptr::to(
            &mut result_obj.get(context_a, Local::from_local(TestWithIsolate::new_string(self, c"customPreview".p()))),
        )
        .to_local_checked()
        .as_();
        let body_getter_id = Ptr::to(
            &mut custom_preview
                .get(context_a, Local::from_local(TestWithIsolate::new_string(self, c"bodyGetterId".p()))),
        )
        .to_local_checked()
        .as_string();
        rt::object!(object_id_utf8 = Utf8Value::construct(isolate, Local::from_local(object_id)));
        rt::object!(body_getter_id_utf8 = Utf8Value::construct(isolate, Local::from_local(body_getter_id)));
        let mut call_command = rt::room!(string);
        {
            rt::scoped!(
                string,
                t = string::with_value(
                    c"{\"id\": 4, \"method\": \"Runtime.callFunctionOn\", \"params\": {".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::object!(string, t_2 = add_string(t.p(), c"\"objectId\": \"".p()));
            rt::object!(string, t_3 = add_string(t_2, (*object_id_utf8).deref_mut()));
            rt::object!(string, t_4 = add_string(t_3, c"\", ".p()));
            rt::object!(
                string,
                t_5 = add_string(
                    t_4,
                    c"\"functionDeclaration\": \"function(bodyGetter) { return bodyGetter.call(this); }\", ".p()
                )
            );
            rt::object!(string, t_6 = add_string(t_5, c"\"arguments\": [{\"objectId\": \"".p()));
            rt::object!(string, t_8 = add_string(t_6, (*body_getter_id_utf8).deref_mut()));
            rt::object!(string, t_7 = add_string(t_8, c"\"}], ".p()));
            add_string(call_command.p(), t_7, c"\"returnByValue\": true}}".p());
        }
        let _call_command = rt::guard(call_command.p());
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(call_command.c_str()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        check!(
            !eq(channel.responses.find_mut_3(Ptr::to(&mut 4)), channel.responses.end_mut()),
            c"channel.responses_.find(4) != channel.responses_.end()"
        );
        rt::scoped!(String16, call_response = String16::new_copy(channel.responses.index(Ptr::to(&mut 4))));
        let _cmp: bool = {
            rt::temp!(t, String16);
            t.p().construct_from_str(c"custom body".p());
            call_response.find(t.live(), 0) != String16::NOT_FOUND
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"call_response.find(v8_inspector::String16(\"custom body\")) != v8_inspector::String16::kNotFound"
        );
    }
}

pub static INSPECTOR_TEST_CROSS_CONTEXT_CUSTOM_PREVIEW_BODY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_cross_context_custom_preview_body_test_test_info() {
    *INSPECTOR_TEST_CROSS_CONTEXT_CUSTOM_PREVIEW_BODY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossContextCustomPreviewBody".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 310)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 310), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 310), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestCrossContextCustomPreviewBodyTest>(TestFactoryImpl::<InspectorTestCrossContextCustomPreviewBodyTest>::new_inspector_test_cross_context_custom_preview_body_test())).0).release().cast())
    };
}

pub static CONTEXT_A_NAME: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"contextA"));

pub static CONTEXT_B_NAME: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"contextB"));

impl InspectorTestCrossContextCustomPreviewBodyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_CROSS_CONTEXT_CUSTOM_PREVIEW_BODY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestCrossContextCustomPreviewBodyTestVtable {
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
pub struct InspectorTestBinaryToBase64Test {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestBinaryToBase64Test, base: TestWithContext);

impl InspectorTestBinaryToBase64Test {
    pub unsafe fn test_body(&self) {
        let mut input: [u8; 3] = [b'a', b'b', b'c'];
        {
            rt::scoped!(Binary, binary = Binary::from_span(span::with_first(input.p().cast(), 0)));
            rt::object!(String16, base64 = binary.to_base64());
            let _cmp: bool = {
                rt::object!(string, t = base64.utf8());
                logging::cmp_eq_impl_string_2(t, Ptr::new(rt::EMPTY.as_ptr()))
            };
            rt::check!(_cmp, v8_fatal, c"base64.utf8() == \"\"");
        }
        {
            rt::scoped!(Binary, binary = Binary::from_span(span::with_first(input.p().cast(), 1)));
            rt::object!(String16, base64 = binary.to_base64());
            let _cmp: bool = {
                rt::object!(string, t = base64.utf8());
                logging::cmp_eq_impl_string_2(t, c"YQ==".p())
            };
            rt::check!(_cmp, v8_fatal, c"base64.utf8() == \"YQ==\"");
        }
        {
            rt::scoped!(Binary, binary = Binary::from_span(span::with_first(input.p().cast(), 2)));
            rt::object!(String16, base64 = binary.to_base64());
            let _cmp: bool = {
                rt::object!(string, t = base64.utf8());
                logging::cmp_eq_impl_string_2(t, c"YWI=".p())
            };
            rt::check!(_cmp, v8_fatal, c"base64.utf8() == \"YWI=\"");
        }
        rt::scoped!(Binary, binary = Binary::from_span(span::with_first(input.p().cast(), 3)));
        rt::object!(String16, base64 = binary.to_base64());
        let _cmp: bool = {
            rt::object!(string, t = base64.utf8());
            logging::cmp_eq_impl_string_2(t, c"YWJj".p())
        };
        rt::check!(_cmp, v8_fatal, c"base64.utf8() == \"YWJj\"");
    }
}

pub static INSPECTOR_TEST_BINARY_TO_BASE64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_binary_to_base64_test_test_info() {
    *INSPECTOR_TEST_BINARY_TO_BASE64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinaryToBase64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    412,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                412,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                412,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInspectorTestBinaryToBase64Test>(
                    TestFactoryImpl::<InspectorTestBinaryToBase64Test>::new_inspector_test_binary_to_base64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InspectorTestBinaryToBase64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INSPECTOR_TEST_BINARY_TO_BASE64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestBinaryToBase64TestVtable {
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
pub struct InspectorTestBinaryBase64RoundTripTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestBinaryBase64RoundTripTest, base: TestWithContext);

impl InspectorTestBinaryBase64RoundTripTest {
    pub unsafe fn test_body(&self) {
        rt::local!(values, array<u8, 256>);
        let mut b: u16 = 0;
        while b <= 0xFF {
            *values.index_mut(b as usize).m() = b as u8;
            b += 1;
        }
        rt::scoped!(Binary, binary = Binary::from_span(span::from_array_mut(values)));
        rt::object!(String16, base64 = binary.to_base64());
        let mut success = false;
        rt::scoped!(Binary, roundtrip_binary = Binary::from_base64(base64, success.p()));
        check!(success, c"success");
        check_eq!(values.size_2(), roundtrip_binary.size(), c"values.size() == roundtrip_binary.size()");
        for i in 0..values.size_2() {
            check_eq!(
                *values.index_mut(i),
                *roundtrip_binary.data().add(i),
                c"values[i] == roundtrip_binary.data()[i]"
            );
        }
    }
}

pub static INSPECTOR_TEST_BINARY_BASE64_ROUND_TRIP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_binary_base64_round_trip_test_test_info() {
    *INSPECTOR_TEST_BINARY_BASE64_ROUND_TRIP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BinaryBase64RoundTrip".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 440)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 440), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 440), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestBinaryBase64RoundTripTest>(TestFactoryImpl::<InspectorTestBinaryBase64RoundTripTest>::new_inspector_test_binary_base64_round_trip_test())).0).release().cast())
    };
}

impl InspectorTestBinaryBase64RoundTripTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_BINARY_BASE64_ROUND_TRIP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestBinaryBase64RoundTripTestVtable {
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
pub struct InspectorTestNoInterruptOnGetAssociatedDataTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestNoInterruptOnGetAssociatedDataTest, base: TestWithContext);

impl InspectorTestNoInterruptOnGetAssociatedDataTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let p = rt::operator_new(size_of::<V8InspectorImpl>()).cast::<V8InspectorImpl>();
        p.construct(isolate, default_client.p());
        rt::scoped!(unique_ptr<V8InspectorImpl, default_delete<V8InspectorImpl>>, inspector = unique_ptr::<V8InspectorImpl, default_delete<V8InspectorImpl>>::with_ptr(p));
        let error = Exception::error(TestWithIsolate::new_string(self, c"custom error".p()), Local::new());
        let key = Local::<Name>::from_local(TestWithIsolate::new_string(self, c"key".p()));
        let value = Local::<Value>::from_local(TestWithIsolate::new_string(self, c"value".p()));
        inspector.associate_exception_data(self.v8_context(), error, key, value);
        let mut recorder = InspectorTestNoInterruptOnGetAssociatedDataTestTestBodyInterruptRecorder::new();
        isolate.request_interrupt(
            Some(InspectorTestNoInterruptOnGetAssociatedDataTestTestBodyInterruptRecorder::handler_plain),
            recorder.p().cast(),
        );
        let data = Ptr::to(&mut inspector.get_associated_exception_data(error)).to_local_checked();
        check!(!recorder.was_invoked, c"!recorder.WasInvoked");
        let _cmp = cmp_eq_impl_value(
            Ptr::to(&mut Ptr::to(&mut data.get(self.v8_context(), Local::from_local_name(key))).to_local_checked()),
            value.p(),
        );
        rt::check!(_cmp, v8_fatal, c"data->Get(v8_context(), key).ToLocalChecked() == value");
        TestWithIsolate::try_run_js(self, c"0".p());
        check!(recorder.was_invoked, c"recorder.WasInvoked");
    }
}

pub static INSPECTOR_TEST_NO_INTERRUPT_ON_GET_ASSOCIATED_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_interrupt_on_get_associated_data_test_test_info() {
    *INSPECTOR_TEST_NO_INTERRUPT_ON_GET_ASSOCIATED_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoInterruptOnGetAssociatedData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 456)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 456), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 456), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestNoInterruptOnGetAssociatedDataTest>(TestFactoryImpl::<InspectorTestNoInterruptOnGetAssociatedDataTest>::new_inspector_test_no_interrupt_on_get_associated_data_test())).0).release().cast())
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
    pub unsafe fn handler(isolate: Ptr<Isolate>, data: Ptr<rt::c_void>) { data.cast::<Self>().m().was_invoked = true; }

    pub unsafe fn handler_plain(p0: *mut Isolate, p1: *mut rt::c_void) { Self::handler(Ptr::new(p0), Ptr::new(p1)) }
}

impl InspectorTestNoInterruptOnGetAssociatedDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_NO_INTERRUPT_ON_GET_ASSOCIATED_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestNoInterruptOnGetAssociatedDataTestVtable {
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
pub struct TestChannel {
    pub base: V8InspectorChannel,
    pub expected_response_matcher: String16,
}

rt::derives!(TestChannel, base: V8InspectorChannel);

impl TestChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorChannel::new(), expected_response_matcher: String16::new() };
        this.vptr = Ptr::new(rt::table!(TEST_CHANNEL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_CHANNEL_VTABLE));
        self.expected_response_matcher.destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        check_eq!(call_id, 1, c"callId == 1");
        let _cmp: bool = {
            let mut t = rt::room!(StringView);
            t = message.string();
            rt::temp!(t_2, String16);
            to_string16(t_2.p(), t.p());
            t_2.live().find(self.expected_response_matcher.p(), 0) != String16::NOT_FOUND
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"toString16(message->string()).find(expected_response_matcher_) != String16::kNotFound"
        );
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}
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
    unsafe fn destroy(this: *mut TestChannel) { TestChannel::destroy(&*this) }
}

pub static TEST_CHANNEL_VTABLE: rt::Const<(rt::VTable<TestChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestChannelVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
        flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializeEmbedderClient {
    pub base: V8InspectorClient,
}

rt::derives!(DeepSerializeEmbedderClient, base: V8InspectorClient);

impl DeepSerializeEmbedderClient {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorClient::new() };
        this.vptr = Ptr::new(rt::table!(DEEP_SERIALIZE_EMBEDDER_CLIENT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { V8InspectorClient::destroy(self); }

    #[inline]
    pub unsafe fn deep_serialize(
        &self,
        v8_value: Local<Value>,
        max_depth: i32,
        additional_parameters: Local<Object>,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>> {
        let isolate = Isolate::get_current();
        let context = isolate.get_current_context();
        if v8_value.is_object() {
            let obj = v8_value.as_();
            let mut marker = Local::<Value>::new();
            if obj
                .get(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<16, 16>(
                        isolate,
                        Ptr::new(rt::literal(b"embedder_marker\0")),
                        NewStringType::Normal,
                    )),
                )
                .to_local(marker.p())
                && marker.is_true()
            {
                rt::scoped!(unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>, deep_val = {
                    rt::object!(t = String16::construct_from_str(c"embedder_node".p()));
                    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, t_2 = StringBuffer::create(to_string_view(t)));
                    make_unique_with_args_string_buffer(t_2.p(), Ptr::to(&mut String::new_from_utf8_literal_with_type::<2, 2>(isolate, Ptr::new(rt::literal(b"a\0")), NewStringType::Normal)))
                });
                return make_unique_with_args_2(deep_val.p());
            }
            if obj
                .get(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<16, 16>(
                        isolate,
                        Ptr::new(rt::literal(b"embedder_exceed\0")),
                        NewStringType::Normal,
                    )),
                )
                .to_local(marker.p())
                && marker.is_true()
            {
                let mut arr = Array::make(isolate, 2);
                let a1 = Array::make(isolate, 1);
                let a2 = Array::make(isolate, 10_000_000 - 3);
                check!(
                    Ptr::to(&mut arr.set_u32(context, 0, Local::from_local_array(a1))).from_just_move(),
                    c"arr->Set(context, 0, a1).FromJust()"
                );
                check!(
                    Ptr::to(&mut arr.set_u32(context, 1, Local::from_local_array(a2))).from_just_move(),
                    c"arr->Set(context, 1, a2).FromJust()"
                );
                rt::scoped!(unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>, deep_val = {
                    rt::object!(t = String16::construct_from_str(c"embedder_node".p()));
                    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, t_2 = StringBuffer::create(to_string_view(t)));
                    make_unique_with_args_string_buffer(t_2.p(), arr.p())
                });
                return make_unique_with_args_2(deep_val.p());
            }
            if obj
                .get(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<13, 13>(
                        isolate,
                        Ptr::new(rt::literal(b"embedder_one\0")),
                        NewStringType::Normal,
                    )),
                )
                .to_local(marker.p())
                && marker.is_true()
            {
                let mut arr = Array::make(isolate, 1);
                rt::scoped!(unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>, deep_val = {
                    rt::object!(t = String16::construct_from_str(c"embedder_node".p()));
                    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, t_2 = StringBuffer::create(to_string_view(t)));
                    make_unique_with_args_string_buffer(t_2.p(), arr.p())
                });
                return make_unique_with_args_2(deep_val.p());
            }
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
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
    pub deep_serialize: unsafe fn(
        *mut DeepSerializeEmbedderClient,
        usize,
        i32,
        usize,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>,
    pub value_subtype:
        unsafe fn(*mut DeepSerializeEmbedderClient, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub description_for_value_subtype: unsafe fn(
        *mut DeepSerializeEmbedderClient,
        usize,
        usize,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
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
    pub resource_name_to_url: unsafe fn(
        *mut DeepSerializeEmbedderClient,
        *const StringView,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub generate_unique_id: unsafe fn(*mut DeepSerializeEmbedderClient) -> isize,
    pub dispatch_error: unsafe fn(*mut DeepSerializeEmbedderClient, usize, usize, usize),
}

pub static DEEP_SERIALIZE_EMBEDDER_CLIENT_VTABLE: rt::Const<(rt::VTable<DeepSerializeEmbedderClientVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeepSerializeEmbedderClientVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_pause(p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_instrumentation_pause(p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).quit_message_loop_on_pause()
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_if_waiting_for_debugger(p1)
            },
            mute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).mute_metrics(p1) },
            unmute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).unmute_metrics(p1) },
            begin_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).begin_user_gesture() },
            end_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).end_user_gesture() },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                (*p0).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).value_subtype(rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient)
                    .description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).is_inspectable_heap_object(rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).ensure_default_context_in_group(p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).begin_ensure_all_contexts_in_group(p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).end_ensure_all_contexts_in_group(p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient)
                    .install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message(
                    p1,
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    Ptr::new(p7),
                )
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message_i32(
                    p1,
                    p2,
                    p3,
                    Ptr::new(p4),
                    Ptr::new(p5),
                    p6,
                    p7,
                    Ptr::new(p8),
                )
            },
            memory_info: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).memory_info(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_end(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp_with_args(
                    Ptr::new(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            console_clear: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).console_clear(p1) },
            current_time_ms: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).current_time_ms() },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).start_repeating_timer(p1, p2, Ptr::new(p3))
            },
            cancel_timer: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).cancel_timer(Ptr::new(p1)) },
            can_execute_scripts: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).can_execute_scripts(p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).max_async_call_stack_depth_changed(p1)
            },
            resource_name_to_url: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).resource_name_to_url(Ptr::new(p1))
            },
            generate_unique_id: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).generate_unique_id() },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).dispatch_error(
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

rt::derives!(SubtypeDescriptionClient, base: V8InspectorClient);

impl SubtypeDescriptionClient {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorClient::new(), description_calls: 0 };
        this.vptr = Ptr::new(rt::table!(SUBTYPE_DESCRIPTION_CLIENT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { V8InspectorClient::destroy(self); }

    #[inline]
    pub unsafe fn value_subtype(&self, value: Local<Value>) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        if value.is_object() && !value.is_array() && !value.is_map() {
            rt::object!(t = String16::construct_from_str(c"node".p()));
            return StringBuffer::create(to_string_view(t));
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }

    #[inline]
    pub unsafe fn description_for_value_subtype(
        &self,
        p1: Local<Context>,
        p2: Local<Value>,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        self.m().description_calls = self.description_calls.wrapping_add(1);
        rt::object!(t = String16::construct_from_str(c"node_desc".p()));
        StringBuffer::create(to_string_view(t))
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
    pub deep_serialize: unsafe fn(
        *mut SubtypeDescriptionClient,
        usize,
        i32,
        usize,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>,
    pub value_subtype:
        unsafe fn(*mut SubtypeDescriptionClient, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub description_for_value_subtype: unsafe fn(
        *mut SubtypeDescriptionClient,
        usize,
        usize,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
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
    pub resource_name_to_url: unsafe fn(
        *mut SubtypeDescriptionClient,
        *const StringView,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub generate_unique_id: unsafe fn(*mut SubtypeDescriptionClient) -> isize,
    pub dispatch_error: unsafe fn(*mut SubtypeDescriptionClient, usize, usize, usize),
}

pub static SUBTYPE_DESCRIPTION_CLIENT_VTABLE: rt::Const<(rt::VTable<SubtypeDescriptionClientVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SubtypeDescriptionClientVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_pause(p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_instrumentation_pause(p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).quit_message_loop_on_pause()
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_if_waiting_for_debugger(p1)
            },
            mute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).mute_metrics(p1) },
            unmute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).unmute_metrics(p1) },
            begin_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).begin_user_gesture() },
            end_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).end_user_gesture() },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { (*p0).value_subtype(rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                (*p0).description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).is_inspectable_heap_object(rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).ensure_default_context_in_group(p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).begin_ensure_all_contexts_in_group(p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).end_ensure_all_contexts_in_group(p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient)
                    .install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message(
                    p1,
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    Ptr::new(p7),
                )
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message_i32(
                    p1,
                    p2,
                    p3,
                    Ptr::new(p4),
                    Ptr::new(p5),
                    p6,
                    p7,
                    Ptr::new(p8),
                )
            },
            memory_info: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).memory_info(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_end(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp_with_args(
                    Ptr::new(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            console_clear: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).console_clear(p1) },
            current_time_ms: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).current_time_ms() },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).start_repeating_timer(p1, p2, Ptr::new(p3))
            },
            cancel_timer: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).cancel_timer(Ptr::new(p1)) },
            can_execute_scripts: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).can_execute_scripts(p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).max_async_call_stack_depth_changed(p1)
            },
            resource_name_to_url: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).resource_name_to_url(Ptr::new(p1))
            },
            generate_unique_id: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).generate_unique_id() },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).dispatch_error(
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

rt::derives!(OOMTestChannel, base: V8InspectorChannel);

impl OOMTestChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: V8InspectorChannel::new(), response: String16::new() };
        this.vptr = Ptr::new(rt::table!(OOM_TEST_CHANNEL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OOM_TEST_CHANNEL_VTABLE));
        self.response.destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        let mut t = message.string();
        rt::object!(String16, t_2 = to_string16(t.p()));
        self.response.assign_move(t_2);
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}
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
    unsafe fn destroy(this: *mut OOMTestChannel) { OOMTestChannel::destroy(&*this) }
}

pub static OOM_TEST_CHANNEL_VTABLE: rt::Const<(rt::VTable<OOMTestChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OOMTestChannelVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
        flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestRegressDeepSerializeBudgetTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestRegressDeepSerializeBudgetTest, base: TestWithContext);

impl InspectorTestRegressDeepSerializeBudgetTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = DeepSerializeEmbedderClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, client.p().cast()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(OOMTestChannel, channel = OOMTestChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        let mut command = rt::room!(string);
        {
            rt::temp!(t, string);
            to_string(t.p().raw(), String::MAX_LENGTH);
            rt::object!(string, t_2 = add_str(c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"[{embedder_marker: true}, 'x'.repeat(".p(), t.live()));
            add_string(command.p(), t_2, c")]\", \"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".p());
        }
        let _command = rt::guard(command.p());
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(command.c_str()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        let _cmp: bool = {
            rt::temp!(t, String16);
            let mut t_2 = rt::room!(StringView);
            t.p().construct_from_str(c"Object is too large".p());
            t_2 = to_string_view(t.live());
            rt::temp!(t_3, String16);
            to_string16(t_3.p(), t_2.p());
            channel.response.find(t_3.live(), 0) != String16::NOT_FOUND
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"channel.response_.find(toString16(toStringView(\"Object is too large\"))) != String16::kNotFound"
        );
    }
}

pub static INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_BUDGET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_regress_deep_serialize_budget_test_test_info() {
    *INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_BUDGET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegressDeepSerializeBudget".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 588)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 588), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 588), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestRegressDeepSerializeBudgetTest>(TestFactoryImpl::<InspectorTestRegressDeepSerializeBudgetTest>::new_inspector_test_regress_deep_serialize_budget_test())).0).release().cast())
    };
}

impl InspectorTestRegressDeepSerializeBudgetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_BUDGET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestRegressDeepSerializeBudgetTestVtable {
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
pub struct InspectorTestRegressDeepSerializeValuesBudgetTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestRegressDeepSerializeValuesBudgetTest, base: TestWithContext);

impl InspectorTestRegressDeepSerializeValuesBudgetTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = DeepSerializeEmbedderClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, client.p().cast()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(vector<string, allocator<string>>, expressions = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(c"[new Array(1), {embedder_exceed: true}]".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"[{a: 1}, {embedder_exceed: true}]".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"[new Map([[1, 1]]), {embedder_exceed: true}]".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"[{embedder_one: true}, new Array(10000000)]".p(), rt::zeroed!(allocator<i8>))]).0)));
        for expr in rt::each(expressions.begin_mut().__i, expressions.end_mut().__i) {
            rt::scoped!(OOMTestChannel, channel = OOMTestChannel::new());
            rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
                let a = inspector.arrow();
                rt::object!(t = String16::construct_from_str(c"{}".p()));
                a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
            });
            let mut command = rt::room!(string);
            {
                rt::object!(
                    string,
                    t = add_str_copy(
                        c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"".p(),
                        expr
                    )
                );
                add_string(command.p(), t, c"\", \"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".p());
            }
            let _command = rt::guard(command.p());
            {
                let a = session.arrow();
                rt::object!(t = String16::construct_from_str(command.c_str()));
                a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
            }
            let _cmp: bool = {
                rt::temp!(t, String16);
                let mut t_2 = rt::room!(StringView);
                t.p().construct_from_str(c"Object is too large".p());
                t_2 = to_string_view(t.live());
                rt::temp!(t_3, String16);
                to_string16(t_3.p(), t_2.p());
                channel.response.find(t_3.live(), 0) != String16::NOT_FOUND
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"channel.response_.find(toString16(toStringView(\"Object is too large\"))) != String16::kNotFound"
            );
        }
    }
}

pub static INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_VALUES_BUDGET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_regress_deep_serialize_values_budget_test_test_info() {
    *INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_VALUES_BUDGET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegressDeepSerializeValuesBudget".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 619)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 619), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 619), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestRegressDeepSerializeValuesBudgetTest>(TestFactoryImpl::<InspectorTestRegressDeepSerializeValuesBudgetTest>::new_inspector_test_regress_deep_serialize_values_budget_test())).0).release().cast())
    };
}

impl InspectorTestRegressDeepSerializeValuesBudgetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_REGRESS_DEEP_SERIALIZE_VALUES_BUDGET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestRegressDeepSerializeValuesBudgetTestVtable {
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
pub struct InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest, base: TestWithContext);

impl InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut client = SubtypeDescriptionClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, client.p().cast()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(OOMTestChannel, channel = OOMTestChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        rt::scoped!(string, command = string::with_value(c"{\"id\": 1, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"const x = {}; [x, x, {a: x}, new Map([[x, x]])]\",\"contextId\": 1, \"generatePreview\": false, \"serializationOptions\": {\"serialization\": \"deep\"}}}".p(), rt::zeroed!(allocator<i8>)));
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(command.c_str()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        check_eq!(client.description_calls, 0, c"client.description_calls_ == 0");
    }
}

pub static INSPECTOR_TEST_DEEP_SERIALIZE_DOES_NOT_DESCRIBE_CHILD_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_deep_serialize_does_not_describe_child_objects_test_test_info() {
    *INSPECTOR_TEST_DEEP_SERIALIZE_DOES_NOT_DESCRIBE_CHILD_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeepSerializeDoesNotDescribeChildObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 657)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 657), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 657), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestDeepSerializeDoesNotDescribeChildObjectsTest>(TestFactoryImpl::<InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest>::new_inspector_test_deep_serialize_does_not_describe_child_objects_test())).0).release().cast())
    };
}

impl InspectorTestDeepSerializeDoesNotDescribeChildObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_DEEP_SERIALIZE_DOES_NOT_DESCRIBE_CHILD_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestDeepSerializeDoesNotDescribeChildObjectsTestVtable {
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
pub struct InspectorTestNoConsoleAPIForUntrustedClientTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestNoConsoleAPIForUntrustedClientTest, base: TestWithContext);

impl InspectorTestNoConsoleAPIForUntrustedClientTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(TestChannel, channel = TestChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, trusted_session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            rt::object!(t = String16::construct_from_str(c"\"value\":42".p()));
            channel.expected_response_matcher.assign_move(t);
        }
        {
            let a = trusted_session.arrow();
            rt::object!(t = String16::construct_from_str(TEST_BODY_COMMAND.p().cast()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, untrusted_session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::Untrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            rt::object!(t = String16::construct_from_str(c"\"className\":\"ReferenceError\"".p()));
            channel.expected_response_matcher.assign_move(t);
        }
        let a = untrusted_session.arrow();
        rt::object!(t = String16::construct_from_str(TEST_BODY_COMMAND.p().cast()));
        a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
    }
}

pub static INSPECTOR_TEST_NO_CONSOLE_API_FOR_UNTRUSTED_CLIENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_console_api_for_untrusted_client_test_test_info() {
    *INSPECTOR_TEST_NO_CONSOLE_API_FOR_UNTRUSTED_CLIENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoConsoleAPIForUntrustedClient".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 683)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 683), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 683), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestNoConsoleAPIForUntrustedClientTest>(TestFactoryImpl::<InspectorTestNoConsoleAPIForUntrustedClientTest>::new_inspector_test_no_console_api_for_untrusted_client_test())).0).release().cast())
    };
}

pub static TEST_BODY_COMMAND: rt::Const<[i8; 165]> = rt::Const::new(rt::chars(b"{\n    \"id\": 1,\n    \"method\": \"Runtime.evaluate\",\n    \"params\": {\n      \"expression\": \"$0 || 42\",\n      \"contextId\": 1,\n      \"includeCommandLineAPI\": true\n    }\n  }"));

impl InspectorTestNoConsoleAPIForUntrustedClientTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_NO_CONSOLE_API_FOR_UNTRUSTED_CLIENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestNoConsoleAPIForUntrustedClientTestVtable {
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
pub struct InspectorTestCanHandleMalformedCborMessageTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestCanHandleMalformedCborMessageTest, base: TestWithContext);

impl InspectorTestCanHandleMalformedCborMessageTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(TestChannel, channel = TestChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, trusted_session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            rt::object!(t = String16::construct_from_str(c"\"value\":42".p()));
            channel.expected_response_matcher.assign_move(t);
        }
        trusted_session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
            StringView::with_characters(
                INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_BODY_COMMAND.p().cast(),
                rt::len(INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_BODY_COMMAND.p()),
            ),
            StringView::new(),
        );
    }
}

pub static INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_can_handle_malformed_cbor_message_test_test_info() {
    *INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanHandleMalformedCborMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 715)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 715), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 715), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestCanHandleMalformedCborMessageTest>(TestFactoryImpl::<InspectorTestCanHandleMalformedCborMessageTest>::new_inspector_test_can_handle_malformed_cbor_message_test())).0).release().cast())
    };
}

pub static INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_TEST_BODY_COMMAND: rt::Const<[u8; 7]> =
    rt::Const::new([0xD8, 0x5A, 0, 0xBA, 0xDB, 0xEE, 0xF0]);

impl InspectorTestCanHandleMalformedCborMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_CAN_HANDLE_MALFORMED_CBOR_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestCanHandleMalformedCborMessageTestVtable {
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
pub struct InspectorTestEvaluateTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestEvaluateTest, base: TestWithContext);

impl InspectorTestEvaluateTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(TestChannel, channel = TestChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, trusted_session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        let result: EvaluateResult = {
            let a = trusted_session.arrow();
            let a_2 = self.v8_context();
            rt::object!(t = String16::construct_from_str(c"21 + 21".p()));
            a.cast::<V8InspectorSessionImpl>().evaluate(a_2, to_string_view(t), false)
        };
        let _cmp = matches!(result.type_, EvaluateResultResultType::Success);
        rt::check!(
            _cmp,
            v8_fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kSuccess"
        );
        check_eq!(
            Ptr::to(&mut result.value.integer_value(self.v8_context())).from_just_move(),
            42,
            c"result.value->IntegerValue(v8_context()).FromJust() == 42"
        );
        let result: EvaluateResult = {
            let a = trusted_session.arrow();
            let a_2 = self.v8_context();
            rt::object!(t = String16::construct_from_str(c"throw new Error('foo')".p()));
            a.cast::<V8InspectorSessionImpl>().evaluate(a_2, to_string_view(t), false)
        };
        let _cmp = matches!(result.type_, EvaluateResultResultType::Exception);
        rt::check!(
            _cmp,
            v8_fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult:: ResultType::kException"
        );
        check!(result.value.is_native_error(), c"result.value->IsNativeError()");
        // Unknown context.
        let ctx = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let result: EvaluateResult = {
            let a = trusted_session.arrow();
            rt::object!(t = String16::construct_from_str(c"21 + 21".p()));
            a.cast::<V8InspectorSessionImpl>().evaluate(ctx, to_string_view(t), false)
        };
        let _cmp = matches!(result.type_, EvaluateResultResultType::NotRun);
        rt::check!(
            _cmp,
            v8_fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kNotRun"
        );
        // command_line API
        let result: EvaluateResult = {
            let a = trusted_session.arrow();
            let a_2 = self.v8_context();
            rt::object!(t = String16::construct_from_str(c"debug(console.log)".p()));
            a.cast::<V8InspectorSessionImpl>().evaluate(a_2, to_string_view(t), /* includeCommandLineAPI= */ true)
        };
        let _cmp = matches!(result.type_, EvaluateResultResultType::Success);
        rt::check!(
            _cmp,
            v8_fatal,
            c"result.type == v8_inspector::V8InspectorSession::EvaluateResult::ResultType::kSuccess"
        );
        check!(result.value.is_undefined(), c"result.value->IsUndefined()");
    }
}

pub static INSPECTOR_TEST_EVALUATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_evaluate_test_test_info() {
    *INSPECTOR_TEST_EVALUATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Evaluate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    735,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                735,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                735,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInspectorTestEvaluateTest>(TestFactoryImpl::<
                    InspectorTestEvaluateTest,
                >::new_inspector_test_evaluate_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InspectorTestEvaluateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INSPECTOR_TEST_EVALUATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: InspectorTestEvaluateTestVtable {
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

/// Regression test for crbug.com/323813642.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoInterruptWhileBuildingConsoleMessagesTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestNoInterruptWhileBuildingConsoleMessagesTest, base: TestWithContext);

impl InspectorTestNoInterruptWhileBuildingConsoleMessagesTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        let p = rt::operator_new(size_of::<V8InspectorImpl>()).cast::<V8InspectorImpl>();
        p.construct(isolate, default_client.p());
        rt::scoped!(unique_ptr<V8InspectorImpl, default_delete<V8InspectorImpl>>, inspector = unique_ptr::<V8InspectorImpl, default_delete<V8InspectorImpl>>::with_ptr(p));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.context_created(context_info.p());
        rt::scoped!(TestChannel, channel = TestChannel::new());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            rt::temp!(t, DispatchResponse);
            session.get().cast::<V8InspectorSessionImpl>().runtime_agent().enable(t.p());
            t.live();
        }
        let mut recorder = InspectorTestNoInterruptWhileBuildingConsoleMessagesTestTestBodyInterruptRecorder::new();
        isolate.request_interrupt(
            Some(InspectorTestNoInterruptWhileBuildingConsoleMessagesTestTestBodyInterruptRecorder::handler_plain),
            recorder.p().cast(),
        );
        let error = Exception::error(TestWithIsolate::new_string(self, c"custom error".p()), Local::new());
        {
            let a = inspector.arrow();
            let a_2 = self.v8_context();
            rt::object!(t = String16::construct_from_str(c"message".p()));
            let a_3 = to_string_view(t);
            rt::object!(t_2 = String16::construct_from_str(c"detailed message".p()));
            let a_4 = to_string_view(t_2);
            rt::object!(t_3 = String16::construct_from_str(c"https://example.com/script.js".p()));
            a.exception_thrown(a_2, a_3, error, a_4, to_string_view(t_3), 42, 21, unique_ptr::new(), 0);
        }
        check!(!recorder.was_invoked, c"!recorder.WasInvoked");
        TestWithIsolate::try_run_js(self, c"0".p());
        check!(recorder.was_invoked, c"recorder.WasInvoked");
    }
}

pub static INSPECTOR_TEST_NO_INTERRUPT_WHILE_BUILDING_CONSOLE_MESSAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_interrupt_while_building_console_messages_test_test_info() {
    *INSPECTOR_TEST_NO_INTERRUPT_WHILE_BUILDING_CONSOLE_MESSAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoInterruptWhileBuildingConsoleMessages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 786)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 786), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 786), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestNoInterruptWhileBuildingConsoleMessagesTest>(TestFactoryImpl::<InspectorTestNoInterruptWhileBuildingConsoleMessagesTest>::new_inspector_test_no_interrupt_while_building_console_messages_test())).0).release().cast())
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
    pub unsafe fn handler(isolate: Ptr<Isolate>, data: Ptr<rt::c_void>) { data.cast::<Self>().m().was_invoked = true; }

    pub unsafe fn handler_plain(p0: *mut Isolate, p1: *mut rt::c_void) { Self::handler(Ptr::new(p0), Ptr::new(p1)) }
}

impl InspectorTestNoInterruptWhileBuildingConsoleMessagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_NO_INTERRUPT_WHILE_BUILDING_CONSOLE_MESSAGES_TEST_VTABLE));
        // Regression test for crbug.com/323813642.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestNoInterruptWhileBuildingConsoleMessagesTestVtable {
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
pub struct UAFTriggerChannel {
    pub base: V8InspectorChannel,
    pub m_isolate: Ptr<Isolate>,
    pub m_inspector: Ptr<V8Inspector>,
    pub m_context_group_id: i32,
    pub m_context: Global<Context>,
    pub m_target_notification: string,
    pub m_trigger_count: i32,
    pub m_console_api_called: bool,
}

rt::derives!(UAFTriggerChannel, base: V8InspectorChannel);

impl UAFTriggerChannel {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        inspector: Ptr<V8Inspector>,
        context_group_id: i32,
        context: Local<Context>,
        target_notification: Ptr<string>,
    ) -> Self {
        let mut this = Self {
            base: V8InspectorChannel::new(),
            m_isolate: isolate,
            m_inspector: inspector,
            m_context_group_id: context_group_id,
            m_context: Global::with_isolate(isolate, context),
            m_target_notification: string::new_copy(target_notification),
            m_trigger_count: 0,
            m_console_api_called: false,
        };
        this.vptr = Ptr::new(rt::table!(UAF_TRIGGER_CHANNEL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UAF_TRIGGER_CHANNEL_VTABLE));
        self.m_target_notification.destroy();
        self.m_context.destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        rt::object!(String16, message_str = to_string16(Ptr::to(&mut message.string())));
        if {
            rt::object!(t = String16::construct_from_str(c"Runtime.consoleAPICalled".p()));
            message_str.find(t, 0) != String16::NOT_FOUND
        } {
            self.m().m_console_api_called = true;
        }
        if {
            rt::object!(t = String16::construct_from_str(self.m_target_notification.c_str()));
            message_str.find(t, 0) != String16::NOT_FOUND
        } {
            self.m().m_trigger_count = self.m_trigger_count.wrapping_add(1);
            self.m_inspector.cast::<V8InspectorImpl>().reset_context_group(self.m_context_group_id);
            // Recreate storage using public exceptionThrown API.
            // This avoids depending on internal non-exported V8InspectorImpl methods.
            let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
            let context = self.m_context.get(self.m_isolate);
            rt::object!(context_scope = ContextScope::construct(context));
            let error = Exception::error(
                Ptr::to(&mut String::new_from_utf8(self.m_isolate, c"dummy".p(), NewStringType::Normal, -1))
                    .to_local_checked(),
                Local::new(),
            );
            let dummy_str = c"dummy".p();
            let dummy_view = StringView::with_characters(dummy_str.cast(), rt::strlen(dummy_str));
            self.m_inspector.cast::<V8InspectorImpl>().exception_thrown(
                context,
                dummy_view,
                error,
                dummy_view,
                dummy_view,
                0,
                0,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                0,
            );
        }
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}

    /// triggerCount() tracks how many times the target notification was
    /// intercepted. Asserting that triggerCount() == 1 in the tests serves a dual
    /// purpose:
    /// 1. Verifies Activation: Confirms the UAF sequence (reset and recreate)
    ///    successfully ran, preventing false positives.
    /// 2. Verifies Early Termination: In loop tests (Test 1 & 2), confirms that
    ///    the loop successfully aborted after the first message and did not
    ///    process subsequent queued messages (which would trigger a second count).
    #[inline]
    pub unsafe fn trigger_count(&self) -> i32 { self.m_trigger_count }

    #[inline]
    pub unsafe fn console_api_called(&self) -> bool { self.m_console_api_called }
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
    unsafe fn destroy(this: *mut UAFTriggerChannel) { UAFTriggerChannel::destroy(&*this) }
}

pub static UAF_TRIGGER_CHANNEL_VTABLE: rt::Const<(rt::VTable<UAFTriggerChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UAFTriggerChannelVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest, base: TestWithContext);

impl InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(
            UAFTriggerChannel,
            channel = UAFTriggerChannel::new(
                isolate,
                inspector.get(),
                1,
                self.v8_context(),
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Runtime.consoleAPICalled".p(), rt::zeroed!(allocator<i8>))).0
                )
            )
        );
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        // Log messages to accumulate them in storage while Runtime agent is disabled.
        TestWithIsolate::try_run_js(self, c"console.log(1); console.log(2);".p());
        // Enable Runtime agent, which will trigger reporting of accumulated messages.
        // The first message will trigger UAFTriggerChannel::sendNotification,
        // which will reset the context group and destroy the storage.
        // The loop in V8RuntimeAgentImpl::enable should safely break.
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(ENABLE_COMMAND.p().cast()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        // Verify that we only received one notification (for the first message)
        // and did not crash due to UAF on the second message.
        check_eq!(channel.trigger_count(), 1, c"channel.triggerCount() == 1");
    }
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_MESSAGE_REPORTING_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_uaf_when_resetting_context_group_during_message_reporting_test_test_info() {
    *INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_MESSAGE_REPORTING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoUAFWhenResettingContextGroupDuringMessageReporting".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 891)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 891), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 891), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest>(TestFactoryImpl::<InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTest>::new_inspector_test_no_uaf_when_resetting_context_group_during_message_reporting_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_MESSAGE_REPORTING_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestNoUAFWhenResettingContextGroupDuringMessageReportingTestVtable {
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
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest, base: TestWithContext);

impl InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(
            UAFTriggerChannel,
            channel = UAFTriggerChannel::new(
                isolate,
                inspector.get(),
                1,
                self.v8_context(),
                Ptr::to(&mut rt::scoped(string::with_value(c"Console.messageAdded".p(), rt::zeroed!(allocator<i8>))).0)
            )
        );
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        // Log messages to accumulate them in storage while Console agent is disabled.
        TestWithIsolate::try_run_js(self, c"console.log(1); console.log(2);".p());
        // Enable Console agent, which will trigger reporting of accumulated messages.
        // The first message will trigger UAFTriggerChannel::sendNotification, which
        // will reset the context group and destroy the storage. The loop in
        // V8ConsoleAgentImpl::reportAllMessages should safely break.
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(TEST_BODY_ENABLE_COMMAND.p().cast()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        // Verify that we only received one notification (for the first message)
        // and did not crash due to UAF on the second message.
        check_eq!(channel.trigger_count(), 1, c"channel.triggerCount() == 1");
    }
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_CONSOLE_MESSAGE_REPORTING_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_uaf_when_resetting_context_group_during_console_message_reporting_test_test_info()
{
    *INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_CONSOLE_MESSAGE_REPORTING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoUAFWhenResettingContextGroupDuringConsoleMessageReporting".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 926)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 926), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 926), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest>(TestFactoryImpl::<InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTest>::new_inspector_test_no_uaf_when_resetting_context_group_during_console_message_reporting_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_CONSOLE_MESSAGE_REPORTING_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestNoUAFWhenResettingContextGroupDuringConsoleMessageReportingTestVtable {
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
pub struct InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest, base: TestWithContext);

impl InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(
            UAFTriggerChannel,
            channel = UAFTriggerChannel::new(
                isolate,
                inspector.get(),
                1,
                self.v8_context(),
                Ptr::to(&mut rt::scoped(string::with_value(c"Debugger.paused".p(), rt::zeroed!(allocator<i8>))).0)
            )
        );
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        // Enable Runtime and Debugger agents.
        {
            let a = session.arrow();
            rt::object!(
                t = String16::construct_from_str(c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".p())
            );
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        {
            let a = session.arrow();
            rt::object!(
                t = String16::construct_from_str(c"{\n    \"id\": 2,\n    \"method\": \"Debugger.enable\"\n  }".p())
            );
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        // Run JS that overrides Error.prepareStackTrace and logs an Error object.
        // This will trigger wrapArguments -> wrapObject -> reads 'stack' ->
        // Error.prepareStackTrace -> debugger; Debugger.paused will be sent
        // synchronously during wrapping, and our channel will reset the context
        // group. reportToFrontend and addMessage should detect the changed storage
        // and abort early.
        TestWithIsolate::try_run_js(self, c"\n    Error.prepareStackTrace = function(error, stack) {\n      debugger;\n      return stack;\n    };\n    const err = new Error(\"Trigger UAF\");\n    console.log(err);\n  ".p());
        // Verify that we paused once and did not crash.
        check_eq!(channel.trigger_count(), 1, c"channel.triggerCount() == 1");
        // Verify that reportToFrontend was aborted and did not send the notification.
        check!(!channel.console_api_called(), c"!channel.consoleAPICalled()");
    }
}

pub static INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_ARGUMENT_WRAPPING_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_no_uaf_when_resetting_context_group_during_argument_wrapping_test_test_info() {
    *INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_ARGUMENT_WRAPPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoUAFWhenResettingContextGroupDuringArgumentWrapping".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 960)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 960), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 960), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest>(TestFactoryImpl::<InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest>::new_inspector_test_no_uaf_when_resetting_context_group_during_argument_wrapping_test())).0).release().cast())
    };
}

impl InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INSPECTOR_TEST_NO_UAF_WHEN_RESETTING_CONTEXT_GROUP_DURING_ARGUMENT_WRAPPING_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestNoUAFWhenResettingContextGroupDuringArgumentWrappingTestVtable {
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
pub struct InspectorTestWrapObjectWithCustomPreviewNoPreviewTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestWrapObjectWithCustomPreviewNoPreviewTest, base: TestWithContext);

impl InspectorTestWrapObjectWithCustomPreviewNoPreviewTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(
            UAFTriggerChannel,
            channel = UAFTriggerChannel::new(
                isolate,
                inspector.get(),
                1,
                self.v8_context(),
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Runtime.consoleAPICalled".p(), rt::zeroed!(allocator<i8>))).0
                )
            )
        );
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        // Enable Runtime agent.
        {
            let a = session.arrow();
            rt::object!(
                t = String16::construct_from_str(c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".p())
            );
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\n    \"id\": 2,\n    \"method\": \"Runtime.setCustomObjectFormatterEnabled\",\n    \"params\": {\n      \"enabled\": true\n    }\n  }".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        TestWithIsolate::try_run_js(self, c"\n    this.devtoolsFormatters = [{\n      header: (x) => {\n        console.log(new Error(\"FAILED: custom preview logic executed\"));\n        return ['span', {}, 'custom_preview_header'];\n      },\n      hasBody: (x) => false,\n    }];\n    this.obj = { a: 1 };\n  ".p());
        let obj = Ptr::to(
            &mut self
                .v8_context()
                .global()
                .get(self.v8_context(), Local::from_local(TestWithIsolate::new_string(self, c"obj".p()))),
        )
        .to_local_checked();
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object_api = {
            let a = session.arrow();
            let a_2 = self.v8_context();
            rt::object!(t = String16::construct_from_str(c"testGroup".p()));
            a.cast::<V8InspectorSessionImpl>().wrap_object(a_2, obj, to_string_view(t), /* generatePreview= */ false)
        });
        {
            rt::check!(remote_object_api.to_bool(), v8_fatal, c"remote_object_api");
        }
        let p = remote_object_api.get();
        let remote_object: Ptr<Runtime::RemoteObject> = if p.is_null() {
            Ptr::null()
        } else {
            p.cast::<u8>().sub(offset_of!(Runtime::RemoteObject, base_remote_object)).cast()
        };
        expect_false!(
            remote_object.has_preview(),
            c"../../test/unittests/inspector/inspector-unittest.cc",
            c"remote_object->hasPreview()",
            1062
        );
        expect_false!(
            remote_object.has_custom_preview(),
            c"../../test/unittests/inspector/inspector-unittest.cc",
            c"remote_object->hasCustomPreview()",
            1063
        );
        expect_eq_2!(
            Ptr::to(&mut channel.trigger_count()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"channel.triggerCount()",
            c"0",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1064
        );
    }
}

pub static INSPECTOR_TEST_WRAP_OBJECT_WITH_CUSTOM_PREVIEW_NO_PREVIEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_wrap_object_with_custom_preview_no_preview_test_test_info() {
    *INSPECTOR_TEST_WRAP_OBJECT_WITH_CUSTOM_PREVIEW_NO_PREVIEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapObjectWithCustomPreviewNoPreview".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1007)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1007), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1007), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestWrapObjectWithCustomPreviewNoPreviewTest>(TestFactoryImpl::<InspectorTestWrapObjectWithCustomPreviewNoPreviewTest>::new_inspector_test_wrap_object_with_custom_preview_no_preview_test())).0).release().cast())
    };
}

impl InspectorTestWrapObjectWithCustomPreviewNoPreviewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_WRAP_OBJECT_WITH_CUSTOM_PREVIEW_NO_PREVIEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestWrapObjectWithCustomPreviewNoPreviewTestVtable {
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

pub unsafe fn terminate_execution_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    info.get_isolate().terminate_execution();
}

pub unsafe fn terminate_execution_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    terminate_execution_callback(Ptr::new(p0))
}

/// Regression test for the dangling termination exception left behind by
/// generateCustomPreview() when it runs at call depth zero without an outer
/// v8::TryCatch (e.g. an embedder calling V8InspectorSession::wrapObject with
/// generatePreview=true from C++).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest, base: TestWithContext);

impl InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        let mut channel = NoopChannel::new();
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            let a = session.arrow();
            rt::object!(
                t = String16::construct_from_str(c"{\n    \"id\": 1,\n    \"method\": \"Runtime.enable\"\n  }".p())
            );
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\n    \"id\": 2,\n    \"method\": \"Runtime.setCustomObjectFormatterEnabled\",\n    \"params\": {\"enabled\": true}\n  }".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        let terminate = Ptr::to(&mut Function::make(
            self.v8_context(),
            Some(terminate_execution_callback_plain),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        check!(
            Ptr::to(&mut self.v8_context().global().set(
                self.v8_context(),
                Local::from_local(TestWithIsolate::new_string(self, c"terminate".p())),
                Local::from_local_function(terminate)
            ))
            .from_just_move(),
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"terminate\"), terminate) .FromJust()"
        );
        // The custom formatter terminates execution while generateCustomPreview()
        // calls into it.
        TestWithIsolate::try_run_js(self, c"\n    this.devtoolsFormatters = [{\n      header: (x) => { terminate(); return ['span', 'header']; },\n      hasBody: (x) => false,\n    }];\n    this.obj = {a: 1};\n  ".p());
        check!(!isolate.is_execution_terminating(), c"!isolate->IsExecutionTerminating()");
        let obj = Ptr::to(
            &mut self
                .v8_context()
                .global()
                .get(self.v8_context(), Local::from_local(TestWithIsolate::new_string(self, c"obj".p()))),
        )
        .to_local_checked();
        // No enclosing v8::TryCatch and no JavaScript on the stack: call depth is
        // zero here.
        {
            let a = session.arrow();
            let a_2 = self.v8_context();
            rt::object!(t = String16::construct_from_str(c"testGroup".p()));
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_2 = a.cast::<V8InspectorSessionImpl>().wrap_object(a_2, obj, to_string_view(t), /* generatePreview= */ true));
        }
        // The termination must not be left pending on the isolate after the API
        // call returned at call depth zero: the next V8 API call would hit
        // DCHECK(!is_execution_terminating()) in EnterV8InternalScope.
        check!(!isolate.is_execution_terminating(), c"!isolate->IsExecutionTerminating()");
    }
}

pub static INSPECTOR_TEST_TERMINATION_IN_CUSTOM_PREVIEW_AT_CALL_DEPTH_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_termination_in_custom_preview_at_call_depth_zero_test_test_info() {
    *INSPECTOR_TEST_TERMINATION_IN_CUSTOM_PREVIEW_AT_CALL_DEPTH_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminationInCustomPreviewAtCallDepthZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1080)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1080), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1080), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestTerminationInCustomPreviewAtCallDepthZeroTest>(TestFactoryImpl::<InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest>::new_inspector_test_termination_in_custom_preview_at_call_depth_zero_test())).0).release().cast())
    };
}

impl InspectorTestTerminationInCustomPreviewAtCallDepthZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_TERMINATION_IN_CUSTOM_PREVIEW_AT_CALL_DEPTH_ZERO_TEST_VTABLE));
        // Regression test for the dangling termination exception left behind by
        // generateCustomPreview() when it runs at call depth zero without an outer
        // v8::TryCatch (e.g. an embedder calling V8InspectorSession::wrapObject with
        // generatePreview=true from C++).
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestTerminationInCustomPreviewAtCallDepthZeroTestVtable {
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
pub struct DefaultContextClient {
    pub base: V8InspectorClient,
    pub m_isolate: Ptr<Isolate>,
    pub m_context: Global<Context>,
}

rt::derives!(DefaultContextClient, base: V8InspectorClient);

impl DefaultContextClient {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_CONTEXT_CLIENT_VTABLE));
        self.m_context.destroy();
        V8InspectorClient::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, context: Local<Context>) -> Self {
        let mut this = Self {
            base: V8InspectorClient::new(),
            m_isolate: isolate,
            m_context: Global::with_isolate(isolate, context),
        };
        this.vptr = Ptr::new(rt::table!(DEFAULT_CONTEXT_CLIENT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn ensure_default_context_in_group(&self, context_group_id: i32) -> Local<Context> {
        self.m_context.get(self.m_isolate)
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
    pub deep_serialize: unsafe fn(
        *mut DefaultContextClient,
        usize,
        i32,
        usize,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>,
    pub value_subtype:
        unsafe fn(*mut DefaultContextClient, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub description_for_value_subtype:
        unsafe fn(*mut DefaultContextClient, usize, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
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
    pub resource_name_to_url: unsafe fn(
        *mut DefaultContextClient,
        *const StringView,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub generate_unique_id: unsafe fn(*mut DefaultContextClient) -> isize,
    pub dispatch_error: unsafe fn(*mut DefaultContextClient, usize, usize, usize),
}

impl rt::Destroy for DefaultContextClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultContextClient) { DefaultContextClient::destroy(&*this) }
}

pub static DEFAULT_CONTEXT_CLIENT_VTABLE: rt::Const<(rt::VTable<DefaultContextClientVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultContextClientVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_pause(p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_instrumentation_pause(p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).quit_message_loop_on_pause()
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_if_waiting_for_debugger(p1)
            },
            mute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).mute_metrics(p1) },
            unmute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).unmute_metrics(p1) },
            begin_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).begin_user_gesture() },
            end_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).end_user_gesture() },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).value_subtype(rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient)
                    .description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).is_inspectable_heap_object(rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe { (*p0).ensure_default_context_in_group(p1) },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).begin_ensure_all_contexts_in_group(p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).end_ensure_all_contexts_in_group(p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient)
                    .install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message(
                    p1,
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    Ptr::new(p7),
                )
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message_i32(
                    p1,
                    p2,
                    p3,
                    Ptr::new(p4),
                    Ptr::new(p5),
                    p6,
                    p7,
                    Ptr::new(p8),
                )
            },
            memory_info: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).memory_info(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_end(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp_with_args(
                    Ptr::new(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            console_clear: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).console_clear(p1) },
            current_time_ms: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).current_time_ms() },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).start_repeating_timer(p1, p2, Ptr::new(p3))
            },
            cancel_timer: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).cancel_timer(Ptr::new(p1)) },
            can_execute_scripts: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).can_execute_scripts(p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).max_async_call_stack_depth_changed(p1)
            },
            resource_name_to_url: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).resource_name_to_url(Ptr::new(p1))
            },
            generate_unique_id: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).generate_unique_id() },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).dispatch_error(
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
    pub base: TestWithContext,
}

rt::derives!(InspectorTestTerminateExecutionWithDetachedDefaultContextTest, base: TestWithContext);

impl InspectorTestTerminateExecutionWithDetachedDefaultContextTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::scoped!(DefaultContextClient, client = DefaultContextClient::new(isolate, context));
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, client.p().cast()));
        let context_info: V8ContextInfo = {
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(context, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        let mut channel = NoopChannel::new();
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        // 1. Detach default context while terminateExecution callback is registered.
        {
            let a = session.arrow();
            rt::object!(
                t = String16::construct_from_str(
                    c"{\n    \"id\": 1,\n    \"method\": \"Runtime.terminateExecution\"\n  }".p()
                )
            );
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        context.detach_global();
        // Destroying session and inspector should not crash when removing the
        // callback from the detached context's microtask queue.
        session.reset::<(), (), (), ()>(Ptr::null());
        inspector.reset::<(), (), (), ()>(Ptr::null());
        // 2. Calling Runtime.terminateExecution when the default context is already
        // detached.
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector2 = V8Inspector::create(isolate, client.p().cast()));
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session2 = {
            let a = inspector2.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            let a = session2.arrow();
            rt::object!(
                t = String16::construct_from_str(
                    c"{\n    \"id\": 2,\n    \"method\": \"Runtime.terminateExecution\"\n  }".p()
                )
            );
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        session2.reset::<(), (), (), ()>(Ptr::null());
        inspector2.reset::<(), (), (), ()>(Ptr::null());
    }
}

pub static INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_DEFAULT_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_terminate_execution_with_detached_default_context_test_test_info() {
    *INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_DEFAULT_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateExecutionWithDetachedDefaultContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1157)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1157), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1157), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestTerminateExecutionWithDetachedDefaultContextTest>(TestFactoryImpl::<InspectorTestTerminateExecutionWithDetachedDefaultContextTest>::new_inspector_test_terminate_execution_with_detached_default_context_test())).0).release().cast())
    };
}

impl InspectorTestTerminateExecutionWithDetachedDefaultContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_DEFAULT_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestTerminateExecutionWithDetachedDefaultContextTestVtable {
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
pub struct InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest, base: TestWithContext);

impl InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        // 1. Destroying session and inspector after DetachGlobal + GC.
        {
            let microtask_queue = MicrotaskQueue::make(isolate, MicrotasksPolicy::Auto);
            let context = Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                microtask_queue,
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::scoped!(DefaultContextClient, client = DefaultContextClient::new(isolate, context));
            rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, client.p().cast()));
            let context_info: V8ContextInfo = {
                rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
                V8ContextInfo::new(context, 1, to_string_view(t))
            };
            inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
            let mut channel = NoopChannel::new();
            rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
                let a = inspector.arrow();
                rt::object!(t = String16::construct_from_str(c"{}".p()));
                a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
            });
            {
                let a = session.arrow();
                rt::object!(
                    t = String16::construct_from_str(
                        c"{\n      \"id\": 1,\n      \"method\": \"Runtime.terminateExecution\"\n    }".p()
                    )
                );
                a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
            }
            context.detach_global();
            {
                rt::object!(
                    stack_scope = EmbedderStackStateScope::construct(
                        TestWithIsolate::i_isolate(self).heap_mut(),
                        EmbedderStackStateOrigin::ExplicitInvocation,
                        EmbedderStackState::NoHeapPointers
                    )
                );
                invoke_major_gc_with_gc_flag(TestWithIsolate::i_isolate(self), GCFlag::Forced);
            }
            session.reset::<(), (), (), ()>(Ptr::null());
            inspector.reset::<(), (), (), ()>(Ptr::null());
        }
        // 2. Running JS to trigger reportTermination after DetachGlobal + GC.
        let microtask_queue = MicrotaskQueue::make(isolate, MicrotasksPolicy::Auto);
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            microtask_queue,
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::scoped!(DefaultContextClient, client = DefaultContextClient::new(isolate, context));
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, client.p().cast()));
        let context_info: V8ContextInfo = {
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(context, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        let mut channel = NoopChannel::new();
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            let a = session.arrow();
            rt::object!(
                t = String16::construct_from_str(
                    c"{\n      \"id\": 1,\n      \"method\": \"Runtime.terminateExecution\"\n    }".p()
                )
            );
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        context.detach_global();
        {
            rt::object!(
                stack_scope = EmbedderStackStateScope::construct(
                    TestWithIsolate::i_isolate(self).heap_mut(),
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    EmbedderStackState::NoHeapPointers
                )
            );
            invoke_major_gc_with_gc_flag(TestWithIsolate::i_isolate(self), GCFlag::Forced);
        }
        TestWithIsolate::try_run_js(self, c"1".p());
        session.reset::<(), (), (), ()>(Ptr::null());
        inspector.reset::<(), (), (), ()>(Ptr::null());
    }
}

pub static INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_CUSTOM_MICROTASK_QUEUE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_terminate_execution_with_detached_custom_microtask_queue_test_test_info() {
    *INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_CUSTOM_MICROTASK_QUEUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateExecutionWithDetachedCustomMicrotaskQueue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1199)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1199), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest>(TestFactoryImpl::<InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest>::new_inspector_test_terminate_execution_with_detached_custom_microtask_queue_test())).0).release().cast())
    };
}

impl InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_TERMINATE_EXECUTION_WITH_DETACHED_CUSTOM_MICROTASK_QUEUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestTerminateExecutionWithDetachedCustomMicrotaskQueueTestVtable {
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

/// Calls into JavaScript for every Debugger.paused and Debugger.resumed
/// notification, like an embedder that exposes an in-process session to JS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallbackChannel {
    pub base: V8InspectorChannel,
    pub m_isolate: Ptr<Isolate>,
    pub m_context: Global<Context>,
    pub m_callback: Global<Function>,
}

rt::derives!(JSCallbackChannel, base: V8InspectorChannel);

impl JSCallbackChannel {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, context: Local<Context>, callback: Local<Function>) -> Self {
        let mut this = Self {
            base: V8InspectorChannel::new(),
            m_isolate: isolate,
            m_context: Global::with_isolate(isolate, context),
            m_callback: Global::with_isolate(isolate, callback),
        };
        this.vptr = Ptr::new(rt::table!(JS_CALLBACK_CHANNEL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JS_CALLBACK_CHANNEL_VTABLE));
        self.m_callback.destroy();
        self.m_context.destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        rt::object!(String16, message_str = to_string16(Ptr::to(&mut message.string())));
        if {
            rt::object!(t = String16::construct_from_str(c"Debugger.paused".p()));
            message_str.find(t, 0) == String16::NOT_FOUND && {
                rt::object!(t_2 = String16::construct_from_str(c"Debugger.resumed".p()));
                message_str.find(t_2, 0) == String16::NOT_FOUND
            }
        } {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        let context = self.m_context.get(self.m_isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        Ptr::to(&mut self.m_callback.get(self.m_isolate).call(
            context,
            Local::from_local_primitive(undefined(self.m_isolate)),
            0,
            Ptr::null(),
        ))
        .to_local_checked();
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}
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
    unsafe fn destroy(this: *mut JSCallbackChannel) { JSCallbackChannel::destroy(&*this) }
}

pub static JS_CALLBACK_CHANNEL_VTABLE: rt::Const<(rt::VTable<JSCallbackChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSCallbackChannelVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },));

pub unsafe fn dispatch_pause(info: Ptr<FunctionCallbackInfo<Value>>) {
    let a = info.data_v2().as_external().value(EXTERNAL_POINTER_TYPE_TAG_DEFAULT).cast::<V8InspectorSession>();
    rt::object!(t = String16::construct_from_str(c"{\"id\": 2, \"method\": \"Debugger.pause\"}".p()));
    a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
}

pub unsafe fn dispatch_pause_plain(p0: *const FunctionCallbackInfo<Value>) { dispatch_pause(Ptr::new(p0)) }

pub unsafe fn capture_is_top_script_opaque(info: Ptr<FunctionCallbackInfo<Value>>) {
    let inspector = info.data_v2().as_external().value(EXTERNAL_POINTER_TYPE_TAG_DEFAULT).cast::<V8Inspector>();
    rt::scoped!(unique_ptr<V8StackTrace, default_delete<V8StackTrace>>, stack_trace = inspector.cast::<V8InspectorImpl>().capture_stack_trace(/* fullStack= */ false));
    check_5!(stack_trace, c"stack_trace");
    check!(!stack_trace.arrow().cast::<V8StackTraceImpl>().is_empty(), c"!stack_trace->isEmpty()");
    Ptr::to(&mut info.get_return_value())
        .set_bool(stack_trace.arrow().cast::<V8StackTraceImpl>().is_top_script_opaque());
}

pub unsafe fn capture_is_top_script_opaque_plain(p0: *const FunctionCallbackInfo<Value>) {
    capture_is_top_script_opaque(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestChannelCanRunJSWhenPausedOnInterruptTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestChannelCanRunJSWhenPausedOnInterruptTest, base: TestWithContext);

impl InspectorTestChannelCanRunJSWhenPausedOnInterruptTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        let callback =
            TestWithIsolate::run_js(self, c"globalThis.notifications = 0; () => notifications++".p()).as_function();
        rt::scoped!(JSCallbackChannel, channel = JSCallbackChannel::new(isolate, self.v8_context(), callback));
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 1, \"method\": \"Debugger.enable\"}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        let pause = Ptr::to(&mut Function::make(
            self.v8_context(),
            Some(dispatch_pause_plain),
            Local::from_local_external(External::make(
                isolate,
                session.get().cast(),
                EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
            )),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        check!(
            Ptr::to(&mut self.v8_context().global().set(
                self.v8_context(),
                Local::from_local(TestWithIsolate::new_string(self, c"pause".p())),
                Local::from_local_function(pause)
            ))
            .from_just_move(),
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"pause\"), pause) .FromJust()"
        );
        // Debugger.pause while JavaScript runs schedules the break through an API
        // interrupt, where JavaScript execution is disallowed. The loop spins until
        // it takes that interrupt on a back edge. Taken on function entry instead,
        // V8 would step in and pause at the next statement, outside the interrupt,
        // so the count is read in the same script.
        let result = TestWithIsolate::run_js(
            self,
            c"pause();for (let i = 0; i < 1e7 && notifications === 0; i++) {}notifications".p(),
        );
        check_eq!(
            Ptr::to(&mut result.int32_value(self.v8_context())).from_just_move(),
            2,
            c"result->Int32Value(v8_context()).FromJust() == 2"
        );
    }
}

pub static INSPECTOR_TEST_CHANNEL_CAN_RUN_JS_WHEN_PAUSED_ON_INTERRUPT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_channel_can_run_js_when_paused_on_interrupt_test_test_info() {
    *INSPECTOR_TEST_CHANNEL_CAN_RUN_JS_WHEN_PAUSED_ON_INTERRUPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChannelCanRunJSWhenPausedOnInterrupt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1327)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1327), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestChannelCanRunJSWhenPausedOnInterruptTest>(TestFactoryImpl::<InspectorTestChannelCanRunJSWhenPausedOnInterruptTest>::new_inspector_test_channel_can_run_js_when_paused_on_interrupt_test())).0).release().cast())
    };
}

impl InspectorTestChannelCanRunJSWhenPausedOnInterruptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_CHANNEL_CAN_RUN_JS_WHEN_PAUSED_ON_INTERRUPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestChannelCanRunJSWhenPausedOnInterruptTestVtable {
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
pub struct ReentrantReportTerminationChannel {
    pub base_channel: V8InspectorChannel,
    pub base_v8_inspector_client: V8InspectorClient,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
    pub session: Ptr<V8InspectorSession>,
    pub first_terminate_responses: i32,
    pub second_terminate_responses: i32,
}

rt::derives!(ReentrantReportTerminationChannel, base_channel: V8InspectorChannel);

impl ReentrantReportTerminationChannel {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, context: Local<Context>) -> Self {
        let mut this = Self {
            base_channel: V8InspectorChannel::new(),
            base_v8_inspector_client: V8InspectorClient::new(),
            isolate,
            context: Global::with_isolate(isolate, context),
            session: Ptr::null(),
            first_terminate_responses: 0,
            second_terminate_responses: 0,
        };
        this.vptr = Ptr::new(rt::table!(REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE));
        this.base_v8_inspector_client.vptr = Ptr::new(rt::table!(REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE, 1));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE));
        self.m().base_v8_inspector_client.vptr = Ptr::new(rt::table!(REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE, 1));
        self.context.destroy();
        self.base_v8_inspector_client.destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn set_session(&self, session: Ptr<V8InspectorSession>) { self.m().session = session; }

    #[inline]
    pub unsafe fn ensure_default_context_in_group(&self, p1: i32) -> Local<Context> { self.context.get(self.isolate) }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        if call_id == 1 {
            self.m().first_terminate_responses = self.first_terminate_responses.wrapping_add(1);
            if self.first_terminate_responses == 1 {
                {
                    let session = self.session;
                    rt::object!(t = String16::construct_from_str(c"{\"id\": 2, \"method\": \"Debugger.enable\"}".p()));
                    session
                        .cast::<V8InspectorSessionImpl>()
                        .dispatch_protocol_message(to_string_view(t), StringView::new());
                }
                {
                    let session = self.session;
                    rt::object!(t = String16::construct_from_str(c"{\"id\": 3, \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"debugger; for (;;){}\"}}".p()));
                    session
                        .cast::<V8InspectorSessionImpl>()
                        .dispatch_protocol_message(to_string_view(t), StringView::new());
                }
                let session = self.session;
                rt::object!(
                    t = String16::construct_from_str(c"{\"id\": 5, \"method\": \"Runtime.terminateExecution\"}".p())
                );
                session
                    .cast::<V8InspectorSessionImpl>()
                    .dispatch_protocol_message(to_string_view(t), StringView::new());
            }
        } else if call_id == 5 {
            rt::object!(String16, message_str = to_string16(Ptr::to(&mut message.string())));
            if {
                rt::object!(t = String16::construct_from_str(c"\"result\":{}".p()));
                message_str.find(t, 0) != String16::NOT_FOUND
            } {
                self.m().second_terminate_responses = self.second_terminate_responses.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        rt::object!(String16, message_str = to_string16(Ptr::to(&mut message.string())));
        if {
            rt::object!(t = String16::construct_from_str(c"Debugger.paused".p()));
            message_str.find(t, 0) != String16::NOT_FOUND
        } {
            let session = self.session;
            rt::object!(
                t = String16::construct_from_str(
                    c"{\"id\": 4, \"method\": \"Debugger.resume\", \"params\": {\"terminateOnResume\": true}}".p()
                )
            );
            session.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}

    #[inline]
    pub unsafe fn first_terminate_responses(&self) -> i32 { self.first_terminate_responses }

    #[inline]
    pub unsafe fn second_terminate_responses(&self) -> i32 { self.second_terminate_responses }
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
    unsafe fn destroy(this: *mut ReentrantReportTerminationChannel) {
        ReentrantReportTerminationChannel::destroy(&*this)
    }
}

pub static REENTRANT_REPORT_TERMINATION_CHANNEL_VTABLE: rt::Const<(
    rt::VTable<ReentrantReportTerminationChannelVtable>,
    rt::VTable<V8InspectorClientVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ReentrantReportTerminationChannelVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
            ensure_default_context_in_group: |p0, p1| unsafe { (*p0).ensure_default_context_in_group(p1) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client) as isize),
        type_info: ptr::null(),
        slots: V8InspectorClientVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client))
                    .cast::<ReentrantReportTerminationChannel>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client))
                    .cast::<ReentrantReportTerminationChannel>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client))
                        .cast::<rt::c_void>(),
                );
            },
            run_message_loop_on_pause: |p0, p1| unsafe { (*p0).run_message_loop_on_pause(p1) },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                (*p0).run_message_loop_on_instrumentation_pause(p1)
            },
            quit_message_loop_on_pause: |p0| unsafe { (*p0).quit_message_loop_on_pause() },
            run_if_waiting_for_debugger: |p0, p1| unsafe { (*p0).run_if_waiting_for_debugger(p1) },
            mute_metrics: |p0, p1| unsafe { (*p0).mute_metrics(p1) },
            unmute_metrics: |p0, p1| unsafe { (*p0).unmute_metrics(p1) },
            begin_user_gesture: |p0| unsafe { (*p0).begin_user_gesture() },
            end_user_gesture: |p0| unsafe { (*p0).end_user_gesture() },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                (*p0).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { (*p0).value_subtype(rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                (*p0).description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe { (*p0).is_inspectable_heap_object(rt::same_bytes(p1)) },
            ensure_default_context_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ReentrantReportTerminationChannel, base_v8_inspector_client))
                    .cast::<ReentrantReportTerminationChannel>()
                    .ensure_default_context_in_group(p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe { (*p0).begin_ensure_all_contexts_in_group(p1) },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe { (*p0).end_ensure_all_contexts_in_group(p1) },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                (*p0).install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).console_api_message(p1, p2, Ptr::new(p3), Ptr::new(p4), p5, p6, Ptr::new(p7))
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                (*p0).console_api_message_i32(p1, p2, p3, Ptr::new(p4), Ptr::new(p5), p6, p7, Ptr::new(p8))
            },
            memory_info: |p0, p1, p2| unsafe { (*p0).memory_info(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe { (*p0).console_time(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_end: |p0, p1, p2| unsafe { (*p0).console_time_end(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_stamp: |p0, p1, p2| unsafe { (*p0).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                (*p0).console_time_stamp_with_args(Ptr::new(p1), rt::same_bytes(p2), Ptr::new(p3))
            },
            console_clear: |p0, p1| unsafe { (*p0).console_clear(p1) },
            current_time_ms: |p0| unsafe { (*p0).current_time_ms() },
            start_repeating_timer: |p0, p1, p2, p3| unsafe { (*p0).start_repeating_timer(p1, p2, Ptr::new(p3)) },
            cancel_timer: |p0, p1| unsafe { (*p0).cancel_timer(Ptr::new(p1)) },
            can_execute_scripts: |p0, p1| unsafe { (*p0).can_execute_scripts(p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe { (*p0).max_async_call_stack_depth_changed(p1) },
            resource_name_to_url: |p0, p1| unsafe { (*p0).resource_name_to_url(Ptr::new(p1)) },
            generate_unique_id: |p0| unsafe { (*p0).generate_unique_id() },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                (*p0).dispatch_error(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestReentrantReportTerminationTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestReentrantReportTerminationTest, base: TestWithContext);

impl InspectorTestReentrantReportTerminationTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            ReentrantReportTerminationChannel,
            channel = ReentrantReportTerminationChannel::new(isolate, self.v8_context())
        );
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, channel.base_v8_inspector_client.p()));
        let context_info = V8ContextInfo::new(self.v8_context(), 1, StringView::new());
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        channel.set_session(session.get());
        {
            let a = session.arrow();
            rt::object!(
                t = String16::construct_from_str(c"{\"id\": 1, \"method\": \"Runtime.terminateExecution\"}".p())
            );
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        check!(TestWithIsolate::try_run_js(self, c"for (;;){}".p()).is_empty(), c"TryRunJS(\"for (;;){}\").IsEmpty()");
        check_eq!(1, channel.first_terminate_responses(), c"1 == channel.first_terminate_responses()");
        check_eq!(1, channel.second_terminate_responses(), c"1 == channel.second_terminate_responses()");
    }
}

pub static INSPECTOR_TEST_REENTRANT_REPORT_TERMINATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_reentrant_report_termination_test_test_info() {
    *INSPECTOR_TEST_REENTRANT_REPORT_TERMINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReentrantReportTermination".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1429)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1429), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1429), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestReentrantReportTerminationTest>(TestFactoryImpl::<InspectorTestReentrantReportTerminationTest>::new_inspector_test_reentrant_report_termination_test())).0).release().cast())
    };
}

impl InspectorTestReentrantReportTerminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_REENTRANT_REPORT_TERMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestReentrantReportTerminationTestVtable {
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
pub struct DeoptOnRestartFrameChannel {
    pub base_channel: V8InspectorChannel,
    pub base_v8_inspector_client: V8InspectorClient,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
    pub session: Ptr<V8InspectorSession>,
    pub call_frame_id: string,
    pub restarted: bool,
    pub response_received: bool,
}

rt::derives!(DeoptOnRestartFrameChannel, base_channel: V8InspectorChannel);

impl DeoptOnRestartFrameChannel {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, context: Local<Context>) -> Self {
        let mut this = Self {
            base_channel: V8InspectorChannel::new(),
            base_v8_inspector_client: V8InspectorClient::new(),
            isolate,
            context: Global::with_isolate(isolate, context),
            session: Ptr::null(),
            call_frame_id: string::new(),
            restarted: false,
            response_received: false,
        };
        this.vptr = Ptr::new(rt::table!(DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE));
        this.base_v8_inspector_client.vptr = Ptr::new(rt::table!(DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE, 1));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE));
        self.m().base_v8_inspector_client.vptr = Ptr::new(rt::table!(DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE, 1));
        self.call_frame_id.destroy();
        self.context.destroy();
        rt::base_after!(self.p(), V8InspectorChannel, V8InspectorClient).destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn set_session(&self, session: Ptr<V8InspectorSession>) { self.m().session = session; }

    #[inline]
    pub unsafe fn dispatch_restart_frame(&self) {
        if !self.call_frame_id.empty() && !self.session.is_null() {
            let mut msg = rt::room!(string);
            {
                rt::object!(
                    string,
                    t = add_str_copy(
                        c"{\"id\": 2, \"method\": \"Debugger.restartFrame\", \"params\": {\"callFrameId\": \"".p(),
                        self.call_frame_id.p()
                    )
                );
                add_string(msg.p(), t, c"\", \"mode\": \"StepInto\"}}".p());
            }
            let _msg = rt::guard(msg.p());
            let msg_view = StringView::with_characters(msg.data_mut().cast(), msg.size());
            self.session.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(msg_view, StringView::new());
        }
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        if call_id == 2 {
            let i_isolate = self.isolate.cast::<isolate::Isolate>();
            check!(!i_isolate.debug().is_restart_frame_scheduled(), c"!i_isolate->debug()->IsRestartFrameScheduled()");
            self.m().response_received = true;
        }
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        let str_view = message.string();
        rt::scoped!(string, message_str = string::new());
        if str_view.is8_bit() {
            message_str.assign_move(Ptr::to(
                &mut rt::scoped(string::with_value_and_n(
                    str_view.characters8().cast(),
                    str_view.length(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ));
        } else {
            let mut i: usize = 0;
            while i < str_view.length() {
                message_str.add_assign_i8(*str_view.characters16().add(i) as i8);
                i += 1;
            }
        }
        if message_str.find_str(c"Debugger.paused".p(), 0) != usize::MAX {
            let pos = message_str.find_str(SEND_NOTIFICATION_TARGET.p().cast(), 0);
            if pos != usize::MAX {
                let start = pos.wrapping_add(15);
                let end = message_str.find_str(c"\"".p(), start);
                if end != usize::MAX {
                    rt::object!(string, t = message_str.substr(start, end.wrapping_sub(start)));
                    self.call_frame_id.assign_move(t);
                }
            }
        }
    }
}

pub static SEND_NOTIFICATION_TARGET: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"\"callFrameId\":\""));

impl DeoptOnRestartFrameChannel {
    #[inline]
    pub unsafe fn run_message_loop_on_pause(&self, context_group_id: i32) {
        if !self.restarted && !self.call_frame_id.empty() && !self.session.is_null() {
            self.m().restarted = true;
            self.dispatch_restart_frame();
        }
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(&self) {}

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}

    #[inline]
    pub unsafe fn response_received(&self) -> bool { self.response_received }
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
    unsafe fn destroy(this: *mut DeoptOnRestartFrameChannel) { DeoptOnRestartFrameChannel::destroy(&*this) }
}

pub static DEOPT_ON_RESTART_FRAME_CHANNEL_VTABLE: rt::Const<(
    rt::VTable<DeoptOnRestartFrameChannelVtable>,
    rt::VTable<V8InspectorClientVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeoptOnRestartFrameChannelVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
            run_message_loop_on_pause: |p0, p1| unsafe { (*p0).run_message_loop_on_pause(p1) },
            quit_message_loop_on_pause: |p0| unsafe { (*p0).quit_message_loop_on_pause() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client) as isize),
        type_info: ptr::null(),
        slots: V8InspectorClientVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                    .cast::<DeoptOnRestartFrameChannel>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                    .cast::<DeoptOnRestartFrameChannel>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                        .cast::<rt::c_void>(),
                );
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                    .cast::<DeoptOnRestartFrameChannel>()
                    .run_message_loop_on_pause(p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                (*p0).run_message_loop_on_instrumentation_pause(p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(DeoptOnRestartFrameChannel, base_v8_inspector_client))
                    .cast::<DeoptOnRestartFrameChannel>()
                    .quit_message_loop_on_pause()
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe { (*p0).run_if_waiting_for_debugger(p1) },
            mute_metrics: |p0, p1| unsafe { (*p0).mute_metrics(p1) },
            unmute_metrics: |p0, p1| unsafe { (*p0).unmute_metrics(p1) },
            begin_user_gesture: |p0| unsafe { (*p0).begin_user_gesture() },
            end_user_gesture: |p0| unsafe { (*p0).end_user_gesture() },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                (*p0).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { (*p0).value_subtype(rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                (*p0).description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe { (*p0).is_inspectable_heap_object(rt::same_bytes(p1)) },
            ensure_default_context_in_group: |p0, p1| unsafe { (*p0).ensure_default_context_in_group(p1) },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe { (*p0).begin_ensure_all_contexts_in_group(p1) },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe { (*p0).end_ensure_all_contexts_in_group(p1) },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                (*p0).install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).console_api_message(p1, p2, Ptr::new(p3), Ptr::new(p4), p5, p6, Ptr::new(p7))
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                (*p0).console_api_message_i32(p1, p2, p3, Ptr::new(p4), Ptr::new(p5), p6, p7, Ptr::new(p8))
            },
            memory_info: |p0, p1, p2| unsafe { (*p0).memory_info(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe { (*p0).console_time(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_end: |p0, p1, p2| unsafe { (*p0).console_time_end(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_stamp: |p0, p1, p2| unsafe { (*p0).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                (*p0).console_time_stamp_with_args(Ptr::new(p1), rt::same_bytes(p2), Ptr::new(p3))
            },
            console_clear: |p0, p1| unsafe { (*p0).console_clear(p1) },
            current_time_ms: |p0| unsafe { (*p0).current_time_ms() },
            start_repeating_timer: |p0, p1, p2, p3| unsafe { (*p0).start_repeating_timer(p1, p2, Ptr::new(p3)) },
            cancel_timer: |p0, p1| unsafe { (*p0).cancel_timer(Ptr::new(p1)) },
            can_execute_scripts: |p0, p1| unsafe { (*p0).can_execute_scripts(p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe { (*p0).max_async_call_stack_depth_changed(p1) },
            resource_name_to_url: |p0, p1| unsafe { (*p0).resource_name_to_url(Ptr::new(p1)) },
            generate_unique_id: |p0| unsafe { (*p0).generate_unique_id() },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                (*p0).dispatch_error(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestChannelCanDeoptWhenRestartingFrameTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestChannelCanDeoptWhenRestartingFrameTest, base: TestWithContext);

impl InspectorTestChannelCanDeoptWhenRestartingFrameTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(DeoptOnRestartFrameChannel, channel = DeoptOnRestartFrameChannel::new(isolate, self.v8_context()));
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, channel.p().cast::<u8>().add(size_of::<V8InspectorChannel>()).cast()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.p().cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        channel.set_session(session.get());
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 1, \"method\": \"Debugger.enable\"}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        TestWithIsolate::try_run_js(self, c"\n    function target() { debugger; return 42; }\n  ".p());
        let result = Ptr::to(&mut TestWithIsolate::try_run_js(self, c"target()".p())).to_local_checked();
        check_eq!(
            Ptr::to(&mut result.int32_value(self.v8_context())).from_just_move(),
            42,
            c"result->Int32Value(v8_context()).FromJust() == 42"
        );
        check!(channel.response_received(), c"channel.response_received()");
    }
}

pub static INSPECTOR_TEST_CHANNEL_CAN_DEOPT_WHEN_RESTARTING_FRAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_channel_can_deopt_when_restarting_frame_test_test_info() {
    *INSPECTOR_TEST_CHANNEL_CAN_DEOPT_WHEN_RESTARTING_FRAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChannelCanDeoptWhenRestartingFrame".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1533)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1533), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1533), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestChannelCanDeoptWhenRestartingFrameTest>(TestFactoryImpl::<InspectorTestChannelCanDeoptWhenRestartingFrameTest>::new_inspector_test_channel_can_deopt_when_restarting_frame_test())).0).release().cast())
    };
}

impl InspectorTestChannelCanDeoptWhenRestartingFrameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_CHANNEL_CAN_DEOPT_WHEN_RESTARTING_FRAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestChannelCanDeoptWhenRestartingFrameTestVtable {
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
pub struct InspectorTestIsTopScriptOpaqueTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestIsTopScriptOpaqueTest, base: TestWithContext);

impl InspectorTestIsTopScriptOpaqueTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info: V8ContextInfo = {
            let a = self.v8_context();
            rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
            V8ContextInfo::new(a, 1, to_string_view(t))
        };
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        let capture = Ptr::to(&mut Function::make(
            self.v8_context(),
            Some(capture_is_top_script_opaque_plain),
            Local::from_local_external(External::make(
                isolate,
                inspector.get().cast(),
                EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
            )),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        check!(Ptr::to(&mut self.v8_context().global().set(self.v8_context(), Local::from_local(TestWithIsolate::new_string(self, c"captureIsTopScriptOpaque".p())), Local::from_local_function(capture))).from_just_move(), c"v8_context() ->Global() ->Set(v8_context(), NewString(\"captureIsTopScriptOpaque\"), capture) .FromJust()");
        let compile_and_run = move |source: Ptr<i8>, url: Ptr<i8>, is_opaque: bool| -> Local<Value> {
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::from_local(TestWithIsolate::new_string(self, url)),
                    /* resource_line_offset= */ 0,
                    /* resource_column_offset= */ 0,
                    /* resource_is_shared_cross_origin= */ false,
                    /* script_id= */ -1,
                    /* source_map_url= */ Local::<Value>::new(),
                    /* resource_is_opaque= */ is_opaque,
                    false,
                    false,
                    Local::new()
                )
            );
            let script =
                Ptr::to(&mut Script::compile(self.v8_context(), TestWithIsolate::new_string(self, source), origin))
                    .to_local_checked();
            Ptr::to(&mut script.run(self.v8_context())).to_local_checked()
        };
        compile_and_run(c"function nonOpaqueFn() { return captureIsTopScriptOpaque(); }function nonOpaqueEvalFn() { return eval('captureIsTopScriptOpaque()'); }".p(), c"https://example.com/non-opaque.js".p(), /* is_opaque= */ false);
        compile_and_run(c"function opaqueFn() { return captureIsTopScriptOpaque(); }function opaqueEvalFn() { return eval('captureIsTopScriptOpaque()'); }".p(), c"https://other.example/opaque.js".p(), /* is_opaque= */ true);
        // Exercise both scripts (including repeated calls that hit
        // V8Debugger::symbolize()'s m_cachedStackFrames cache) and eval inside each.
        expect_false_3!(
            compile_and_run(c"nonOpaqueFn()".p(), c"https://example.com/caller1.js".p(), false).boolean_value(isolate),
            c"compile_and_run(\"nonOpaqueFn()\", \"https://example.com/caller1.js\", false) ->BooleanValue(isolate)",
            1610
        );
        expect_false_3!(
            compile_and_run(c"nonOpaqueFn()".p(), c"https://other.example/caller2.js".p(), true).boolean_value(isolate),
            c"compile_and_run(\"nonOpaqueFn()\", \"https://other.example/caller2.js\", true) ->BooleanValue(isolate)",
            1614
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        compile_and_run(c"opaqueFn()".p(), c"https://example.com/caller3.js".p(), false)
                            .boolean_value(isolate)
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                // is_opaque=
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/inspector/inspector-unittest.cc");
                rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"compile_and_run(\"opaqueFn()\", \"https://example.com/caller3.js\", false) ->BooleanValue(isolate)".p(), c"false".p(), c"true".p()));
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        1617,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        compile_and_run(c"opaqueFn()".p(), c"https://other.example/caller4.js".p(), true)
                            .boolean_value(isolate)
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                // is_opaque=
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/inspector/inspector-unittest.cc");
                rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"compile_and_run(\"opaqueFn()\", \"https://other.example/caller4.js\", true) ->BooleanValue(isolate)".p(), c"false".p(), c"true".p()));
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        1620,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        expect_false_3!(compile_and_run(c"nonOpaqueEvalFn()".p(), c"https://other.example/caller5.js".p(), true).boolean_value(isolate), c"compile_and_run(\"nonOpaqueEvalFn()\", \"https://other.example/caller5.js\", true) ->BooleanValue(isolate)", 1624);
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(
                    compile_and_run(c"opaqueEvalFn()".p(), c"https://example.com/caller6.js".p(), false)
                        .boolean_value(isolate)
                ),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            // is_opaque=
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/inspector/inspector-unittest.cc");
            rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"compile_and_run(\"opaqueEvalFn()\", \"https://example.com/caller6.js\", false) ->BooleanValue(isolate)".p(), c"false".p(), c"true".p()));
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    1628,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static INSPECTOR_TEST_IS_TOP_SCRIPT_OPAQUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_is_top_script_opaque_test_test_info() {
    *INSPECTOR_TEST_IS_TOP_SCRIPT_OPAQUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsTopScriptOpaque".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1562,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                1562,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/inspector/inspector-unittest.cc".p(),
                1562,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrInspectorTestIsTopScriptOpaqueTest>(
                    TestFactoryImpl::<InspectorTestIsTopScriptOpaqueTest>::new_inspector_test_is_top_script_opaque_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl InspectorTestIsTopScriptOpaqueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INSPECTOR_TEST_IS_TOP_SCRIPT_OPAQUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestIsTopScriptOpaqueTestVtable {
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
pub struct TerminateOnPauseChannel {
    pub base_channel: V8InspectorChannel,
    pub base_v8_inspector_client: V8InspectorClient,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
    pub session: Ptr<V8InspectorSession>,
    pub terminated: bool,
    pub responses: MapStringBasicStringI32,
}

rt::derives!(TerminateOnPauseChannel, base_channel: V8InspectorChannel);

impl TerminateOnPauseChannel {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, context: Local<Context>) {
        *self.p().cast::<V8InspectorChannel>().m() = V8InspectorChannel::new();
        *rt::base_after!(self.p(), V8InspectorChannel, V8InspectorClient).m() = V8InspectorClient::new();
        self.m().vptr = Ptr::new(rt::table!(TERMINATE_ON_PAUSE_CHANNEL_VTABLE));
        self.m().base_v8_inspector_client.vptr = Ptr::new(rt::table!(TERMINATE_ON_PAUSE_CHANNEL_VTABLE, 1));
        self.m().isolate = isolate;
        self.m().context = Global::with_isolate(isolate, context);
        self.m().session = Ptr::null();
        self.m().terminated = false;
        self.responses.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TERMINATE_ON_PAUSE_CHANNEL_VTABLE));
        self.m().base_v8_inspector_client.vptr = Ptr::new(rt::table!(TERMINATE_ON_PAUSE_CHANNEL_VTABLE, 1));
        self.responses.destroy();
        self.context.destroy();
        rt::base_after!(self.p(), V8InspectorChannel, V8InspectorClient).destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn set_session(&self, session: Ptr<V8InspectorSession>) { self.m().session = session; }

    #[inline]
    pub unsafe fn reset_pause_state(&self) { self.m().terminated = false; }

    #[inline]
    pub unsafe fn ensure_default_context_in_group(&self, context_group_id: i32) -> Local<Context> {
        self.context.get(self.isolate)
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        rt::object!(String16, str16 = to_string16(Ptr::to(&mut message.string())));
        rt::object!(string, t = str16.utf8());
        self.responses.index_copy(call_id.p()).assign_move(t);
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
    }

    #[inline]
    pub unsafe fn run_message_loop_on_pause(&self, context_group_id: i32) {
        if !self.terminated && !self.session.is_null() {
            self.m().terminated = true;
            {
                let session = self.session;
                rt::object!(
                    t = String16::construct_from_str(c"{\"id\": 100, \"method\": \"Runtime.terminateExecution\"}".p())
                );
                session
                    .cast::<V8InspectorSessionImpl>()
                    .dispatch_protocol_message(to_string_view(t), StringView::new());
            }
            let session = self.session;
            rt::object!(t = String16::construct_from_str(c"{\"id\": 101, \"method\": \"Debugger.resume\"}".p()));
            session.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(&self) {}

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}

    #[inline]
    pub unsafe fn response(&self, call_id: i32) -> Ptr<string> { self.responses.index_copy(call_id.p()) }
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
    unsafe fn destroy(this: *mut TerminateOnPauseChannel) { TerminateOnPauseChannel::destroy(&*this) }
}

pub static TERMINATE_ON_PAUSE_CHANNEL_VTABLE: rt::Const<(
    rt::VTable<TerminateOnPauseChannelVtable>,
    rt::VTable<V8InspectorClientVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TerminateOnPauseChannelVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
            ensure_default_context_in_group: |p0, p1| unsafe { (*p0).ensure_default_context_in_group(p1) },
            run_message_loop_on_pause: |p0, p1| unsafe { (*p0).run_message_loop_on_pause(p1) },
            quit_message_loop_on_pause: |p0| unsafe { (*p0).quit_message_loop_on_pause() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client) as isize),
        type_info: ptr::null(),
        slots: V8InspectorClientVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                    .cast::<TerminateOnPauseChannel>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                    .cast::<TerminateOnPauseChannel>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                        .cast::<rt::c_void>(),
                );
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                    .cast::<TerminateOnPauseChannel>()
                    .run_message_loop_on_pause(p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                (*p0).run_message_loop_on_instrumentation_pause(p1)
            },
            quit_message_loop_on_pause: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                    .cast::<TerminateOnPauseChannel>()
                    .quit_message_loop_on_pause()
            },
            run_if_waiting_for_debugger: |p0, p1| unsafe { (*p0).run_if_waiting_for_debugger(p1) },
            mute_metrics: |p0, p1| unsafe { (*p0).mute_metrics(p1) },
            unmute_metrics: |p0, p1| unsafe { (*p0).unmute_metrics(p1) },
            begin_user_gesture: |p0| unsafe { (*p0).begin_user_gesture() },
            end_user_gesture: |p0| unsafe { (*p0).end_user_gesture() },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                (*p0).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { (*p0).value_subtype(rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                (*p0).description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe { (*p0).is_inspectable_heap_object(rt::same_bytes(p1)) },
            ensure_default_context_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TerminateOnPauseChannel, base_v8_inspector_client))
                    .cast::<TerminateOnPauseChannel>()
                    .ensure_default_context_in_group(p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe { (*p0).begin_ensure_all_contexts_in_group(p1) },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe { (*p0).end_ensure_all_contexts_in_group(p1) },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                (*p0).install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).console_api_message(p1, p2, Ptr::new(p3), Ptr::new(p4), p5, p6, Ptr::new(p7))
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                (*p0).console_api_message_i32(p1, p2, p3, Ptr::new(p4), Ptr::new(p5), p6, p7, Ptr::new(p8))
            },
            memory_info: |p0, p1, p2| unsafe { (*p0).memory_info(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe { (*p0).console_time(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_end: |p0, p1, p2| unsafe { (*p0).console_time_end(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_stamp: |p0, p1, p2| unsafe { (*p0).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                (*p0).console_time_stamp_with_args(Ptr::new(p1), rt::same_bytes(p2), Ptr::new(p3))
            },
            console_clear: |p0, p1| unsafe { (*p0).console_clear(p1) },
            current_time_ms: |p0| unsafe { (*p0).current_time_ms() },
            start_repeating_timer: |p0, p1, p2, p3| unsafe { (*p0).start_repeating_timer(p1, p2, Ptr::new(p3)) },
            cancel_timer: |p0, p1| unsafe { (*p0).cancel_timer(Ptr::new(p1)) },
            can_execute_scripts: |p0, p1| unsafe { (*p0).can_execute_scripts(p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe { (*p0).max_async_call_stack_depth_changed(p1) },
            resource_name_to_url: |p0, p1| unsafe { (*p0).resource_name_to_url(Ptr::new(p1)) },
            generate_unique_id: |p0| unsafe { (*p0).generate_unique_id() },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                (*p0).dispatch_error(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },
));

pub unsafe fn query_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    query_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn query_callback(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
    Intercepted::Yes
}

pub unsafe fn throwing_descriptor_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    throwing_descriptor_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn throwing_descriptor_callback(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let mut thrown_val = Local::<Value>::new();
    if context
        .global()
        .get(
            context,
            Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                Ptr::new(rt::literal(b"thrownObj\0")),
                NewStringType::Normal,
            )),
        )
        .to_local(thrown_val.p())
    {
        isolate.throw_exception(thrown_val);
    }
    Intercepted::Yes
}

pub unsafe fn enumerator_callback(info: Ptr<PropertyCallbackInfo<Array>>) {
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let arr = Array::make(isolate, 1);
    check!(
        Ptr::to(&mut arr.set_u32(
            context,
            0,
            Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                Ptr::new(rt::literal(b"prop\0")),
                NewStringType::Normal
            ))
        ))
        .from_just_move(),
        c"arr->Set(context, 0, v8::String::NewFromUtf8Literal(isolate, \"prop\")) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(arr);
}

pub unsafe fn enumerator_callback_plain(p0: *const PropertyCallbackInfo<Array>) { enumerator_callback(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestGetPropertiesTerminationInAccessorPreviewTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestGetPropertiesTerminationInAccessorPreviewTest, base: TestWithContext);

impl InspectorTestGetPropertiesTerminationInAccessorPreviewTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(channel = TerminateOnPauseChannel::construct(isolate, self.v8_context()));
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, channel.cast::<u8>().add(size_of::<V8InspectorChannel>()).cast()));
        let context_info = V8ContextInfo::new(self.v8_context(), 1, StringView::new());
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = {
            let a = inspector.arrow();
            rt::object!(t = String16::construct_from_str(c"{}".p()));
            a.cast::<V8InspectorImpl>().connect(1, channel.cast(), to_string_view(t), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger)
        });
        channel.set_session(session.get());
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 1, \"method\": \"Runtime.enable\"}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        {
            let a = session.arrow();
            rt::object!(t = String16::construct_from_str(c"{\"id\": 2, \"method\": \"Debugger.enable\"}".p()));
            a.cast::<V8InspectorSessionImpl>().dispatch_protocol_message(to_string_view(t), StringView::new());
        }
        let tmpl = ObjectTemplate::make(isolate, Local::new());
        tmpl.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
            /* getter= */ None,
            /* setter= */ None,
            /* query= */ Some(query_callback_plain),
            /* deleter= */ None,
            /* enumerator= */ Some(enumerator_callback_plain),
            /* definer= */ None,
            /* descriptor= */ Some(throwing_descriptor_callback_plain),
            Local::new(),
            property_handler_flags::NONE,
        )));
        let interceptor_obj = Ptr::to(&mut tmpl.new_instance(self.v8_context())).to_local_checked();
        check!(
            Ptr::to(&mut self.v8_context().global().set(
                self.v8_context(),
                Local::from_local(TestWithIsolate::new_string(self, c"interceptorObj".p())),
                Local::from_local_object(interceptor_obj)
            ))
            .from_just_move(),
            c"v8_context() ->Global() ->Set(v8_context(), NewString(\"interceptorObj\"), interceptor_obj) .FromJust()"
        );
        TestWithIsolate::run_js(self, c"\n    var log = [];\n    var pausing = false;\n    function makeError(tag, terminate) {\n      const err = new Error();\n      Object.setPrototypeOf(err, {\n        get name() {\n          if (pausing && terminate) return 'Error';\n          log.push(tag);\n          if (terminate) {\n            pausing = true;\n            Promise.resolve().then(() => log.push('microtask'));\n            debugger;\n            for (;;) {}\n          }\n          return tag;\n        },\n      });\n      return err;\n    }\n    globalThis.err1 = makeError('err1', true);\n    globalThis.err2 = makeError('err2', false);\n\n    const targetFn = () => {};\n    targetFn.e = globalThis.err1;\n\n    globalThis.getterTarget = Promise.resolve(globalThis.err2);\n    Object.defineProperty(globalThis.getterTarget, 'prop', {\n      get: new Proxy(targetFn, {}),\n      enumerable: true,\n      configurable: true,\n    });\n\n    globalThis.setterTarget = Promise.resolve(globalThis.err2);\n    Object.defineProperty(globalThis.setterTarget, 'prop', {\n      set: new Proxy(targetFn, {}),\n      enumerable: true,\n      configurable: true,\n    });\n\n    globalThis.thrownObj = { e: globalThis.err1 };\n\n    globalThis.exceptionTarget = Promise.resolve(globalThis.err2);\n    Object.setPrototypeOf(globalThis.exceptionTarget, globalThis.interceptorObj);\n  ".p());
        let mut test_cases: [InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase; 3] = [
            InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase {
                expr: c"globalThis.getterTarget".p(),
                own_properties: true,
            },
            InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase {
                expr: c"globalThis.setterTarget".p(),
                own_properties: true,
            },
            InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase {
                expr: c"globalThis.exceptionTarget".p(),
                own_properties: false,
            },
        ];
        let mut next_id: i32 = 3;
        for test_case in rt::each_in(test_cases.p()) {
            TestWithIsolate::run_js(self, c"log = []; pausing = false;".p());
            channel.reset_pause_state();
            let eval_id = next_id;
            next_id = next_id.wrapping_add(1);
            let mut eval_msg = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string(t.p().raw(), eval_id);
                rt::object!(string, t_2 = add_str(c"{\"id\": ".p(), t.live()));
                rt::object!(
                    string,
                    t_3 = add_string(t_2, c", \"method\": \"Runtime.evaluate\", \"params\": {\"expression\": \"".p())
                );
                rt::scoped!(string, t_5 = string::with_value(test_case.expr, rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_4 = add_string_string(t_3, t_5.p()));
                add_string(eval_msg.p(), t_4, c"\"}}".p());
            }
            let _eval_msg = rt::guard(eval_msg.p());
            let eval_view = StringView::with_characters(eval_msg.data_mut().cast(), eval_msg.size());
            session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(eval_view, StringView::new());
            let eval_response = channel.response(eval_id);
            let mut start = eval_response.find_str(
                INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_TEST_BODY_OBJECT_ID_KEY.p().cast(),
                0,
            );
            check_ne!(start, c"start != std::string::npos");
            start = start.wrapping_add(12);
            let end = eval_response.find_str(c"\"".p(), start);
            check_ne!(end, c"end != std::string::npos");
            rt::object!(string, mut object_id = eval_response.substr(start, end.wrapping_sub(start)));
            let get_props_id = next_id;
            next_id = next_id.wrapping_add(1);
            let mut get_props_msg = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string(t.p().raw(), get_props_id);
                rt::object!(string, t_2 = add_str(c"{\"id\": ".p(), t.live()));
                rt::object!(
                    string,
                    t_3 =
                        add_string(t_2, c", \"method\": \"Runtime.getProperties\", \"params\": {\"objectId\": \"".p())
                );
                rt::object!(string, t_4 = add_string_string_copy(t_3, object_id.p()));
                rt::object!(string, t_5 = add_string(t_4, c"\", \"ownProperties\": ".p()));
                rt::object!(
                    string,
                    t_6 = add_string(t_5, if test_case.own_properties { c"true".p() } else { c"false".p() })
                );
                add_string(get_props_msg.p(), t_6, c", \"generatePreview\": true}}".p());
            }
            let _get_props_msg = rt::guard(get_props_msg.p());
            let get_props_view = StringView::with_characters(get_props_msg.data_mut().cast(), get_props_msg.size());
            session
                .arrow()
                .cast::<V8InspectorSessionImpl>()
                .dispatch_protocol_message(get_props_view, StringView::new());
            let get_props_response = channel.response(get_props_id);
            expect_ne_3!(
                Ptr::to(&mut get_props_response.find_str(c"\"error\":".p(), 0)),
                NPOS_STATIC.p(),
                c"get_props_response.find(\"\\\"error\\\":\")",
                c"std::string::npos",
                c"../../test/unittests/inspector/inspector-unittest.cc",
                1838
            );
            expect_ne_3!(
                Ptr::to(&mut get_props_response.find_str(c"\"message\":\"Execution was terminated\"".p(), 0)),
                NPOS_STATIC.p(),
                c"get_props_response.find(\"\\\"message\\\":\\\"Execution was terminated\\\"\")",
                c"std::string::npos",
                c"../../test/unittests/inspector/inspector-unittest.cc",
                1841
            );
            expect_eq!(
                Ptr::to(&mut get_props_response.find_str(c"\"result\":[".p(), 0)),
                NPOS_STATIC.p(),
                usize,
                usize,
                c"get_props_response.find(\"\\\"result\\\":[\")",
                c"std::string::npos",
                c"../../test/unittests/inspector/inspector-unittest.cc",
                1842
            );
            let log_json = TestWithIsolate::run_js(self, c"JSON.stringify(log)".p());
            rt::object!(log_utf8 = Utf8Value::construct(isolate, log_json));
            let _cmp = cmp_eq_impl_string_2(
                Ptr::to(&mut rt::scoped(string::with_value((*log_utf8).deref_mut(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"[\"err1\"]".p(), rt::zeroed!(allocator<i8>))).0),
            );
            rt::check!(_cmp, v8_fatal, c"std::string(*log_utf8) == std::string(\"[\\\"err1\\\"]\")");
        }
    }
}

pub static INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_get_properties_termination_in_accessor_preview_test_test_info() {
    *INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetPropertiesTerminationInAccessorPreview".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1711)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1711), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1711), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestGetPropertiesTerminationInAccessorPreviewTest>(TestFactoryImpl::<InspectorTestGetPropertiesTerminationInAccessorPreviewTest>::new_inspector_test_get_properties_termination_in_accessor_preview_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestGetPropertiesTerminationInAccessorPreviewTestTestBodyTestCase {
    pub expr: Ptr<i8>,
    pub own_properties: bool,
}

pub static INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_TEST_BODY_OBJECT_ID_KEY: rt::Const<
    [i8; 13],
> = rt::Const::new(rt::chars(b"\"objectId\":\""));

impl InspectorTestGetPropertiesTerminationInAccessorPreviewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_GET_PROPERTIES_TERMINATION_IN_ACCESSOR_PREVIEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestGetPropertiesTerminationInAccessorPreviewTestVtable {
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

pub unsafe fn utf8_view(str_: Ptr<string>) -> StringView {
    StringView::with_characters(str_.data().cast(), str_.size())
}

pub unsafe fn view_to_utf8(ret: Ptr<string>, isolate: Ptr<Isolate>, view: Ptr<StringView>) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let str_: Local<String> = if view.is8_bit() {
        Ptr::to(&mut String::new_from_one_byte(
            isolate,
            view.characters8(),
            NewStringType::Normal,
            view.length() as i32,
        ))
        .to_local_checked()
    } else {
        Ptr::to(&mut String::new_from_two_byte(
            isolate,
            view.characters16(),
            NewStringType::Normal,
            view.length() as i32,
        ))
        .to_local_checked()
    };
    rt::object!(utf8 = Utf8Value::construct(isolate, Local::from_local(str_)));
    *ret.m() = string::with_value_and_n((*utf8).deref_mut(), utf8.length(), rt::zeroed!(allocator<i8>));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstrumentationPauseClient {
    pub base_v8_inspector_client: V8InspectorClient,
    pub base_channel: V8InspectorChannel,
    pub isolate: Ptr<Isolate>,
    pub on_pause: function_6,
    pub entered_count: i32,
    pub quit_count: i32,
    pub last_response_has_error: bool,
    pub last_script_id: string,
}

rt::derives!(InstrumentationPauseClient, base_v8_inspector_client: V8InspectorClient);

impl InstrumentationPauseClient {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INSTRUMENTATION_PAUSE_CLIENT_VTABLE));
        self.m().base_channel.vptr = Ptr::new(rt::table!(INSTRUMENTATION_PAUSE_CLIENT_VTABLE, 1));
        self.last_script_id.destroy();
        self.on_pause.destroy();
        rt::base_after!(self.p(), V8InspectorClient, V8InspectorChannel).destroy();
        V8InspectorClient::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self {
            base_v8_inspector_client: V8InspectorClient::new(),
            base_channel: V8InspectorChannel::new(),
            isolate,
            on_pause: function_6::new(),
            entered_count: 0,
            quit_count: 0,
            last_response_has_error: false,
            last_script_id: string::new(),
        };
        this.vptr = Ptr::new(rt::table!(INSTRUMENTATION_PAUSE_CLIENT_VTABLE));
        this.base_channel.vptr = Ptr::new(rt::table!(INSTRUMENTATION_PAUSE_CLIENT_VTABLE, 1));
        this
    }

    #[inline]
    pub unsafe fn run_message_loop_on_instrumentation_pause(&self, context_group_id: i32) {
        self.m().entered_count = self.entered_count.wrapping_add(1);
        if self.on_pause.to_bool() {
            rt::scoped!(function_6, callback = function_6::new_move(self.on_pause.p()));
            callback.call();
        }
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(&self) { self.m().quit_count = self.quit_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        if message.to_bool() {
            rt::object!(string, s = view_to_utf8(self.isolate, Ptr::to(&mut message.string())));
            self.m().last_response_has_error = s.find_str(c"\"error\"".p(), 0) != usize::MAX;
        }
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        if !message.to_bool() {
            return;
        }
        rt::object!(string, s = view_to_utf8(self.isolate, Ptr::to(&mut message.string())));
        if s.find_str(c"Debugger.scriptParsed".p(), 0) == usize::MAX {
            return;
        }
        rt::scoped!(string, key = string::with_value(c"\"scriptId\":\"".p(), rt::zeroed!(allocator<i8>)));
        let pos = s.find(key.p(), 0);
        if pos == usize::MAX {
            return;
        }
        let start = pos.wrapping_add(key.size());
        let end = s.find_2(b'"' as i8, start);
        if end != usize::MAX {
            rt::object!(string, t = s.substr(start, end.wrapping_sub(start)));
            self.last_script_id.assign_move(t);
        }
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}

    #[inline]
    pub unsafe fn set_on_pause(&self, callback: Ptr<function_6>) { self.on_pause.assign_move(callback); }

    #[inline]
    pub unsafe fn entered_count(&self) -> i32 { self.entered_count }

    #[inline]
    pub unsafe fn quit_count(&self) -> i32 { self.quit_count }

    #[inline]
    pub unsafe fn last_response_has_error(&self) -> bool { self.last_response_has_error }

    #[inline]
    pub unsafe fn last_script_id(&self) -> Ptr<string> { self.last_script_id.p() }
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
    pub deep_serialize: unsafe fn(
        *mut InstrumentationPauseClient,
        usize,
        i32,
        usize,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>,
    pub value_subtype:
        unsafe fn(*mut InstrumentationPauseClient, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub description_for_value_subtype: unsafe fn(
        *mut InstrumentationPauseClient,
        usize,
        usize,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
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
    pub resource_name_to_url: unsafe fn(
        *mut InstrumentationPauseClient,
        *const StringView,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub generate_unique_id: unsafe fn(*mut InstrumentationPauseClient) -> isize,
    pub dispatch_error: unsafe fn(*mut InstrumentationPauseClient, usize, usize, usize),
    pub send_response: unsafe fn(*mut InstrumentationPauseClient, i32, usize),
    pub send_notification: unsafe fn(*mut InstrumentationPauseClient, usize),
    pub flush_protocol_notifications: unsafe fn(*mut InstrumentationPauseClient),
}

impl rt::Destroy for InstrumentationPauseClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstrumentationPauseClient) { InstrumentationPauseClient::destroy(&*this) }
}

pub static INSTRUMENTATION_PAUSE_CLIENT_VTABLE: rt::Const<(
    rt::VTable<InstrumentationPauseClientVtable>,
    rt::VTable<V8InspectorChannelVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InstrumentationPauseClientVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_message_loop_on_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_pause(p1)
            },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                (*p0).run_message_loop_on_instrumentation_pause(p1)
            },
            quit_message_loop_on_pause: |p0| unsafe { (*p0).quit_message_loop_on_pause() },
            run_if_waiting_for_debugger: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_if_waiting_for_debugger(p1)
            },
            mute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).mute_metrics(p1) },
            unmute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).unmute_metrics(p1) },
            begin_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).begin_user_gesture() },
            end_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).end_user_gesture() },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).value_subtype(rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient)
                    .description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).is_inspectable_heap_object(rt::same_bytes(p1))
            },
            ensure_default_context_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).ensure_default_context_in_group(p1)
            },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).begin_ensure_all_contexts_in_group(p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).end_ensure_all_contexts_in_group(p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient)
                    .install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message(
                    p1,
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    Ptr::new(p7),
                )
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message_i32(
                    p1,
                    p2,
                    p3,
                    Ptr::new(p4),
                    Ptr::new(p5),
                    p6,
                    p7,
                    Ptr::new(p8),
                )
            },
            memory_info: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).memory_info(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_end(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp_with_args(
                    Ptr::new(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            console_clear: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).console_clear(p1) },
            current_time_ms: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).current_time_ms() },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).start_repeating_timer(p1, p2, Ptr::new(p3))
            },
            cancel_timer: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).cancel_timer(Ptr::new(p1)) },
            can_execute_scripts: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).can_execute_scripts(p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).max_async_call_stack_depth_changed(p1)
            },
            resource_name_to_url: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).resource_name_to_url(Ptr::new(p1))
            },
            generate_unique_id: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).generate_unique_id() },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).dispatch_error(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(InstrumentationPauseClient, base_channel) as isize),
        type_info: ptr::null(),
        slots: V8InspectorChannelVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(InstrumentationPauseClient, base_channel))
                    .cast::<InstrumentationPauseClient>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(InstrumentationPauseClient, base_channel))
                    .cast::<InstrumentationPauseClient>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(InstrumentationPauseClient, base_channel))
                        .cast::<rt::c_void>(),
                );
            },
            send_response: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(InstrumentationPauseClient, base_channel))
                    .cast::<InstrumentationPauseClient>()
                    .send_response(p1, rt::same_bytes(p2))
            },
            send_notification: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(InstrumentationPauseClient, base_channel))
                    .cast::<InstrumentationPauseClient>()
                    .send_notification(rt::same_bytes(p1))
            },
            flush_protocol_notifications: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(InstrumentationPauseClient, base_channel))
                    .cast::<InstrumentationPauseClient>()
                    .flush_protocol_notifications()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest, base: TestWithContext);

impl InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = self.v8_context();
        rt::scoped!(InstrumentationPauseClient, client = InstrumentationPauseClient::new(isolate));
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, client.p().cast()));
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = inspector.arrow().cast::<V8InspectorImpl>().connect(1, client.p().cast::<u8>().add(size_of::<V8InspectorClient>()).cast(), StringView::new(), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger));
        inspector.arrow().cast::<V8InspectorImpl>().context_created(Ptr::to(&mut V8ContextInfo::new(
            context,
            1,
            StringView::new(),
        )));
        session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
            utf8_view(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"{\"id\":1,\"method\":\"Runtime.enable\"}".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            )),
            StringView::new(),
        );
        session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
            utf8_view(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"{\"id\":2,\"method\":\"Debugger.enable\"}".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            )),
            StringView::new(),
        );
        session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(utf8_view(Ptr::to(&mut rt::scoped(string::with_value(c"{\"id\":3,\"method\":\"Debugger.setInstrumentationBreakpoint\",\"params\":{\"instrumentation\":\"beforeScriptExecution\"}}".p(), rt::zeroed!(allocator<i8>))).0)), StringView::new());
        client.set_on_pause(Ptr::to(
            &mut rt::scoped::<function_6>(rt::function!(move || {
                session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
                    utf8_view(Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"{\"id\":10,\"method\":\"Debugger.stepInto\"}".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    )),
                    StringView::new(),
                );
            }))
            .0,
        ));
        TestWithIsolate::run_js(self, c"function f1() { return 1; } f1();".p());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut client.entered_count()),
            i32,
            i32,
            c"1",
            c"client.entered_count()",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1958
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut client.quit_count()),
            i32,
            i32,
            c"1",
            c"client.quit_count()",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1959
        );
        session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
            utf8_view(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"{\"id\":11,\"method\":\"Debugger.resume\"}".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            )),
            StringView::new(),
        );
        client.set_on_pause(Ptr::to(
            &mut rt::scoped::<function_6>(rt::function!(move || {
                session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
                    utf8_view(Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"{\"id\":12,\"method\":\"Debugger.stepOver\"}".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    )),
                    StringView::new(),
                );
            }))
            .0,
        ));
        TestWithIsolate::run_js(self, c"function f2() { return 2; } f2();".p());
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut client.entered_count()),
            i32,
            i32,
            c"2",
            c"client.entered_count()",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1968
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut client.quit_count()),
            i32,
            i32,
            c"2",
            c"client.quit_count()",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1969
        );
        session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
            utf8_view(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"{\"id\":13,\"method\":\"Debugger.resume\"}".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            )),
            StringView::new(),
        );
        client.set_on_pause(Ptr::to(
            &mut rt::scoped::<function_6>(rt::function!(move || {
                session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
                    utf8_view(Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"{\"id\":14,\"method\":\"Debugger.stepOut\"}".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    )),
                    StringView::new(),
                );
            }))
            .0,
        ));
        TestWithIsolate::run_js(self, c"function f3() { return 3; } f3();".p());
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut client.entered_count()),
            i32,
            i32,
            c"3",
            c"client.entered_count()",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1978
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut client.quit_count()),
            i32,
            i32,
            c"3",
            c"client.quit_count()",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1979
        );
        session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
            utf8_view(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"{\"id\":15,\"method\":\"Debugger.resume\"}".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            )),
            StringView::new(),
        );
        client.set_on_pause(Ptr::to(&mut rt::scoped::<function_6>(rt::function!({
            let client = client.p();
            move || {
                session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(utf8_view(Ptr::to(&mut rt::scoped(string::with_value(c"{\"id\":16,\"method\":\"Debugger.continueToLocation\",\"params\":{\"location\":{\"scriptId\":\"invalid\",\"lineNumber\":0,\"columnNumber\":0}}}".p(), rt::zeroed!(allocator<i8>))).0)), StringView::new());
                expect_true!(client.last_response_has_error(), c"../../test/unittests/inspector/inspector-unittest.cc", c"client.last_response_has_error()", 1986);
                expect_eq!(Ptr::to(&mut 3), Ptr::to(&mut client.quit_count()), i32, i32, c"3", c"client.quit_count()", c"../../test/unittests/inspector/inspector-unittest.cc", 1987);
                let mut cmd = rt::room!(string);
                {
                    rt::object!(string, t = add_str_copy(c"{\"id\":17,\"method\":\"Debugger.continueToLocation\",\"params\":{\"location\":{\"scriptId\":\"".p(), client.last_script_id()));
                    add_string(cmd.p(), t, c"\",\"lineNumber\":0,\"columnNumber\":14}}}".p());
                }
                let _cmd = rt::guard(cmd.p());
                session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(utf8_view(cmd.p()), StringView::new());
                expect_false_2!(client.last_response_has_error(), c"../../test/unittests/inspector/inspector-unittest.cc", c"client.last_response_has_error()", 1993);
            }
        })).0));
        TestWithIsolate::run_js(self, c"function f4() { return 4; } f4();".p());
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut client.entered_count()),
            i32,
            i32,
            c"4",
            c"client.entered_count()",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1996
        );
        expect_eq_2!(
            Ptr::to(&mut 4),
            Ptr::to(&mut client.quit_count()),
            i32,
            i32,
            c"4",
            c"client.quit_count()",
            c"../../test/unittests/inspector/inspector-unittest.cc",
            1997
        );
    }
}

pub static INSPECTOR_TEST_STEPPING_AND_CONTINUE_TO_LOCATION_EXIT_INSTRUMENTATION_PAUSE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_inspector_test_stepping_and_continue_to_location_exit_instrumentation_pause_test_test_info() {
    *INSPECTOR_TEST_STEPPING_AND_CONTINUE_TO_LOCATION_EXIT_INSTRUMENTATION_PAUSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SteppingAndContinueToLocationExitInstrumentationPause".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1933)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1933), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 1933), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest>(TestFactoryImpl::<InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest>::new_inspector_test_stepping_and_continue_to_location_exit_instrumentation_pause_test())).0).release().cast())
    };
}

impl InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INSPECTOR_TEST_STEPPING_AND_CONTINUE_TO_LOCATION_EXIT_INSTRUMENTATION_PAUSE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestSteppingAndContinueToLocationExitInstrumentationPauseTestVtable {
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
pub struct InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest {
    pub base: TestWithContext,
}

rt::derives!(InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest, base: TestWithContext);

impl InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut default_client = V8InspectorClient::new();
        rt::scoped!(unique_ptr<V8Inspector, default_delete<V8Inspector>>, inspector = V8Inspector::create(isolate, default_client.p()));
        let context_info = V8ContextInfo::new(self.v8_context(), 1, StringView::new());
        inspector.arrow().cast::<V8InspectorImpl>().context_created(context_info.p());
        let mut channel = NoopChannel::new();
        rt::scoped!(unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>, session = inspector.arrow().cast::<V8InspectorImpl>().connect(1, channel.p().cast(), StringView::new(), ClientTrustLevel::FullyTrusted, SessionPauseState::NotWaitingForDebugger));
        session.arrow().cast::<V8InspectorSessionImpl>().dispatch_protocol_message(
            StringView::with_characters(ENABLE_MESSAGE.p().cast(), rt::len(ENABLE_MESSAGE.p()) - 1),
            StringView::new(),
        );
        TestWithIsolate::i_isolate(self).heap_mut().collect_all_available_garbage(GarbageCollectionReason::LastResort);
        session.reset::<(), (), (), ()>(Ptr::null());
        inspector.reset::<(), (), (), ()>(Ptr::null());
        let debugger_size: usize = size_of::<V8Debugger>();
        rt::scoped!(VectorU8UniquePtr, allocations = VectorU8UniquePtr::new());
        for _ in 0..8i32 {
            rt::scoped!(UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>, buf = make_unique_with_n::<u8>(debugger_size));
            rt::memset_inline(buf.get().cast::<rt::c_void>(), 1i32, debugger_size);
            allocations.push_back(buf.p());
        }
        TestWithIsolate::run_js(self, c"1".p());
        for buf in rt::each(allocations.begin_mut().__i, allocations.end_mut().__i) {
            for i in 0..debugger_size {
                let _cmp = cmp_eq_impl_u8_3(*buf.index(i), 1);
                rt::check!(_cmp, v8_fatal, c"buf[i] == 0x01");
            }
        }
    }
}

pub static INSPECTOR_TEST_DESTROY_INSPECTOR_BEFORE_NEAR_HEAP_LIMIT_INTERRUPT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_inspector_test_destroy_inspector_before_near_heap_limit_interrupt_test_test_info() {
    *INSPECTOR_TEST_DESTROY_INSPECTOR_BEFORE_NEAR_HEAP_LIMIT_INTERRUPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InspectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DestroyInspectorBeforeNearHeapLimitInterrupt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/inspector/inspector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2000)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 2000), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/inspector/inspector-unittest.cc".p(), 2000), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest>(TestFactoryImpl::<InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTest>::new_inspector_test_destroy_inspector_before_near_heap_limit_interrupt_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSPECTOR_TEST_DESTROY_INSPECTOR_BEFORE_NEAR_HEAP_LIMIT_INTERRUPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: InspectorTestDestroyInspectorBeforeNearHeapLimitInterruptTestVtable {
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
