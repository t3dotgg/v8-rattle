// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/accessor-unittest.cc

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{DONT_DELETE, NONE, Private, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, String, Utf8Value, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrAccessorTestAccessorSetHasNoSideEffectTest,
    UniquePtrAccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest,
    UniquePtrAccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest,
    UniquePtrAccessorTestAccessorsWithSideEffectsTest,
    UniquePtrAccessorTestBindFunctionTemplateSetNativeDataPropertyTest,
    UniquePtrAccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest,
    UniquePtrAccessorTestCachedAccessorOnGlobalObjectStoreTest, UniquePtrAccessorTestCachedAccessorOnGlobalObjectTest,
    UniquePtrAccessorTestCachedAccessorTest, UniquePtrAccessorTestCachedAccessorTurboFanTest,
    UniquePtrAccessorTestNativeAccessorsWithSideEffectsTest,
    UniquePtrAccessorTestNativeTemplateAccessorWithSideEffectsTest,
    UniquePtrAccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest,
    UniquePtrAccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest,
    UniquePtrAccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest,
    UniquePtrAccessorTestRedeclareAccessorTest,
    UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test,
    UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test,
    UniquePtrAccessorTestTemplateAccessorsWithSideEffectsTest,
    UniquePtrAccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_3, check_eq, check_ne, unreachable, v8_fatal};
use crate::src::debug::debug_interface::{DebugDelegate, EvaluateGlobalMode, ExceptionType, evaluate_global};
use crate::src::debug::interface_types::Location;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_shadow_realm_with_context, get_type_id_test_with_context,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestShadowRealmWithContext, TestWithContext, TestWithIsolate, WithDefaultPlatformMixin,
    WithIsolateMixin, WithIsolateScopeMixin, WithShadowRealmFeatureFlagsMixin,
};
use crate::testing::gmock_support::{is_int32, is_string, is_undefined};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    expect_that, expect_that_2, expect_that_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// The goal is to avoid the callback.
pub unsafe fn unreachable_callback(info: Ptr<FunctionCallbackInfo<Value>>) { unreachable!() }

pub unsafe fn unreachable_callback_plain(p0: *const FunctionCallbackInfo<Value>) { unreachable_callback(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestCachedAccessorTest, base: TestWithContext);

impl AccessorTestCachedAccessorTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Create 'foo' class, with a hidden property.
        let foo = ObjectTemplate::make(isolate, Local::new());
        let priv_ = Private::for_api(isolate, TestWithIsolate::new_string(self, c"Foo#draft".p()));
        foo.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"draft".p())),
            FunctionTemplate::new_with_cache(
                isolate,
                Some(unreachable_callback_plain),
                priv_,
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                SideEffectType::HasSideEffect,
            ),
            Local::new(),
            NONE,
        );
        // Create 'obj', instance of 'foo'.
        let obj = Ptr::to(&mut foo.new_instance(self.context())).to_local_checked();
        // Install the private property on the instance.
        check!(
            Ptr::to(&mut obj.set_private(
                isolate.get_current_context(),
                priv_,
                Local::from_local_primitive(undefined(isolate))
            ))
            .from_just_move(),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, v8::Undefined(isolate)) .FromJust()"
        );
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Access cached accessor.
        expect_that!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"obj.draft".p())),
            is_undefined(),
            Local<Value>,
            c"RunJS(\"obj.draft\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            60
        );
        // Set hidden property.
        check!(
            Ptr::to(&mut obj.set_private(
                isolate.get_current_context(),
                priv_,
                Local::from_local(TestWithIsolate::new_string(self, c"Shhh, I'm private!".p()))
            ))
            .from_just_move(),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, NewString(\"Shhh, I'm private!\")) .FromJust()"
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"obj.draft".p())),
            is_string(c"Shhh, I'm private!".p()),
            Local<Value>,
            c"RunJS(\"obj.draft\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            67
        );
        // Stress the accessor to use the IC.
        expect_that_5!(Ptr::to(&mut TestWithIsolate::run_js(self, c"var result = '';for (var i = 0; i < 10; ++i) {   result = obj.draft; } result; ".p())), is_string(c"Shhh, I'm private!".p()), Local<Value>, c"RunJS(\"var result = '';\" \"for (var i = 0; i < 10; ++i) { \" \"  result = obj.draft; \" \"} \" \"result; \")", c"../../test/unittests/api/accessor-unittest.cc", 75);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CachedAccessor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/accessor-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    34,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".p(),
                34,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".p(),
                34,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAccessorTestCachedAccessorTest>(
                    TestFactoryImpl::<AccessorTestCachedAccessorTest>::new_accessor_test_cached_accessor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AccessorTestCachedAccessorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorTest),
    pub setup: unsafe fn(*mut AccessorTestCachedAccessorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_TEST_VTABLE: rt::Const<(rt::VTable<AccessorTestCachedAccessorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AccessorTestCachedAccessorTestVtable {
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
pub struct AccessorTestCachedAccessorTurboFanTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestCachedAccessorTurboFanTest, base: TestWithContext);

impl AccessorTestCachedAccessorTurboFanTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let isolate = TestWithIsolate::isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Create 'foo' class, with a hidden property.
        let foo = ObjectTemplate::make(isolate, Local::new());
        let priv_ = Private::for_api(isolate, TestWithIsolate::new_string(self, c"Foo#draft".p()));
        // Install the private property on the template.
        // foo->set_private(priv, v8::Undefined(isolate));

        foo.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"draft".p())),
            FunctionTemplate::new_with_cache(
                isolate,
                Some(unreachable_callback_plain),
                priv_,
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                SideEffectType::HasSideEffect,
            ),
            Local::new(),
            NONE,
        );
        // Create 'obj', instance of 'foo'.
        let obj = Ptr::to(&mut foo.new_instance(self.context())).to_local_checked();
        // Install the private property on the instance.
        check!(
            Ptr::to(&mut obj.set_private(
                isolate.get_current_context(),
                priv_,
                Local::from_local_primitive(undefined(isolate))
            ))
            .from_just_move(),
            c"obj->SetPrivate(isolate->GetCurrentContext(), priv, v8::Undefined(isolate)) .FromJust()"
        );
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Access surrogate accessor.
        expect_that!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"obj.draft".p())),
            is_undefined(),
            Local<Value>,
            c"RunJS(\"obj.draft\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            107
        );
        // Set hidden property.
        check!(
            Ptr::to(&mut obj.set_private(
                self.context(),
                priv_,
                Local::from_local_integer(Integer::make(isolate, 123))
            ))
            .from_just_move(),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 123)) .FromJust()"
        );
        // Test ICs.
        TestWithIsolate::run_js(self, c"function f() {  var x;  for (var i = 0; i < 100; i++) {    x = obj.draft;  }  return x;};%PrepareFunctionForOptimization(f);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"f()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(\"f()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            124
        );
        // Reset hidden property.
        check!(
            Ptr::to(&mut obj.set_private(
                self.context(),
                priv_,
                Local::from_local_integer(Integer::make(isolate, 456))
            ))
            .from_just_move(),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 456)) .FromJust()"
        );
        // Test TurboFan.
        TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"f()".p())),
            is_int32(456),
            Local<Value>,
            c"RunJS(\"f()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            133
        );
        check!(
            Ptr::to(&mut obj.set_private(
                self.context(),
                priv_,
                Local::from_local_integer(Integer::make(isolate, 456))
            ))
            .from_just_move(),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 456)) .FromJust()"
        );
        // Test non-global ICs.
        TestWithIsolate::run_js(self, c"function g() {  var x = obj;  var r = 0;  for (var i = 0; i < 100; i++) {    r = x.draft;  }  return r;};%PrepareFunctionForOptimization(g);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"g()".p())),
            is_int32(456),
            Local<Value>,
            c"RunJS(\"g()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            149
        );
        // Reset hidden property.
        check!(
            Ptr::to(&mut obj.set_private(
                self.context(),
                priv_,
                Local::from_local_integer(Integer::make(isolate, 789))
            ))
            .from_just_move(),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate, 789)) .FromJust()"
        );
        // Test non-global access in TurboFan.
        TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(g);".p());
        expect_that_5!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"g()".p())),
            is_int32(789),
            Local<Value>,
            c"RunJS(\"g()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            158
        );
    }
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_cached_accessor_turbo_fan_test_test_info() {
    *ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CachedAccessorTurboFan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 78), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestCachedAccessorTurboFanTest>(TestFactoryImpl::<AccessorTestCachedAccessorTurboFanTest>::new_accessor_test_cached_accessor_turbo_fan_test())).0).release().cast())
    };
}

impl AccessorTestCachedAccessorTurboFanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorTurboFanTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest),
    pub setup: unsafe fn(*mut AccessorTestCachedAccessorTurboFanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_TURBO_FAN_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestCachedAccessorTurboFanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestCachedAccessorTurboFanTestVtable {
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
pub struct AccessorTestCachedAccessorOnGlobalObjectTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestCachedAccessorOnGlobalObjectTest, base: TestWithContext);

impl AccessorTestCachedAccessorOnGlobalObjectTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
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
        let object_template = templ.instance_template();
        let priv_ =
            Private::for_api(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"Foo#draft".p()));
        object_template.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"draft".p())),
            FunctionTemplate::new_with_cache(
                TestWithIsolate::isolate(self),
                Some(unreachable_callback_plain),
                priv_,
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                SideEffectType::HasSideEffect,
            ),
            Local::new(),
            NONE,
        );
        let ctx = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::from_local(object_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let obj = ctx.global();
        // Install the private property on the instance.
        check!(
            Ptr::to(&mut obj.set_private(
                TestWithIsolate::isolate(self).get_current_context(),
                priv_,
                Local::from_local_primitive(undefined(TestWithIsolate::isolate(self)))
            ))
            .from_just_move(),
            c"obj->SetPrivate(isolate()->GetCurrentContext(), priv, v8::Undefined(isolate())) .FromJust()"
        );
        rt::object!(context_scope = ContextScope::construct(ctx));
        // Access surrogate accessor.
        expect_that!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"draft".p())),
            is_undefined(),
            Local<Value>,
            c"RunJS(\"draft\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            188
        );
        // Set hidden property.
        check!(
            Ptr::to(&mut obj.set_private(
                self.context(),
                priv_,
                Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 123))
            ))
            .from_just_move(),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 123)) .FromJust()"
        );
        // Test ICs.
        TestWithIsolate::run_js(self, c"function f() {  var x;  for (var i = 0; i < 100; i++) {    x = draft;  }  return x;}%PrepareFunctionForOptimization(f);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"f()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(\"f()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            205
        );
        // Reset hidden property.
        check!(
            Ptr::to(&mut obj.set_private(
                self.context(),
                priv_,
                Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 456))
            ))
            .from_just_move(),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 456)) .FromJust()"
        );
        // Test TurboFan.
        TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"f()".p())),
            is_int32(456),
            Local<Value>,
            c"RunJS(\"f()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            214
        );
        check!(
            Ptr::to(&mut obj.set_private(
                self.context(),
                priv_,
                Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 456))
            ))
            .from_just_move(),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 456)) .FromJust()"
        );
        // Test non-global ICs.
        TestWithIsolate::run_js(self, c"var x = this;function g() {  var r = 0;  for (var i = 0; i < 100; i++) {    r = x.draft;  }  return r;}%PrepareFunctionForOptimization(g);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"g()".p())),
            is_int32(456),
            Local<Value>,
            c"RunJS(\"g()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            230
        );
        // Reset hidden property.
        check!(
            Ptr::to(&mut obj.set_private(
                self.context(),
                priv_,
                Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 789))
            ))
            .from_just_move(),
            c"obj->SetPrivate(context(), priv, v8::Integer::New(isolate(), 789)) .FromJust()"
        );
        // Test non-global access in TurboFan.
        TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(g);".p());
        expect_that_5!(
            Ptr::to(&mut TestWithIsolate::run_js(self, c"g()".p())),
            is_int32(789),
            Local<Value>,
            c"RunJS(\"g()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            239
        );
    }
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_cached_accessor_on_global_object_test_test_info() {
    *ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CachedAccessorOnGlobalObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 161)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 161), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestCachedAccessorOnGlobalObjectTest>(TestFactoryImpl::<AccessorTestCachedAccessorOnGlobalObjectTest>::new_accessor_test_cached_accessor_on_global_object_test())).0).release().cast())
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest),
    pub setup: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestCachedAccessorOnGlobalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestCachedAccessorOnGlobalObjectTestVtable {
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

pub static CACHED_ACCESSOR_SETTER_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn counting_setter_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    *CACHED_ACCESSOR_SETTER_CALL_COUNT.p().m() = (*CACHED_ACCESSOR_SETTER_CALL_COUNT.p()).wrapping_add(1);
}

pub unsafe fn counting_setter_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    counting_setter_callback(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectStoreTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestCachedAccessorOnGlobalObjectStoreTest, base: TestWithContext);

impl AccessorTestCachedAccessorOnGlobalObjectStoreTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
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
        let object_template = templ.instance_template();
        let priv_ =
            Private::for_api(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"Foo#draft".p()));
        object_template.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"draft".p())),
            FunctionTemplate::new_with_cache(
                TestWithIsolate::isolate(self),
                Some(unreachable_callback_plain),
                priv_,
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                SideEffectType::HasSideEffect,
            ),
            FunctionTemplate::make(
                TestWithIsolate::isolate(self),
                Some(counting_setter_callback_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
            NONE,
        );
        let ctx = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::from_local(object_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let obj = ctx.global();
        *CACHED_ACCESSOR_SETTER_CALL_COUNT.p().m() = 0;
        // Write the cache a few times so that its PropertyCell leaves the kConstant
        // state and becomes kMutable.
        check!(
            Ptr::to(&mut obj.set_private(
                ctx,
                priv_,
                Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 11))
            ))
            .from_just_move(),
            c"obj->SetPrivate(ctx, priv, v8::Integer::New(isolate(), 11)).FromJust()"
        );
        check!(
            Ptr::to(&mut obj.set_private(ctx, priv_, Local::from_local(TestWithIsolate::new_string(self, c"str".p()))))
                .from_just_move(),
            c"obj->SetPrivate(ctx, priv, NewString(\"str\")).FromJust()"
        );
        check!(
            Ptr::to(&mut obj.set_private(
                ctx,
                priv_,
                Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 123))
            ))
            .from_just_move(),
            c"obj->SetPrivate(ctx, priv, v8::Integer::New(isolate(), 123)).FromJust()"
        );
        rt::object!(context_scope = ContextScope::construct(ctx));
        TestWithIsolate::run_js_context(self, ctx, c"function f(v) { globalThis.draft = v; }%PrepareFunctionForOptimization(f);f(1); f(2);%OptimizeMaglevOnNextCall(f);f(3);%OptimizeFunctionOnNextCall(f);f(4);".p());
        // The setter must have been invoked for every store, and the private cache
        // value must be untouched by the stores.
        check_eq!(4, *CACHED_ACCESSOR_SETTER_CALL_COUNT.p(), c"4 == cached_accessor_setter_call_count");
        expect_that_5!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"draft".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"draft\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            292
        );
    }
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_cached_accessor_on_global_object_store_test_test_info() {
    *ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CachedAccessorOnGlobalObjectStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 250)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 250), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 250), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestCachedAccessorOnGlobalObjectStoreTest>(TestFactoryImpl::<AccessorTestCachedAccessorOnGlobalObjectStoreTest>::new_accessor_test_cached_accessor_on_global_object_store_test())).0).release().cast())
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectStoreTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest),
    pub setup: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestCachedAccessorOnGlobalObjectStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestCachedAccessorOnGlobalObjectStoreTestVtable {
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
pub struct AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest, base: TestWithContext);

impl AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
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
        let object_template = templ.instance_template();
        let priv_ =
            Private::for_api(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"Foo#draft".p()));
        let cached_getter = FunctionTemplate::new_with_cache(
            TestWithIsolate::isolate(self),
            Some(unreachable_callback_plain),
            priv_,
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            0,
            SideEffectType::HasSideEffect,
        );
        object_template.set_private(
            priv_,
            Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 123)),
            DONT_DELETE,
        );
        object_template.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"draft".p())),
            cached_getter,
            Local::new(),
            NONE,
        );
        object_template.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"draft2".p())),
            cached_getter,
            Local::new(),
            NONE,
        );
        object_template.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"draft3".p())),
            cached_getter,
            Local::new(),
            NONE,
        );
        object_template.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"keep".p())),
            cached_getter,
            Local::new(),
            DONT_DELETE,
        );
        let ctx = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::from_local(object_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(ctx));
        TestWithIsolate::run_js_context(self, ctx, c"function loadGlobal() { return draft; }function loadProp(o) { return o.draft; }function loadGlobal2() { return draft2; }function loadProp2(o) { return o.draft2; }function loadGlobal3() { return draft3; }function loadProp3(o) { return o.draft3; }function loadKeep() { return keep; }%PrepareFunctionForOptimization(loadGlobal);%PrepareFunctionForOptimization(loadProp);%PrepareFunctionForOptimization(loadGlobal2);%PrepareFunctionForOptimization(loadProp2);%PrepareFunctionForOptimization(loadGlobal3);%PrepareFunctionForOptimization(loadProp3);%PrepareFunctionForOptimization(loadKeep);for (let i = 0; i < 10; i++) {  loadGlobal(); loadProp(globalThis);  loadGlobal2(); loadProp2(globalThis);  loadGlobal3(); loadProp3(globalThis);  loadKeep();}%OptimizeFunctionOnNextCall(loadGlobal);%OptimizeFunctionOnNextCall(loadProp);%OptimizeFunctionOnNextCall(loadGlobal2);%OptimizeFunctionOnNextCall(loadProp2);%OptimizeFunctionOnNextCall(loadGlobal3);%OptimizeFunctionOnNextCall(loadProp3);%OptimizeFunctionOnNextCall(loadKeep);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadGlobal()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadGlobal()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            352
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadProp(globalThis)".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadProp(globalThis)\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            353
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadGlobal2()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadGlobal2()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            354
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadProp2(globalThis)".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadProp2(globalThis)\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            355
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadGlobal3()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadGlobal3()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            356
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadProp3(globalThis)".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadProp3(globalThis)\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            357
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadKeep()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadKeep()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            358
        );
        // Reconfiguring "draft" into a data property must invalidate cached loads
        // of "draft" while keeping "keep" intact.
        TestWithIsolate::run_js_context(
            self,
            ctx,
            c"Object.defineProperty(globalThis, 'draft', {  value: 42, configurable: true, writable: true});".p(),
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadGlobal()".p())),
            is_int32(42),
            Local<Value>,
            c"RunJS(ctx, \"loadGlobal()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            367
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadProp(globalThis)".p())),
            is_int32(42),
            Local<Value>,
            c"RunJS(ctx, \"loadProp(globalThis)\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            368
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadKeep()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadKeep()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            369
        );
        // Warm up loadGlobal2 and loadProp2 again after the first invalidation,
        // then delete "draft2".
        TestWithIsolate::run_js_context(self, ctx, c"for (let i = 0; i < 10; i++) {  loadGlobal2(); loadProp2(globalThis);}%OptimizeFunctionOnNextCall(loadGlobal2);%OptimizeFunctionOnNextCall(loadProp2);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadGlobal2()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadGlobal2()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            379
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadProp2(globalThis)".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadProp2(globalThis)\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            380
        );
        TestWithIsolate::run_js_context(self, ctx, c"delete globalThis.draft2;".p());
        expect_that!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadProp2(globalThis)".p())),
            is_undefined(),
            Local<Value>,
            c"RunJS(ctx, \"loadProp2(globalThis)\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            383
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"typeof draft2".p())),
            is_string(c"undefined".p()),
            Local<Value>,
            c"RunJS(ctx, \"typeof draft2\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            384
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadKeep()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadKeep()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            385
        );
        // Warm up loadGlobal3 and loadProp3 again, then shadow "draft3" with a
        // top-level lexical declaration.
        TestWithIsolate::run_js_context(self, ctx, c"for (let i = 0; i < 10; i++) {  loadGlobal3(); loadProp3(globalThis);}%OptimizeFunctionOnNextCall(loadGlobal3);%OptimizeFunctionOnNextCall(loadProp3);".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadGlobal3()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadGlobal3()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            395
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadProp3(globalThis)".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadProp3(globalThis)\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            396
        );
        TestWithIsolate::run_js_context(self, ctx, c"let draft3 = 99;".p());
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadGlobal3()".p())),
            is_int32(99),
            Local<Value>,
            c"RunJS(ctx, \"loadGlobal3()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            399
        );
        expect_that_2!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadProp3(globalThis)".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadProp3(globalThis)\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            400
        );
        expect_that_5!(
            Ptr::to(&mut TestWithIsolate::run_js_context(self, ctx, c"loadKeep()".p())),
            is_int32(123),
            Local<Value>,
            c"RunJS(ctx, \"loadKeep()\")",
            c"../../test/unittests/api/accessor-unittest.cc",
            401
        );
    }
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_cached_accessor_on_global_object_reconfigure_and_delete_test_test_info() {
    *ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CachedAccessorOnGlobalObjectReconfigureAndDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 296)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 296), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 296), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest>(TestFactoryImpl::<AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest>::new_accessor_test_cached_accessor_on_global_object_reconfigure_and_delete_test())).0).release().cast())
    };
}

impl AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub delete: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub set_up: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub tear_down: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub test_body: unsafe fn(*mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest),
    pub setup: unsafe fn(
        *mut AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_CACHED_ACCESSOR_ON_GLOBAL_OBJECT_RECONFIGURE_AND_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestCachedAccessorOnGlobalObjectReconfigureAndDeleteTestVtable {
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

/// Getter return value should be non-null to trigger lazy property paths.
pub unsafe fn getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    Ptr::to(&mut info.get_return_value()).set_local(
        Ptr::to(&mut String::new_from_utf8(info.get_isolate(), c"return value".p(), NewStringType::Normal, -1))
            .to_local_checked(),
    );
}

pub unsafe fn getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn string_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {}

pub unsafe fn string_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    string_getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub static SET_ACCESSOR_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn setter(name: Local<Name>, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) {
    *SET_ACCESSOR_CALL_COUNT.p().m() = (*SET_ACCESSOR_CALL_COUNT.p()).wrapping_add(1);
}

pub unsafe fn setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn empty_callback(info: Ptr<FunctionCallbackInfo<Value>>) {}

pub unsafe fn empty_callback_plain(p0: *const FunctionCallbackInfo<Value>) { empty_callback(Ptr::new(p0)) }

/// Re-declaration of non-configurable accessors should throw.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestRedeclareAccessorTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestRedeclareAccessorTest, base: TestWithContext);

impl AccessorTestRedeclareAccessorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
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
        let object_template = templ.instance_template();
        object_template.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            None,
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::new()),
            DONT_DELETE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let ctx = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::from_local(object_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Declare function.
        let code = TestWithIsolate::new_string(self, c"function foo() {};".p());
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx).is_empty();
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
}

pub static ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_redeclare_accessor_test_test_info() {
    *ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RedeclareAccessor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/accessor-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    430,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".p(),
                430,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/accessor-unittest.cc".p(),
                430,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAccessorTestRedeclareAccessorTest>(
                    TestFactoryImpl::<AccessorTestRedeclareAccessorTest>::new_accessor_test_redeclare_accessor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AccessorTestRedeclareAccessorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_VTABLE));
        // Re-declaration of non-configurable accessors should throw.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestRedeclareAccessorTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub delete: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub set_up: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub tear_down: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub test_body: unsafe fn(*mut AccessorTestRedeclareAccessorTest),
    pub setup: unsafe fn(*mut AccessorTestRedeclareAccessorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_REDECLARE_ACCESSOR_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestRedeclareAccessorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestRedeclareAccessorTestVtable {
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
pub struct NoopDelegate {
    pub base: DebugDelegate,
}

rt::derives!(NoopDelegate, base: DebugDelegate);

impl NoopDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DebugDelegate::new() };
        this.vptr = Ptr::new(rt::table!(NOOP_DELEGATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugDelegate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoopDelegateVtable {
    pub destroy: unsafe fn(*mut NoopDelegate),
    pub delete: unsafe fn(*mut NoopDelegate),
    pub script_compiled: unsafe fn(*mut NoopDelegate, usize, bool),
    pub break_program_requested: unsafe fn(*mut NoopDelegate, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut NoopDelegate, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut NoopDelegate, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut NoopDelegate, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut NoopDelegate, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut NoopDelegate, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut NoopDelegate, usize, i32, bool, usize),
}

pub static NOOP_DELEGATE_VTABLE: rt::Const<(rt::VTable<NoopDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NoopDelegateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        script_compiled: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).script_compiled(rt::same_bytes(p1), p2)
        },
        break_program_requested: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).break_program_requested(
                rt::same_bytes(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
            )
        },
        break_on_instrumentation: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).break_on_instrumentation(rt::same_bytes(p1), p2) as i32
        },
        exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).exception_thrown(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                ExceptionType::from_raw(p5),
            )
        },
        is_function_blackboxed: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).is_function_blackboxed(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        should_be_skipped: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).should_be_skipped(rt::same_bytes(p1), p2, p3)
        },
        should_enter_function: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).should_enter_function(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).breakpoint_condition_evaluated(
                rt::same_bytes(p1),
                p2,
                p3,
                rt::same_bytes(p4),
            )
        },
    },
},));

pub unsafe fn check_side_effect_free_accesses(
    isolate: Ptr<Isolate>,
    call_getter: Local<String>,
    call_setter: Local<String>,
) {
    let iterations_count_for_ic_progression: i32 = 20;
    let context = isolate.get_current_context();
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let mut delegate = NoopDelegate::new();
    i_isolate.debug().set_debug_delegate(delegate.p().cast());
    let mut func = Ptr::to(&mut Script::compile(context, call_getter, Ptr::null())).to_local_checked();
    // Check getter. Run enough number of times to ensure IC creates data handler.
    for _ in 0..iterations_count_for_ic_progression {
        rt::object!(try_catch = TryCatch::construct(isolate));
        check!(evaluate_global(isolate, call_getter, EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, true).is_empty(), c"EvaluateGlobal( isolate, call_getter, v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect, true) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        // Ensure that IC state progresses.
        check!(!func.run(context).is_empty(), c"!func->Run(context).IsEmpty()");
    }
    func = Ptr::to(&mut Script::compile(context, call_setter, Ptr::null())).to_local_checked();
    // Check setter. Run enough number of times to ensure IC creates data handler.
    for _ in 0..iterations_count_for_ic_progression {
        rt::object!(try_catch = TryCatch::construct(isolate));
        check!(evaluate_global(isolate, call_setter, EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, true).is_empty(), c"EvaluateGlobal( isolate, call_setter, v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect, true) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        // Ensure that IC state progresses.
        check!(!func.run(context).is_empty(), c"!func->Run(context).IsEmpty()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorsWithSideEffectsTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestAccessorsWithSideEffectsTest, base: TestWithContext);

impl AccessorTestAccessorsWithSideEffectsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        let templ_with_sideffect = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            Some(empty_callback_plain),
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let templ_no_sideffect = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            Some(empty_callback_plain),
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasNoSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        // Install non-native properties with side effects
        obj.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"get".p())),
            Ptr::to(&mut templ_with_sideffect.get_function(self.context())).to_local_checked(),
            Local::new(),
            NONE,
        );
        obj.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"set".p())),
            Ptr::to(&mut templ_no_sideffect.get_function(self.context())).to_local_checked(),
            Ptr::to(&mut templ_with_sideffect.get_function(self.context())).to_local_checked(),
            NONE,
        );
        TestWithIsolate::run_js(
            self,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".p(),
        );
        check_side_effect_free_accesses(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"callGetter()".p()),
            TestWithIsolate::new_string(self, c"callSetter()".p()),
        );
    }
}

pub static ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessorsWithSideEffects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 496)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 496), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 496), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestAccessorsWithSideEffectsTest>(TestFactoryImpl::<AccessorTestAccessorsWithSideEffectsTest>::new_accessor_test_accessors_with_side_effects_test())).0).release().cast())
    };
}

impl AccessorTestAccessorsWithSideEffectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorsWithSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub delete: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub set_up: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub tear_down: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub test_body: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest),
    pub setup: unsafe fn(*mut AccessorTestAccessorsWithSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestAccessorsWithSideEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestAccessorsWithSideEffectsTestVtable {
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
pub struct AccessorTestTemplateAccessorsWithSideEffectsTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestTemplateAccessorsWithSideEffectsTest, base: TestWithContext);

impl AccessorTestTemplateAccessorsWithSideEffectsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ_with_sideffect = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            Some(empty_callback_plain),
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let templ_no_sideffect = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            Some(empty_callback_plain),
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasNoSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        templ.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"get".p())),
            templ_with_sideffect,
            Local::new(),
            NONE,
        );
        templ.set_accessor_property(
            Local::from_local(TestWithIsolate::new_string(self, c"set".p())),
            templ_no_sideffect,
            templ_with_sideffect,
            NONE,
        );
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        TestWithIsolate::run_js(
            self,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".p(),
        );
        check_side_effect_free_accesses(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"callGetter()".p()),
            TestWithIsolate::new_string(self, c"callSetter()".p()),
        );
    }
}

pub static ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_template_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TemplateAccessorsWithSideEffects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 537)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 537), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 537), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestTemplateAccessorsWithSideEffectsTest>(TestFactoryImpl::<AccessorTestTemplateAccessorsWithSideEffectsTest>::new_accessor_test_template_accessors_with_side_effects_test())).0).release().cast())
    };
}

impl AccessorTestTemplateAccessorsWithSideEffectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestTemplateAccessorsWithSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub delete: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub set_up: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub tear_down: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub test_body: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest),
    pub setup: unsafe fn(*mut AccessorTestTemplateAccessorsWithSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_TEMPLATE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestTemplateAccessorsWithSideEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestTemplateAccessorsWithSideEffectsTestVtable {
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
pub struct AccessorTestNativeTemplateAccessorWithSideEffectsTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestNativeTemplateAccessorWithSideEffectsTest, base: TestWithContext);

impl AccessorTestNativeTemplateAccessorWithSideEffectsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        templ.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"get".p())),
            Some(getter_plain),
            None,
            Local::<Data>::from_local_value(Local::new()),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        templ.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"set".p())),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        TestWithIsolate::run_js(
            self,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".p(),
        );
        check_side_effect_free_accesses(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"callGetter()".p()),
            TestWithIsolate::new_string(self, c"callSetter()".p()),
        );
    }
}

pub static ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_native_template_accessor_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeTemplateAccessorWithSideEffects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 569)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 569), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 569), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestNativeTemplateAccessorWithSideEffectsTest>(TestFactoryImpl::<AccessorTestNativeTemplateAccessorWithSideEffectsTest>::new_accessor_test_native_template_accessor_with_side_effects_test())).0).release().cast())
    };
}

impl AccessorTestNativeTemplateAccessorWithSideEffectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestNativeTemplateAccessorWithSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub delete: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub set_up: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub tear_down: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub test_body: unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest),
    pub setup:
        unsafe fn(*mut AccessorTestNativeTemplateAccessorWithSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_NATIVE_TEMPLATE_ACCESSOR_WITH_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestNativeTemplateAccessorWithSideEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestNativeTemplateAccessorWithSideEffectsTestVtable {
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
pub struct AccessorTestNativeAccessorsWithSideEffectsTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestNativeAccessorsWithSideEffectsTest, base: TestWithContext);

impl AccessorTestNativeAccessorsWithSideEffectsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        // Install native data property with side effects.
        obj.set_native_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"get".p())),
            Some(getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        )
        .to_checked();
        obj.set_native_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"set".p())),
            Some(getter_plain),
            Some(setter_plain),
            Local::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        )
        .to_checked();
        TestWithIsolate::run_js(
            self,
            c"function callGetter() { obj.get; }function callSetter() { obj.set = 123; }".p(),
        );
        check_side_effect_free_accesses(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"callGetter()".p()),
            TestWithIsolate::new_string(self, c"callSetter()".p()),
        );
    }
}

pub static ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_native_accessors_with_side_effects_test_test_info() {
    *ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeAccessorsWithSideEffects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 595)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 595), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 595), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestNativeAccessorsWithSideEffectsTest>(TestFactoryImpl::<AccessorTestNativeAccessorsWithSideEffectsTest>::new_accessor_test_native_accessors_with_side_effects_test())).0).release().cast())
    };
}

impl AccessorTestNativeAccessorsWithSideEffectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestNativeAccessorsWithSideEffectsTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub delete: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub set_up: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub tear_down: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub test_body: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest),
    pub setup: unsafe fn(*mut AccessorTestNativeAccessorsWithSideEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_NATIVE_ACCESSORS_WITH_SIDE_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestNativeAccessorsWithSideEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestNativeAccessorsWithSideEffectsTestVtable {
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

/// Accessors can be allowlisted as side-effect-free via set_native_data_property.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetHasNoSideEffectTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestAccessorSetHasNoSideEffectTest, base: TestWithContext);

impl AccessorTestAccessorSetHasNoSideEffectTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        obj.set_native_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        )
        .to_checked();
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        obj.set_native_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        )
        .to_checked();
        Ptr::to(&mut evaluate_global(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"obj.foo".p()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ))
        .to_local_checked();
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check_ne!(1, Ptr::to(&mut Ptr::to(&mut evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::Default, false)).to_local_checked().int32_value(self.context())).from_just_move(), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
        check_eq!(0, *SET_ACCESSOR_CALL_COUNT.p(), c"0 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessorSetHasNoSideEffect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 621)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 621), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 621), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestAccessorSetHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestAccessorSetHasNoSideEffectTest>::new_accessor_test_accessor_set_has_no_side_effect_test())).0).release().cast())
    };
}

impl AccessorTestAccessorSetHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_VTABLE));
        // Accessors can be allowlisted as side-effect-free via set_native_data_property.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest),
    pub setup: unsafe fn(*mut AccessorTestAccessorSetHasNoSideEffectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_ACCESSOR_SET_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestAccessorSetHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestAccessorSetHasNoSideEffectTestVtable {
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

/// Set accessors can be allowlisted as side-effect-free via
/// set_native_data_property.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test, base: TestWithContext);

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        obj.set_native_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            Some(setter_plain),
            Local::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffectToReceiver,
        )
        .to_checked();
        check!(Ptr::to(&mut Ptr::to(&mut evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false)).to_local_checked().equals(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"return value".p())))).from_just_move(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .ToLocalChecked() ->Equals(context(), NewString(\"return value\")) .FromJust()");
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check_eq!(0, *SET_ACCESSOR_CALL_COUNT.p(), c"0 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_set_native_data_property_set_side_effect_receiver_check1_test_test_info() {
    *ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetNativeDataPropertySetSideEffectReceiverCheck1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 663)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 663), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 663), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test>(TestFactoryImpl::<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test>::new_accessor_test_set_native_data_property_set_side_effect_receiver_check1_test())).0).release().cast())
    };
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_VTABLE));
        // Set accessors can be allowlisted as side-effect-free via
        // set_native_data_property.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1TestVtable {
    pub destroy: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub delete: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub set_up: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub tear_down: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub test_body: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test),
    pub setup: unsafe fn(
        *mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK1_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck1TestVtable {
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

pub unsafe fn construct_callback(info: Ptr<FunctionCallbackInfo<Value>>) {}

pub unsafe fn construct_callback_plain(p0: *const FunctionCallbackInfo<Value>) { construct_callback(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test, base: TestWithContext);

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            Some(construct_callback_plain),
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasNoSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        templ.instance_template().set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"bar".p())),
            Some(getter_plain),
            Some(setter_plain),
            Local::<Data>::from_local_value(Local::new()),
            NONE,
            SideEffectType::HasSideEffectToReceiver,
            SideEffectType::HasSideEffectToReceiver,
        );
        check!(Ptr::to(&mut self.context().global().set(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"f".p())), Local::from_local_function(Ptr::to(&mut templ.get_function(self.context())).to_local_checked()))).from_just_move(), c"context() ->Global() ->Set(context(), NewString(\"f\"), templ->GetFunction(context()).ToLocalChecked()) .FromJust()");
        check!(Ptr::to(&mut Ptr::to(&mut evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"new f().bar".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false)).to_local_checked().equals(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"return value".p())))).from_just_move(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"new f().bar\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .ToLocalChecked() ->Equals(context(), NewString(\"return value\")) .FromJust()");
        Ptr::to(&mut evaluate_global(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"new f().bar = 1".p()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ))
        .to_local_checked();
        check_eq!(1, *SET_ACCESSOR_CALL_COUNT.p(), c"1 == set_accessor_call_count");
    }
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_set_native_data_property_set_side_effect_receiver_check2_test_test_info() {
    *ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetNativeDataPropertySetSideEffectReceiverCheck2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 696)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 696), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 696), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test>(TestFactoryImpl::<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test>::new_accessor_test_set_native_data_property_set_side_effect_receiver_check2_test())).0).release().cast())
    };
}

impl AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2TestVtable {
    pub destroy: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub delete: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub set_up: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub tear_down: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub test_body: unsafe fn(*mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test),
    pub setup: unsafe fn(
        *mut AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_SET_NATIVE_DATA_PROPERTY_SET_SIDE_EFFECT_RECEIVER_CHECK2_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestSetNativeDataPropertySetSideEffectReceiverCheck2TestVtable {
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

/// Accessors can be allowlisted as side-effect-free via set_native_data_property.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest, base: TestWithContext);

impl AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        obj.set_native_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        )
        .to_checked();
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        obj.set_native_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            None,
            Local::<Data>::from_local_value(Local::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        )
        .to_checked();
        Ptr::to(&mut evaluate_global(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"obj.foo".p()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ))
        .to_local_checked();
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check_ne!(1, Ptr::to(&mut Ptr::to(&mut evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::Default, false)).to_local_checked().int32_value(self.context())).from_just_move(), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_native_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessorSetNativeDataPropertyHasNoSideEffect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 730)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 730), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 730), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest>::new_accessor_test_accessor_set_native_data_property_has_no_side_effect_test())).0).release().cast())
    };
}

impl AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE));
        // Accessors can be allowlisted as side-effect-free via set_native_data_property.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_ACCESSOR_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestAccessorSetNativeDataPropertyHasNoSideEffectTestVtable {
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

/// Accessors can be allowlisted as side-effect-free via set_lazy_data_property.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest, base: TestWithContext);

impl AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        obj.set_lazy_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        )
        .to_checked();
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        obj.set_lazy_data_property(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            Local::<Data>::from_local_value(Local::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        )
        .to_checked();
        Ptr::to(&mut evaluate_global(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"obj.foo".p()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ))
        .to_local_checked();
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check_ne!(1, Ptr::to(&mut Ptr::to(&mut evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::Default, false)).to_local_checked().int32_value(self.context())).from_just_move(), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_accessor_set_lazy_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessorSetLazyDataPropertyHasNoSideEffect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 770)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 770), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 770), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest>::new_accessor_test_accessor_set_lazy_data_property_has_no_side_effect_test())).0).release().cast())
    };
}

impl AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE));
        // Accessors can be allowlisted as side-effect-free via set_lazy_data_property.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_ACCESSOR_SET_LAZY_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestAccessorSetLazyDataPropertyHasNoSideEffectTestVtable {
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
pub struct AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest, base: TestWithContext);

impl AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        templ.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(string_getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        templ.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"foo2".p())),
            Some(string_getter_plain),
            None,
            Local::<Data>::from_local_value(Local::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Ptr::to(&mut evaluate_global(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"obj.foo2".p()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ))
        .to_local_checked();
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo2 = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check_ne!(1, Ptr::to(&mut Ptr::to(&mut evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo2".p()), EvaluateGlobalMode::Default, false)).to_local_checked().int32_value(self.context())).from_just_move(), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_native_data_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectTemplateSetNativeDataPropertyHasNoSideEffect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 809)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 809), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 809), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest>::new_accessor_test_object_template_set_native_data_property_has_no_side_effect_test())).0).release().cast())
    };
}

impl AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_DATA_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestObjectTemplateSetNativeDataPropertyHasNoSideEffectTestVtable {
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
pub struct AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest, base: TestWithContext);

impl AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        templ.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        templ.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"foo2".p())),
            Some(getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Ptr::to(&mut evaluate_global(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"obj.foo2".p()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ))
        .to_local_checked();
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo2 = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check_ne!(1, Ptr::to(&mut Ptr::to(&mut evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo2".p()), EvaluateGlobalMode::Default, false)).to_local_checked().int32_value(self.context())).from_just_move(), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_native_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectTemplateSetNativePropertyHasNoSideEffect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 847)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 847), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 847), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest>::new_accessor_test_object_template_set_native_property_has_no_side_effect_test())).0).release().cast())
    };
}

impl AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_NATIVE_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestObjectTemplateSetNativePropertyHasNoSideEffectTestVtable {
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
pub struct AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest, base: TestWithContext);

impl AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let i_isolate = TestWithIsolate::isolate(self).cast::<isolate::Isolate>();
        let mut delegate = NoopDelegate::new();
        i_isolate.debug().set_debug_delegate(delegate.p().cast());
        let templ = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        templ.set_lazy_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(getter_plain),
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        templ.set_lazy_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"foo2".p())),
            Some(getter_plain),
            Local::<Data>::from_local_value(Local::new()),
            NONE,
            SideEffectType::HasNoSideEffect,
            SideEffectType::HasSideEffect,
        );
        let obj = Ptr::to(&mut templ.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"obj".p())),
                Local::from_local_object(obj)
            ))
            .from_just_move(),
            c"context()->Global()->Set(context(), NewString(\"obj\"), obj).FromJust()"
        );
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        Ptr::to(&mut evaluate_global(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"obj.foo2".p()),
            EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
            false,
        ))
        .to_local_checked();
        // Check that setter is not allowlisted.
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo2 = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate(), NewString(\"obj.foo2 = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check_ne!(1, Ptr::to(&mut Ptr::to(&mut evaluate_global(TestWithIsolate::isolate(self), TestWithIsolate::new_string(self, c"obj.foo2".p()), EvaluateGlobalMode::Default, false)).to_local_checked().int32_value(self.context())).from_just_move(), c"1 != v8::debug::EvaluateGlobal(isolate(), NewString(\"obj.foo2\"), v8::debug::EvaluateGlobalMode::kDefault) .ToLocalChecked() ->Int32Value(context()) .FromJust()");
    }
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_object_template_set_lazy_property_has_no_side_effect_test_test_info() {
    *ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectTemplateSetLazyPropertyHasNoSideEffect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 885)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 885), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 885), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest>(TestFactoryImpl::<AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest>::new_accessor_test_object_template_set_lazy_property_has_no_side_effect_test())).0).release().cast())
    };
}

impl AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub delete: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub set_up: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub tear_down: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub test_body: unsafe fn(*mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest),
    pub setup: unsafe fn(
        *mut AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_OBJECT_TEMPLATE_SET_LAZY_PROPERTY_HAS_NO_SIDE_EFFECT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestObjectTemplateSetLazyPropertyHasNoSideEffectTestVtable {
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

pub unsafe fn function_native_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    function_native_getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn function_native_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    info.get_isolate().throw_error_string(
        Ptr::to(&mut String::new_from_utf8(
            info.get_isolate(),
            c"side effect in getter".p(),
            NewStringType::Normal,
            -1,
        ))
        .to_local_checked(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestBindFunctionTemplateSetNativeDataPropertyTest {
    pub base: TestWithContext,
}

rt::derives!(AccessorTestBindFunctionTemplateSetNativeDataPropertyTest, base: TestWithContext);

impl AccessorTestBindFunctionTemplateSetNativeDataPropertyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Check that getter is called on Function.prototype.bind.
        {
            let templ = FunctionTemplate::make(
                TestWithIsolate::isolate(self),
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
            templ.set_native_data_property(
                Local::from_local(TestWithIsolate::new_string(self, c"name".p())),
                Some(function_native_getter_plain),
                None,
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            let func = Ptr::to(&mut templ.get_function(self.context())).to_local_checked();
            check!(
                Ptr::to(&mut self.context().global().set(
                    self.context(),
                    Local::from_local(TestWithIsolate::new_string(self, c"func".p())),
                    Local::from_local_function(func)
                ))
                .from_just_move(),
                c"context() ->Global() ->Set(context(), NewString(\"func\"), func) .FromJust()"
            );
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(
                TestWithIsolate::try_run_js(self, c"func.bind()".p()).is_empty(),
                c"TryRunJS(\"func.bind()\").IsEmpty()"
            );
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        }
        // Check that getter is called on Function.prototype.bind.
        let templ = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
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
        templ.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"length".p())),
            Some(function_native_getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let func = Ptr::to(&mut templ.get_function(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"func".p())),
                Local::from_local_function(func)
            ))
            .from_just_move(),
            c"context() ->Global() ->Set(context(), NewString(\"func\"), func) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(
            TestWithIsolate::try_run_js(self, c"func.bind()".p()).is_empty(),
            c"TryRunJS(\"func.bind()\").IsEmpty()"
        );
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
}

pub static ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_accessor_test_bind_function_template_set_native_data_property_test_test_info() {
    *ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BindFunctionTemplateSetNativeDataProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 932)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 932), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 932), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestBindFunctionTemplateSetNativeDataPropertyTest>(TestFactoryImpl::<AccessorTestBindFunctionTemplateSetNativeDataPropertyTest>::new_accessor_test_bind_function_template_set_native_data_property_test())).0).release().cast())
    };
}

impl AccessorTestBindFunctionTemplateSetNativeDataPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestBindFunctionTemplateSetNativeDataPropertyTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub delete: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub set_up: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub tear_down: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub test_body: unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest),
    pub setup:
        unsafe fn(*mut AccessorTestBindFunctionTemplateSetNativeDataPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_BIND_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestBindFunctionTemplateSetNativeDataPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestBindFunctionTemplateSetNativeDataPropertyTestVtable {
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

pub unsafe fn test_host_create_shadow_realm_context_callback(initiator_context: Local<Context>) -> MaybeLocal<Context> {
    let isolate = Isolate::get_current();
    let global_constructor = FunctionTemplate::make(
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
    let global_template = global_constructor.instance_template();
    // Check that getter is called on Function.prototype.bind.
    global_template.set_native_data_property(
        Local::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"func1".p(), NewStringType::Normal, -1)).to_local_checked(),
        ),
        Some(|property: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(property);
            let info = Ptr::new(info);
            let isolate = info.get_isolate();
            let templ = FunctionTemplate::make(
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
            templ.set_native_data_property(
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(isolate, c"name".p(), NewStringType::Normal, -1))
                        .to_local_checked(),
                ),
                Some(function_native_getter_plain),
                None,
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            Ptr::to(&mut info.get_return_value())
                .set_local(Ptr::to(&mut templ.get_function(isolate.get_current_context())).to_local_checked());
        }),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    // Check that getter is called on Function.prototype.bind.
    global_template.set_native_data_property(
        Local::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"func2".p(), NewStringType::Normal, -1)).to_local_checked(),
        ),
        Some(|property: usize, info: *const PropertyCallbackInfo<Value>| {
            rt::same_bytes::<_, Local<Name>>(property);
            let info = Ptr::new(info);
            let isolate = info.get_isolate();
            let templ = FunctionTemplate::make(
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
            templ.set_native_data_property(
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(isolate, c"length".p(), NewStringType::Normal, -1))
                        .to_local_checked(),
                ),
                Some(function_native_getter_plain),
                None,
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            Ptr::to(&mut info.get_return_value())
                .set_local(Ptr::to(&mut templ.get_function(isolate.get_current_context())).to_local_checked());
        }),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    MaybeLocal::from_local(Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::from_local(global_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    ))
}

pub unsafe fn test_host_create_shadow_realm_context_callback_plain(p0: usize) -> MaybeLocal<Context> {
    test_host_create_shadow_realm_context_callback(rt::same_bytes(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    pub base: TestShadowRealmWithContext,
}

rt::derives!(AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest, base: TestShadowRealmWithContext);

impl AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    pub unsafe fn test_body(&self) {
        check_3!(V8_FLAGS.harmony_shadow_realm, c"i::v8_flags.harmony_shadow_realm");
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::isolate(self)
        .set_host_create_shadow_realm_context_callback(Some(test_host_create_shadow_realm_context_callback_plain));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::isolate(self)));
        // Check that getter is called on WrappedFunctionCreate.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixin::<
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                        { CountersMode::NoCounters as u32 },
                    >,
                >::isolate(self))
            );
            check!(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                        { CountersMode::NoCounters as u32 },
                    >,
                >::try_run_js(self, c"new ShadowRealm().evaluate('globalThis.func1')".p())
                .is_empty(),
                c"TryRunJS(\"new ShadowRealm().evaluate('globalThis.func1')\").IsEmpty()"
            );
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            rt::scoped!(
                string,
                message = {
                    rt::object!(
                        t = Utf8Value::construct(
                            WithIsolateScopeMixin::<
                                WithIsolateMixin<
                                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                                    { CountersMode::NoCounters as u32 },
                                >,
                            >::isolate(self),
                            try_catch.exception()
                        )
                    );
                    string::with_value((*t).deref_mut(), rt::zeroed!(allocator<i8>))
                }
            );
            let _cmp = cmp_eq_impl_string_2(
                message.p(),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"TypeError: Cannot wrap target callable (Error: side effect in getter)".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"message == std::string(\"TypeError: Cannot wrap target callable \" \"(Error: side effect in getter)\")");
        }
        // Check that getter is called on WrappedFunctionCreate.
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            >::isolate(self))
        );
        check!(
            WithIsolateScopeMixin::<
                WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            >::try_run_js(self, c"new ShadowRealm().evaluate('globalThis.func2')".p())
            .is_empty(),
            c"TryRunJS(\"new ShadowRealm().evaluate('globalThis.func2')\").IsEmpty()"
        );
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        rt::scoped!(
            string,
            message = {
                rt::object!(
                    t = Utf8Value::construct(
                        WithIsolateScopeMixin::<
                            WithIsolateMixin<
                                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                                { CountersMode::NoCounters as u32 },
                            >,
                        >::isolate(self),
                        try_catch.exception()
                    )
                );
                string::with_value((*t).deref_mut(), rt::zeroed!(allocator<i8>))
            }
        );
        let _cmp = cmp_eq_impl_string_2(
            message.p(),
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"TypeError: Cannot wrap target callable (Error: side effect in getter)".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"message == std::string(\"TypeError: Cannot wrap target callable \" \"(Error: side effect in getter)\")"
        );
    }
}

pub static ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_accessor_test_with_shadow_realm_wrap_function_template_set_native_data_property_test_test_info() {
    *ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessorTestWithShadowRealm".p(), rt::zeroed!(allocator<i8>))).0), c"WrapFunctionTemplateSetNativeDataProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/accessor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1013)).0), get_type_id_test_shadow_realm_with_context(), SuiteApiResolver::<TestShadowRealmWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 1013), SuiteApiResolver::<TestShadowRealmWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/accessor-unittest.cc".p(), 1013), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest>(TestFactoryImpl::<AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest>::new_accessor_test_with_shadow_realm_wrap_function_template_set_native_data_property_test())).0).release().cast())
    };
}

impl AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestShadowRealmWithContext::construct_test(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestShadowRealmWithContext::destroy_test(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTestVtable {
    pub destroy: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub delete: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub set_up: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub tear_down: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub test_body: unsafe fn(*mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest),
    pub setup: unsafe fn(
        *mut AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESSOR_TEST_WITH_SHADOW_REALM_WRAP_FUNCTION_TEMPLATE_SET_NATIVE_DATA_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessorTestWithShadowRealmWrapFunctionTemplateSetNativeDataPropertyTestVtable {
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
