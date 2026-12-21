// Copyright 2013 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/objects/global-object-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Name, Number, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate,
    property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrGlobalObjectTestKeysGlobalObjectRegress2764Test,
    UniquePtrGlobalObjectTestKeysGlobalObjectSetPrototypeTest,
    UniquePtrGlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest,
    UniquePtrGlobalObjectTestStrictUndeclaredGlobalVariableTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_lt, cmp_eq_impl_local, v8_fatal};
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged};
use crate::src::objects::map::Map;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// This test fails if properties on the prototype of the global object appear
/// as declared globals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestStrictUndeclaredGlobalVariableTest {
    pub base: TestWithContext,
}

rt::derives!(GlobalObjectTestStrictUndeclaredGlobalVariableTest, base: TestWithContext);

impl GlobalObjectTestStrictUndeclaredGlobalVariableTest {
    pub unsafe fn test_body(&self) {
        let var_name = TestWithIsolate::new_string(self, c"x".p());
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let proto = Object::make(TestWithIsolate::isolate(self));
        let global = self.context().global();
        Ptr::to(&mut proto.set(
            self.context(),
            Local::from_local(var_name),
            Local::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 100)),
        ))
        .from_just_move();
        Ptr::to(&mut global.set_prototype(self.context(), Local::from_local_object(proto))).from_just_move();
        let _cmp = cmp_eq_impl_local(Ptr::to(&mut global.get_prototype()), proto.p());
        rt::check!(_cmp, v8_fatal, c"global->GetPrototype() == proto");
        check!(
            TestWithIsolate::try_run_js(self, c"\"use strict\"; x = 42;".p()).is_empty(),
            c"TryRunJS(\"\\\"use strict\\\"; x = 42;\").IsEmpty()"
        );
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        rt::object!(exception = Utf8Value::construct(TestWithIsolate::isolate(self), try_catch.exception()));
        check_eq!(
            0,
            strcmp(c"ReferenceError: x is not defined".as_ptr(), (*exception).deref_mut().raw()),
            c"0 == strcmp(\"ReferenceError: x is not defined\", *exception)"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"StrictUndeclaredGlobalVariable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/global-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".p(), 41), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalObjectTestStrictUndeclaredGlobalVariableTest>(TestFactoryImpl::<GlobalObjectTestStrictUndeclaredGlobalVariableTest>::new_global_object_test_strict_undeclared_global_variable_test())).0).release().cast())
    };
}

impl GlobalObjectTestStrictUndeclaredGlobalVariableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_OBJECT_TEST_STRICT_UNDECLARED_GLOBAL_VARIABLE_TEST_VTABLE));
        // This test fails if properties on the prototype of the global object appear
        // as declared globals.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestStrictUndeclaredGlobalVariableTestVtable {
    pub destroy: unsafe fn(*mut GlobalObjectTestStrictUndeclaredGlobalVariableTest),
    pub delete: unsafe fn(*mut GlobalObjectTestStrictUndeclaredGlobalVariableTest),
    pub set_up: unsafe fn(*mut GlobalObjectTestStrictUndeclaredGlobalVariableTest),
    pub tear_down: unsafe fn(*mut GlobalObjectTestStrictUndeclaredGlobalVariableTest),
    pub test_body: unsafe fn(*mut GlobalObjectTestStrictUndeclaredGlobalVariableTest),
    pub setup: unsafe fn(*mut GlobalObjectTestStrictUndeclaredGlobalVariableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_OBJECT_TEST_STRICT_UNDECLARED_GLOBAL_VARIABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalObjectTestStrictUndeclaredGlobalVariableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GlobalObjectTestStrictUndeclaredGlobalVariableTestVtable {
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
pub struct GlobalObjectTestKeysGlobalObjectRegress2764Test {
    pub base: TestWithContext,
}

rt::derives!(GlobalObjectTestKeysGlobalObjectRegress2764Test, base: TestWithContext);

impl GlobalObjectTestKeysGlobalObjectRegress2764Test {
    pub unsafe fn test_body(&self) {
        let env1 = self.context();
        // Create second environment.
        let env2 = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let token = Local::<Value>::from_local(TestWithIsolate::new_string(self, c"foo".p()));
        // Set same security token for env1 and env2.
        env1.set_security_token(token);
        env2.set_security_token(token);
        // Create a reference to env2 global from env1 global.
        Ptr::to(&mut env1.global().set(
            env1,
            Local::from_local(TestWithIsolate::new_string(self, c"global2".p())),
            Local::from_local_object(env2.global()),
        ))
        .from_just_move();
        // Set some global variables in global2
        Ptr::to(&mut env2.global().set(
            env2,
            Local::from_local(TestWithIsolate::new_string(self, c"a".p())),
            Local::from_local(TestWithIsolate::new_string(self, c"a".p())),
        ))
        .from_just_move();
        Ptr::to(&mut env2.global().set(
            env2,
            Local::from_local(TestWithIsolate::new_string(self, c"42".p())),
            Local::from_local(TestWithIsolate::new_string(self, c"42".p())),
        ))
        .from_just_move();
        // List all entries from global2.
        let mut result = Local::<Array>::cast(TestWithIsolate::run_js(self, c"Object.keys(global2)".p()));
        check_eq!(2, result.length(), c"2u == result->Length()");
        check!(
            Ptr::to(
                &mut TestWithIsolate::new_string(self, c"42".p())
                    .equals(env1, Ptr::to(&mut result.get_u32(env1, 0)).to_local_checked())
            )
            .from_just_move(),
            c"NewString(\"42\") ->Equals(env1, result->Get(env1, 0).ToLocalChecked()) .FromJust()"
        );
        check!(
            Ptr::to(
                &mut TestWithIsolate::new_string(self, c"a".p())
                    .equals(env1, Ptr::to(&mut result.get_u32(env1, 1)).to_local_checked())
            )
            .from_just_move(),
            c"NewString(\"a\") ->Equals(env1, result->Get(env1, 1).ToLocalChecked()) .FromJust()"
        );
        result = Local::<Array>::cast(TestWithIsolate::run_js(self, c"Object.getOwnPropertyNames(global2)".p()));
        check_lt!(2, result.length(), c"2u < result->Length()");
        // Check that all elements are in the property names
        check!(
            TestWithIsolate::run_js(self, c"-1 < Object.getOwnPropertyNames(global2).indexOf('42')".p()).is_true(),
            c"RunJS(\"-1 < Object.getOwnPropertyNames(global2).indexOf('42')\") ->IsTrue()"
        );
        check!(
            TestWithIsolate::run_js(self, c"-1 < Object.getOwnPropertyNames(global2).indexOf('a')".p()).is_true(),
            c"RunJS(\"-1 < Object.getOwnPropertyNames(global2).indexOf('a')\")->IsTrue()"
        );
        // Hold on to global from env2 and detach global from env2.
        env2.detach_global();
        // List again all entries from the detached global2.
        result = Local::<Array>::cast(TestWithIsolate::run_js(self, c"Object.keys(global2)".p()));
        check_eq!(0, result.length(), c"0u == result->Length()");
        result = Local::<Array>::cast(TestWithIsolate::run_js(self, c"Object.getOwnPropertyNames(global2)".p()));
        check_eq!(0, result.length(), c"0u == result->Length()");
    }
}

pub static GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_REGRESS2764_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_global_object_test_keys_global_object_regress2764_test_test_info() {
    *GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_REGRESS2764_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"KeysGlobalObject_Regress2764".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/global-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".p(), 55), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalObjectTestKeysGlobalObjectRegress2764Test>(TestFactoryImpl::<GlobalObjectTestKeysGlobalObjectRegress2764Test>::new_global_object_test_keys_global_object_regress2764_test())).0).release().cast())
    };
}

impl GlobalObjectTestKeysGlobalObjectRegress2764Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_REGRESS2764_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestKeysGlobalObjectRegress2764TestVtable {
    pub destroy: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectRegress2764Test),
    pub delete: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectRegress2764Test),
    pub set_up: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectRegress2764Test),
    pub tear_down: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectRegress2764Test),
    pub test_body: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectRegress2764Test),
    pub setup: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectRegress2764Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_REGRESS2764_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalObjectTestKeysGlobalObjectRegress2764TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GlobalObjectTestKeysGlobalObjectRegress2764TestVtable {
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
pub struct GlobalObjectTestKeysGlobalObjectSetPrototypeTest {
    pub base: TestWithContext,
}

rt::derives!(GlobalObjectTestKeysGlobalObjectSetPrototypeTest, base: TestWithContext);

impl GlobalObjectTestKeysGlobalObjectSetPrototypeTest {
    pub unsafe fn test_body(&self) {
        let env1 = self.context();
        // Create second environment.
        let env2 = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let token = Local::<Value>::from_local(TestWithIsolate::new_string(self, c"foo".p()));
        // Set same security token for env1 and env2.
        env1.set_security_token(token);
        env2.set_security_token(token);
        // Create a reference to env2 global from env1 global.
        Ptr::to(&mut env1.global().set_prototype(env1, Local::from_local_object(env2.global()))).from_just_move();
        let _cmp = cmp_eq_impl_local(Ptr::to(&mut env1.global().get_prototype()), Ptr::to(&mut env2.global()));
        rt::check!(_cmp, v8_fatal, c"env1->Global()->GetPrototype() == env2->Global()");
        // Set some global variables in global2
        Ptr::to(&mut env2.global().set(
            env2,
            Local::from_local(TestWithIsolate::new_string(self, c"a".p())),
            Local::from_local(TestWithIsolate::new_string(self, c"a".p())),
        ))
        .from_just_move();
        Ptr::to(&mut env2.global().set(
            env2,
            Local::from_local(TestWithIsolate::new_string(self, c"42".p())),
            Local::from_local(TestWithIsolate::new_string(self, c"42".p())),
        ))
        .from_just_move();
        // List all entries from global2.
        check!(TestWithIsolate::run_js(self, c"a == 'a'".p()).is_true(), c"RunJS(\"a == 'a'\")->IsTrue()");
    }
}

pub static GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_SET_PROTOTYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_global_object_test_keys_global_object_set_prototype_test_test_info() {
    *GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_SET_PROTOTYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"KeysGlobalObject_SetPrototype".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/global-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".p(), 101), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalObjectTestKeysGlobalObjectSetPrototypeTest>(TestFactoryImpl::<GlobalObjectTestKeysGlobalObjectSetPrototypeTest>::new_global_object_test_keys_global_object_set_prototype_test())).0).release().cast())
    };
}

impl GlobalObjectTestKeysGlobalObjectSetPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_SET_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestKeysGlobalObjectSetPrototypeTestVtable {
    pub destroy: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectSetPrototypeTest),
    pub delete: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectSetPrototypeTest),
    pub set_up: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectSetPrototypeTest),
    pub tear_down: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectSetPrototypeTest),
    pub test_body: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectSetPrototypeTest),
    pub setup: unsafe fn(*mut GlobalObjectTestKeysGlobalObjectSetPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_SET_PROTOTYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalObjectTestKeysGlobalObjectSetPrototypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GlobalObjectTestKeysGlobalObjectSetPrototypeTestVtable {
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
pub struct GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest {
    pub base: TestWithContext,
}

rt::derives!(GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest, base: TestWithContext);

impl GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest {
    pub unsafe fn test_body(&self) {
        let global_template = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        global_template.set_access_check_callback_and_handler(
            Some(|_: usize, _: usize, _: usize| -> bool { true }),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestTestBodyClosure { _empty: 0 }
                    .to_fn(),
                None,
                None,
                None,
                None,
                Local::new(),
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
        // 1. Reinitialize global proxy in a new context without prior DetachGlobal.
        let env1 = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let proxy: Local<Object>;
        let env1_map: DirectHandle<Map>;
        {
            rt::object!(scope = ContextScope::construct(env1));
            proxy = env1.global();
            let v = Ptr::to(
                &mut Ptr::to(&mut Script::compile(
                    env1,
                    TestWithIsolate::new_string(self, c"globalThis.tag = 1; Object.create(globalThis)".p()),
                    Ptr::null(),
                ))
                .to_local_checked()
                .run(env1),
            )
            .to_local_checked();
            assert_true!(
                v.is_object(),
                c"../../test/unittests/objects/global-object-unittest.cc",
                c"v->IsObject()",
                147
            );
            expect_eq!(
                env1.p(),
                Ptr::to(&mut v.as_().get_creation_context_checked_with_isolate(TestWithIsolate::isolate(self))),
                Local<Context>,
                Local<Context>,
                c"env1",
                c"v.As<Object>()->GetCreationContextChecked(isolate())",
                c"../../test/unittests/objects/global-object-unittest.cc",
                148
            );
            env1_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(
                Utils::open_direct_handle_object(proxy.deref()).map(),
                TestWithIsolate::i_isolate(self),
            );
        }
        let env2 = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::from_local_2(proxy),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let env2_map: DirectHandle<Map> = {
            rt::object!(scope = ContextScope::construct(env2));
            let v = Ptr::to(&mut Ptr::to(&mut Script::compile(env2, TestWithIsolate::new_string(self, c"globalThis.tag = 2; const o1 = Object.create(globalThis); const o2 = Object.create(globalThis); [o1, o2.tag]".p()), Ptr::null())).to_local_checked().run(env2)).to_local_checked();
            assert_true!(v.is_array(), c"../../test/unittests/objects/global-object-unittest.cc", c"v->IsArray()", 170);
            let arr = v.as_array_();
            let o1 = Ptr::to(&mut arr.get_u32(env2, 0)).to_local_checked().as_();
            expect_eq!(
                env2.p(),
                Ptr::to(&mut o1.get_creation_context_checked_with_isolate(TestWithIsolate::isolate(self))),
                Local<Context>,
                Local<Context>,
                c"env2",
                c"o1->GetCreationContextChecked(isolate())",
                c"../../test/unittests/objects/global-object-unittest.cc",
                173
            );
            expect_eq!(
                Ptr::to(&mut 2),
                Ptr::to(
                    &mut Ptr::to(&mut Ptr::to(&mut arr.get_u32(env2, 1)).to_local_checked().int32_value(env2))
                        .from_just_move()
                ),
                i32,
                i32,
                c"2",
                c"arr->Get(env2, 1).ToLocalChecked()->Int32Value(env2).FromJust()",
                c"../../test/unittests/objects/global-object-unittest.cc",
                175
            );
            direct_handle_tagged::<Map, _, Handle_2<Map>>(
                Utils::open_direct_handle_object(proxy.deref()).map(),
                TestWithIsolate::i_isolate(self),
            )
        };
        // 2. Transition global proxy through NewRemoteContext and back to
        // Context::New.
        let remote_proxy = Ptr::to(&mut Context::new_remote_context(
            TestWithIsolate::isolate(self),
            global_template,
            MaybeLocal::from_local_2(proxy),
        ))
        .to_local_checked();
        expect_eq!(
            proxy.p(),
            remote_proxy.p(),
            Local<Object>,
            Local<Object>,
            c"proxy",
            c"remote_proxy",
            c"../../test/unittests/objects/global-object-unittest.cc",
            185
        );
        {
            rt::object!(scope = ContextScope::construct(self.context()));
            self.context()
                .global()
                .set(
                    self.context(),
                    Local::from_local(TestWithIsolate::new_string(self, c"remoteProxy".p())),
                    Local::from_local_object(remote_proxy),
                )
                .check();
            let v = Ptr::to(
                &mut Ptr::to(&mut Script::compile(
                    self.context(),
                    TestWithIsolate::new_string(self, c"Object.create(remoteProxy)".p()),
                    Ptr::null(),
                ))
                .to_local_checked()
                .run(self.context()),
            )
            .to_local_checked();
            assert_true!(
                v.is_object(),
                c"../../test/unittests/objects/global-object-unittest.cc",
                c"v->IsObject()",
                201
            );
            expect_eq_2!(
                Ptr::to(&mut self.context()),
                Ptr::to(&mut v.as_().get_creation_context_checked_with_isolate(TestWithIsolate::isolate(self))),
                Local<Context>,
                Local<Context>,
                c"context()",
                c"v.As<Object>()->GetCreationContextChecked(isolate())",
                c"../../test/unittests/objects/global-object-unittest.cc",
                202
            );
        }
        let env3 = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::from_local_2(remote_proxy),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let env3_map: DirectHandle<Map> = {
            rt::object!(scope = ContextScope::construct(env3));
            let v = Ptr::to(
                &mut Ptr::to(&mut Script::compile(
                    env3,
                    TestWithIsolate::new_string(self, c"globalThis.tag = 3; Object.create(globalThis)".p()),
                    Ptr::null(),
                ))
                .to_local_checked()
                .run(env3),
            )
            .to_local_checked();
            assert_true!(
                v.is_object(),
                c"../../test/unittests/objects/global-object-unittest.cc",
                c"v->IsObject()",
                216
            );
            let o3 = v.as_();
            expect_eq!(
                env3.p(),
                Ptr::to(&mut o3.get_creation_context_checked_with_isolate(TestWithIsolate::isolate(self))),
                Local<Context>,
                Local<Context>,
                c"env3",
                c"o3->GetCreationContextChecked(isolate())",
                c"../../test/unittests/objects/global-object-unittest.cc",
                218
            );
            expect_eq!(
                Ptr::to(&mut 3),
                Ptr::to(
                    &mut Ptr::to(
                        &mut Ptr::to(
                            &mut o3.get(env3, Local::from_local(TestWithIsolate::new_string(self, c"tag".p())))
                        )
                        .to_local_checked()
                        .int32_value(env3)
                    )
                    .from_just_move()
                ),
                i32,
                i32,
                c"3",
                c"o3->Get(env3, NewString(\"tag\")) .ToLocalChecked() ->Int32Value(env3) .FromJust()",
                c"../../test/unittests/objects/global-object-unittest.cc",
                222
            );
            direct_handle_tagged::<Map, _, Handle_2<Map>>(
                Utils::open_direct_handle_object(remote_proxy.deref()).map(),
                TestWithIsolate::i_isolate(self),
            )
        };
        env3.detach_global();
    }
}

pub static GLOBAL_OBJECT_TEST_OBJECT_CREATE_GLOBAL_PROXY_ACROSS_REINITIALIZE_AND_REMOTE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_global_object_test_object_create_global_proxy_across_reinitialize_and_remote_test_test_info() {
    *GLOBAL_OBJECT_TEST_OBJECT_CREATE_GLOBAL_PROXY_ACROSS_REINITIALIZE_AND_REMOTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GlobalObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectCreateGlobalProxyAcrossReinitializeAndRemote".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/global-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 124)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".p(), 124), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".p(), 124), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest>(TestFactoryImpl::<GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest>::new_global_object_test_object_create_global_proxy_across_reinitialize_and_remote_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestTestBodyClosure {
    pub _empty: u8,
}

impl GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, p2: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        rt::zeroed!(Self).call(p1, p2)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::__invoke(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Name>, p2: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted { Intercepted::No }
}

impl GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GLOBAL_OBJECT_TEST_OBJECT_CREATE_GLOBAL_PROXY_ACROSS_REINITIALIZE_AND_REMOTE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestVtable {
    pub destroy: unsafe fn(*mut GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest),
    pub delete: unsafe fn(*mut GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest),
    pub set_up: unsafe fn(*mut GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest),
    pub tear_down: unsafe fn(*mut GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest),
    pub test_body: unsafe fn(*mut GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest),
    pub setup: unsafe fn(
        *mut GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_OBJECT_TEST_OBJECT_CREATE_GLOBAL_PROXY_ACROSS_REINITIALIZE_AND_REMOTE_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestVtable {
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
