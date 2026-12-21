// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/access-check-unittest.cc

use std::ptr;
use crate::include::v8_callbacks::AccessType;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{DONT_DELETE, NONE, Object, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, String};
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
    UniquePtrAccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest,
    UniquePtrAccessCheckTestAccessCheckWithInterceptorTest,
    UniquePtrAccessCheckTestCallFunctionWithRemoteContextReceiverTest,
    UniquePtrAccessCheckTestGetOwnPropertyDescriptorTest, UniquePtrAccessCheckTestNewRemoteContextTest,
    UniquePtrAccessCheckTestNewRemoteInstanceTest,
    UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest,
    UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::debug::debug::BreakPointKind;
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, handle};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::is_js_function_heap_object;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_access_check_test, get_type_id_access_regression_test,
};
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::testing::gmock_support::{is_int32, is_string};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{expect_that_2, expect_that_5};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2, expect_true, expect_true_2, fail,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static G_CROSS_CONTEXT_INT: rt::Global<i32> = rt::Global::new(0);

pub static G_EXPECT_INTERCEPTOR_CALL: rt::Global<bool> = rt::Global::new(false);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTest {
    pub base: TestWithIsolate,
}

rt::derives!(AccessCheckTest, base: TestWithIsolate);

impl AccessCheckTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ACCESS_CHECK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn check_can_run_script_in_context(&self, context: Local<Context>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context_scope = ContextScope::construct(context));
        *G_EXPECT_INTERCEPTOR_CALL.p().m() = false;
        *G_CROSS_CONTEXT_INT.p().m() = 0;
        // Running script in this context should work.
        self.run_js(c"this.foo = 42; this[23] = true;".p());
        self.run_js(c"this.cross_context_int = 23".p());
        check_eq!(*G_CROSS_CONTEXT_INT.p(), 23, c"g_cross_context_int == 23");
        expect_that_5!(
            Ptr::to(&mut self.run_js(c"this.cross_context_int".p())),
            is_int32(23),
            Local<Value>,
            c"RunJS(\"this.cross_context_int\")",
            c"../../test/unittests/api/access-check-unittest.cc",
            39
        );
    }

    #[inline]
    pub unsafe fn check_cross_context_access(&self, accessing_context: Local<Context>, accessed_object: Local<Object>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        Ptr::to(&mut accessing_context.global().set(
            accessing_context,
            Local::from_local(self.new_string(c"other".p())),
            Local::from_local_object(accessed_object),
        ))
        .from_just_move();
        rt::object!(context_scope = ContextScope::construct(accessing_context));
        *G_EXPECT_INTERCEPTOR_CALL.p().m() = false;
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            check!(accessed_object.set_native_data_property(accessing_context, Local::from_local(self.new_string(c"foo".p())), Some(|_: usize, _: *const PropertyCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 57);
            }), None, Local::new(), NONE, SideEffectType::HasSideEffect, SideEffectType::HasSideEffect).is_nothing(), c"accessed_object ->SetNativeDataProperty( accessing_context, NewString(\"foo\"), [](Local<Name>, const PropertyCallbackInfo<Value>&) { FAIL(); }) .IsNothing()");
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        }
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            check!(accessed_object.set_lazy_data_property(accessing_context, Local::from_local(self.new_string(c"foo".p())), Some(|_: usize, _: *const PropertyCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 68);
            }), Local::new(), NONE, SideEffectType::HasSideEffect, SideEffectType::HasSideEffect).is_nothing(), c"accessed_object ->SetLazyDataProperty( accessing_context, NewString(\"foo\"), [](Local<Name>, const PropertyCallbackInfo<Value>&) { FAIL(); }) .IsNothing()");
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        }
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            check!(accessed_object.create_data_property(accessing_context, Local::from_local(self.new_string(c"foo".p())), Local::from_local_integer(Integer::make(self.isolate(), 42))).is_nothing(), c"accessed_object ->CreateDataProperty(accessing_context, NewString(\"foo\"), v8::Integer::New(isolate(), 42)) .IsNothing()");
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        }
        *G_EXPECT_INTERCEPTOR_CALL.p().m() = true;
        *G_CROSS_CONTEXT_INT.p().m() = 23;
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            check!(self.try_run_js(c"this.other.foo".p()).is_empty(), c"TryRunJS(\"this.other.foo\").IsEmpty()");
        }
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            check!(self.try_run_js(c"this.other[23]".p()).is_empty(), c"TryRunJS(\"this.other[23]\").IsEmpty()");
        }
        // Intercepted properties are accessible, however.
        expect_that_2!(
            Ptr::to(&mut self.run_js(c"this.other.cross_context_int".p())),
            is_int32(23),
            Local<Value>,
            c"RunJS(\"this.other.cross_context_int\")",
            c"../../test/unittests/api/access-check-unittest.cc",
            95
        );
        self.run_js(c"this.other.cross_context_int = 42".p());
        expect_that_2!(
            Ptr::to(&mut self.run_js(c"this.other[7]".p())),
            is_int32(42),
            Local<Value>,
            c"RunJS(\"this.other[7]\")",
            c"../../test/unittests/api/access-check-unittest.cc",
            97
        );
        expect_that_5!(
            Ptr::to(&mut self.run_js(c"JSON.stringify(Object.getOwnPropertyNames(this.other))".p())),
            is_string(c"[\"7\",\"cross_context_int\"]".p()),
            Local<Value>,
            c"RunJS(\"JSON.stringify(Object.getOwnPropertyNames(this.other))\")",
            c"../../test/unittests/api/access-check-unittest.cc",
            99
        );
    }

    #[inline]
    pub unsafe fn check_cross_context_access_with_exception(
        &self,
        accessing_context: Local<Context>,
        accessed_object: Local<Object>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        Ptr::to(&mut accessing_context.global().set(
            accessing_context,
            Local::from_local(self.new_string(c"other".p())),
            Local::from_local_object(accessed_object),
        ))
        .from_just_move();
        rt::object!(context_scope = ContextScope::construct(accessing_context));
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            self.try_run_js(c"this.other.should_throw".p());
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            check!(try_catch.exception().is_string(), c"try_catch.Exception()->IsString()");
            check!(
                Ptr::to(&mut self.new_string(c"exception".p()).equals(accessing_context, try_catch.exception()))
                    .from_just_move(),
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            self.try_run_js(c"this.other.should_throw = 8".p());
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            check!(try_catch.exception().is_string(), c"try_catch.Exception()->IsString()");
            check!(
                Ptr::to(&mut self.new_string(c"exception".p()).equals(accessing_context, try_catch.exception()))
                    .from_just_move(),
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            self.try_run_js(c"this.other[42]".p());
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            check!(try_catch.exception().is_string(), c"try_catch.Exception()->IsString()");
            check!(
                Ptr::to(&mut self.new_string(c"exception".p()).equals(accessing_context, try_catch.exception()))
                    .from_just_move(),
                c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
            );
        }
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        self.try_run_js(c"this.other[42] = 8".p());
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(try_catch.exception().is_string(), c"try_catch.Exception()->IsString()");
        check!(
            Ptr::to(&mut self.new_string(c"exception".p()).equals(accessing_context, try_catch.exception()))
                .from_just_move(),
            c"NewString(\"exception\") ->Equals(accessing_context, try_catch.Exception()) .FromJust()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTest),
    pub delete: unsafe fn(*mut AccessCheckTest),
    pub set_up: unsafe fn(*mut AccessCheckTest),
    pub tear_down: unsafe fn(*mut AccessCheckTest),
    pub test_body: unsafe fn(*mut AccessCheckTest),
    pub setup: unsafe fn(*mut AccessCheckTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_VTABLE: rt::Const<(rt::VTable<AccessCheckTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessCheckTestVtable {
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

#[inline]
pub unsafe fn v8_str(x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), x, NewStringType::Normal, -1)).to_local_checked()
}

#[inline]
pub unsafe fn v8_str_isolate(isolate: Ptr<Isolate>, x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1)).to_local_checked()
}

pub unsafe fn access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    false
}

pub unsafe fn access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn compile_run(isolate: Ptr<Isolate>, source: Ptr<i8>) -> MaybeLocal<Value> {
    let source_string = v8_str_isolate(isolate, source);
    let context = isolate.get_current_context();
    let script = Ptr::to(&mut Script::compile(context, source_string, Ptr::null())).to_local_checked();
    script.run(context)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestGetOwnPropertyDescriptorTest {
    pub base: AccessCheckTest,
}

rt::derives!(AccessCheckTestGetOwnPropertyDescriptorTest, base: AccessCheckTest);

impl AccessCheckTestGetOwnPropertyDescriptorTest {
    pub unsafe fn test_body(&self) {
        self.isolate().set_failed_access_check_callback_function(Some(|host: usize, type_: u32, data: usize| {
            rt::same_bytes::<_, Local<Object>>(host);
            AccessType::from_raw(type_);
            rt::same_bytes::<_, Local<Value>>(data);
        }));
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_access_check_callback(Some(access_check_plain), Local::new());
        let getter_template = FunctionTemplate::make(
            self.isolate(),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 185);
            }),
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
        getter_template.set_accept_any_receiver(false);
        let setter_template = FunctionTemplate::make(
            self.isolate(),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 188);
            }),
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
        setter_template.set_accept_any_receiver(false);
        global_template.set_accessor_property(
            Local::from_local(self.new_string(c"property".p())),
            getter_template,
            setter_template,
            NONE,
        );
        let target_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let accessing_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        Ptr::to(&mut accessing_context.global().set(
            accessing_context,
            Local::from_local(self.new_string(c"other".p())),
            Local::from_local_object(target_context.global()),
        ))
        .from_just_move();
        rt::object!(context_scope = ContextScope::construct(accessing_context));
        let no_access_str = self.new_string(c"no access".p());
        let mut result = Ptr::to(&mut compile_run(self.isolate(), c"var m = null; try {  Object.getOwnPropertyDescriptor(this, 'property')      .get.call(other);} catch(e) {  m = e.message;};m".p())).to_local_checked();
        expect_true!(
            Ptr::to(&mut no_access_str.equals(accessing_context, result)).from_just_move(),
            c"../../test/unittests/api/access-check-unittest.cc",
            c"no_access_str->Equals(accessing_context, result).FromJust()",
            215
        );
        result = Ptr::to(&mut compile_run(self.isolate(), c"var m = null; try {  Object.getOwnPropertyDescriptor(this, 'property')      .set.call(other, 42);} catch(e) {  m = e.message;};m".p())).to_local_checked();
        expect_true_2!(
            Ptr::to(&mut no_access_str.equals(accessing_context, result)).from_just_move(),
            c"../../test/unittests/api/access-check-unittest.cc",
            c"no_access_str->Equals(accessing_context, result).FromJust()",
            227
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessCheckTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetOwnPropertyDescriptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/access-check-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 177)).0), get_type_id_access_check_test(), SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 177), SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 177), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessCheckTestGetOwnPropertyDescriptorTest>(TestFactoryImpl::<AccessCheckTestGetOwnPropertyDescriptorTest>::new_access_check_test_get_own_property_descriptor_test())).0).release().cast())
    };
}

impl AccessCheckTestGetOwnPropertyDescriptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessCheckTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESS_CHECK_TEST_GET_OWN_PROPERTY_DESCRIPTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessCheckTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestGetOwnPropertyDescriptorTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub delete: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub set_up: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub test_body: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest),
    pub setup: unsafe fn(*mut AccessCheckTestGetOwnPropertyDescriptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_GET_OWN_PROPERTY_DESCRIPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestGetOwnPropertyDescriptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessCheckTestGetOwnPropertyDescriptorTestVtable {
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
pub struct AccessRegressionTest {
    pub base: AccessCheckTest,
}

rt::derives!(AccessRegressionTest, base: AccessCheckTest);

impl AccessRegressionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessCheckTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ACCESS_REGRESSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessCheckTest::destroy(self); }

    #[inline]
    pub unsafe fn retrieve_function_from(&self, context: Local<Context>, script: Ptr<i8>) -> DirectHandle<JSFunction> {
        rt::object!(context_scope = ContextScope::construct(context));
        let getter = Ptr::to(&mut compile_run(self.isolate(), script)).to_local_checked();
        expect_true!(
            getter.is_function(),
            c"../../test/unittests/api/access-check-unittest.cc",
            c"getter->IsFunction()",
            236
        );
        let r = Utils::open_direct_handle_function(Local::<Function>::cast(getter).deref());
        expect_true!(
            is_js_function_heap_object(r.deref().base),
            c"../../test/unittests/api/access-check-unittest.cc",
            c"IsJSFunction(*r)",
            240
        );
        cast::<JSFunction, JSReceiver, _, _>(r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestVtable {
    pub destroy: unsafe fn(*mut AccessRegressionTest),
    pub delete: unsafe fn(*mut AccessRegressionTest),
    pub set_up: unsafe fn(*mut AccessRegressionTest),
    pub tear_down: unsafe fn(*mut AccessRegressionTest),
    pub test_body: unsafe fn(*mut AccessRegressionTest),
    pub setup: unsafe fn(*mut AccessRegressionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_REGRESSION_TEST_VTABLE: rt::Const<(rt::VTable<AccessRegressionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AccessRegressionTestVtable {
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
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest {
    pub base: AccessRegressionTest,
}

rt::derives!(AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest, base: AccessRegressionTest);

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest {
    pub unsafe fn test_body(&self) {
        // The setup creates two contexts and sets an object created
        // in context 1 on the global of context 2.
        // The object has an accessor pair {property}. Accessing the
        // property descriptor of {property} causes instantiation of the
        // accessor pair. The test checks that the access pair has the
        // correct native context.
        let getter_template = FunctionTemplate::make(
            self.isolate(),
            Some(|_: *const FunctionCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 254);
            }),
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
        let setter_template = FunctionTemplate::make(
            self.isolate(),
            Some(|_: *const FunctionCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 256);
            }),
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
        let object_template = ObjectTemplate::make(self.isolate(), Local::new());
        object_template.set_accessor_property(
            Local::from_local(self.new_string(c"property".p())),
            getter_template,
            setter_template,
            NONE,
        );
        let context1 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let context2 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let object = Ptr::to(&mut object_template.new_instance(context1)).to_local_checked();
        context2
            .global()
            .set(
                context2,
                Local::from_local(self.new_string(c"object_from_context1".p())),
                Local::from_local_object(object),
            )
            .check();
        let getter = self.retrieve_function_from(
            context2,
            c"Object.getOwnPropertyDescriptor(object_from_context1, 'property').get".p(),
        );
        assert_eq_2!(
            Ptr::to(&mut getter.native_context()),
            Ptr::to(&mut Utils::open_direct_handle_context(context1.deref()).deref()),
            Tagged<NativeContext>,
            Tagged<NativeContext>,
            c"getter->native_context()",
            c"*Utils::OpenDirectHandle(*context1)",
            c"../../test/unittests/api/access-check-unittest.cc",
            275
        );
    }
}

pub static ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_access_regression_test_instantiated_lazy_accessor_pairs_have_correct_native_context_test_test_info()
{
    *ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessRegressionTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstantiatedLazyAccessorPairsHaveCorrectNativeContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/access-check-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 246)).0), get_type_id_access_regression_test(), SuiteApiResolver::<AccessRegressionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 246), SuiteApiResolver::<AccessRegressionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 246), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest>(TestFactoryImpl::<AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest>::new_access_regression_test_instantiated_lazy_accessor_pairs_have_correct_native_context_test())).0).release().cast())
    };
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessRegressionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessRegressionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestVtable {
    pub destroy: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub delete: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub set_up: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub tear_down: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub test_body: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest),
    pub setup: unsafe fn(
        *mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_TEST_VTABLE: rt::Const<
    (rt::VTable<AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextTestVtable {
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

/// Regression test for https://crbug.com/986063.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest {
    pub base: AccessRegressionTest,
}

rt::derives!(AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest, base: AccessRegressionTest);

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest {
    pub unsafe fn test_body(&self) {
        // The setup creates two contexts and installs an object "object"
        // on the global this for each context.
        // The object consists of:
        //    - an accessor pair "property".
        //    - a normal function "breakfn".
        //
        // The test sets a break point on {object.breakfn} in the first context.
        // This forces instantiation of the JSFunction for the {object.property}
        // accessor pair. The test verifies afterwards that the respective
        // JSFunction of the getter have the correct native context.

        let getter_template = FunctionTemplate::make(
            self.isolate(),
            Some(|_: *const FunctionCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 293);
            }),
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
        let setter_template = FunctionTemplate::make(
            self.isolate(),
            Some(|_: *const FunctionCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 295);
            }),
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
        let break_template = FunctionTemplate::make(
            self.isolate(),
            Some(|_: *const FunctionCallbackInfo<Value>| {
                fail!(c"../../test/unittests/api/access-check-unittest.cc", 297);
            }),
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
        let context1 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let context2 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let object_template = ObjectTemplate::make(self.isolate(), Local::new());
        object_template.set_isolate(
            self.isolate(),
            c"breakfn".p(),
            Local::<Data>::from_local_function_template(break_template),
            NONE,
        );
        object_template.set_accessor_property(
            Local::from_local(self.new_string(c"property".p())),
            getter_template,
            setter_template,
            NONE,
        );
        let object1 = Ptr::to(&mut object_template.new_instance(context1)).to_local_checked();
        expect_true!(
            context1
                .global()
                .set(context1, Local::from_local(self.new_string(c"object".p())), Local::from_local_object(object1))
                .is_just(),
            c"../../test/unittests/api/access-check-unittest.cc",
            c"context1->Global()->Set(context1, NewString(\"object\"), object1).IsJust()",
            310
        );
        let object2 = Ptr::to(&mut object_template.new_instance(context2)).to_local_checked();
        expect_true!(
            context2
                .global()
                .set(context2, Local::from_local(self.new_string(c"object".p())), Local::from_local_object(object2))
                .is_just(),
            c"../../test/unittests/api/access-check-unittest.cc",
            c"context2->Global()->Set(context2, NewString(\"object\"), object2).IsJust()",
            315
        );
        // Force instantiation of the JSFunction for the getter and setter
        // of {object.property} by setting a break point on {object.breakfn}
        {
            rt::object!(context_scope = ContextScope::construct(context1));
            let iso = self.isolate().cast::<isolate::Isolate>();
            let break_fn = self.retrieve_function_from(context1, c"object.breakfn".p());
            let mut id: i32 = 0;
            iso.debug().set_breakpoint_for_function(
                handle(break_fn.shared(), iso),
                DirectHandle::from_handle_internalized_string(iso.factory().empty_string()),
                id.p(),
                BreakPointKind::Regular,
            );
        }
        let getter_c1 =
            self.retrieve_function_from(context1, c"Object.getOwnPropertyDescriptor(object, 'property').get".p());
        let getter_c2 =
            self.retrieve_function_from(context2, c"Object.getOwnPropertyDescriptor(object, 'property').get".p());
        assert_eq!(
            Ptr::to(&mut getter_c1.native_context()),
            Ptr::to(&mut Utils::open_direct_handle_context(context1.deref()).deref()),
            Tagged<NativeContext>,
            Tagged<NativeContext>,
            c"getter_c1->native_context()",
            c"*Utils::OpenDirectHandle(*context1)",
            c"../../test/unittests/api/access-check-unittest.cc",
            335
        );
        assert_eq_2!(
            Ptr::to(&mut getter_c2.native_context()),
            Ptr::to(&mut Utils::open_direct_handle_context(context2.deref()).deref()),
            Tagged<NativeContext>,
            Tagged<NativeContext>,
            c"getter_c2->native_context()",
            c"*Utils::OpenDirectHandle(*context2)",
            c"../../test/unittests/api/access-check-unittest.cc",
            336
        );
    }
}

pub static ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_DEBUG_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_access_regression_test_instantiated_lazy_accessor_pairs_have_correct_native_context_debug_test_test_info()
 {
    *ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_DEBUG_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessRegressionTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstantiatedLazyAccessorPairsHaveCorrectNativeContextDebug".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/access-check-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 280)).0), get_type_id_access_regression_test(), SuiteApiResolver::<AccessRegressionTest>::get_set_up_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 280), SuiteApiResolver::<AccessRegressionTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 280), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest>(TestFactoryImpl::<AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest>::new_access_regression_test_instantiated_lazy_accessor_pairs_have_correct_native_context_debug_test())).0).release().cast())
    };
}

impl AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessRegressionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_DEBUG_TEST_VTABLE
        ));
        // Regression test for https://crbug.com/986063.
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessRegressionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestVtable {
    pub destroy: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub delete: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub set_up: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub tear_down: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub test_body: unsafe fn(*mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest),
    pub setup: unsafe fn(
        *mut AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_REGRESSION_TEST_INSTANTIATED_LAZY_ACCESSOR_PAIRS_HAVE_CORRECT_NATIVE_CONTEXT_DEBUG_TEST_VTABLE:
    rt::Const<(rt::VTable<AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AccessRegressionTestInstantiatedLazyAccessorPairsHaveCorrectNativeContextDebugTestVtable {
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

pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn named_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    if !Ptr::to(&mut property.equals(context, Local::from_local(v8_str(c"cross_context_int".p())))).from_just_move() {
        return Intercepted::No;
    }
    Ptr::to(&mut info.get_return_value()).set_i32(*G_CROSS_CONTEXT_INT.p());
    Intercepted::Yes
}

pub unsafe fn named_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    named_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn named_setter(
    property: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    if !Ptr::to(&mut property.equals(context, Local::from_local(v8_str(c"cross_context_int".p())))).from_just_move() {
        return Intercepted::No;
    }
    if value.is_int32() {
        *G_CROSS_CONTEXT_INT.p().m() = Ptr::to(&mut value.to_int32(context)).to_local_checked().value();
    }
    Intercepted::Yes
}

pub unsafe fn named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    named_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn named_query(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    if !Ptr::to(&mut property.equals(context, Local::from_local(v8_str(c"cross_context_int".p())))).from_just_move() {
        return Intercepted::No;
    }
    Ptr::to(&mut info.get_return_value()).set_i32(DONT_DELETE as i32);
    Intercepted::Yes
}

pub unsafe fn named_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    named_deleter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn named_deleter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    if !Ptr::to(&mut property.equals(context, Local::from_local(v8_str(c"cross_context_int".p())))).from_just_move() {
        return Intercepted::No;
    }
    Ptr::to(&mut info.get_return_value()).set_bool(false);
    Intercepted::Yes
}

pub unsafe fn named_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let names = Array::make(isolate, 1);
    Ptr::to(&mut names.set_u32(context, 0, Local::from_local(v8_str(c"cross_context_int".p())))).from_just_move();
    Ptr::to(&mut info.get_return_value()).set_local(names);
}

pub unsafe fn named_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) { named_enumerator(Ptr::new(p0)) }

pub unsafe fn indexed_getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    if index == 7 {
        Ptr::to(&mut info.get_return_value()).set_i32(*G_CROSS_CONTEXT_INT.p());
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_getter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn indexed_setter(index: u32, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    if index == 7 {
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        if value.is_int32() {
            *G_CROSS_CONTEXT_INT.p().m() = Ptr::to(&mut value.to_int32(context)).to_local_checked().value();
        }
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    indexed_setter(p0, rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn indexed_query(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    if index == 7 {
        Ptr::to(&mut info.get_return_value()).set_i32(DONT_DELETE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    indexed_query(p0, Ptr::new(p1)) as u32
}

pub unsafe fn indexed_deleter(index: u32, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    if index == 7 {
        Ptr::to(&mut info.get_return_value()).set_bool(false);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    indexed_deleter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn indexed_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
    check!(*G_EXPECT_INTERCEPTOR_CALL.p(), c"g_expect_interceptor_call");
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let names = Array::make(isolate, 1);
    Ptr::to(&mut names.set_u32(context, 0, Local::from_local(v8_str_isolate(isolate, c"7".p())))).from_just_move();
    Ptr::to(&mut info.get_return_value()).set_local(names);
}

pub unsafe fn indexed_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) { indexed_enumerator(Ptr::new(p0)) }

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const FUNCTION_TEMPLATE_TAG: u16 = 24;

pub unsafe fn method_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    method_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn method_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let data = info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_external();
    let function_template = data.value(FUNCTION_TEMPLATE_TAG).cast::<Local<FunctionTemplate>>();
    Ptr::to(&mut info.get_return_value())
        .set_local(Ptr::to(&mut function_template.get_function(context)).to_local_checked());
    Intercepted::Yes
}

pub unsafe fn method_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    Ptr::to(&mut info.get_return_value()).set_i32(8);
}

pub unsafe fn method_callback_plain(p0: *const FunctionCallbackInfo<Value>) { method_callback(Ptr::new(p0)) }

pub unsafe fn named_getter_throws_exception_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_getter_throws_exception(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn named_getter_throws_exception(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    isolate.throw_exception(Local::from_local(v8_str_isolate(isolate, c"exception".p())));
    Intercepted::Yes
}

pub unsafe fn named_setter_throws_exception_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    named_setter_throws_exception(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn named_setter_throws_exception(
    property: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    isolate.throw_exception(Local::from_local(v8_str_isolate(isolate, c"exception".p())));
    Intercepted::Yes
}

pub unsafe fn indexed_getter_throws_exception(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let isolate = info.get_isolate();
    isolate.throw_exception(Local::from_local(v8_str_isolate(isolate, c"exception".p())));
    Intercepted::Yes
}

pub unsafe fn indexed_getter_throws_exception_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_getter_throws_exception(p0, Ptr::new(p1)) as u32
}

pub unsafe fn indexed_setter_throws_exception(
    index: u32,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    isolate.throw_exception(Local::from_local(v8_str_isolate(isolate, c"exception".p())));
    Intercepted::Yes
}

pub unsafe fn indexed_setter_throws_exception_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    indexed_setter_throws_exception(p0, rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn get_cross_context_int_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    get_cross_context_int(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn get_cross_context_int(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    check!(!*G_EXPECT_INTERCEPTOR_CALL.p(), c"!g_expect_interceptor_call");
    Ptr::to(&mut info.get_return_value()).set_i32(*G_CROSS_CONTEXT_INT.p());
}

pub unsafe fn set_cross_context_int_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    set_cross_context_int(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn set_cross_context_int(
    property: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) {
    check!(!*G_EXPECT_INTERCEPTOR_CALL.p(), c"!g_expect_interceptor_call");
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    if value.is_int32() {
        *G_CROSS_CONTEXT_INT.p().m() = Ptr::to(&mut value.to_int32(context)).to_local_checked().value();
    }
}

pub unsafe fn return42(property: Local<String>, info: Ptr<PropertyCallbackInfo<Value>>) {
    Ptr::to(&mut info.get_return_value()).set_i32(42);
}

pub unsafe fn ctor(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(info.is_construct_call(), c"info.IsConstructCall()");
}

pub unsafe fn ctor_plain(p0: *const FunctionCallbackInfo<Value>) { ctor(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestAccessCheckWithInterceptorTest {
    pub base: AccessCheckTest,
}

rt::derives!(AccessCheckTestAccessCheckWithInterceptorTest, base: AccessCheckTest);

impl AccessCheckTestAccessCheckWithInterceptorTest {
    pub unsafe fn test_body(&self) {
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                Some(named_setter_plain),
                Some(named_query_plain),
                Some(named_deleter_plain),
                Some(named_enumerator_plain),
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                Some(indexed_getter_plain),
                Some(indexed_setter_plain),
                Some(indexed_query_plain),
                Some(indexed_deleter_plain),
                Some(indexed_enumerator_plain),
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        global_template.set_native_data_property(
            Local::from_local(self.new_string(c"cross_context_int".p())),
            Some(get_cross_context_int_plain),
            Some(set_cross_context_int_plain),
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let context0 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.check_can_run_script_in_context(context0);
        // Create another context.
        let context1 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.check_cross_context_access(context1, context0.global());
    }
}

pub static ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_INTERCEPTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_access_check_test_access_check_with_interceptor_test_test_info() {
    *ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_INTERCEPTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessCheckTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessCheckWithInterceptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/access-check-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 528)).0), get_type_id_access_check_test(), SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 528), SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 528), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessCheckTestAccessCheckWithInterceptorTest>(TestFactoryImpl::<AccessCheckTestAccessCheckWithInterceptorTest>::new_access_check_test_access_check_with_interceptor_test())).0).release().cast())
    };
}

impl AccessCheckTestAccessCheckWithInterceptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessCheckTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_INTERCEPTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessCheckTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestAccessCheckWithInterceptorTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub delete: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub set_up: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub test_body: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest),
    pub setup: unsafe fn(*mut AccessCheckTestAccessCheckWithInterceptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_INTERCEPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestAccessCheckWithInterceptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessCheckTestAccessCheckWithInterceptorTestVtable {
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
pub struct AccessCheckTestCallFunctionWithRemoteContextReceiverTest {
    pub base: AccessCheckTest,
}

rt::derives!(AccessCheckTestCallFunctionWithRemoteContextReceiverTest, base: AccessCheckTest);

impl AccessCheckTestCallFunctionWithRemoteContextReceiverTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global_template = FunctionTemplate::make(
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
        let signature = Signature::make(self.isolate(), global_template);
        let mut function_template = rt::room!(Local<FunctionTemplate>);
        function_template = FunctionTemplate::make(
            self.isolate(),
            Some(method_callback_plain),
            Local::from_local_external(External::make(
                self.isolate(),
                function_template.p().cast(),
                FUNCTION_TEMPLATE_TAG,
            )),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        global_template.instance_template().set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(method_getter_plain),
                None,
                None,
                None,
                None,
                Local::from_local_external(External::make(
                    self.isolate(),
                    function_template.p().cast(),
                    FUNCTION_TEMPLATE_TAG,
                )),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        let accessed_object = Ptr::to(&mut Context::new_remote_context(
            self.isolate(),
            global_template.instance_template(),
            MaybeLocal::new(),
        ))
        .to_local_checked();
        let accessing_context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template.instance_template()),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        Ptr::to(&mut accessing_context.global().set(
            accessing_context,
            Local::from_local(self.new_string(c"other".p())),
            Local::from_local_object(accessed_object),
        ))
        .from_just_move();
        rt::object!(context_scope = ContextScope::construct(accessing_context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        expect_that_2!(
            Ptr::to(&mut self.run_js(c"this.other.method()".p())),
            is_int32(8),
            Local<Value>,
            c"RunJS(\"this.other.method()\")",
            c"../../test/unittests/api/access-check-unittest.cc",
            579
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }
}

pub static ACCESS_CHECK_TEST_CALL_FUNCTION_WITH_REMOTE_CONTEXT_RECEIVER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_access_check_test_call_function_with_remote_context_receiver_test_test_info() {
    *ACCESS_CHECK_TEST_CALL_FUNCTION_WITH_REMOTE_CONTEXT_RECEIVER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessCheckTest".p(), rt::zeroed!(allocator<i8>))).0), c"CallFunctionWithRemoteContextReceiver".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/access-check-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_access_check_test(), SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 548), SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessCheckTestCallFunctionWithRemoteContextReceiverTest>(TestFactoryImpl::<AccessCheckTestCallFunctionWithRemoteContextReceiverTest>::new_access_check_test_call_function_with_remote_context_receiver_test())).0).release().cast())
    };
}

impl AccessCheckTestCallFunctionWithRemoteContextReceiverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessCheckTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESS_CHECK_TEST_CALL_FUNCTION_WITH_REMOTE_CONTEXT_RECEIVER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessCheckTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestCallFunctionWithRemoteContextReceiverTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub delete: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub set_up: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub test_body: unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest),
    pub setup:
        unsafe fn(*mut AccessCheckTestCallFunctionWithRemoteContextReceiverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_CALL_FUNCTION_WITH_REMOTE_CONTEXT_RECEIVER_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestCallFunctionWithRemoteContextReceiverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessCheckTestCallFunctionWithRemoteContextReceiverTestVtable {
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
pub struct AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest {
    pub base: AccessCheckTest,
}

rt::derives!(AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest, base: AccessCheckTest);

impl AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest {
    pub unsafe fn test_body(&self) {
        self.isolate().set_failed_access_check_callback_function(Some(|target: usize, type_: u32, data: usize| {
            rt::same_bytes::<_, Local<Object>>(target);
            AccessType::from_raw(type_);
            rt::same_bytes::<_, Local<Value>>(data);
            // This should never be called.
            unreachable!()
        }));
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_throws_exception_plain),
                Some(named_setter_throws_exception_plain),
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                Some(indexed_getter_throws_exception_plain),
                Some(indexed_setter_throws_exception_plain),
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        // Create two contexts.
        let context0 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let context1 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.check_cross_context_access_with_exception(context1, context0.global());
    }
}

pub static ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_EXCEPTION_THROWING_INTERCEPTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_access_check_test_access_check_with_exception_throwing_interceptor_test_test_info() {
    *ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_EXCEPTION_THROWING_INTERCEPTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessCheckTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessCheckWithExceptionThrowingInterceptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/access-check-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 584)).0), get_type_id_access_check_test(), SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 584), SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 584), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest>(TestFactoryImpl::<AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest>::new_access_check_test_access_check_with_exception_throwing_interceptor_test())).0).release().cast())
    };
}

impl AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessCheckTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_EXCEPTION_THROWING_INTERCEPTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessCheckTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub delete: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub set_up: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub test_body: unsafe fn(*mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest),
    pub setup: unsafe fn(
        *mut AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_ACCESS_CHECK_WITH_EXCEPTION_THROWING_INTERCEPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessCheckTestAccessCheckWithExceptionThrowingInterceptorTestVtable {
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
pub struct AccessCheckTestNewRemoteContextTest {
    pub base: AccessCheckTest,
}

rt::derives!(AccessCheckTestNewRemoteContextTest, base: AccessCheckTest);

impl AccessCheckTestNewRemoteContextTest {
    pub unsafe fn test_body(&self) {
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                Some(named_setter_plain),
                Some(named_query_plain),
                Some(named_deleter_plain),
                Some(named_enumerator_plain),
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                Some(indexed_getter_plain),
                Some(indexed_setter_plain),
                Some(indexed_query_plain),
                Some(indexed_deleter_plain),
                Some(indexed_enumerator_plain),
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        global_template.set_native_data_property(
            Local::from_local(self.new_string(c"cross_context_int".p())),
            Some(get_cross_context_int_plain),
            Some(set_cross_context_int_plain),
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let global0 = Ptr::to(&mut Context::new_remote_context(self.isolate(), global_template, MaybeLocal::new()))
            .to_local_checked();
        // Create a real context.
        {
            let _other_scope = rt::scoped(HandleScope::new(self.isolate()));
            let context1 = Context::make(
                self.isolate(),
                Ptr::null(),
                MaybeLocal::from_local(global_template),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            self.check_cross_context_access(context1, global0);
        }
        // Create a context using the detached global.
        {
            let _other_scope = rt::scoped(HandleScope::new(self.isolate()));
            let context2 = Context::make(
                self.isolate(),
                Ptr::null(),
                MaybeLocal::from_local(global_template),
                MaybeLocal::from_local_2(global0),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            self.check_can_run_script_in_context(context2);
        }
        // Turn a regular context into a remote context.
        let _other_scope = rt::scoped(HandleScope::new(self.isolate()));
        let context3 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.check_can_run_script_in_context(context3);
        // Turn the global object into a remote context, and try to access it.
        let context3_global = context3.global();
        context3.detach_global();
        let global3 = Ptr::to(&mut Context::new_remote_context(
            self.isolate(),
            global_template,
            MaybeLocal::from_local_2(context3_global),
        ))
        .to_local_checked();
        let context4 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.check_cross_context_access(context4, global3);
        // Turn it back into a regular context.
        let context5 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::from_local_2(global3),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.check_can_run_script_in_context(context5);
    }
}

pub static ACCESS_CHECK_TEST_NEW_REMOTE_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_access_check_test_new_remote_context_test_test_info() {
    *ACCESS_CHECK_TEST_NEW_REMOTE_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessCheckTest".p(), rt::zeroed!(allocator<i8>))).0), c"NewRemoteContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/access-check-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 605)).0), get_type_id_access_check_test(), SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 605), SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 605), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessCheckTestNewRemoteContextTest>(TestFactoryImpl::<AccessCheckTestNewRemoteContextTest>::new_access_check_test_new_remote_context_test())).0).release().cast())
    };
}

impl AccessCheckTestNewRemoteContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessCheckTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ACCESS_CHECK_TEST_NEW_REMOTE_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessCheckTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestNewRemoteContextTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub delete: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub set_up: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub test_body: unsafe fn(*mut AccessCheckTestNewRemoteContextTest),
    pub setup: unsafe fn(*mut AccessCheckTestNewRemoteContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_NEW_REMOTE_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestNewRemoteContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessCheckTestNewRemoteContextTestVtable {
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
pub struct AccessCheckTestNewRemoteInstanceTest {
    pub base: AccessCheckTest,
}

rt::derives!(AccessCheckTestNewRemoteInstanceTest, base: AccessCheckTest);

impl AccessCheckTestNewRemoteInstanceTest {
    pub unsafe fn test_body(&self) {
        let tmpl = FunctionTemplate::make(
            self.isolate(),
            Some(ctor_plain),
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
        let instance = tmpl.instance_template();
        instance.set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                Some(named_setter_plain),
                Some(named_query_plain),
                Some(named_deleter_plain),
                Some(named_enumerator_plain),
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                Some(indexed_getter_plain),
                Some(indexed_setter_plain),
                Some(indexed_query_plain),
                Some(indexed_deleter_plain),
                Some(indexed_enumerator_plain),
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        let obj = Ptr::to(&mut tmpl.new_remote_instance()).to_local_checked();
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
        self.check_cross_context_access(context, obj);
    }
}

pub static ACCESS_CHECK_TEST_NEW_REMOTE_INSTANCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_access_check_test_new_remote_instance_test_test_info() {
    *ACCESS_CHECK_TEST_NEW_REMOTE_INSTANCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AccessCheckTest".p(), rt::zeroed!(allocator<i8>))).0), c"NewRemoteInstance".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/access-check-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 662)).0), get_type_id_access_check_test(), SuiteApiResolver::<AccessCheckTest>::get_set_up_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 662), SuiteApiResolver::<AccessCheckTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/access-check-unittest.cc".p(), 662), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAccessCheckTestNewRemoteInstanceTest>(TestFactoryImpl::<AccessCheckTestNewRemoteInstanceTest>::new_access_check_test_new_remote_instance_test())).0).release().cast())
    };
}

impl AccessCheckTestNewRemoteInstanceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AccessCheckTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ACCESS_CHECK_TEST_NEW_REMOTE_INSTANCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AccessCheckTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckTestNewRemoteInstanceTestVtable {
    pub destroy: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub delete: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub set_up: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub tear_down: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub test_body: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest),
    pub setup: unsafe fn(*mut AccessCheckTestNewRemoteInstanceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACCESS_CHECK_TEST_NEW_REMOTE_INSTANCE_TEST_VTABLE: rt::Const<(
    rt::VTable<AccessCheckTestNewRemoteInstanceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AccessCheckTestNewRemoteInstanceTestVtable {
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
