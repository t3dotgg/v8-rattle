// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/remote-object-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::{Name, String_, String__Utf8Value, new_string_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, Signature, constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_89a0, unique_ptr_8dc0, unique_ptr_9ec9, unique_ptr_c2cd, unique_ptr_c8cc,
    unique_ptr_da71,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_8eb79;
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    CmpHelperSTREQ, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};

pub unsafe fn AccessCheck(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    false
}

pub unsafe fn AccessCheck_plain(p0: usize, p1: usize, p2: usize) -> bool {
    AccessCheck(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    NamedGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedGetter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    intercepted::kNo
}

pub unsafe fn Constructor(info: *const FunctionCallbackInfo<Value>) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(FunctionCallbackInfo::<Value>::IsConstructCall(info)),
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
                        __data_: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    32,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"info.IsConstructCall()".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_CreationContextOfRemoteContext_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_CreationContextOfRemoteContext_Test_vtable {
    pub destroy: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteContext_Test),
    pub delete: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteContext_Test),
    pub SetUp: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteContext_Test),
    pub TearDown: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteContext_Test),
    pub TestBody: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteContext_Test),
    pub Setup:
        unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RemoteObjectTest_CreationContextOfRemoteContext_Test_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTest_CreationContextOfRemoteContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTest_CreationContextOfRemoteContext_Test_vtable {
        destroy: RemoteObjectTest_CreationContextOfRemoteContext_Test::dtor,
        delete: |p0| unsafe {
            RemoteObjectTest_CreationContextOfRemoteContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RemoteObjectTest_CreationContextOfRemoteContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RemoteObjectTest_CreationContextOfRemoteContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RemoteObjectTest_CreationContextOfRemoteContext_Test_VTABLE.0.0.slots as *const rt::Table;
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
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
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
        let remote_context = MaybeLocal::<Object>::ToLocalChecked(&mut Context::NewRemoteContext(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            global_template,
            MaybeLocal::<Value>::new(),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::GetCreationContext_Isolate_ptr(
                        Local::<Object>::op_arrow(&raw const remote_context),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )
                    .IsEmpty(),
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
                            __data_: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remote_context->GetCreationContext(isolate()).IsEmpty()".as_ptr(),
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
    }
}

pub static RemoteObjectTest_CreationContextOfRemoteContext_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RemoteObjectTest_CreationContextOfRemoteContext_Test_test_info_() {
    *RemoteObjectTest_CreationContextOfRemoteContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c8cc);
        string::ctor_0(t_1.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CreationContextOfRemoteContext".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 37);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 37), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 37), unique_ptr_c8cc::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<RemoteObjectTest_CreationContextOfRemoteContext_Test>>(TestFactoryImpl::<RemoteObjectTest_CreationContextOfRemoteContext_Test>::internal_new_f1d05());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl RemoteObjectTest_CreationContextOfRemoteContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_CreationContextOfRemoteObject_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_CreationContextOfRemoteObject_Test_vtable {
    pub destroy: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteObject_Test),
    pub delete: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteObject_Test),
    pub SetUp: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteObject_Test),
    pub TearDown: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteObject_Test),
    pub TestBody: unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteObject_Test),
    pub Setup:
        unsafe fn(*mut RemoteObjectTest_CreationContextOfRemoteObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RemoteObjectTest_CreationContextOfRemoteObject_Test_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTest_CreationContextOfRemoteObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTest_CreationContextOfRemoteObject_Test_vtable {
        destroy: RemoteObjectTest_CreationContextOfRemoteObject_Test::dtor,
        delete: |p0| unsafe {
            RemoteObjectTest_CreationContextOfRemoteObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RemoteObjectTest_CreationContextOfRemoteObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RemoteObjectTest_CreationContextOfRemoteObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RemoteObjectTest_CreationContextOfRemoteObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let constructor_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(Constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
            )),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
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
        let remote_object =
            MaybeLocal::<Object>::ToLocalChecked(&mut FunctionTemplate::NewRemoteInstance(
                Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::GetCreationContext_Isolate_ptr(
                        Local::<Object>::op_arrow(&raw const remote_object),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )
                    .IsEmpty(),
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
                            __data_: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        57,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remote_object->GetCreationContext(isolate()).IsEmpty()".as_ptr(),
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
    }
}

pub static RemoteObjectTest_CreationContextOfRemoteObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RemoteObjectTest_CreationContextOfRemoteObject_Test_test_info_() {
    *RemoteObjectTest_CreationContextOfRemoteObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8dc0);
        string::ctor_0(t_1.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CreationContextOfRemoteObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 48);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 48), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 48), unique_ptr_8dc0::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<RemoteObjectTest_CreationContextOfRemoteObject_Test>>(TestFactoryImpl::<RemoteObjectTest_CreationContextOfRemoteObject_Test>::internal_new_263b3());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl RemoteObjectTest_CreationContextOfRemoteObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_RemoteContextInstanceChecks_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_RemoteContextInstanceChecks_Test_vtable {
    pub destroy: unsafe fn(*mut RemoteObjectTest_RemoteContextInstanceChecks_Test),
    pub delete: unsafe fn(*mut RemoteObjectTest_RemoteContextInstanceChecks_Test),
    pub SetUp: unsafe fn(*mut RemoteObjectTest_RemoteContextInstanceChecks_Test),
    pub TearDown: unsafe fn(*mut RemoteObjectTest_RemoteContextInstanceChecks_Test),
    pub TestBody: unsafe fn(*mut RemoteObjectTest_RemoteContextInstanceChecks_Test),
    pub Setup:
        unsafe fn(*mut RemoteObjectTest_RemoteContextInstanceChecks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RemoteObjectTest_RemoteContextInstanceChecks_Test_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTest_RemoteContextInstanceChecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTest_RemoteContextInstanceChecks_Test_vtable {
        destroy: RemoteObjectTest_RemoteContextInstanceChecks_Test::dtor,
        delete: |p0| unsafe {
            RemoteObjectTest_RemoteContextInstanceChecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RemoteObjectTest_RemoteContextInstanceChecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RemoteObjectTest_RemoteContextInstanceChecks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RemoteObjectTest_RemoteContextInstanceChecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let parent_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(Constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let constructor_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(Constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
            )),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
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
        FunctionTemplate::Inherit(
            Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
            parent_template,
        );
        let remote_context = MaybeLocal::<Object>::ToLocalChecked(&mut Context::NewRemoteContext(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const constructor_template)),
            MaybeLocal::<Value>::new(),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FunctionTemplate::HasInstance(
                    Local::<FunctionTemplate>::op_arrow(&raw const parent_template),
                    Local::<Value>::new_T_373::<Object>(remote_context),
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
                            __data_: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parent_template->HasInstance(remote_context)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(FunctionTemplate::HasInstance(
                    Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
                    Local::<Value>::new_T_373::<Object>(remote_context),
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
                            __data_: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"constructor_template->HasInstance(remote_context)".as_ptr(),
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
    }
}

pub static RemoteObjectTest_RemoteContextInstanceChecks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RemoteObjectTest_RemoteContextInstanceChecks_Test_test_info_() {
    *RemoteObjectTest_RemoteContextInstanceChecks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ec9);
        string::ctor_0(t_1.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"RemoteContextInstanceChecks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 60);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 60), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 60), unique_ptr_9ec9::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<RemoteObjectTest_RemoteContextInstanceChecks_Test>>(TestFactoryImpl::<RemoteObjectTest_RemoteContextInstanceChecks_Test>::internal_new_2640b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl RemoteObjectTest_RemoteContextInstanceChecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_TypeOfRemoteContext_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_TypeOfRemoteContext_Test_vtable {
    pub destroy: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteContext_Test),
    pub delete: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteContext_Test),
    pub SetUp: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteContext_Test),
    pub TearDown: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteContext_Test),
    pub TestBody: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteContext_Test),
    pub Setup: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RemoteObjectTest_TypeOfRemoteContext_Test_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTest_TypeOfRemoteContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTest_TypeOfRemoteContext_Test_vtable {
        destroy: RemoteObjectTest_TypeOfRemoteContext_Test::dtor,
        delete: |p0| unsafe {
            RemoteObjectTest_TypeOfRemoteContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RemoteObjectTest_TypeOfRemoteContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RemoteObjectTest_TypeOfRemoteContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RemoteObjectTest_TypeOfRemoteContext_Test_VTABLE.0.0.slots as *const rt::Table;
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
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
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
        let remote_context = MaybeLocal::<Object>::ToLocalChecked(&mut Context::NewRemoteContext(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            global_template,
            MaybeLocal::<Value>::new(),
        ));
        rt::local!(result, String__Utf8Value);
        String__Utf8Value::ctor(
            result,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<Value>::new_T_373::<String_>(Value::TypeOf(
                Local::<Object>::op_arrow(&raw const remote_context) as *mut Value,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
        );
        let _result = rt::guard(result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"object\"".as_ptr(),
                c"*result".as_ptr(),
                c"object".as_ptr(),
                String__Utf8Value::op_deref(result),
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
                        c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static RemoteObjectTest_TypeOfRemoteContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RemoteObjectTest_TypeOfRemoteContext_Test_test_info_() {
    *RemoteObjectTest_TypeOfRemoteContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c2cd);
        string::ctor_0(t_1.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TypeOfRemoteContext".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 79);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 79), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 79), unique_ptr_c2cd::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<RemoteObjectTest_TypeOfRemoteContext_Test>>(TestFactoryImpl::<RemoteObjectTest_TypeOfRemoteContext_Test>::internal_new_72d4d());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl RemoteObjectTest_TypeOfRemoteContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_TypeOfRemoteObject_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_TypeOfRemoteObject_Test_vtable {
    pub destroy: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteObject_Test),
    pub delete: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteObject_Test),
    pub SetUp: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteObject_Test),
    pub TearDown: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteObject_Test),
    pub TestBody: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteObject_Test),
    pub Setup: unsafe fn(*mut RemoteObjectTest_TypeOfRemoteObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RemoteObjectTest_TypeOfRemoteObject_Test_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTest_TypeOfRemoteObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTest_TypeOfRemoteObject_Test_vtable {
        destroy: RemoteObjectTest_TypeOfRemoteObject_Test::dtor,
        delete: |p0| unsafe {
            RemoteObjectTest_TypeOfRemoteObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RemoteObjectTest_TypeOfRemoteObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RemoteObjectTest_TypeOfRemoteObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RemoteObjectTest_TypeOfRemoteObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let constructor_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(Constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
            )),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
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
        let remote_object =
            MaybeLocal::<Object>::ToLocalChecked(&mut FunctionTemplate::NewRemoteInstance(
                Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
            ));
        rt::local!(result, String__Utf8Value);
        String__Utf8Value::ctor(
            result,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<Value>::new_T_373::<String_>(Value::TypeOf(
                Local::<Object>::op_arrow(&raw const remote_object) as *mut Value,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
        );
        let _result = rt::guard(result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"object\"".as_ptr(),
                c"*result".as_ptr(),
                c"object".as_ptr(),
                String__Utf8Value::op_deref(result),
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
                        c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static RemoteObjectTest_TypeOfRemoteObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RemoteObjectTest_TypeOfRemoteObject_Test_test_info_() {
    *RemoteObjectTest_TypeOfRemoteObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_89a0);
        string::ctor_0(t_1.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"TypeOfRemoteObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 91);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 91), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 91), unique_ptr_89a0::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<RemoteObjectTest_TypeOfRemoteObject_Test>>(TestFactoryImpl::<RemoteObjectTest_TypeOfRemoteObject_Test>::internal_new_f7b47());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl RemoteObjectTest_TypeOfRemoteObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_NormalizeRemoteObject_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTest_NormalizeRemoteObject_Test_vtable {
    pub destroy: unsafe fn(*mut RemoteObjectTest_NormalizeRemoteObject_Test),
    pub delete: unsafe fn(*mut RemoteObjectTest_NormalizeRemoteObject_Test),
    pub SetUp: unsafe fn(*mut RemoteObjectTest_NormalizeRemoteObject_Test),
    pub TearDown: unsafe fn(*mut RemoteObjectTest_NormalizeRemoteObject_Test),
    pub TestBody: unsafe fn(*mut RemoteObjectTest_NormalizeRemoteObject_Test),
    pub Setup: unsafe fn(*mut RemoteObjectTest_NormalizeRemoteObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RemoteObjectTest_NormalizeRemoteObject_Test_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTest_NormalizeRemoteObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTest_NormalizeRemoteObject_Test_vtable {
        destroy: RemoteObjectTest_NormalizeRemoteObject_Test::dtor,
        delete: |p0| unsafe {
            RemoteObjectTest_NormalizeRemoteObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RemoteObjectTest_NormalizeRemoteObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RemoteObjectTest_NormalizeRemoteObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RemoteObjectTest_NormalizeRemoteObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let constructor_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(Constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
            )),
            Some(AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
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
        let remote_object =
            MaybeLocal::<Object>::ToLocalChecked(&mut FunctionTemplate::NewRemoteInstance(
                Local::<FunctionTemplate>::op_arrow(&raw const constructor_template),
            ));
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
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<10, 10>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"remoteObj".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            )),
            Local::<Value>::new_T_373::<Object>(remote_object),
        )
        .Check();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"const src = {};for (let i = 0; i < 1200; i++) src['p' + i] = 1;try { Object.assign(remoteObj, src); } catch (e) {}".as_ptr());
    }
}

pub static RemoteObjectTest_NormalizeRemoteObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RemoteObjectTest_NormalizeRemoteObject_Test_test_info_() {
    *RemoteObjectTest_NormalizeRemoteObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da71);
        string::ctor_0(t_1.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"NormalizeRemoteObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 104);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 104), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 104), unique_ptr_da71::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<RemoteObjectTest_NormalizeRemoteObject_Test>>(TestFactoryImpl::<RemoteObjectTest_NormalizeRemoteObject_Test>::internal_new_6e72b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl RemoteObjectTest_NormalizeRemoteObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}
