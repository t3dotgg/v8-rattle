// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/remote-object-unittest.cc

use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_primitive::{Name, NewStringType, String, Utf8Value};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrRemoteObjectTestCreationContextOfRemoteContextTest,
    UniquePtrRemoteObjectTestCreationContextOfRemoteObjectTest, UniquePtrRemoteObjectTestNormalizeRemoteObjectTest,
    UniquePtrRemoteObjectTestRemoteContextInstanceChecksTest, UniquePtrRemoteObjectTestTypeOfRemoteContextTest,
    UniquePtrRemoteObjectTestTypeOfRemoteObjectTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    cmp_helper_streq, get_bool_assertion_failure_message, make_and_register_test_info,
};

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

pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn named_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn constructor(info: *const FunctionCallbackInfo<Value>) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(FunctionCallbackInfo::<Value>::is_construct_call(info)),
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
                    TestPartResultType::FatalFailure,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    32,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"info.IsConstructCall()".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestCreationContextOfRemoteContextTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl RemoteObjectTestCreationContextOfRemoteContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let global_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&raw const global_template),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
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
        let remote_context = MaybeLocal::<Object>::to_local_checked(&mut Context::new_remote_context(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            global_template,
            MaybeLocal::<Value>::new(),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::get_creation_context_with_isolate(
                            Local::<Object>::arrow(&raw const remote_context),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        )
                        .is_empty()
                    ),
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
                            __data: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remote_context->GetCreationContext(isolate()).IsEmpty()".as_ptr(),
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
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRemoteObjectTestCreationContextOfRemoteContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CreationContextOfRemoteContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 37),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 37
            ),
            UniquePtrRemoteObjectTestCreationContextOfRemoteContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RemoteObjectTestCreationContextOfRemoteContextTest>>(TestFactoryImplVtable::<RemoteObjectTestCreationContextOfRemoteContextTest>::new_remote_object_test_creation_context_of_remote_context_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RemoteObjectTestCreationContextOfRemoteContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestCreationContextOfRemoteContextTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub delete: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub setup: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestCreationContextOfRemoteContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTestCreationContextOfRemoteContextTestVtable {
        destroy: RemoteObjectTestCreationContextOfRemoteContextTest::destroy,
        delete: |p0| unsafe {
            RemoteObjectTestCreationContextOfRemoteContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RemoteObjectTestCreationContextOfRemoteContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestCreationContextOfRemoteObjectTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl RemoteObjectTestCreationContextOfRemoteObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let constructor_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const constructor_template,
            ))),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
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
        let remote_object = MaybeLocal::<Object>::to_local_checked(&mut FunctionTemplate::new_remote_instance(
            Local::<FunctionTemplate>::arrow(&raw const constructor_template),
        ));
        expect_true!(Object::get_creation_context_with_isolate(Local::<Object>::arrow(&raw const remote_object), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)).is_empty(), c"../../test/unittests/api/remote-object-unittest.cc", c"remote_object->GetCreationContext(isolate()).IsEmpty()");
    }
}

pub static REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_remote_object_test_creation_context_of_remote_object_test_test_info() {
    *REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRemoteObjectTestCreationContextOfRemoteObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CreationContextOfRemoteObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 48),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 48
            ),
            UniquePtrRemoteObjectTestCreationContextOfRemoteObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RemoteObjectTestCreationContextOfRemoteObjectTest>>(TestFactoryImplVtable::<RemoteObjectTestCreationContextOfRemoteObjectTest>::new_remote_object_test_creation_context_of_remote_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RemoteObjectTestCreationContextOfRemoteObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestCreationContextOfRemoteObjectTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub delete: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub setup: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestCreationContextOfRemoteObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTestCreationContextOfRemoteObjectTestVtable {
        destroy: RemoteObjectTestCreationContextOfRemoteObjectTest::destroy,
        delete: |p0| unsafe {
            RemoteObjectTestCreationContextOfRemoteObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RemoteObjectTestCreationContextOfRemoteObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestRemoteContextInstanceChecksTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl RemoteObjectTestRemoteContextInstanceChecksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let parent_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let constructor_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const constructor_template,
            ))),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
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
        FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const constructor_template), parent_template);
        let remote_context = MaybeLocal::<Object>::to_local_checked(&mut Context::new_remote_context(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const constructor_template)),
            MaybeLocal::<Value>::new(),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FunctionTemplate::has_instance(
                        Local::<FunctionTemplate>::arrow(&raw const parent_template),
                        Local::<Value>::from_local_object(remote_context)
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
                            __data: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parent_template->HasInstance(remote_context)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FunctionTemplate::has_instance(
                        Local::<FunctionTemplate>::arrow(&raw const constructor_template),
                        Local::<Value>::from_local_object(remote_context)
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
                            __data: c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"constructor_template->HasInstance(remote_context)".as_ptr(),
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
    }
}

pub static REMOTE_OBJECT_TEST_REMOTE_CONTEXT_INSTANCE_CHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_remote_object_test_remote_context_instance_checks_test_test_info() {
    *REMOTE_OBJECT_TEST_REMOTE_CONTEXT_INSTANCE_CHECKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRemoteObjectTestRemoteContextInstanceChecksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoteContextInstanceChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    60,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 60),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 60
            ),
            UniquePtrRemoteObjectTestRemoteContextInstanceChecksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RemoteObjectTestRemoteContextInstanceChecksTest>>(TestFactoryImplVtable::<RemoteObjectTestRemoteContextInstanceChecksTest>::new_remote_object_test_remote_context_instance_checks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RemoteObjectTestRemoteContextInstanceChecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REMOTE_OBJECT_TEST_REMOTE_CONTEXT_INSTANCE_CHECKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestRemoteContextInstanceChecksTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub delete: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub setup: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_REMOTE_CONTEXT_INSTANCE_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestRemoteContextInstanceChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTestRemoteContextInstanceChecksTestVtable {
        destroy: RemoteObjectTestRemoteContextInstanceChecksTest::destroy,
        delete: |p0| unsafe {
            RemoteObjectTestRemoteContextInstanceChecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RemoteObjectTestRemoteContextInstanceChecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestTypeOfRemoteContextTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl RemoteObjectTestTypeOfRemoteContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let global_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&raw const global_template),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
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
        let remote_context = MaybeLocal::<Object>::to_local_checked(&mut Context::new_remote_context(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            global_template,
            MaybeLocal::<Value>::new(),
        ));
        rt::object!(result = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Local::<Value>::from_local(Value::type_of(Local::<Object>::arrow(&raw const remote_context) as *mut Value, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)))));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"object\"".as_ptr(),
                c"*result".as_ptr(),
                c"object".as_ptr(),
                Utf8Value::deref(result),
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
                        c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_remote_object_test_type_of_remote_context_test_test_info() {
    *REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRemoteObjectTestTypeOfRemoteContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeOfRemoteContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 79),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 79
            ),
            UniquePtrRemoteObjectTestTypeOfRemoteContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RemoteObjectTestTypeOfRemoteContextTest>>(TestFactoryImplVtable::<RemoteObjectTestTypeOfRemoteContextTest>::new_remote_object_test_type_of_remote_context_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RemoteObjectTestTypeOfRemoteContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestTypeOfRemoteContextTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub delete: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub setup: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestTypeOfRemoteContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTestTypeOfRemoteContextTestVtable {
        destroy: RemoteObjectTestTypeOfRemoteContextTest::destroy,
        delete: |p0| unsafe {
            RemoteObjectTestTypeOfRemoteContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RemoteObjectTestTypeOfRemoteContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestTypeOfRemoteObjectTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl RemoteObjectTestTypeOfRemoteObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let constructor_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const constructor_template,
            ))),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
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
        let remote_object = MaybeLocal::<Object>::to_local_checked(&mut FunctionTemplate::new_remote_instance(
            Local::<FunctionTemplate>::arrow(&raw const constructor_template),
        ));
        rt::object!(result = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Local::<Value>::from_local(Value::type_of(Local::<Object>::arrow(&raw const remote_object) as *mut Value, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)))));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"object\"".as_ptr(),
                c"*result".as_ptr(),
                c"object".as_ptr(),
                Utf8Value::deref(result),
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
                        c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_remote_object_test_type_of_remote_object_test_test_info() {
    *REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRemoteObjectTestTypeOfRemoteObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypeOfRemoteObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 91),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 91
            ),
            UniquePtrRemoteObjectTestTypeOfRemoteObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RemoteObjectTestTypeOfRemoteObjectTest>>(TestFactoryImplVtable::<RemoteObjectTestTypeOfRemoteObjectTest>::new_remote_object_test_type_of_remote_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RemoteObjectTestTypeOfRemoteObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestTypeOfRemoteObjectTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub delete: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub setup: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestTypeOfRemoteObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTestTypeOfRemoteObjectTestVtable {
        destroy: RemoteObjectTestTypeOfRemoteObjectTest::destroy,
        delete: |p0| unsafe {
            RemoteObjectTestTypeOfRemoteObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RemoteObjectTestTypeOfRemoteObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestNormalizeRemoteObjectTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl RemoteObjectTestNormalizeRemoteObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let constructor_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(constructor),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const constructor_template,
            ))),
            Some(access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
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
        let remote_object = MaybeLocal::<Object>::to_local_checked(&mut FunctionTemplate::new_remote_instance(
            Local::<FunctionTemplate>::arrow(&raw const constructor_template),
        ));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        Object::set(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))), context, Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"remoteObj\0"), NewStringType::Normal)), Local::<Value>::from_local_object(remote_object)).check();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"const src = {};for (let i = 0; i < 1200; i++) src['p' + i] = 1;try { Object.assign(remoteObj, src); } catch (e) {}".as_ptr());
    }
}

pub static REMOTE_OBJECT_TEST_NORMALIZE_REMOTE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_remote_object_test_normalize_remote_object_test_test_info() {
    *REMOTE_OBJECT_TEST_NORMALIZE_REMOTE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRemoteObjectTestNormalizeRemoteObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RemoteObjectTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NormalizeRemoteObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 104),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/api/remote-object-unittest.cc".as_ptr(), 104
            ),
            UniquePtrRemoteObjectTestNormalizeRemoteObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RemoteObjectTestNormalizeRemoteObjectTest>>(TestFactoryImplVtable::<RemoteObjectTestNormalizeRemoteObjectTest>::new_remote_object_test_normalize_remote_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RemoteObjectTestNormalizeRemoteObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const REMOTE_OBJECT_TEST_NORMALIZE_REMOTE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestNormalizeRemoteObjectTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub delete: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub setup: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_NORMALIZE_REMOTE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestNormalizeRemoteObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoteObjectTestNormalizeRemoteObjectTestVtable {
        destroy: RemoteObjectTestNormalizeRemoteObjectTest::destroy,
        delete: |p0| unsafe {
            RemoteObjectTestNormalizeRemoteObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RemoteObjectTestNormalizeRemoteObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
