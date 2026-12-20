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
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Name, Number, String_, String__Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_3116, unique_ptr_4d76, unique_ptr_8588, unique_ptr_cbee,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_b8453,
};
use crate::src::copies::base::logging::CmpLTImpl_u32_u32;
use crate::src::handles::handles::{DirectHandle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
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
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

/// This test fails if properties on the prototype of the global object appear
/// as declared globals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_StrictUndeclaredGlobalVariable_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_StrictUndeclaredGlobalVariable_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalObjectTest_StrictUndeclaredGlobalVariable_Test),
    pub delete: unsafe fn(*mut GlobalObjectTest_StrictUndeclaredGlobalVariable_Test),
    pub SetUp: unsafe fn(*mut GlobalObjectTest_StrictUndeclaredGlobalVariable_Test),
    pub TearDown: unsafe fn(*mut GlobalObjectTest_StrictUndeclaredGlobalVariable_Test),
    pub TestBody: unsafe fn(*mut GlobalObjectTest_StrictUndeclaredGlobalVariable_Test),
    pub Setup:
        unsafe fn(*mut GlobalObjectTest_StrictUndeclaredGlobalVariable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalObjectTest_StrictUndeclaredGlobalVariable_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalObjectTest_StrictUndeclaredGlobalVariable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalObjectTest_StrictUndeclaredGlobalVariable_Test_vtable {
        destroy: GlobalObjectTest_StrictUndeclaredGlobalVariable_Test::dtor,
        delete: |p0| unsafe {
            GlobalObjectTest_StrictUndeclaredGlobalVariable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalObjectTest_StrictUndeclaredGlobalVariable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalObjectTest_StrictUndeclaredGlobalVariable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GlobalObjectTest_StrictUndeclaredGlobalVariable_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test fails if properties on the prototype of the global object appear
        // as declared globals.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let var_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"x".as_ptr(),
        );
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let proto = Object::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const proto),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(var_name),
            Local::<Value>::new_T_373::<Number>(Number::New_i32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                100,
            )),
        ));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrototype(
            Local::<Object>::op_arrow(&raw const global),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<Object>(proto),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Object>(
            &Object::GetPrototype(Local::<Object>::op_arrow(&raw const global)),
            &raw const proto,
        );
        rt::check!(_cmp, V8_Fatal, c"global->GetPrototype() == proto");
        rt::check!(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"\"use strict\"; x = 42;".as_ptr()
            )
            .IsEmpty(),
            V8_Fatal,
            c"TryRunJS(\"\\\"use strict\\\"; x = 42;\").IsEmpty()"
        );
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::local!(exception, String__Utf8Value);
        String__Utf8Value::ctor(
            exception,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TryCatch::Exception(try_catch),
        );
        let _exception = rt::guard(exception);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp(c"ReferenceError: x is not defined".as_ptr(), String__Utf8Value::op_deref(exception)),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"ReferenceError: x is not defined\", *exception)");
    }
}

pub static GlobalObjectTest_StrictUndeclaredGlobalVariable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GlobalObjectTest_StrictUndeclaredGlobalVariable_Test_test_info_() {
    *GlobalObjectTest_StrictUndeclaredGlobalVariable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cbee);
        string::ctor_0(t_1.p(), c"GlobalObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StrictUndeclaredGlobalVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_cbee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalObjectTest_StrictUndeclaredGlobalVariable_Test>>(
                    TestFactoryImpl::<GlobalObjectTest_StrictUndeclaredGlobalVariable_Test>::internal_new_1b715(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalObjectTest_StrictUndeclaredGlobalVariable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_KeysGlobalObject_Regress2764_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_KeysGlobalObject_Regress2764_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_Regress2764_Test),
    pub delete: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_Regress2764_Test),
    pub SetUp: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_Regress2764_Test),
    pub TearDown: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_Regress2764_Test),
    pub TestBody: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_Regress2764_Test),
    pub Setup:
        unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_Regress2764_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalObjectTest_KeysGlobalObject_Regress2764_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalObjectTest_KeysGlobalObject_Regress2764_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalObjectTest_KeysGlobalObject_Regress2764_Test_vtable {
        destroy: GlobalObjectTest_KeysGlobalObject_Regress2764_Test::dtor,
        delete: |p0| unsafe {
            GlobalObjectTest_KeysGlobalObject_Regress2764_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalObjectTest_KeysGlobalObject_Regress2764_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalObjectTest_KeysGlobalObject_Regress2764_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GlobalObjectTest_KeysGlobalObject_Regress2764_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let env1 = WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
            WithDefaultPlatformMixin<Test>,
        >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        // Create second environment.
        let env2 = Context::New(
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
        let token = Local::<Value>::new_T_373::<String_>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"foo".as_ptr(),
            ),
        );
        // Set same security token for env1 and env2.
        Context::SetSecurityToken(Local::<Context>::op_arrow(&raw const env1), token);
        Context::SetSecurityToken(Local::<Context>::op_arrow(&raw const env2), token);
        // Create a reference to env2 global from env1 global.
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env1))),
            env1,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"global2".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const env2))),
        ));
        // Set some global variables in global2
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env2))),
            env2,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"a".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"a".as_ptr(),
                ),
            ),
        ));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env2))),
            env2,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"42".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"42".as_ptr(),
                ),
            ),
        ));
        // List all entries from global2.
        let mut result = Local::<Array>::v8_Cast_T_416_d5435::<Value>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Object.keys(global2)".as_ptr(),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(2, Array::Length(Local::<Array>::op_arrow(&raw const result)));
        rt::check!(_cmp, V8_Fatal, c"2u == result->Length()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"42".as_ptr()
                )) as *const Value,
                env1,
                MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                    Local::<Array>::op_arrow(&raw const result) as *mut Object,
                    env1,
                    0
                ))
            )),
            V8_Fatal,
            c"NewString(\"42\") ->Equals(env1, result->Get(env1, 0).ToLocalChecked()) .FromJust()"
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"a".as_ptr()
                )) as *const Value,
                env1,
                MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                    Local::<Array>::op_arrow(&raw const result) as *mut Object,
                    env1,
                    1
                ))
            )),
            V8_Fatal,
            c"NewString(\"a\") ->Equals(env1, result->Get(env1, 1).ToLocalChecked()) .FromJust()"
        );
        result = Local::<Array>::v8_Cast_T_416_d5435::<Value>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"Object.getOwnPropertyNames(global2)".as_ptr(),
            ),
        );
        let _cmp = CmpLTImpl_u32_u32(2, Array::Length(Local::<Array>::op_arrow(&raw const result)));
        rt::check!(_cmp, V8_Fatal, c"2u < result->Length()");
        // Check that all elements are in the property names
        rt::check!(
            Value::IsTrue(Local::<Value>::op_arrow(
                &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"-1 < Object.getOwnPropertyNames(global2).indexOf('42')".as_ptr()
                )
            )),
            V8_Fatal,
            c"RunJS(\"-1 < Object.getOwnPropertyNames(global2).indexOf('42')\") ->IsTrue()"
        );
        rt::check!(
            Value::IsTrue(Local::<Value>::op_arrow(
                &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"-1 < Object.getOwnPropertyNames(global2).indexOf('a')".as_ptr()
                )
            )),
            V8_Fatal,
            c"RunJS(\"-1 < Object.getOwnPropertyNames(global2).indexOf('a')\")->IsTrue()"
        );
        // Hold on to global from env2 and detach global from env2.
        Context::DetachGlobal(Local::<Context>::op_arrow(&raw const env2));
        // List again all entries from the detached global2.
        result = Local::<Array>::v8_Cast_T_416_d5435::<Value>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"Object.keys(global2)".as_ptr(),
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(0, Array::Length(Local::<Array>::op_arrow(&raw const result)));
        rt::check!(_cmp, V8_Fatal, c"0u == result->Length()");
        result = Local::<Array>::v8_Cast_T_416_d5435::<Value>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"Object.getOwnPropertyNames(global2)".as_ptr(),
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(0, Array::Length(Local::<Array>::op_arrow(&raw const result)));
        rt::check!(_cmp, V8_Fatal, c"0u == result->Length()");
    }
}

pub static GlobalObjectTest_KeysGlobalObject_Regress2764_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalObjectTest_KeysGlobalObject_Regress2764_Test_test_info_() {
    *GlobalObjectTest_KeysGlobalObject_Regress2764_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d76);
        string::ctor_0(t_1.p(), c"GlobalObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeysGlobalObject_Regress2764".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_4d76::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalObjectTest_KeysGlobalObject_Regress2764_Test>>(
                    TestFactoryImpl::<GlobalObjectTest_KeysGlobalObject_Regress2764_Test>::internal_new_c7142(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalObjectTest_KeysGlobalObject_Regress2764_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_KeysGlobalObject_SetPrototype_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_KeysGlobalObject_SetPrototype_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_SetPrototype_Test),
    pub delete: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_SetPrototype_Test),
    pub SetUp: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_SetPrototype_Test),
    pub TearDown: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_SetPrototype_Test),
    pub TestBody: unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_SetPrototype_Test),
    pub Setup:
        unsafe fn(*mut GlobalObjectTest_KeysGlobalObject_SetPrototype_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalObjectTest_KeysGlobalObject_SetPrototype_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalObjectTest_KeysGlobalObject_SetPrototype_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalObjectTest_KeysGlobalObject_SetPrototype_Test_vtable {
        destroy: GlobalObjectTest_KeysGlobalObject_SetPrototype_Test::dtor,
        delete: |p0| unsafe {
            GlobalObjectTest_KeysGlobalObject_SetPrototype_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalObjectTest_KeysGlobalObject_SetPrototype_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalObjectTest_KeysGlobalObject_SetPrototype_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GlobalObjectTest_KeysGlobalObject_SetPrototype_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let env1 = WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
            WithDefaultPlatformMixin<Test>,
        >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        // Create second environment.
        let env2 = Context::New(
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
        let token = Local::<Value>::new_T_373::<String_>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"foo".as_ptr(),
            ),
        );
        // Set same security token for env1 and env2.
        Context::SetSecurityToken(Local::<Context>::op_arrow(&raw const env1), token);
        Context::SetSecurityToken(Local::<Context>::op_arrow(&raw const env2), token);
        // Create a reference to env2 global from env1 global.
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrototype(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env1))),
            env1,
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const env2))),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Object>(
            &Object::GetPrototype(Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                &raw const env1,
            )))),
            &Context::Global(Local::<Context>::op_arrow(&raw const env2)),
        );
        rt::check!(_cmp, V8_Fatal, c"env1->Global()->GetPrototype() == env2->Global()");
        // Set some global variables in global2
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env2))),
            env2,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"a".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"a".as_ptr(),
                ),
            ),
        ));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env2))),
            env2,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"42".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"42".as_ptr(),
                ),
            ),
        ));
        // List all entries from global2.
        rt::check!(
            Value::IsTrue(Local::<Value>::op_arrow(
                &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"a == 'a'".as_ptr()
                )
            )),
            V8_Fatal,
            c"RunJS(\"a == 'a'\")->IsTrue()"
        );
    }
}

pub static GlobalObjectTest_KeysGlobalObject_SetPrototype_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalObjectTest_KeysGlobalObject_SetPrototype_Test_test_info_() {
    *GlobalObjectTest_KeysGlobalObject_SetPrototype_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3116);
        string::ctor_0(t_1.p(), c"GlobalObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeysGlobalObject_SetPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_3116::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalObjectTest_KeysGlobalObject_SetPrototype_Test>>(
                    TestFactoryImpl::<GlobalObjectTest_KeysGlobalObject_SetPrototype_Test>::internal_new_cf994(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalObjectTest_KeysGlobalObject_SetPrototype_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test),
    pub delete: unsafe fn(*mut GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test),
    pub SetUp: unsafe fn(*mut GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test),
    pub TearDown: unsafe fn(*mut GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test),
    pub TestBody: unsafe fn(*mut GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test),
    pub Setup: unsafe fn(
        *mut GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_vtable {
        destroy: GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test::dtor,
        delete: |p0| unsafe {
            GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let global_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template),
            GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_TestBody_Lambda_127::to_fn(
                &GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_TestBody_Lambda_127 {
                    _empty: 0,
                },
            ),
            &NamedPropertyHandlerConfiguration::new(
                GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_TestBody_Lambda_129::to_fn(
                    &GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_TestBody_Lambda_129 {
                        _empty: 0,
                    },
                ),
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            Local::<Value>::new(),
        );
        // 1. Reinitialize global proxy in a new context without prior DetachGlobal.
        let env1 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let proxy: Local<Object>;
        let env1_map: DirectHandle<Map>;
        {
            rt::local!(scope, Context_Scope);
            Context_Scope::ctor(scope, env1);
            let _scope = rt::guard(scope);
            proxy = Context::Global(Local::<Context>::op_arrow(&raw const env1));
            let v = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    env1,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"globalThis.tag = 1; Object.create(globalThis)".as_ptr(),
                    ),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                env1,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Value>::op_arrow(
                        &raw const v,
                    ))),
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
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            147,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                    &raw mut gtest_ar,
                    c"env1".as_ptr(),
                    c"v.As<Object>()->GetCreationContextChecked(isolate())".as_ptr(),
                    &raw const env1,
                    &Object::GetCreationContextChecked_Isolate_ptr(
                        Local::<Object>::op_arrow(&v.v8_As_const_432_fa655::<Object>()),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    ),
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
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            148,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            env1_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                HeapObject::map(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const proxy), false)
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow() as *const HeapObject,
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
        }
        let env2 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Object>(proxy),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let env2_map: DirectHandle<Map> = {
            rt::local!(scope, Context_Scope);
            Context_Scope::ctor(scope, env2);
            let _scope_2 = rt::guard(scope);
            let v = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(env2, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"globalThis.tag = 2; const o1 = Object.create(globalThis); const o2 = Object.create(globalThis); [o1, o2.tag]".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), env2));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsArray(Local::<Value>::op_arrow(
                        &raw const v,
                    ))),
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
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            170,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v->IsArray()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
            }
            let arr = v.v8_As_const_432_fa655::<Array>();
            let o1 = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                Local::<Array>::op_arrow(&raw const arr) as *mut Object,
                env2,
                0,
            ))
            .v8_As_const_432_fa655::<Object>();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                    &raw mut gtest_ar,
                    c"env2".as_ptr(),
                    c"o1->GetCreationContextChecked(isolate())".as_ptr(),
                    &raw const env2,
                    &Object::GetCreationContextChecked_Isolate_ptr(
                        Local::<Object>::op_arrow(&raw const o1),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    ),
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
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            173,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"2".as_ptr(),
                    c"arr->Get(env2, 1).ToLocalChecked()->Int32Value(env2).FromJust()".as_ptr(),
                    &2,
                    &Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                        Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                            Local::<Array>::op_arrow(&raw const arr) as *mut Object,
                            env2,
                            1,
                        ))),
                        env2,
                    )),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            175,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                HeapObject::map(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const proxy), false)
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow() as *const HeapObject,
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )
        };
        // 2. Transition global proxy through NewRemoteContext and back to
        // Context::New.
        let remote_proxy = MaybeLocal::<Object>::ToLocalChecked(&mut Context::NewRemoteContext(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            global_template,
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Object>(proxy),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Object, Object>(
                &raw mut gtest_ar,
                c"proxy".as_ptr(),
                c"remote_proxy".as_ptr(),
                &raw const proxy,
                &raw const remote_proxy,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            rt::local!(scope, Context_Scope);
            Context_Scope::ctor(
                scope,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            );
            let _scope_3 = rt::guard(scope);
            Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
                )))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"remoteProxy".as_ptr(),
                    ),
                ),
                Local::<Value>::new_T_373::<Object>(remote_proxy),
            )
            .Check();
            let v = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"Object.create(remoteProxy)".as_ptr(),
                    ),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Value>::op_arrow(
                        &raw const v,
                    ))),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, string);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            201,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                    &raw mut gtest_ar,
                    c"context()".as_ptr(),
                    c"v.As<Object>()->GetCreationContextChecked(isolate())".as_ptr(),
                    &WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    &Object::GetCreationContextChecked_Isolate_ptr(
                        Local::<Object>::op_arrow(&v.v8_As_const_432_fa655::<Object>()),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    ),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            202,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        let env3 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Object>(remote_proxy),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let env3_map: DirectHandle<Map> = {
            rt::local!(scope, Context_Scope);
            Context_Scope::ctor(scope, env3);
            let _scope_4 = rt::guard(scope);
            let v = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    env3,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"globalThis.tag = 3; Object.create(globalThis)".as_ptr(),
                    ),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                env3,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Value>::op_arrow(
                        &raw const v,
                    ))),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_31, string);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_30.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            216,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_31.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_31.live()
                            }),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                    return;
                }
            }
            let o3 = v.v8_As_const_432_fa655::<Object>();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Context, Context>(
                    &raw mut gtest_ar,
                    c"env3".as_ptr(),
                    c"o3->GetCreationContextChecked(isolate())".as_ptr(),
                    &raw const env3,
                    &Object::GetCreationContextChecked_Isolate_ptr(
                        Local::<Object>::op_arrow(&raw const o3),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    ),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_32, Message);
                        rt::temp!(t_34, AssertHelper);
                        Message::ctor(t_32.p());
                        let a_33 = t_32.live() as *const Message;
                        AssertHelper::ctor(
                            t_34.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            218,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_34.live(), a_33);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"3".as_ptr(),
                    c"o3->Get(env3, NewString(\"tag\")) .ToLocalChecked() ->Int32Value(env3) .FromJust()".as_ptr(),
                    &3,
                    &Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                        Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                            &mut Object::Get_Local_Context_Local_Value(
                                Local::<Object>::op_arrow(&raw const o3),
                                env3,
                                Local::<Value>::new_T_373::<String_>(WithIsolateScopeMixin::<
                                    WithIsolateMixin_TestWithPlatform,
                                >::NewString(
                                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    c"tag".as_ptr(),
                                )),
                            ),
                        )),
                        env3,
                    )),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_35, Message);
                        rt::temp!(t_37, AssertHelper);
                        Message::ctor(t_35.p());
                        let a_36 = t_35.live() as *const Message;
                        AssertHelper::ctor(
                            t_37.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            222,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_37.live(), a_36);
                    }
                }
            }
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                HeapObject::map(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const remote_proxy), false)
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow() as *const HeapObject,
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )
        };
        Context::DetachGlobal(Local::<Context>::op_arrow(&raw const env3));
    }
}

pub static GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_test_info_() {
    *GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8588);
        string::ctor_0(t_1.p(), c"GlobalObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectCreateGlobalProxyAcrossReinitializeAndRemote".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/global-object-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_8588::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test>,
                >(TestFactoryImpl::<
                    GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test,
                >::internal_new_248a2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_TestBody_Lambda_127 {
    pub _empty: u8,
}

impl GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_TestBody_Lambda_127 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>, p2: Local<Object>, p3: Local<Value>) -> bool {
        Self::call(std::ptr::null::<Self>(), p1, p2, p3)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize, p2: usize) -> bool {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize, usize) -> bool> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Context>, p2: Local<Object>, p3: Local<Value>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_TestBody_Lambda_129 {
    pub _empty: u8,
}

impl GlobalObjectTest_ObjectCreateGlobalProxyAcrossReinitializeAndRemote_Test_TestBody_Lambda_129 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::call(std::ptr::null::<Self>(), p1, p2)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::__invoke(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Name>, p2: *const PropertyCallbackInfo<Value>) -> Intercepted {
        intercepted::kNo
    }
}
