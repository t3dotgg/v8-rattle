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

use crate::imports::strcmp;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Name, Number, String, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrGlobalObjectTestKeysGlobalObjectRegress2764Test,
    UniquePtrGlobalObjectTestKeysGlobalObjectSetPrototypeTest,
    UniquePtrGlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest,
    UniquePtrGlobalObjectTestStrictUndeclaredGlobalVariableTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_lt_2, cmp_eq_impl_local_2, v8_fatal};
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

/// This test fails if properties on the prototype of the global object appear
/// as declared globals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestStrictUndeclaredGlobalVariableTest {
    pub base: TestWithContext,
}

impl GlobalObjectTestStrictUndeclaredGlobalVariableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let var_name = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"x".as_ptr());
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let proto = Object::make(TestWithIsolate::isolate(this as *const TestWithIsolate));
        let global =
            Context::global(Local::<Context>::arrow(&TestWithContext::context(this as *const TestWithContext)));
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&raw const proto),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(var_name),
            Local::<Value>::from_local_number(Number::make_i32(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                100,
            )),
        ));
        Maybe::<bool>::from_just_move(&mut Object::set_prototype(
            Local::<Object>::arrow(&raw const global),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local_object(proto),
        ));
        let _cmp = cmp_eq_impl_local_2::<Value, Object>(
            &Object::get_prototype(Local::<Object>::arrow(&raw const global)),
            &raw const proto,
        );
        rt::check!(_cmp, v8_fatal, c"global->GetPrototype() == proto");
        check!(
            TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"\"use strict\"; x = 42;".as_ptr()).is_empty(),
            c"TryRunJS(\"\\\"use strict\\\"; x = 42;\").IsEmpty()"
        );
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        rt::object!(
            exception = Utf8Value::construct(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                TryCatch::exception(try_catch)
            )
        );
        check_eq!(
            0,
            strcmp(c"ReferenceError: x is not defined".as_ptr(), Utf8Value::deref_mut(exception)),
            c"0 == strcmp(\"ReferenceError: x is not defined\", *exception)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GlobalObjectTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StrictUndeclaredGlobalVariable".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), 41), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), 41), UniquePtrGlobalObjectTestStrictUndeclaredGlobalVariableTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GlobalObjectTestStrictUndeclaredGlobalVariableTest>, UniquePtrGlobalObjectTestStrictUndeclaredGlobalVariableTest>(TestFactoryImpl::<GlobalObjectTestStrictUndeclaredGlobalVariableTest>::new_global_object_test_strict_undeclared_global_variable_test())).0) as *mut TestFactoryBase)
    };
}

impl GlobalObjectTestStrictUndeclaredGlobalVariableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(GLOBAL_OBJECT_TEST_STRICT_UNDECLARED_GLOBAL_VARIABLE_TEST_VTABLE);
        // This test fails if properties on the prototype of the global object appear
        // as declared globals.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: GlobalObjectTestStrictUndeclaredGlobalVariableTestVtable {
        destroy: GlobalObjectTestStrictUndeclaredGlobalVariableTest::destroy,
        delete: |p0| unsafe {
            GlobalObjectTestStrictUndeclaredGlobalVariableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalObjectTestStrictUndeclaredGlobalVariableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestKeysGlobalObjectRegress2764Test {
    pub base: TestWithContext,
}

impl GlobalObjectTestKeysGlobalObjectRegress2764Test {
    pub unsafe fn test_body(this: *mut Self) {
        let env1 = TestWithContext::context(this as *const TestWithContext);
        // Create second environment.
        let env2 = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let token =
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr()));
        // Set same security token for env1 and env2.
        Context::set_security_token(Local::<Context>::arrow(&raw const env1), token);
        Context::set_security_token(Local::<Context>::arrow(&raw const env2), token);
        // Create a reference to env2 global from env1 global.
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env1))),
            env1,
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"global2".as_ptr())),
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const env2))),
        ));
        // Set some global variables in global2
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env2))),
            env2,
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"a".as_ptr())),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"a".as_ptr())),
        ));
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env2))),
            env2,
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"42".as_ptr())),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"42".as_ptr())),
        ));
        // List all entries from global2.
        let mut result = Local::<Array>::cast(TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"Object.keys(global2)".as_ptr(),
        ));
        check_eq_2!(2, Array::length(Local::<Array>::arrow(&raw const result)), c"2u == result->Length()");
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<String>::arrow(&TestWithIsolate::new_string(this as *mut TestWithIsolate, c"42".as_ptr()))
                    as *const Value,
                env1,
                MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                    Local::<Array>::arrow(&raw const result) as *mut Object,
                    env1,
                    0
                ))
            )),
            c"NewString(\"42\") ->Equals(env1, result->Get(env1, 0).ToLocalChecked()) .FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<String>::arrow(&TestWithIsolate::new_string(this as *mut TestWithIsolate, c"a".as_ptr()))
                    as *const Value,
                env1,
                MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                    Local::<Array>::arrow(&raw const result) as *mut Object,
                    env1,
                    1
                ))
            )),
            c"NewString(\"a\") ->Equals(env1, result->Get(env1, 1).ToLocalChecked()) .FromJust()"
        );
        result = Local::<Array>::cast(TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"Object.getOwnPropertyNames(global2)".as_ptr(),
        ));
        check_lt_2!(2, Array::length(Local::<Array>::arrow(&raw const result)), c"2u < result->Length()");
        // Check that all elements are in the property names
        check!(
            Value::is_true(Local::<Value>::arrow(&TestWithIsolate::run_js(
                this as *mut TestWithIsolate,
                c"-1 < Object.getOwnPropertyNames(global2).indexOf('42')".as_ptr()
            ))),
            c"RunJS(\"-1 < Object.getOwnPropertyNames(global2).indexOf('42')\") ->IsTrue()"
        );
        check!(
            Value::is_true(Local::<Value>::arrow(&TestWithIsolate::run_js(
                this as *mut TestWithIsolate,
                c"-1 < Object.getOwnPropertyNames(global2).indexOf('a')".as_ptr()
            ))),
            c"RunJS(\"-1 < Object.getOwnPropertyNames(global2).indexOf('a')\")->IsTrue()"
        );
        // Hold on to global from env2 and detach global from env2.
        Context::detach_global(Local::<Context>::arrow(&raw const env2));
        // List again all entries from the detached global2.
        result = Local::<Array>::cast(TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"Object.keys(global2)".as_ptr(),
        ));
        check_eq_2!(0, Array::length(Local::<Array>::arrow(&raw const result)), c"0u == result->Length()");
        result = Local::<Array>::cast(TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"Object.getOwnPropertyNames(global2)".as_ptr(),
        ));
        check_eq_2!(0, Array::length(Local::<Array>::arrow(&raw const result)), c"0u == result->Length()");
    }
}

pub static GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_REGRESS2764_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_global_object_test_keys_global_object_regress2764_test_test_info() {
    *GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_REGRESS2764_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GlobalObjectTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"KeysGlobalObject_Regress2764".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 55)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), 55), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), 55), UniquePtrGlobalObjectTestKeysGlobalObjectRegress2764Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GlobalObjectTestKeysGlobalObjectRegress2764Test>, UniquePtrGlobalObjectTestKeysGlobalObjectRegress2764Test>(TestFactoryImpl::<GlobalObjectTestKeysGlobalObjectRegress2764Test>::new_global_object_test_keys_global_object_regress2764_test())).0) as *mut TestFactoryBase)
    };
}

impl GlobalObjectTestKeysGlobalObjectRegress2764Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_REGRESS2764_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: GlobalObjectTestKeysGlobalObjectRegress2764TestVtable {
        destroy: GlobalObjectTestKeysGlobalObjectRegress2764Test::destroy,
        delete: |p0| unsafe {
            GlobalObjectTestKeysGlobalObjectRegress2764Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalObjectTestKeysGlobalObjectRegress2764Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestKeysGlobalObjectSetPrototypeTest {
    pub base: TestWithContext,
}

impl GlobalObjectTestKeysGlobalObjectSetPrototypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let env1 = TestWithContext::context(this as *const TestWithContext);
        // Create second environment.
        let env2 = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let token =
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"foo".as_ptr()));
        // Set same security token for env1 and env2.
        Context::set_security_token(Local::<Context>::arrow(&raw const env1), token);
        Context::set_security_token(Local::<Context>::arrow(&raw const env2), token);
        // Create a reference to env2 global from env1 global.
        Maybe::<bool>::from_just_move(&mut Object::set_prototype(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env1))),
            env1,
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const env2))),
        ));
        let _cmp = cmp_eq_impl_local_2::<Value, Object>(
            &Object::get_prototype(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env1)))),
            &Context::global(Local::<Context>::arrow(&raw const env2)),
        );
        rt::check!(_cmp, v8_fatal, c"env1->Global()->GetPrototype() == env2->Global()");
        // Set some global variables in global2
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env2))),
            env2,
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"a".as_ptr())),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"a".as_ptr())),
        ));
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env2))),
            env2,
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"42".as_ptr())),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"42".as_ptr())),
        ));
        // List all entries from global2.
        check!(
            Value::is_true(Local::<Value>::arrow(&TestWithIsolate::run_js(
                this as *mut TestWithIsolate,
                c"a == 'a'".as_ptr()
            ))),
            c"RunJS(\"a == 'a'\")->IsTrue()"
        );
    }
}

pub static GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_SET_PROTOTYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_global_object_test_keys_global_object_set_prototype_test_test_info() {
    *GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_SET_PROTOTYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GlobalObjectTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"KeysGlobalObject_SetPrototype".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 101)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), 101), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), 101), UniquePtrGlobalObjectTestKeysGlobalObjectSetPrototypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GlobalObjectTestKeysGlobalObjectSetPrototypeTest>, UniquePtrGlobalObjectTestKeysGlobalObjectSetPrototypeTest>(TestFactoryImpl::<GlobalObjectTestKeysGlobalObjectSetPrototypeTest>::new_global_object_test_keys_global_object_set_prototype_test())).0) as *mut TestFactoryBase)
    };
}

impl GlobalObjectTestKeysGlobalObjectSetPrototypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(GLOBAL_OBJECT_TEST_KEYS_GLOBAL_OBJECT_SET_PROTOTYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: GlobalObjectTestKeysGlobalObjectSetPrototypeTestVtable {
        destroy: GlobalObjectTestKeysGlobalObjectSetPrototypeTest::destroy,
        delete: |p0| unsafe {
            GlobalObjectTestKeysGlobalObjectSetPrototypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalObjectTestKeysGlobalObjectSetPrototypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest {
    pub base: TestWithContext,
}

impl GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let global_template = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&raw const global_template),
            Some(|_: usize, _: usize, _: usize| -> bool { true }),
            &NamedPropertyHandlerConfiguration::new(
                GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestTestBodyClosure::to_fn(
                    &GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestTestBodyClosure {
                        _empty: 0,
                    },
                ),
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            Local::<Value>::new(),
        );
        // 1. Reinitialize global proxy in a new context without prior DetachGlobal.
        let env1 = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let proxy: Local<Object>;
        let env1_map: DirectHandle<Map>;
        {
            rt::object!(scope = ContextScope::construct(env1));
            proxy = Context::global(Local::<Context>::arrow(&raw const env1));
            let v = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    env1,
                    TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"globalThis.tag = 1; Object.create(globalThis)".as_ptr(),
                    ),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                env1,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Value>::arrow(
                            &raw const v
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/objects/global-object-unittest.cc"),
                            147,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Local<Context>, Local<Context>>(
                    &raw mut gtest_ar,
                    c"env1".as_ptr(),
                    c"v.As<Object>()->GetCreationContextChecked(isolate())".as_ptr(),
                    &raw const env1,
                    &Object::get_creation_context_checked_with_isolate(
                        Local::<Object>::arrow(&v.as_()),
                        TestWithIsolate::isolate(this as *const TestWithIsolate),
                    ),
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
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            148,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            env1_map = direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(
                    Utils::open_direct_handle_object(Local::<Object>::deref(&raw const proxy)).arrow().arrow().arrow()
                        as *const HeapObject,
                ),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
        }
        let env2 = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::from_local_2::<Object>(proxy),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let env2_map: DirectHandle<Map> = {
            rt::object!(scope = ContextScope::construct(env2));
            let v = MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(env2, TestWithIsolate::new_string(this as *mut TestWithIsolate, c"globalThis.tag = 2; const o1 = Object.create(globalThis); const o2 = Object.create(globalThis); [o1, o2.tag]".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), env2));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_array(Local::<Value>::arrow(
                            &raw const v
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/objects/global-object-unittest.cc"),
                            170,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v->IsArray()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            let arr = v.as_array();
            let o1 = MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                Local::<Array>::arrow(&raw const arr) as *mut Object,
                env2,
                0,
            ))
            .as_();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Local<Context>, Local<Context>>(
                    &raw mut gtest_ar,
                    c"env2".as_ptr(),
                    c"o1->GetCreationContextChecked(isolate())".as_ptr(),
                    &raw const env2,
                    &Object::get_creation_context_checked_with_isolate(
                        Local::<Object>::arrow(&raw const o1),
                        TestWithIsolate::isolate(this as *const TestWithIsolate),
                    ),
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
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            173,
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
                    c"arr->Get(env2, 1).ToLocalChecked()->Int32Value(env2).FromJust()".as_ptr(),
                    &2,
                    &Maybe::<i32>::from_just_move(&mut Value::int32_value(
                        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                            Local::<Array>::arrow(&raw const arr) as *mut Object,
                            env2,
                            1,
                        ))),
                        env2,
                    )),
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
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            175,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(
                    Utils::open_direct_handle_object(Local::<Object>::deref(&raw const proxy)).arrow().arrow().arrow()
                        as *const HeapObject,
                ),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            )
        };
        // 2. Transition global proxy through NewRemoteContext and back to
        // Context::New.
        let remote_proxy = MaybeLocal::<Object>::to_local_checked(&mut Context::new_remote_context(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            global_template,
            MaybeLocal::<Value>::from_local_2::<Object>(proxy),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<Object>, Local<Object>>(
                &raw mut gtest_ar,
                c"proxy".as_ptr(),
                c"remote_proxy".as_ptr(),
                &raw const proxy,
                &raw const remote_proxy,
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
                        c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::object!(scope = ContextScope::construct(TestWithContext::context(this as *const TestWithContext)));
            Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                    this as *const TestWithContext,
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"remoteProxy".as_ptr(),
                )),
                Local::<Value>::from_local_object(remote_proxy),
            )
            .check();
            let v = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    TestWithContext::context(this as *const TestWithContext),
                    TestWithIsolate::new_string(this as *mut TestWithIsolate, c"Object.create(remoteProxy)".as_ptr()),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                TestWithContext::context(this as *const TestWithContext),
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Value>::arrow(
                            &raw const v
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/objects/global-object-unittest.cc"),
                            201,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Local<Context>, Local<Context>>(
                    &raw mut gtest_ar,
                    c"context()".as_ptr(),
                    c"v.As<Object>()->GetCreationContextChecked(isolate())".as_ptr(),
                    &TestWithContext::context(this as *const TestWithContext),
                    &Object::get_creation_context_checked_with_isolate(
                        Local::<Object>::arrow(&v.as_()),
                        TestWithIsolate::isolate(this as *const TestWithIsolate),
                    ),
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
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            202,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let env3 = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::from_local_2::<Object>(remote_proxy),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let env3_map: DirectHandle<Map> = {
            rt::object!(scope = ContextScope::construct(env3));
            let v = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    env3,
                    TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"globalThis.tag = 3; Object.create(globalThis)".as_ptr(),
                    ),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                env3,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Value>::arrow(
                            &raw const v
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/objects/global-object-unittest.cc"),
                            216,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            let o3 = v.as_();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Local<Context>, Local<Context>>(
                    &raw mut gtest_ar,
                    c"env3".as_ptr(),
                    c"o3->GetCreationContextChecked(isolate())".as_ptr(),
                    &raw const env3,
                    &Object::get_creation_context_checked_with_isolate(
                        Local::<Object>::arrow(&raw const o3),
                        TestWithIsolate::isolate(this as *const TestWithIsolate),
                    ),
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
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            218,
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
                    c"o3->Get(env3, NewString(\"tag\")) .ToLocalChecked() ->Int32Value(env3) .FromJust()".as_ptr(),
                    &3,
                    &Maybe::<i32>::from_just_move(&mut Value::int32_value(
                        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                            Local::<Object>::arrow(&raw const o3),
                            env3,
                            Local::<Value>::from_local(TestWithIsolate::new_string(
                                this as *mut TestWithIsolate,
                                c"tag".as_ptr(),
                            )),
                        ))),
                        env3,
                    )),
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
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            222,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(
                    Utils::open_direct_handle_object(Local::<Object>::deref(&raw const remote_proxy))
                        .arrow()
                        .arrow()
                        .arrow() as *const HeapObject,
                ),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            )
        };
        Context::detach_global(Local::<Context>::arrow(&raw const env3));
    }
}

pub static GLOBAL_OBJECT_TEST_OBJECT_CREATE_GLOBAL_PROXY_ACROSS_REINITIALIZE_AND_REMOTE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_global_object_test_object_create_global_proxy_across_reinitialize_and_remote_test_test_info() {
    *GLOBAL_OBJECT_TEST_OBJECT_CREATE_GLOBAL_PROXY_ACROSS_REINITIALIZE_AND_REMOTE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GlobalObjectTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectCreateGlobalProxyAcrossReinitializeAndRemote".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 124)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), 124), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(), 124), UniquePtrGlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest>, UniquePtrGlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest>(TestFactoryImpl::<GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest>::new_global_object_test_object_create_global_proxy_across_reinitialize_and_remote_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestTestBodyClosure {
    pub _empty: u8,
}

impl GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::call(std::ptr::null::<Self>(), p1, p2)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::__invoke(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Intercepted::No
    }
}

impl GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(GLOBAL_OBJECT_TEST_OBJECT_CREATE_GLOBAL_PROXY_ACROSS_REINITIALIZE_AND_REMOTE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTestVtable {
        destroy: GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest::destroy,
        delete: |p0| unsafe {
            GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalObjectTestObjectCreateGlobalProxyAcrossReinitializeAndRemoteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
