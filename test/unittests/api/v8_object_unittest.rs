// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-object-unittest.cc

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_isolate::{DisallowJavascriptExecutionScope, OnFailure};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::{DONT_ENUM, NONE, Object, PropertyDescriptor, SideEffectType};
use crate::include::v8_primitive::{Name, NewStringType, String, Symbol, null};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrLapContextTestCurrentContextInLazyAccessorOnInterfaceTest,
    UniquePtrLapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest,
    UniquePtrLapContextTestCurrentContextInLazyAccessorOnPrototypeTest,
    UniquePtrObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest,
    UniquePtrTryGetWithNoSideEffectsTestAccessChecksTest,
    UniquePtrTryGetWithNoSideEffectsTestAccessorsAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest,
    UniquePtrTryGetWithNoSideEffectsTestCrossContextAccessTest, UniquePtrTryGetWithNoSideEffectsTestDataPropertiesTest,
    UniquePtrTryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest,
    UniquePtrTryGetWithNoSideEffectsTestGlobalObjectTest,
    UniquePtrTryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest,
    UniquePtrTryGetWithNoSideEffectsTestMissingPropertiesTest,
    UniquePtrTryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestProxiesAreNotCalledTest,
    UniquePtrTryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_context, get_type_id_test_with_isolate_with_isolate_scope_mixin,
    get_type_id_try_get_with_no_side_effects_test,
};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_false_2, assert_true, expect_eq,
    expect_eq_2, expect_false, expect_lt_2, expect_true, expect_true_2,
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
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn accessor_name_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    accessor_name_getter_callback(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn accessor_name_getter_callback(p1: Local<Name>, p2: Ptr<PropertyCallbackInfo<Value>>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest {
    pub base: TestWithContext,
}

rt::derives!(ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest, base: TestWithContext);

impl ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let global = self.context().global();
        let property_name = String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        );
        rt::object!(prop_desc = PropertyDescriptor::construct());
        prop_desc.set_configurable(false);
        global.define_property(self.context(), Local::from_local(property_name), prop_desc).to_checked();
        let result = global.set_native_data_property(
            self.context(),
            Local::from_local(property_name),
            Some(accessor_name_getter_callback_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        assert_true!(result.is_just(), c"../../test/unittests/api/v8-object-unittest.cc", c"result.IsJust()", 36);
        assert_false!(result.from_just(), c"../../test/unittests/api/v8-object-unittest.cc", c"result.FromJust()", 37);
        assert_false_2!(
            try_catch.has_caught(),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"try_catch.HasCaught()",
            38
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetAccessorWhenUnconfigurablePropAlreadyDefined".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 24)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 24), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 24), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest>(TestFactoryImpl::<ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest>::new_object_test_set_accessor_when_unconfigurable_prop_already_defined_test())).0).release().cast())
    };
}

impl ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OBJECT_TEST_SET_ACCESSOR_WHEN_UNCONFIGURABLE_PROP_ALREADY_DEFINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTestVtable {
    pub destroy: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub delete: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub set_up: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub tear_down: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub test_body: unsafe fn(*mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest),
    pub setup: unsafe fn(
        *mut ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_TEST_SET_ACCESSOR_WHEN_UNCONFIGURABLE_PROP_ALREADY_DEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectTestSetAccessorWhenUnconfigurablePropAlreadyDefinedTestVtable {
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

/// This tag value has been picked arbitrarily between 0 and
/// V_EXTERNAL_POINTER_TAG_COUNT.
pub const CONTEXT_TAG: u16 = 25;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPrototypeTest {
    pub base: TestWithIsolate,
}

rt::derives!(LapContextTestCurrentContextInLazyAccessorOnPrototypeTest, base: TestWithIsolate);

impl LapContextTestCurrentContextInLazyAccessorOnPrototypeTest {
    pub unsafe fn test_body(&self) {
        // The receiver object is created in |receiver_context|, but its prototype
        // object is created in |prototype_context|, and the property is accessed
        // from |caller_context|.
        let receiver_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let mut prototype_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let caller_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        *CALL_COUNT.p().m() = 0;
        let function_template = FunctionTemplate::make(
            self.isolate(),
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let signature = Signature::make(self.isolate(), function_template);
        let property_key = String::new_from_utf8_literal_with_type::<9, 9>(
            self.isolate(),
            Ptr::new(rt::literal(b"property\0")),
            NewStringType::Normal,
        );
        let get_or_set = FunctionTemplate::make(
            self.isolate(),
            Some(move |info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                *CALL_COUNT.p().m() = (*CALL_COUNT.p()).wrapping_add(1);
                let mut prototype_context = *info.data_v2().as_external().value(CONTEXT_TAG).cast::<Local<Context>>();
                expect_eq_2!(
                    prototype_context.p(),
                    Ptr::to(&mut info.get_isolate().get_current_context()),
                    Local<Context>,
                    Local<Context>,
                    c"prototype_context",
                    c"info.GetIsolate()->GetCurrentContext()",
                    c"../../test/unittests/api/v8-object-unittest.cc",
                    67
                );
            }),
            Local::from_local_external(External::make(self.isolate(), prototype_context.p().cast(), CONTEXT_TAG)),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        function_template.prototype_template().set_accessor_property(
            Local::from_local(property_key),
            get_or_set,
            get_or_set,
            NONE,
        );
        // |object| is created in |receiver_context|, and |prototype| is created
        // in |prototype_context|.  And then, object.__proto__ = prototype.
        let interface_for_receiver = Ptr::to(&mut function_template.get_function(receiver_context)).to_local_checked();
        let interface_for_prototype =
            Ptr::to(&mut function_template.get_function(prototype_context)).to_local_checked();
        let prototype_key = String::new_from_utf8_literal_with_type::<10, 10>(
            self.isolate(),
            Ptr::new(rt::literal(b"prototype\0")),
            NewStringType::Normal,
        );
        let prototype = Ptr::to(&mut interface_for_prototype.get(caller_context, Local::from_local(prototype_key)))
            .to_local_checked()
            .as_();
        let object = Ptr::to(&mut interface_for_receiver.new_instance(receiver_context)).to_local_checked();
        object.set_prototype(caller_context, Local::from_local_object(prototype)).to_checked();
        expect_eq!(
            receiver_context.p(),
            Ptr::to(&mut Ptr::to(&mut object.get_creation_context_with_isolate(self.isolate())).to_local_checked()),
            Local<Context>,
            Local<Context>,
            c"receiver_context",
            c"object->GetCreationContext(isolate()).ToLocalChecked()",
            c"../../test/unittests/api/v8-object-unittest.cc",
            89
        );
        expect_eq!(
            prototype_context.p(),
            Ptr::to(&mut Ptr::to(&mut prototype.get_creation_context_with_isolate(self.isolate())).to_local_checked()),
            Local<Context>,
            Local<Context>,
            c"prototype_context",
            c"prototype->GetCreationContext(isolate()).ToLocalChecked()",
            c"../../test/unittests/api/v8-object-unittest.cc",
            91
        );
        expect_eq!(
            Ptr::to(&mut 0),
            CALL_COUNT.p(),
            i32,
            i32,
            c"0",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            93
        );
        Ptr::to(&mut object.get(caller_context, Local::from_local(property_key))).to_local_checked();
        expect_eq!(
            Ptr::to(&mut 1),
            CALL_COUNT.p(),
            i32,
            i32,
            c"1",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            95
        );
        object
            .set(caller_context, Local::from_local(property_key), Local::from_local_primitive(null(self.isolate())))
            .to_checked();
        expect_eq!(
            Ptr::to(&mut 2),
            CALL_COUNT.p(),
            i32,
            i32,
            c"2",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            97
        );
        // Test with a compiled version.
        let object_key = String::new_from_utf8_literal_with_type::<7, 7>(
            self.isolate(),
            Ptr::new(rt::literal(b"object\0")),
            NewStringType::Normal,
        );
        caller_context
            .global()
            .set(caller_context, Local::from_local(object_key), Local::from_local_object(object))
            .to_checked();
        rt::object!(scope = ContextScope::construct(caller_context));
        V8_FLAGS.allow_natives_syntax.set(true);
        Ptr::to(
            &mut Ptr::to(&mut Script::compile(
                caller_context,
                String::new_from_utf8_literal_with_type::<138, 138>(
                    self.isolate(),
                    TEST_BODY_SCRIPT.p(),
                    NewStringType::Normal,
                ),
                Ptr::null(),
            ))
            .to_local_checked()
            .run(caller_context),
        )
        .to_local_checked();
        expect_eq_2!(
            Ptr::to(&mut 8),
            CALL_COUNT.p(),
            i32,
            i32,
            c"8",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            114
        );
    }
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PROTOTYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lap_context_test_current_context_in_lazy_accessor_on_prototype_test_test_info() {
    *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PROTOTYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LapContextTest".p(), rt::zeroed!(allocator<i8>))).0), c"CurrentContextInLazyAccessorOnPrototype".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 46), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLapContextTestCurrentContextInLazyAccessorOnPrototypeTest>(TestFactoryImpl::<LapContextTestCurrentContextInLazyAccessorOnPrototypeTest>::new_lap_context_test_current_context_in_lazy_accessor_on_prototype_test())).0).release().cast())
    };
}

/// The number of calls of the accessor callback.
pub static CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub static TEST_BODY_SCRIPT: rt::Const<[i8; 138]> = rt::Const::new(rt::chars(b"function f() { object.property; object.property = 0; } %PrepareFunctionForOptimization(f); f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

impl LapContextTestCurrentContextInLazyAccessorOnPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPrototypeTestVtable {
    pub destroy: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub delete: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub set_up: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub tear_down: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub test_body: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest),
    pub setup:
        unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PROTOTYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<LapContextTestCurrentContextInLazyAccessorOnPrototypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LapContextTestCurrentContextInLazyAccessorOnPrototypeTestVtable {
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
pub struct LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest {
    pub base: TestWithIsolate,
}

rt::derives!(LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest, base: TestWithIsolate);

impl LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest {
    pub unsafe fn test_body(&self) {
        let mut receiver_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let caller_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        *TEST_BODY_CALL_COUNT.p().m() = 0;
        let function_template = FunctionTemplate::make(
            self.isolate(),
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let signature = Signature::make(self.isolate(), function_template);
        let property_key = String::new_from_utf8_literal_with_type::<9, 9>(
            self.isolate(),
            Ptr::new(rt::literal(b"property\0")),
            NewStringType::Normal,
        );
        let get_or_set = FunctionTemplate::make(
            self.isolate(),
            Some(move |info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                *TEST_BODY_CALL_COUNT.p().m() = (*TEST_BODY_CALL_COUNT.p()).wrapping_add(1);
                let mut receiver_context = *info.data_v2().as_external().value(CONTEXT_TAG).cast::<Local<Context>>();
                expect_eq_2!(
                    receiver_context.p(),
                    Ptr::to(&mut info.get_isolate().get_current_context()),
                    Local<Context>,
                    Local<Context>,
                    c"receiver_context",
                    c"info.GetIsolate()->GetCurrentContext()",
                    c"../../test/unittests/api/v8-object-unittest.cc",
                    134
                );
            }),
            Local::from_local_external(External::make(self.isolate(), receiver_context.p().cast(), CONTEXT_TAG)),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        function_template.instance_template().set_accessor_property(
            Local::from_local(property_key),
            get_or_set,
            get_or_set,
            NONE,
        );
        let interface = Ptr::to(&mut function_template.get_function(receiver_context)).to_local_checked();
        let object = Ptr::to(&mut interface.new_instance(receiver_context)).to_local_checked();
        expect_eq!(
            Ptr::to(&mut 0),
            TEST_BODY_CALL_COUNT.p(),
            i32,
            i32,
            c"0",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            145
        );
        Ptr::to(&mut object.get(caller_context, Local::from_local(property_key))).to_local_checked();
        expect_eq!(
            Ptr::to(&mut 1),
            TEST_BODY_CALL_COUNT.p(),
            i32,
            i32,
            c"1",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            147
        );
        object
            .set(caller_context, Local::from_local(property_key), Local::from_local_primitive(null(self.isolate())))
            .to_checked();
        expect_eq!(
            Ptr::to(&mut 2),
            TEST_BODY_CALL_COUNT.p(),
            i32,
            i32,
            c"2",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            149
        );
        // Test with a compiled version.
        let object_key = String::new_from_utf8_literal_with_type::<7, 7>(
            self.isolate(),
            Ptr::new(rt::literal(b"object\0")),
            NewStringType::Normal,
        );
        caller_context
            .global()
            .set(caller_context, Local::from_local(object_key), Local::from_local_object(object))
            .to_checked();
        rt::object!(scope = ContextScope::construct(caller_context));
        V8_FLAGS.allow_natives_syntax.set(true);
        Ptr::to(
            &mut Ptr::to(&mut Script::compile(
                caller_context,
                String::new_from_utf8_literal_with_type::<137, 137>(
                    self.isolate(),
                    LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_TEST_BODY_SCRIPT.p(),
                    NewStringType::Normal,
                ),
                Ptr::null(),
            ))
            .to_local_checked()
            .run(caller_context),
        )
        .to_local_checked();
        expect_eq_2!(
            Ptr::to(&mut 8),
            TEST_BODY_CALL_COUNT.p(),
            i32,
            i32,
            c"8",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            166
        );
    }
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_lap_context_test_current_context_in_lazy_accessor_on_platform_object_test_test_info() {
    *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LapContextTest".p(), rt::zeroed!(allocator<i8>))).0), c"CurrentContextInLazyAccessorOnPlatformObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 117)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 117), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest>(TestFactoryImpl::<LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest>::new_lap_context_test_current_context_in_lazy_accessor_on_platform_object_test())).0).release().cast())
    };
}

/// The number of calls of the accessor callback.
pub static TEST_BODY_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_TEST_BODY_SCRIPT: rt::Const<[i8; 137]> = rt::Const::new(rt::chars(b"function f() { object.property; object.property = 0; } %PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

impl LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestVtable {
    pub destroy: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub delete: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub set_up: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub tear_down: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub test_body: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest),
    pub setup: unsafe fn(
        *mut LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_PLATFORM_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LapContextTestCurrentContextInLazyAccessorOnPlatformObjectTestVtable {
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
pub struct LapContextTestCurrentContextInLazyAccessorOnInterfaceTest {
    pub base: TestWithIsolate,
}

rt::derives!(LapContextTestCurrentContextInLazyAccessorOnInterfaceTest, base: TestWithIsolate);

impl LapContextTestCurrentContextInLazyAccessorOnInterfaceTest {
    pub unsafe fn test_body(&self) {
        let mut interface_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let caller_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p().m() = 0;
        let function_template = FunctionTemplate::make(
            self.isolate(),
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let property_key = String::new_from_utf8_literal_with_type::<9, 9>(
            self.isolate(),
            Ptr::new(rt::literal(b"property\0")),
            NewStringType::Normal,
        );
        let get_or_set = FunctionTemplate::make(
            self.isolate(),
            Some(move |info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p().m() =
                    (*LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p())
                        .wrapping_add(1);
                let mut interface_context = *info.data_v2().as_external().value(CONTEXT_TAG).cast::<Local<Context>>();
                expect_eq_2!(
                    interface_context.p(),
                    Ptr::to(&mut info.get_isolate().get_current_context()),
                    Local<Context>,
                    Local<Context>,
                    c"interface_context",
                    c"info.GetIsolate()->GetCurrentContext()",
                    c"../../test/unittests/api/v8-object-unittest.cc",
                    185
                );
            }),
            Local::from_local_external(External::make(self.isolate(), interface_context.p().cast(), CONTEXT_TAG)),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        function_template.set_accessor_property(Local::from_local(property_key), get_or_set, get_or_set, NONE);
        let interface = Ptr::to(&mut function_template.get_function(interface_context)).to_local_checked();
        expect_eq!(
            Ptr::to(&mut 0),
            LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p(),
            i32,
            i32,
            c"0",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            194
        );
        Ptr::to(&mut interface.get(caller_context, Local::from_local(property_key))).to_local_checked();
        expect_eq!(
            Ptr::to(&mut 1),
            LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p(),
            i32,
            i32,
            c"1",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            196
        );
        interface
            .set(caller_context, Local::from_local(property_key), Local::from_local_primitive(null(self.isolate())))
            .to_checked();
        expect_eq!(
            Ptr::to(&mut 2),
            LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p(),
            i32,
            i32,
            c"2",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            198
        );
        // Test with a compiled version.
        let interface_key = String::new_from_utf8_literal_with_type::<10, 10>(
            self.isolate(),
            Ptr::new(rt::literal(b"Interface\0")),
            NewStringType::Normal,
        );
        caller_context
            .global()
            .set(caller_context, Local::from_local(interface_key), Local::from_local_function(interface))
            .to_checked();
        rt::object!(scope = ContextScope::construct(caller_context));
        V8_FLAGS.allow_natives_syntax.set(true);
        Ptr::to(
            &mut Ptr::to(&mut Script::compile(
                caller_context,
                String::new_from_utf8_literal_with_type::<143, 143>(
                    self.isolate(),
                    LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_SCRIPT.p(),
                    NewStringType::Normal,
                ),
                Ptr::null(),
            ))
            .to_local_checked()
            .run(caller_context),
        )
        .to_local_checked();
        expect_eq_2!(
            Ptr::to(&mut 8),
            LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT.p(),
            i32,
            i32,
            c"8",
            c"call_count",
            c"../../test/unittests/api/v8-object-unittest.cc",
            218
        );
    }
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lap_context_test_current_context_in_lazy_accessor_on_interface_test_test_info() {
    *LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LapContextTest".p(), rt::zeroed!(allocator<i8>))).0), c"CurrentContextInLazyAccessorOnInterface".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 169), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLapContextTestCurrentContextInLazyAccessorOnInterfaceTest>(TestFactoryImpl::<LapContextTestCurrentContextInLazyAccessorOnInterfaceTest>::new_lap_context_test_current_context_in_lazy_accessor_on_interface_test())).0).release().cast())
    };
}

/// The number of calls of the accessor callback.
pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_CALL_COUNT: rt::Global<i32> =
    rt::Global::zeroed();

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_TEST_BODY_SCRIPT: rt::Const<[i8; 143]> = rt::Const::new(rt::chars(b"function f() { Interface.property; Interface.property = 0; } %PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f); f();"));

impl LapContextTestCurrentContextInLazyAccessorOnInterfaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LapContextTestCurrentContextInLazyAccessorOnInterfaceTestVtable {
    pub destroy: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub delete: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub set_up: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub tear_down: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub test_body: unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest),
    pub setup:
        unsafe fn(*mut LapContextTestCurrentContextInLazyAccessorOnInterfaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAP_CONTEXT_TEST_CURRENT_CONTEXT_IN_LAZY_ACCESSOR_ON_INTERFACE_TEST_VTABLE: rt::Const<(
    rt::VTable<LapContextTestCurrentContextInLazyAccessorOnInterfaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LapContextTestCurrentContextInLazyAccessorOnInterfaceTestVtable {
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
pub struct TryGetWithNoSideEffectsTest {
    pub base: TestWithContext,
}

rt::derives!(TryGetWithNoSideEffectsTest, base: TestWithContext);

impl TryGetWithNoSideEffectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    /// Calls try_get_with_no_side_effects(), which must neither run script nor throw.
    #[inline]
    pub unsafe fn try_get_name(
        &self,
        object: Local<Object>,
        key: Local<Name>,
        context: Local<Context>,
    ) -> MaybeLocal<Value> {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        rt::object!(
            no_script = DisallowJavascriptExecutionScope::construct(
                TestWithIsolate::isolate(self),
                OnFailure::THROW_ON_FAILURE
            )
        );
        let result = object.try_get_with_no_side_effects(context, key);
        expect_false!(
            try_catch.has_caught(),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"try_catch.HasCaught()",
            230
        );
        result
    }

    #[inline]
    pub unsafe fn try_get(&self, object: Local<Object>, key: Ptr<i8>) -> MaybeLocal<Value> {
        self.try_get_name(object, Local::from_local(TestWithIsolate::new_string(self, key)), self.context())
    }

    /// Expects try_get_with_no_side_effects() to return the value of the JavaScript
    /// expression `expected`.
    #[inline]
    pub unsafe fn expect_value(&self, object: Local<Object>, key: Ptr<i8>, expected: Ptr<i8>) {
        let mut value = Local::<Value>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(self.try_get(object, key).to_local(value.p())),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    let a = t.shl_4(key);
                    let a_2 = string_view::of(c"../../test/unittests/api/v8-object-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"TryGet(object, key).ToLocal(&value)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a_2,
                            243,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(a);
                }
                return;
            }
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(
                    value.strict_equals(TestWithIsolate::run_js(self, expected))
                ),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = t.shl_4(key);
            let a_2 = string_view::of(c"../../test/unittests/api/v8-object-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"value->StrictEquals(RunJS(expected))".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a_2,
                    244,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(a);
        }
    }

    #[inline]
    pub unsafe fn expect_empty(&self, object: Local<Object>, key: Ptr<i8>) {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(self.try_get(object, key).is_empty()),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = t.shl_4(key);
            let a_2 = string_view::of(c"../../test/unittests/api/v8-object-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"TryGet(object, key).IsEmpty()".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a_2,
                    248,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(a);
        }
    }

    #[inline]
    pub unsafe fn run_js_object(&self, source: Ptr<i8>) -> Local<Object> { TestWithIsolate::run_js(self, source).as_() }

    #[inline]
    pub unsafe fn run_js_int32(&self, source: Ptr<i8>) -> i32 {
        Ptr::to(&mut TestWithIsolate::run_js(self, source).int32_value(self.context())).from_just_move()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(rt::VTable<TryGetWithNoSideEffectsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TryGetWithNoSideEffectsTestVtable {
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
pub struct TryGetWithNoSideEffectsTestDataPropertiesTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestDataPropertiesTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestDataPropertiesTest {
    pub unsafe fn test_body(&self) {
        let object = self.run_js_object(c"\n      var proto = {inherited: 'inherited', shadowed: 'proto'};\n      var object = Object.create(proto);\n      object.own = 'own';\n      object.shadowed = 'own';\n      object.undefined_value = undefined;\n      object[0] = 'element';\n      object[Symbol.for('symbol')] = 'symbol';\n      Object.defineProperty(object, 'non_configurable', {value: 'nc'});\n      object;\n  ".p());
        self.expect_value(object, c"own".p(), c"'own'".p());
        self.expect_value(object, c"inherited".p(), c"'inherited'".p());
        self.expect_value(object, c"shadowed".p(), c"'own'".p());
        self.expect_value(object, c"undefined_value".p(), c"undefined".p());
        self.expect_value(object, c"0".p(), c"'element'".p());
        self.expect_value(object, c"non_configurable".p(), c"'nc'".p());
        self.expect_value(object, c"toString".p(), c"Object.prototype.toString".p());
        let mut value = Local::<Value>::new();
        assert_true!(
            self.try_get_name(
                object,
                Local::from_local_symbol(Symbol::for_(
                    TestWithIsolate::isolate(self),
                    TestWithIsolate::new_string(self, c"symbol".p())
                )),
                self.context()
            )
            .to_local(value.p()),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"TryGet(object, Symbol::For(isolate(), NewString(\"symbol\")), context()) .ToLocal(&value)",
            282
        );
        expect_true!(
            value.strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"symbol".p()))),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"value->StrictEquals(NewString(\"symbol\"))",
            283
        );
        self.expect_value(self.run_js_object(c"Object.freeze({frozen: 'frozen'})".p()), c"frozen".p(), c"'frozen'".p());
        self.expect_value(self.run_js_object(c"[1, 2]".p()), c"1".p(), c"2".p());
        self.expect_value(self.run_js_object(c"new Uint8Array([1, 2])".p()), c"1".p(), c"2".p());
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_DATA_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_data_properties_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_DATA_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"DataProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 260)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 260), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 260), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestDataPropertiesTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestDataPropertiesTest>::new_try_get_with_no_side_effects_test_data_properties_test())).0).release().cast())
    };
}

impl TryGetWithNoSideEffectsTestDataPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_DATA_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestDataPropertiesTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestDataPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_DATA_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestDataPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestDataPropertiesTestVtable {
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
pub struct TryGetWithNoSideEffectsTestGlobalObjectTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestGlobalObjectTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestGlobalObjectTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"var global_var = 'var'; globalThis.global_property = 'property';".p());
        let global = self.context().global();
        self.expect_value(global, c"global_var".p(), c"'var'".p());
        self.expect_value(global, c"global_property".p(), c"'property'".p());
        self.expect_value(global, c"Object".p(), c"Object".p());
        self.expect_empty(global, c"missing".p());
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_GLOBAL_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_global_object_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_GLOBAL_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"GlobalObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 291)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 291), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 291), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestGlobalObjectTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestGlobalObjectTest>::new_try_get_with_no_side_effects_test_global_object_test())).0).release().cast())
    };
}

impl TryGetWithNoSideEffectsTestGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_GLOBAL_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestGlobalObjectTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestGlobalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_GLOBAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestGlobalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestGlobalObjectTestVtable {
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
pub struct TryGetWithNoSideEffectsTestMissingPropertiesTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestMissingPropertiesTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestMissingPropertiesTest {
    pub unsafe fn test_body(&self) {
        self.expect_empty(self.run_js_object(c"({})".p()), c"missing".p());
        self.expect_empty(self.run_js_object(c"[]".p()), c"0".p());
        self.expect_empty(self.run_js_object(c"Object.create(null)".p()), c"toString".p());
        // Out-of-bounds typed array elements are not looked up on the prototype
        // chain.
        self.expect_empty(self.run_js_object(c"Uint8Array.prototype[2] = 'proto';new Uint8Array(2)".p()), c"2".p());
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_MISSING_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_missing_properties_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_MISSING_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MissingProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 300)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 300), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 300), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestMissingPropertiesTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestMissingPropertiesTest>::new_try_get_with_no_side_effects_test_missing_properties_test())).0).release().cast())
    };
}

impl TryGetWithNoSideEffectsTestMissingPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_MISSING_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestMissingPropertiesTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestMissingPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_MISSING_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestMissingPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestMissingPropertiesTestVtable {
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
pub struct TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest {
    pub unsafe fn test_body(&self) {
        let object = self.run_js_object(c"\n      var calls = 0;\n      function getter() { calls++; return 'getter'; }\n      function setter(value) { calls++; }\n      var proto = Object.defineProperty({}, 'inherited', {get: getter});\n      var object = Object.create(proto);\n      Object.defineProperty(object, 'own', {get: getter, configurable: true});\n      Object.defineProperty(object, 'non_configurable', {get: getter});\n      Object.defineProperty(object, 'setter_only', {set: setter});\n      object;\n  ".p());
        self.expect_empty(object, c"own".p());
        self.expect_empty(object, c"inherited".p());
        self.expect_empty(object, c"non_configurable".p());
        self.expect_empty(object, c"setter_only".p());
        // Data properties shadowing accessors can be read.
        let shadowing = self.run_js_object(c"Object.defineProperty(Object.create(object), 'own', {value: 'data'})".p());
        self.expect_value(shadowing, c"own".p(), c"'data'".p());
        self.expect_empty(shadowing, c"inherited".p());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.run_js_int32(c"calls".p())),
            i32,
            i32,
            c"0",
            c"RunJSInt32(\"calls\")",
            c"../../test/unittests/api/v8-object-unittest.cc",
            333
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESSORS_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_accessors_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESSORS_ARE_NOT_CALLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessorsAreNotCalled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 311)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 311), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 311), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestAccessorsAreNotCalledTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest>::new_try_get_with_no_side_effects_test_accessors_are_not_called_test())).0).release().cast())
    };
}

impl TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESSORS_ARE_NOT_CALLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestAccessorsAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest),
    pub setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTestAccessorsAreNotCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESSORS_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestAccessorsAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestAccessorsAreNotCalledTestVtable {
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

/// Getters are never called, not even native functions declared side-effect
/// free, as script can install any function as a getter on any object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest {
    pub unsafe fn test_body(&self) {
        *TEST_BODY_CALLS.p().m() = 0;
        let getter = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            Some(move |info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                *TEST_BODY_CALLS.p().m() = (*TEST_BODY_CALLS.p()).wrapping_add(1);
                Ptr::to(&mut info.get_return_value()).set_i32(42);
            }),
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasNoSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        object_template.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"getter".p())),
            getter,
            Local::new(),
            NONE,
        );
        let object = Ptr::to(&mut object_template.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"object".p(), Local::from_local_object(object));
        self.expect_empty(object, c"getter".p());
        let array = self.run_js_object(c"\n      var array = [1, 2, 3];\n      Object.defineProperty(array, 'getter',\n                            Object.getOwnPropertyDescriptor(object, 'getter'));\n      Object.defineProperty(array, 'pop', {get: Array.prototype.pop});\n      array;\n  ".p());
        self.expect_empty(array, c"getter".p());
        self.expect_empty(array, c"pop".p());
        expect_eq!(
            Ptr::to(&mut 0),
            TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"0",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            365
        );
        self.expect_value(array, c"length".p(), c"3".p());
        // Unlike try_get_with_no_side_effects(), Get() calls the getter.
        expect_false!(
            object.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"getter".p()))).is_empty(),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"object->Get(context(), NewString(\"getter\")).IsEmpty()",
            369
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"1",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            370
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NATIVE_GETTERS_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_native_getters_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NATIVE_GETTERS_ARE_NOT_CALLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeGettersAreNotCalled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 338)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 338), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 338), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest>::new_try_get_with_no_side_effects_test_native_getters_are_not_called_test())).0).release().cast())
    };
}

pub static TEST_BODY_CALLS: rt::Global<i32> = rt::Global::zeroed();

impl TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NATIVE_GETTERS_ARE_NOT_CALLED_TEST_VTABLE));
        // Getters are never called, not even native functions declared side-effect
        // free, as script can install any function as a getter on any object.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest),
    pub setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NATIVE_GETTERS_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestNativeGettersAreNotCalledTestVtable {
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

/// Properties like these are implemented as side-effect free native data
/// properties, which behave like data properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest {
    pub unsafe fn test_body(&self) {
        let function = self.run_js_object(c"function f(a, b) {}; f".p());
        self.expect_value(function, c"prototype".p(), c"f.prototype".p());
        self.expect_value(function, c"name".p(), c"'f'".p());
        self.expect_value(function, c"length".p(), c"2".p());
        self.expect_value(self.run_js_object(c"[1, 2, 3]".p()), c"length".p(), c"3".p());
        self.expect_value(self.run_js_object(c"new String('abc')".p()), c"length".p(), c"3".p());
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_BUILTIN_NATIVE_DATA_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_builtin_native_data_properties_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_BUILTIN_NATIVE_DATA_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"BuiltinNativeDataProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 375)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 375), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 375), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest>::new_try_get_with_no_side_effects_test_builtin_native_data_properties_test())).0).release().cast())
    };
}

impl TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_BUILTIN_NATIVE_DATA_PROPERTIES_TEST_VTABLE));
        // Properties like these are implemented as side-effect free native data
        // properties, which behave like data properties.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest),
    pub setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_BUILTIN_NATIVE_DATA_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestBuiltinNativeDataPropertiesTestVtable {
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
pub struct TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest {
    pub unsafe fn test_body(&self) {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p().m() = 0;
        let getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> =
            Some(move |_: usize, info: *const PropertyCallbackInfo<Value>| {
                let info = Ptr::new(info);
                *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p().m() =
                    (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p())
                        .wrapping_add(1);
                Ptr::to(&mut info.get_return_value()).set_i32(42);
            });
        let object = Object::make(TestWithIsolate::isolate(self));
        assert_true!(
            Ptr::to(&mut object.set_native_data_property(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"native".p())),
                getter,
                None,
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect
            ))
            .from_just_move(),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"object->SetNativeDataProperty(context(), NewString(\"native\"), getter) .FromJust()",
            395
        );
        assert_true!(
            Ptr::to(&mut object.set_lazy_data_property(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"lazy".p())),
                getter,
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect
            ))
            .from_just_move(),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"object->SetLazyDataProperty(context(), NewString(\"lazy\"), getter) .FromJust()",
            397
        );
        assert_true!(Ptr::to(&mut object.set_native_data_property(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"side_effect_free_native".p())), getter, None, Local::<Data>::from_local_value(Local::new()), NONE, SideEffectType::HasNoSideEffect, SideEffectType::HasSideEffect)).from_just_move(), c"../../test/unittests/api/v8-object-unittest.cc", c"object ->SetNativeDataProperty(context(), NewString(\"side_effect_free_native\"), getter, nullptr, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()", 403);
        assert_true!(Ptr::to(&mut object.set_lazy_data_property(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"side_effect_free_lazy".p())), getter, Local::<Data>::from_local_value(Local::new()), NONE, SideEffectType::HasNoSideEffect, SideEffectType::HasSideEffect)).from_just_move(), c"../../test/unittests/api/v8-object-unittest.cc", c"object ->SetLazyDataProperty( context(), NewString(\"side_effect_free_lazy\"), getter, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()", 408);
        self.set_global_property(c"object".p(), Local::from_local_object(object));
        // Getters that may have side effects are not called.
        self.expect_empty(object, c"native".p());
        self.expect_empty(object, c"lazy".p());
        expect_eq!(
            Ptr::to(&mut 0),
            TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"0",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            414
        );
        self.expect_value(object, c"side_effect_free_native".p(), c"42".p());
        expect_eq!(
            Ptr::to(&mut 1),
            TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"1",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            417
        );
        self.expect_value(self.run_js_object(c"Object.create(object)".p()), c"side_effect_free_native".p(), c"42".p());
        expect_eq!(
            Ptr::to(&mut 2),
            TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"2",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            420
        );
        self.expect_value(object, c"side_effect_free_lazy".p(), c"42".p());
        expect_eq!(
            Ptr::to(&mut 3),
            TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"3",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            422
        );
        // The lazy data property has been replaced by a data property.
        self.expect_value(object, c"side_effect_free_lazy".p(), c"42".p());
        expect_eq_2!(
            Ptr::to(&mut 3),
            TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"3",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            425
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_embedder_native_data_properties_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmbedderNativeDataProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 384)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 384), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 384), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest>::new_try_get_with_no_side_effects_test_embedder_native_data_properties_test())).0).release().cast())
    };
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_TEST_BODY_CALLS: rt::Global<i32> =
    rt::Global::zeroed();

impl TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest),
    pub setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_EMBEDDER_NATIVE_DATA_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestEmbedderNativeDataPropertiesTestVtable {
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
pub struct TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest {
    pub unsafe fn test_body(&self) {
        let getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> =
            Some(|_: usize, info: *const PropertyCallbackInfo<Value>| {
                let info = Ptr::new(info);
                info.get_isolate().throw_error::<6, 6>(Ptr::new(rt::literal(b"error\0")));
            });
        let object = Object::make(TestWithIsolate::isolate(self));
        assert_true!(Ptr::to(&mut object.set_native_data_property(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"throws".p())), getter, None, Local::<Data>::from_local_value(Local::new()), NONE, SideEffectType::HasNoSideEffect, SideEffectType::HasSideEffect)).from_just_move(), c"../../test/unittests/api/v8-object-unittest.cc", c"object ->SetNativeDataProperty(context(), NewString(\"throws\"), getter, nullptr, Local<Value>(), None, SideEffectType::kHasNoSideEffect) .FromJust()", 438);
        // The exception doesn't escape, which try_get() checks.
        self.expect_empty(object, c"throws".p());
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_THROWING_NATIVE_DATA_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_throwing_native_data_property_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_THROWING_NATIVE_DATA_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThrowingNativeDataProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 428)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 428), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 428), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest>::new_try_get_with_no_side_effects_test_throwing_native_data_property_test())).0).release().cast())
    };
}

impl TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_THROWING_NATIVE_DATA_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest),
    pub setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_THROWING_NATIVE_DATA_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestThrowingNativeDataPropertyTestVtable {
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

/// Embedders may install interface objects (e.g. `Node` in Blink) as lazy data
/// properties on the global object. Their `prototype` holds the methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest {
    pub unsafe fn test_body(&self) {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS.p().m() = 0;
        let getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> =
            Some(move |_: usize, info: *const PropertyCallbackInfo<Value>| {
                let info = Ptr::new(info);
                *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS.p().m() =
                    (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS.p())
                        .wrapping_add(1);
                let isolate = info.get_isolate();
                let interface_template = FunctionTemplate::make(
                    isolate,
                    None,
                    Local::new(),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                );
                interface_template.read_only_prototype();
                interface_template.prototype_template().set_isolate(
                    isolate,
                    c"method".p(),
                    Local::<Data>::from_local_function_template(FunctionTemplate::make(
                        isolate,
                        None,
                        Local::new(),
                        Local::new(),
                        0,
                        ConstructorBehavior::Allow,
                        SideEffectType::HasSideEffect,
                        Ptr::null(),
                        0,
                        0,
                        0,
                    )),
                    NONE,
                );
                Ptr::to(&mut info.get_return_value()).set_local(
                    Ptr::to(&mut interface_template.get_function(isolate.get_current_context())).to_local_checked(),
                );
            });
        let global = self.context().global();
        assert_true!(Ptr::to(&mut global.set_lazy_data_property(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"Interface".p())), getter, Local::<Data>::from_local_value(Local::new()), DONT_ENUM, SideEffectType::HasNoSideEffect, SideEffectType::HasSideEffect)).from_just_move(), c"../../test/unittests/api/v8-object-unittest.cc", c"global ->SetLazyDataProperty(context(), NewString(\"Interface\"), getter, Local<Value>(), DontEnum, SideEffectType::kHasNoSideEffect) .FromJust()", 466);
        let mut interface = Local::<Value>::new();
        assert_true!(
            self.try_get(global, c"Interface".p()).to_local(interface.p()),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"TryGet(global, \"Interface\").ToLocal(&interface)",
            469
        );
        assert_true!(
            interface.is_function(),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"interface->IsFunction()",
            470
        );
        let mut prototype = Local::<Value>::new();
        assert_true!(
            self.try_get(interface.as_(), c"prototype".p()).to_local(prototype.p()),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"TryGet(interface.As<Object>(), \"prototype\").ToLocal(&prototype)",
            472
        );
        assert_true!(
            prototype.is_object(),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"prototype->IsObject()",
            473
        );
        let mut method = Local::<Value>::new();
        assert_true!(
            self.try_get(prototype.as_(), c"method".p()).to_local(method.p()),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"TryGet(prototype.As<Object>(), \"method\").ToLocal(&method)",
            475
        );
        expect_true!(
            method.strict_equals(TestWithIsolate::run_js(self, c"Interface.prototype.method".p())),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"method->StrictEquals(RunJS(\"Interface.prototype.method\"))",
            476
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"1",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            477
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_interface_object_on_global_object_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterfaceObjectOnGlobalObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 445)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 445), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 445), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest>::new_try_get_with_no_side_effects_test_interface_object_on_global_object_test())).0).release().cast())
    };
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_TEST_BODY_CALLS: rt::Global<i32> =
    rt::Global::zeroed();

impl TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_VTABLE));
        // Embedders may install interface objects (e.g. `Node` in Blink) as lazy data
        // properties on the global object. Their `prototype` holds the methods.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest),
    pub setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERFACE_OBJECT_ON_GLOBAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestInterfaceObjectOnGlobalObjectTestVtable {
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
pub struct TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest {
    pub unsafe fn test_body(&self) {
        let object_template = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
            TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure { _empty: 0 }.to_fn(),
            None,
            None,
            None,
            None,
            Local::new(),
            property_handler_flags::NONE,
        )));
        object_template.set_handler_indexed_property_handler_configuration(Ptr::to(
            &mut IndexedPropertyHandlerConfiguration::new(
                TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure_2 { _empty: 0 }.to_fn(),
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            ),
        ));
        object_template.set_isolate(
            TestWithIsolate::isolate(self),
            c"own".p(),
            Local::from_local(TestWithIsolate::new_string(self, c"own".p())),
            NONE,
        );
        let object = Ptr::to(&mut object_template.new_instance(self.context())).to_local_checked();
        self.set_global_property(c"object".p(), Local::from_local_object(object));
        let derived = self.run_js_object(c"\n      var derived = Object.create(object);\n      Object.defineProperty(derived, 'own', {value: 'derived'});\n      derived;\n  ".p());
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p().m() = 0;
        // Interceptors are consulted before the object's own properties.
        self.expect_empty(object, c"own".p());
        self.expect_empty(object, c"missing".p());
        self.expect_empty(object, c"0".p());
        // Properties found before reaching the interceptor can be read.
        self.expect_value(derived, c"own".p(), c"'derived'".p());
        self.expect_empty(derived, c"missing".p());
        expect_eq_2!(
            Ptr::to(&mut 0),
            TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"0",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            513
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_interceptors_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InterceptorsAreNotCalled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 480)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 480), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 480), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest>::new_try_get_with_no_side_effects_test_interceptors_are_not_called_test())).0).release().cast())
    };
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS: rt::Global<i32> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        rt::zeroed!(Self).call(p1, info)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::__invoke(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p().m() =
            (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p()).wrapping_add(1);
        Ptr::to(&mut info.get_return_value()).set_i32(42);
        Intercepted::Yes
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        rt::zeroed!(Self).call(p1, info)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::__invoke(p0, Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, p1: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p().m() =
            (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p()).wrapping_add(1);
        Ptr::to(&mut info.get_return_value()).set_i32(42);
        Intercepted::Yes
    }
}

impl TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest),
    pub setup:
        unsafe fn(*mut TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_INTERCEPTORS_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestInterceptorsAreNotCalledTestVtable {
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
pub struct TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest {
    pub unsafe fn test_body(&self) {
        let object_template = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
            TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestTestBodyClosure { _empty: 0 }.to_fn(),
            None,
            None,
            None,
            None,
            Local::<Data>::from_local_value(Local::new()),
            property_handler_flags::NON_MASKING,
        )));
        object_template.set_isolate(
            TestWithIsolate::isolate(self),
            c"own".p(),
            Local::from_local(TestWithIsolate::new_string(self, c"own".p())),
            NONE,
        );
        let object = Ptr::to(&mut object_template.new_instance(self.context())).to_local_checked();
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p().m() = 0;
        // Non-masking interceptors are only consulted for properties that are not
        // found on the prototype chain.
        self.expect_value(object, c"own".p(), c"'own'".p());
        self.expect_value(object, c"toString".p(), c"Object.prototype.toString".p());
        self.expect_empty(object, c"missing".p());
        expect_eq_2!(
            Ptr::to(&mut 0),
            TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p(),
            i32,
            i32,
            c"0",
            c"calls",
            c"../../test/unittests/api/v8-object-unittest.cc",
            537
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_non_masking_interceptors_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonMaskingInterceptorsAreNotCalled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 516)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 516), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 516), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest>::new_try_get_with_no_side_effects_test_non_masking_interceptors_are_not_called_test())).0).release().cast())
    };
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS: rt::Global<
    i32,
> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestTestBodyClosure {
    pub _empty: u8,
}

impl TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        rt::zeroed!(Self).call(p1, info)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::__invoke(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p().m() =
            (*TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_TEST_BODY_CALLS.p())
                .wrapping_add(1);
        Ptr::to(&mut info.get_return_value()).set_i32(42);
        Intercepted::Yes
    }
}

impl TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest),
    pub setup: unsafe fn(
        *mut TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_NON_MASKING_INTERCEPTORS_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestNonMaskingInterceptorsAreNotCalledTestVtable {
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
pub struct TryGetWithNoSideEffectsTestProxiesAreNotCalledTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestProxiesAreNotCalledTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestProxiesAreNotCalledTest {
    pub unsafe fn test_body(&self) {
        let proxy = self.run_js_object(c"\n      var trap_lookups = 0;\n      var handler = new Proxy({}, {\n        get() {\n          trap_lookups++;\n          return undefined;\n        }\n      });\n      var proxy = new Proxy({data: 'data'}, handler);\n      var derived = Object.defineProperty(Object.create(proxy), 'own',\n                                          {value: 'own'});\n      proxy;\n  ".p());
        self.expect_empty(proxy, c"data".p());
        self.expect_empty(proxy, c"missing".p());
        // Properties found before reaching the proxy can be read.
        let derived = self.run_js_object(c"derived".p());
        self.expect_value(derived, c"own".p(), c"'own'".p());
        self.expect_empty(derived, c"data".p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.run_js_int32(c"trap_lookups".p())),
            i32,
            i32,
            c"0",
            c"RunJSInt32(\"trap_lookups\")",
            c"../../test/unittests/api/v8-object-unittest.cc",
            560
        );
        // Proxies are not looked through, even if they have no traps.
        self.expect_empty(self.run_js_object(c"new Proxy({data: 'data'}, {})".p()), c"data".p());
        // Unlike Get(), this doesn't throw for revoked proxies.
        self.expect_empty(self.run_js_object(c"\n      var {proxy: revoked, revoke} = Proxy.revocable({data: 'data'}, {});\n      revoke();\n      revoked;\n  ".p()), c"data".p());
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_PROXIES_ARE_NOT_CALLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_proxies_are_not_called_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_PROXIES_ARE_NOT_CALLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProxiesAreNotCalled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 540)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 540), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 540), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestProxiesAreNotCalledTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestProxiesAreNotCalledTest>::new_try_get_with_no_side_effects_test_proxies_are_not_called_test())).0).release().cast())
    };
}

impl TryGetWithNoSideEffectsTestProxiesAreNotCalledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_PROXIES_ARE_NOT_CALLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestProxiesAreNotCalledTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestProxiesAreNotCalledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_PROXIES_ARE_NOT_CALLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestProxiesAreNotCalledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestProxiesAreNotCalledTestVtable {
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
pub struct TryGetWithNoSideEffectsTestAccessChecksTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestAccessChecksTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestAccessChecksTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::isolate(self).set_failed_access_check_callback_function(Some(
            move |_: usize, _: u32, _: usize| {
                *FAILED_ACCESS_CHECKS.p().m() = (*FAILED_ACCESS_CHECKS.p()).wrapping_add(1);
            },
        ));
        let object_template = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        object_template.set_access_check_callback(
            Some(move |_: usize, _: usize, _: usize| -> bool {
                *ACCESS_CHECKS.p().m() = (*ACCESS_CHECKS.p()).wrapping_add(1);
                *ALLOW_ACCESS.p()
            }),
            Local::new(),
        );
        object_template.set_isolate(
            TestWithIsolate::isolate(self),
            c"data".p(),
            Local::from_local(TestWithIsolate::new_string(self, c"data".p())),
            NONE,
        );
        *ALLOW_ACCESS.p().m() = true;
        let object = Ptr::to(&mut object_template.new_instance(self.context())).to_local_checked();
        *FAILED_ACCESS_CHECKS.p().m() = 0;
        *ACCESS_CHECKS.p().m() = 0;
        self.expect_value(object, c"data".p(), c"'data'".p());
        expect_lt_2!(
            Ptr::to(&mut 0),
            ACCESS_CHECKS.p(),
            c"0",
            c"access_checks",
            c"../../test/unittests/api/v8-object-unittest.cc",
            593
        );
        *ACCESS_CHECKS.p().m() = 0;
        *ALLOW_ACCESS.p().m() = false;
        self.expect_empty(object, c"data".p());
        expect_lt_2!(
            Ptr::to(&mut 0),
            ACCESS_CHECKS.p(),
            c"0",
            c"access_checks",
            c"../../test/unittests/api/v8-object-unittest.cc",
            598
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            FAILED_ACCESS_CHECKS.p(),
            i32,
            i32,
            c"0",
            c"failed_access_checks",
            c"../../test/unittests/api/v8-object-unittest.cc",
            599
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESS_CHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_access_checks_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESS_CHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessChecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 573)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 573), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 573), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestAccessChecksTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestAccessChecksTest>::new_try_get_with_no_side_effects_test_access_checks_test())).0).release().cast())
    };
}

pub static ALLOW_ACCESS: rt::Global<bool> = rt::Global::zeroed();

pub static ACCESS_CHECKS: rt::Global<i32> = rt::Global::zeroed();

pub static FAILED_ACCESS_CHECKS: rt::Global<i32> = rt::Global::zeroed();

impl TryGetWithNoSideEffectsTestAccessChecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESS_CHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestAccessChecksTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestAccessChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_ACCESS_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestAccessChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestAccessChecksTestVtable {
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
pub struct TryGetWithNoSideEffectsTestCrossContextAccessTest {
    pub base: TryGetWithNoSideEffectsTest,
}

rt::derives!(TryGetWithNoSideEffectsTestCrossContextAccessTest, base: TryGetWithNoSideEffectsTest);

impl TryGetWithNoSideEffectsTestCrossContextAccessTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"var data = 'data';".p());
        let global = self.context().global();
        let key = Local::<Name>::from_local(TestWithIsolate::new_string(self, c"data".p()));
        let other_context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        expect_true!(
            self.try_get_name(global, key, other_context).is_empty(),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"TryGet(global, key, other_context).IsEmpty()",
            607
        );
        let token = Local::<Value>::from_local(TestWithIsolate::new_string(self, c"token".p()));
        self.context().set_security_token(token);
        other_context.set_security_token(token);
        let mut value = Local::<Value>::new();
        assert_true!(
            self.try_get_name(global, key, other_context).to_local(value.p()),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"TryGet(global, key, other_context).ToLocal(&value)",
            613
        );
        expect_true_2!(
            value.strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"data".p()))),
            c"../../test/unittests/api/v8-object-unittest.cc",
            c"value->StrictEquals(NewString(\"data\"))",
            614
        );
    }
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_CROSS_CONTEXT_ACCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_try_get_with_no_side_effects_test_cross_context_access_test_test_info() {
    *TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_CROSS_CONTEXT_ACCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TryGetWithNoSideEffectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossContextAccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 602)).0), get_type_id_try_get_with_no_side_effects_test(), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 602), SuiteApiResolver::<TryGetWithNoSideEffectsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-object-unittest.cc".p(), 602), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTryGetWithNoSideEffectsTestCrossContextAccessTest>(TestFactoryImpl::<TryGetWithNoSideEffectsTestCrossContextAccessTest>::new_try_get_with_no_side_effects_test_cross_context_access_test())).0).release().cast())
    };
}

impl TryGetWithNoSideEffectsTestCrossContextAccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TryGetWithNoSideEffectsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_CROSS_CONTEXT_ACCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TryGetWithNoSideEffectsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryGetWithNoSideEffectsTestCrossContextAccessTestVtable {
    pub destroy: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub delete: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub set_up: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub tear_down: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub test_body: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest),
    pub setup: unsafe fn(*mut TryGetWithNoSideEffectsTestCrossContextAccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRY_GET_WITH_NO_SIDE_EFFECTS_TEST_CROSS_CONTEXT_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<TryGetWithNoSideEffectsTestCrossContextAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryGetWithNoSideEffectsTestCrossContextAccessTestVtable {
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
