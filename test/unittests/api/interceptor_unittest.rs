// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/interceptor-unittest.cc

use crate::experimental::redline::commands::selftest_selection::Call;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, Holder, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{IntegrityLevel, NONE, Object, PropertyDescriptor, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, Number, String, Symbol};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, Intrinsic,
    NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, Template, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::{
    UniquePtrInterceptorLoggingTestDispatchTestTest, UniquePtrInterceptorTestFreezeApiObjectWithInterceptorTest,
    UniquePtrInterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListDisabledFlagTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListEnabledFlagTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListMissingCallbackTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListReceiverModificationTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest,
    UniquePtrInterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest, allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, add_move_str, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorI32Allocator;
use crate::src::api::api::Utils;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::{Map, is_js_interceptor_map};
use crate::src::objects::tagged::Tagged;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_interceptor_logging_test, get_type_id_test_with_context,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixinTestWithContext,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable, get_data,
    make_data,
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
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn named_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    Intercepted::No
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestFreezeApiObjectWithInterceptorTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestFreezeApiObjectWithInterceptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let tmpl = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            None,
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
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const tmpl,
            ))),
            &NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::set_integrity_level(
                            Local::<Object>::arrow(&raw const obj),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            IntegrityLevel::Frozen
                        )
                        .is_nothing()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"obj->SetIntegrityLevel(context(), IntegrityLevel::kFrozen).IsNothing()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        40,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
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
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestFreezeApiObjectWithInterceptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreezeApiObjectWithInterceptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    29,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                29,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                29,
            ),
            UniquePtrInterceptorTestFreezeApiObjectWithInterceptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestFreezeApiObjectWithInterceptorTest>>(TestFactoryImplVtable::<InterceptorTestFreezeApiObjectWithInterceptorTest>::new_interceptor_test_freeze_api_object_with_interceptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestFreezeApiObjectWithInterceptorTest {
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
            &raw const INTERCEPTOR_TEST_FREEZE_API_OBJECT_WITH_INTERCEPTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct InterceptorTestFreezeApiObjectWithInterceptorTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub delete: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub set_up: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub tear_down: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub test_body: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest),
    pub setup: unsafe fn(*mut InterceptorTestFreezeApiObjectWithInterceptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_FREEZE_API_OBJECT_WITH_INTERCEPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestFreezeApiObjectWithInterceptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestFreezeApiObjectWithInterceptorTestVtable {
        destroy: InterceptorTestFreezeApiObjectWithInterceptorTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestFreezeApiObjectWithInterceptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestFreezeApiObjectWithInterceptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_descriptor(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn named_descriptor(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let mut names: [Local<Name>; 4] = [
        Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"enumerable".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
        Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"configurable".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
        Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"writable".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
        Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"value".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ];
    let mut values: [Local<Value>; 4] = [
        Local::<Value>::from_local_boolean(Boolean::make(isolate, true)),
        Local::<Value>::from_local_boolean(Boolean::make(isolate, true)),
        Local::<Value>::from_local_boolean(Boolean::make(isolate, true)),
        Local::<Value>::from_local_number(Number::make_i32(isolate, 42)),
    ];
    // The prototype must be an Object, so that `Object.prototype.get` can be
    // looked up.
    let descriptor = Object::make_with_prototype_or_null(
        isolate,
        Local::<Value>::from_local_object(Object::make(isolate)),
        &raw mut names as *mut Local<Name>,
        &raw mut values as *mut Local<Value>,
        4,
    );
    ReturnValue::<Value>::set_local::<Object>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), descriptor);
    Intercepted::Yes
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let tmpl = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            None,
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
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const tmpl,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer(
                None,
                None,
                Some(named_descriptor_plain),
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Object.prototype.get = 3;obj.x = 4;".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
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
}

pub static INTERCEPTOR_TEST_GET_PROPERTY_DESCRIPTOR_WITH_OBJECT_PROTOTYPE_PROPS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_get_property_descriptor_with_object_prototype_props_test_test_info() {
    *INTERCEPTOR_TEST_GET_PROPERTY_DESCRIPTOR_WITH_OBJECT_PROTOTYPE_PROPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetPropertyDescriptorWithObjectPrototypeProps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrInterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest>>(TestFactoryImplVtable::<InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest>::new_interceptor_test_get_property_descriptor_with_object_prototype_props_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest {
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
            &raw const INTERCEPTOR_TEST_GET_PROPERTY_DESCRIPTOR_WITH_OBJECT_PROTOTYPE_PROPS_TEST_VTABLE.0.0.slots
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
pub struct InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub delete: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub set_up: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub tear_down: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub test_body: unsafe fn(*mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest),
    pub setup: unsafe fn(
        *mut InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_GET_PROPERTY_DESCRIPTOR_WITH_OBJECT_PROTOTYPE_PROPS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTestVtable {
        destroy: InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestGetPropertyDescriptorWithObjectPrototypePropsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorData {
    pub call_count: i32,
    pub items: VectorI32Allocator,
}

impl InterceptorData {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).call_count = 0;
        VectorI32Allocator::construct_from_initializer_list(
            &raw mut (*this).items,
            initializer_list::<i32> { __begin: &[11i32, 22, 33] as *const [i32; 3] as *const i32, __size: 3 },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorI32Allocator::destroy(&raw mut (*this).items); }
}

impl rt::Destroy for InterceptorData {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterceptorData) { InterceptorData::destroy(this) }
}

pub unsafe fn length_getter(info: *const FunctionCallbackInfo<Value>) {
    let data = get_data::<FunctionCallbackInfo<Value>, 0>(info);
    ReturnValue::<Value>::set_u32(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        VectorI32Allocator::size(&raw const (*data).items) as u32,
    );
}

pub unsafe fn indexed_iterable_to_list_callback(info: *const PropertyCallbackInfo<Value>) {
    let data = get_data::<PropertyCallbackInfo<Value>, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info);
    (*data).call_count = (*data).call_count.wrapping_add(1);
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let length = VectorI32Allocator::size(&raw const (*data).items);
    let mut index: usize = 0;
    let array: Local<Array> = {
        rt::temp!(t, function_2<MaybeLocal<Value>>);
        function_2::<MaybeLocal<Value>>::construct::<IndexedIterableToListCallbackClosure>(
            t.p(),
            IndexedIterableToListCallbackClosure { isolate, data, index: &raw mut index },
        );
        MaybeLocal::<Array>::to_local_checked(&mut Array::make_context(context, length, t.live()))
    };
    ReturnValue::<Value>::set_local::<Array>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), array);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedIterableToListCallbackClosure {
    pub isolate: *mut Isolate,
    pub data: *mut InterceptorData,
    pub index: *mut usize,
}

impl IndexedIterableToListCallbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MaybeLocal<Value> {
        if *(*this).index < VectorI32Allocator::size(&raw const (*(*this).data).items) {
            return MaybeLocal::<Value>::from_local_2::<Integer>(Integer::make(
                (*this).isolate,
                *VectorI32Allocator::index(&raw mut (*(*this).data).items, {
                    let v = *(*this).index;
                    *(*this).index = v.wrapping_add(1);
                    v
                }),
            ));
        }
        MaybeLocal::new()
    }
}

impl Call<MaybeLocal<Value>, 0> for IndexedIterableToListCallbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> MaybeLocal<Value> { IndexedIterableToListCallbackClosure::call(this) }
}

pub unsafe fn indexed_getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let data = get_data::<PropertyCallbackInfo<Value>, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info);
    if (index as usize) < VectorI32Allocator::size(&raw const (*data).items) {
        ReturnValue::<Value>::set_i32(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            *VectorI32Allocator::index(&raw mut (*data).items, index as usize),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_getter(p0, p1) as u32
}

pub unsafe fn indexed_query(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    let data =
        get_data::<PropertyCallbackInfo<Integer>, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info);
    if (index as usize) < VectorI32Allocator::size(&raw const (*data).items) {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    indexed_query(p0, p1) as u32
}

pub unsafe fn create_iterable_to_list_interceptor_template(
    isolate: *mut Isolate,
    data: *mut InterceptorData,
    has_callback: bool,
) -> Local<FunctionTemplate> {
    let tmpl = FunctionTemplate::make(
        isolate,
        None,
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
    let data_val = Local::<Value>::from_local_external(make_data(isolate, data as *mut rt::c_void));
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const tmpl,
        ))),
        &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor_and_index_of(
            Some(indexed_getter_plain),
            None,
            Some(indexed_query_plain),
            None,
            None,
            None,
            None,
            None,
            if has_callback { Some(indexed_iterable_to_list_callback) } else { None },
            Local::<Data>::from_local_value(data_val),
            property_handler_flags::NONE,
        ),
    );
    let length_getter = FunctionTemplate::make(
        isolate,
        Some(self::length_getter),
        Local::<Data>::from_local_value(data_val),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    Template::set(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
            &raw const tmpl,
        ))) as *mut Template,
        Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        )),
        Local::<Data>::from_local_integer(Integer::make(isolate, 42)),
        NONE,
    );
    Template::set_accessor_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
            &raw const tmpl,
        ))) as *mut Template,
        Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            rt::literal(b"bar\0"),
            NewStringType::Normal,
        )),
        length_getter,
        Local::<FunctionTemplate>::new(),
        NONE,
    );
    Template::set_intrinsic_data_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
            &raw const tmpl,
        ))) as *mut Template,
        Local::<Name>::from_local_symbol(Symbol::get_iterator(isolate)),
        Intrinsic::ArrayProto_values,
        NONE,
    );
    Template::set_accessor_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
            &raw const tmpl,
        ))) as *mut Template,
        Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
            isolate,
            rt::literal(b"length\0"),
            NewStringType::Normal,
        )),
        length_getter,
        Local::<FunctionTemplate>::new(),
        NONE,
    );
    tmpl
}

pub unsafe fn check_fast_iteration_results(
    test: *mut WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    isolate: *mut Isolate,
    context: Local<Context>,
    var_name: *const i8,
    data: *mut InterceptorData,
    expected_fast: bool,
) {
    let initial_count = (*data).call_count;
    let expected_length = VectorI32Allocator::size(&raw const (*data).items) as u32;
    let mut code_from = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"Array.from(".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            var_name,
        );
        add_move_str(&raw mut code_from, t_2.live(), c")".as_ptr());
    }
    let _code_from = rt::guard(&raw mut code_from);
    let res_from =
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            test as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            <basic_string<i8>>::c_str(&raw const code_from),
        );
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(Value::is_array(Local::<Value>::arrow(
                    &raw const res_from
                ))),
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
                        __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        __size: 48,
                        _of: std::marker::PhantomData,
                    },
                    173,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"res_from->IsArray()".as_ptr(),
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
    let arr_from = res_from.as_array();
    let mut code_spread = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"((...args) => args)(...".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            },
            var_name,
        );
        add_move_str(&raw mut code_spread, t_2.live(), c")".as_ptr());
    }
    let _code_spread = rt::guard(&raw mut code_spread);
    let res_spread =
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            test as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            <basic_string<i8>>::c_str(&raw const code_spread),
        );
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(Value::is_array(Local::<Value>::arrow(
                    &raw const res_spread
                ))),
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
                        __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        __size: 48,
                        _of: std::marker::PhantomData,
                    },
                    179,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"res_spread->IsArray()".as_ptr(),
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
    let arr_spread = res_spread.as_array();
    if expected_fast {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"initial_count + 2".as_ptr(),
                c"data->call_count".as_ptr(),
                &initial_count.wrapping_add(2),
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    } else {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"initial_count".as_ptr(),
                c"data->call_count".as_ptr(),
                &raw const initial_count,
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_u32(
            &raw mut gtest_ar,
            c"expected_length".as_ptr(),
            c"arr_from->Length()".as_ptr(),
            &raw const expected_length,
            &Array::length(Local::<Array>::arrow(&raw const arr_from)),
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
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                    188,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    for i in 0..expected_length {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"data->items[i]".as_ptr(),
                c"arr_from->Get(context, i).ToLocalChecked().As<Integer>()->Value()".as_ptr(),
                VectorI32Allocator::index(&raw mut (*data).items, i as usize),
                &Integer::value(Local::<Integer>::arrow(
                    &MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                        Local::<Array>::arrow(&raw const arr_from) as *mut Object,
                        context,
                        i,
                    ))
                    .as_integer(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_u32(
            &raw mut gtest_ar,
            c"expected_length".as_ptr(),
            c"arr_spread->Length()".as_ptr(),
            &raw const expected_length,
            &Array::length(Local::<Array>::arrow(&raw const arr_spread)),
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
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                    195,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    for i in 0..expected_length {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"data->items[i]".as_ptr(),
                c"arr_spread->Get(context, i).ToLocalChecked().As<Integer>()->Value()".as_ptr(),
                VectorI32Allocator::index(&raw mut (*data).items, i as usize),
                &Integer::value(Local::<Integer>::arrow(
                    &MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                        Local::<Array>::arrow(&raw const arr_spread) as *mut Object,
                        context,
                        i,
                    ))
                    .as_integer(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            enable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            true,
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        // Enabled flag state: callback called for Array.from and spread.
        check_fast_iteration_results(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            c"obj".as_ptr(),
            data,
            true,
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ENABLED_FLAG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_enabled_flag_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ENABLED_FLAG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestIndexedInterceptorIterableToListEnabledFlagTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_EnabledFlag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListEnabledFlagTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest>>(TestFactoryImplVtable::<InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_enabled_flag_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest {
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
            &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ENABLED_FLAG_TEST_VTABLE.0.0.slots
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
pub struct InterceptorTestIndexedInterceptorIterableToListEnabledFlagTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ENABLED_FLAG_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListEnabledFlagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListEnabledFlagTestVtable {
        destroy: InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestIndexedInterceptorIterableToListEnabledFlagTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            disable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, false)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            true,
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        // Disabled flag state: callback not called.
        check_fast_iteration_results(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            c"obj".as_ptr(),
            data,
            false,
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_DISABLED_FLAG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_disabled_flag_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_DISABLED_FLAG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestIndexedInterceptorIterableToListDisabledFlagTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_DisabledFlag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    220,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                220,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListDisabledFlagTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest>>(TestFactoryImplVtable::<InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_disabled_flag_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest {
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
            &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_DISABLED_FLAG_TEST_VTABLE.0.0.slots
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
pub struct InterceptorTestIndexedInterceptorIterableToListDisabledFlagTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_DISABLED_FLAG_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListDisabledFlagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListDisabledFlagTestVtable {
        destroy: InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestIndexedInterceptorIterableToListDisabledFlagTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            enable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            true,
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        // Fresh state: callback called for Array.from and spread.
        check_fast_iteration_results(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            c"obj".as_ptr(),
            data,
            true,
        );
        // Invalidate: add an own property to receiver.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"obj.foo = 'bar';".as_ptr(),
        );
        // Invalidated state: callback not called.
        check_fast_iteration_results(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            c"obj".as_ptr(),
            data,
            false,
        );
        let i_obj = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj)),
        );
        let map = HeapObject::map(i_obj.arrow().arrow().arrow() as *const HeapObject);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_js_interceptor_map(map)),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::IsJSInterceptorMap(map)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JSInterceptorMap::supports_fast_iterable_to_list(
                        cast::<Tagged<Map>, Tagged<JSInterceptorMap>, JSInterceptorMap, Map>(map).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        262,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_RECEIVER_MODIFICATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_receiver_modification_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_RECEIVER_MODIFICATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestIndexedInterceptorIterableToListReceiverModificationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_ReceiverModification".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                236,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListReceiverModificationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest>>(TestFactoryImplVtable::<InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_receiver_modification_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest {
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
            &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_RECEIVER_MODIFICATION_TEST_VTABLE.0.0.slots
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
pub struct InterceptorTestIndexedInterceptorIterableToListReceiverModificationTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_RECEIVER_MODIFICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListReceiverModificationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListReceiverModificationTestVtable {
        destroy: InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestIndexedInterceptorIterableToListReceiverModificationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            enable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            true,
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        // Prototype property modifications that don't shadow length or
        // Symbol.iterator can be healed lazily.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Object.getPrototypeOf(obj).foo = 42;".as_ptr(),
        );
        check_fast_iteration_results(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            c"obj".as_ptr(),
            data,
            true,
        );
        let i_obj = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj)),
        );
        let map = HeapObject::map(i_obj.arrow().arrow().arrow() as *const HeapObject);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_js_interceptor_map(map)),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::IsJSInterceptorMap(map)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JSInterceptorMap::supports_fast_iterable_to_list(
                        cast::<Tagged<Map>, Tagged<JSInterceptorMap>, JSInterceptorMap, Map>(map).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        290,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()".as_ptr(),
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
        // Modifying the length property invalidates the fast interceptor iteration.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Object.defineProperty(Object.getPrototypeOf(obj), 'length', {get: () => 0});".as_ptr(),
        );
        let initial_count = (*data).call_count;
        let res_from =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"Array.from(obj)".as_ptr(),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"res_from.As<Array>()->Length()".as_ptr(),
                &0,
                &Array::length(Local::<Array>::arrow(&res_from.as_array())),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let res_spread =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"((...args) => args)(...obj)".as_ptr(),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"res_spread.As<Array>()->Length()".as_ptr(),
                &0,
                &Array::length(Local::<Array>::arrow(&res_spread.as_array())),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        302,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Interceptor callback should not be called because length is 0.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"initial_count".as_ptr(),
                c"data.call_count".as_ptr(),
                &raw const initial_count,
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let i_obj = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj)),
        );
        let map = HeapObject::map(i_obj.arrow().arrow().arrow() as *const HeapObject);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_js_interceptor_map(map)),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        311,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::IsJSInterceptorMap(map)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JSInterceptorMap::supports_fast_iterable_to_list(
                        cast::<Tagged<Map>, Tagged<JSInterceptorMap>, JSInterceptorMap, Map>(map).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        313,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_MODIFICATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_prototype_modification_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_MODIFICATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_PrototypeModification".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest>>(TestFactoryImplVtable::<InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_prototype_modification_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest {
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
            &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_MODIFICATION_TEST_VTABLE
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
pub struct InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_MODIFICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTestVtable {
        destroy: InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestIndexedInterceptorIterableToListPrototypeModificationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            enable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl_no_cb = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            /* has_callback= */ false,
        );
        let ctor_no_cb = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl_no_cb),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj_no_cb = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor_no_cb),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj_no_cb".as_ptr(),
            Local::<Value>::from_local_object(obj_no_cb),
        );
        // Interceptor without callback uses slow path.
        check_fast_iteration_results(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            c"obj_no_cb".as_ptr(),
            data,
            false,
        );
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_MISSING_CALLBACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_missing_callback_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_MISSING_CALLBACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestIndexedInterceptorIterableToListMissingCallbackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_MissingCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                317,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListMissingCallbackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest>>(TestFactoryImplVtable::<InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_missing_callback_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest {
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
            &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_MISSING_CALLBACK_TEST_VTABLE.0.0.slots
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
pub struct InterceptorTestIndexedInterceptorIterableToListMissingCallbackTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_MISSING_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListMissingCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListMissingCallbackTestVtable {
        destroy: InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestIndexedInterceptorIterableToListMissingCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            enable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            true,
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"0".as_ptr(),
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // 1. Make sure the interceptor's prototype is still in setup mode.
        let prototype = Object::get_prototype(Local::<Object>::arrow(&raw const obj)).as_();
        let i_prototype = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const prototype)),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Map::is_dictionary_map(
                        HeapObject::map(i_prototype.arrow().arrow().arrow() as *const HeapObject).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->is_dictionary_map()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Map::should_be_fast_prototype_map(
                        HeapObject::map(i_prototype.arrow().arrow().arrow() as *const HeapObject).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        351,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->should_be_fast_prototype_map()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // 2. Make Symbol.iterator mutable but keep the value unchanged.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\n      var proto = Object.getPrototypeOf(obj);\n      proto[Symbol.iterator] = function() {};\n      proto[Symbol.iterator] = Array.prototype.values;\n    ".as_ptr());
        (*data).call_count = 0;
        // 3. Trigger fast path and let it switch the prototype to fast mode and
        // perform the necessary checks.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Array.from(obj);".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"1".as_ptr(),
                &raw const (*data).call_count,
                &1,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Map::should_be_fast_prototype_map(
                        HeapObject::map(i_prototype.arrow().arrow().arrow() as *const HeapObject).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        365,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->should_be_fast_prototype_map()".as_ptr(),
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
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"!false".as_ptr(),
                c"i_prototype->HasFastProperties()".as_ptr(),
                &!false,
                &JSReceiver::has_fast_properties(i_prototype.arrow().arrow().arrow() as *const JSReceiver),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // 4. Modify Symbol.iterator again, the fast path shouldn't be taken.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"proto[Symbol.iterator] = function*() { yield 42; };".as_ptr(),
        );
        (*data).call_count = 0;
        // 5. Array.from should now use the custom iterator.
        let res =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"Array.from(obj)".as_ptr(),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"0".as_ptr(),
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array(Local::<Value>::arrow(
                        &raw const res
                    ))),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        376,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res->IsArray()".as_ptr(),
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
        let arr = res.as_array();
        // With the bug, arr->Length() will be 3 and arr[0] will be 11.
        // We want to write a failing test, so we assert what it SHOULD be,
        // and the bug will cause the assertion to fail.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"arr->Length()".as_ptr(),
                &1,
                &Array::length(Local::<Array>::arrow(&raw const arr)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"arr->Get(context(), 0).ToLocalChecked().As<Integer>()->Value()".as_ptr(),
                &42,
                &Integer::value(Local::<Integer>::arrow(
                    &MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                        Local::<Array>::arrow(&raw const arr) as *mut Object,
                        WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                        0,
                    ))
                    .as_integer(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_VALIDITY_CELL_BYPASS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_validity_cell_bypass_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_VALIDITY_CELL_BYPASS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_ValidityCellBypass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    334,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                334,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                334,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest>>(TestFactoryImplVtable::<InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_validity_cell_bypass_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest {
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
            &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_VALIDITY_CELL_BYPASS_TEST_VTABLE.0.0.slots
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
pub struct InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_VALIDITY_CELL_BYPASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTestVtable {
        destroy: InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestIndexedInterceptorIterableToListValidityCellBypassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            enable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            true,
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        let prototype = Object::get_prototype(Local::<Object>::arrow(&raw const obj)).as_();
        let i_prototype = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const prototype)),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Map::is_dictionary_map(
                        HeapObject::map(i_prototype.arrow().arrow().arrow() as *const HeapObject).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        401,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->is_dictionary_map()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Map::should_be_fast_prototype_map(
                        HeapObject::map(i_prototype.arrow().arrow().arrow() as *const HeapObject).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        402,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->should_be_fast_prototype_map()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Accessing a property on the prototype via LoadIC (without calling
        // Array.from or spread) must transition the prototype out of setup mode.
        let res =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"obj.length".as_ptr(),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"res.As<Integer>()->Value()".as_ptr(),
                &3,
                &Integer::value(Local::<Integer>::arrow(&res.as_integer())),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"data.call_count".as_ptr(),
                &0,
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Map::should_be_fast_prototype_map(
                        HeapObject::map(i_prototype.arrow().arrow().arrow() as *const HeapObject).arrow()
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        409,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->should_be_fast_prototype_map()".as_ptr(),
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
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"!false".as_ptr(),
                c"i_prototype->HasFastProperties()".as_ptr(),
                &!false,
                &JSReceiver::has_fast_properties(i_prototype.arrow().arrow().arrow() as *const JSReceiver),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_BECOMES_FAST_ON_PROPERTY_ACCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_prototype_becomes_fast_on_property_access_test_test_info()
 {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_BECOMES_FAST_ON_PROPERTY_ACCESS_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(
            t_4,
            UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest
        );
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                387,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest>>(TestFactoryImplVtable::<InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_prototype_becomes_fast_on_property_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_BECOMES_FAST_ON_PROPERTY_ACCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTestVtable {
    pub destroy:
        unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub tear_down:
        unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub test_body:
        unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_PROTOTYPE_BECOMES_FAST_ON_PROPERTY_ACCESS_TEST_VTABLE: rt::Const<(rt::VTable<InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTestVtable { destroy: InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest::destroy, delete: |p0| unsafe {
        InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: InterceptorTestIndexedInterceptorIterableToListPrototypeBecomesFastOnPropertyAccessTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            enable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            true,
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        // 1. Trigger fast path and create validity cell.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Array.from(obj);".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"1".as_ptr(),
                &raw const (*data).call_count,
                &1,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        427,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // 2. Change prototype to an object with a custom iterator.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\n      var custom_proto = {\n        [Symbol.iterator]: function*() { yield 99; }\n      };\n      Object.setPrototypeOf(obj, custom_proto);\n    ".as_ptr());
        (*data).call_count = 0;
        // 3. Array.from should not take the fast path and must use the custom
        // iterator.
        let res =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"Array.from(obj)".as_ptr(),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"0".as_ptr(),
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array(Local::<Value>::arrow(
                        &raw const res
                    ))),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        442,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res->IsArray()".as_ptr(),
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
        let arr = res.as_array();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"arr->Length()".as_ptr(),
                &1,
                &Array::length(Local::<Array>::arrow(&raw const arr)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        444,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"99".as_ptr(),
                c"arr->Get(context(), 0).ToLocalChecked().As<Integer>()->Value()".as_ptr(),
                &99,
                &Integer::value(Local::<Integer>::arrow(
                    &MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                        Local::<Array>::arrow(&raw const arr) as *mut Object,
                        WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                        0,
                    ))
                    .as_integer(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // 4. Change prototype to null.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Object.setPrototypeOf(obj, null);".as_ptr(),
        );
        (*data).call_count = 0;
        let res_null =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"Array.from(obj)".as_ptr(),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"0".as_ptr(),
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array(Local::<Value>::arrow(
                        &raw const res_null
                    ))),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        452,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_null->IsArray()".as_ptr(),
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
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"res_null.As<Array>()->Length()".as_ptr(),
                &0,
                &Array::length(Local::<Array>::arrow(&res_null.as_array())),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let is_error = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\n      try {\n        ((...args) => args)(...obj);\n        false;\n      } catch (e) {\n        e instanceof TypeError;\n      }\n    ".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_true(Local::<Value>::arrow(
                        &raw const is_error
                    ))),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        463,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"is_error->IsTrue()".as_ptr(),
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
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_SET_PROTOTYPE_BYPASS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_set_prototype_bypass_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_SET_PROTOTYPE_BYPASS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_SetPrototypeBypass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    414,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                414,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                414,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest>>(TestFactoryImplVtable::<InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest>::new_interceptor_test_indexed_interceptor_iterable_to_list_set_prototype_bypass_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest {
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
            &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_SET_PROTOTYPE_BYPASS_TEST_VTABLE.0.0.slots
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
pub struct InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_SET_PROTOTYPE_BYPASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTestVtable {
        destroy: InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestIndexedInterceptorIterableToListSetPrototypeBypassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            enable_flag = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).fast_api_iterable_to_list, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(data = InterceptorData::construct());
        let tmpl = create_iterable_to_list_interceptor_template(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            data,
            true,
        );
        let ctor = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const tmpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const ctor),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(obj),
        );
        // Invalidate the ArrayIterator protector.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Object.getPrototypeOf([][Symbol.iterator]()).next = function(){return {done:true}};".as_ptr(),
        );
        let initial_count = (*data).call_count;
        let res_from =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"Array.from(obj)".as_ptr(),
            );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array(Local::<Value>::arrow(
                        &raw const res_from
                    ))),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_from->IsArray()".as_ptr(),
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
        let arr_from = res_from.as_array();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"arr_from->Length()".as_ptr(),
                &0,
                &Array::length(Local::<Array>::arrow(&raw const arr_from)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let res_spread =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"((...a)=>a)(...obj)".as_ptr(),
            );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_array(Local::<Value>::arrow(
                        &raw const res_spread
                    ))),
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
                            __data: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        491,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_spread->IsArray()".as_ptr(),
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
        let arr_spread = res_spread.as_array();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"arr_spread->Length()".as_ptr(),
                &0,
                &Array::length(Local::<Array>::arrow(&raw const arr_spread)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        493,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"initial_count".as_ptr(),
                c"data.call_count".as_ptr(),
                &raw const initial_count,
                &raw const (*data).call_count,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ARRAY_ITERATOR_PROTECTOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_interceptor_test_indexed_interceptor_iterable_to_list_array_iterator_protector_test_test_info() {
    *INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ARRAY_ITERATOR_PROTECTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexedInterceptorIterableToList_ArrayIteratorProtector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    467,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                467,
            ),
            UniquePtrInterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest,
                        >::new_interceptor_test_indexed_interceptor_iterable_to_list_array_iterator_protector_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest {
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
            &raw const INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ARRAY_ITERATOR_PROTECTOR_TEST_VTABLE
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
pub struct InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTestVtable {
    pub destroy: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub delete: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub set_up: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub tear_down: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub test_body: unsafe fn(*mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest),
    pub setup: unsafe fn(
        *mut InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_TEST_INDEXED_INTERCEPTOR_ITERABLE_TO_LIST_ARRAY_ITERATOR_PROTECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTestVtable {
        destroy: InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest::destroy,
        delete: |p0| unsafe {
            InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorTestIndexedInterceptorIterableToListArrayIteratorProtectorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// namespace internal {

pub const TEST_INTERCEPTOR_TAG: u16 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTest {
    pub base: WithInternalIsolateMixinTestWithContext,
    pub log_is_empty: bool,
    pub log: basic_stringstream,
}

impl InterceptorLoggingTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const INTERCEPTOR_LOGGING_TEST_VTABLE.0.0.slots as *const rt::Table;
        basic_stringstream::destroy(&raw mut (*this).log);
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const INTERCEPTOR_LOGGING_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).log_is_empty = false;
        basic_stringstream::construct(&raw mut (*this).log);
    }

    pub const TEST_INDEX: i32 = 0;

    #[inline]
    pub unsafe fn named_property_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::log_callback::<Value>(info, c"named getter".as_ptr());
        Intercepted::No
    }

    pub unsafe fn named_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_property_getter(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_property_setter(
        name: Local<Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) -> Intercepted {
        Self::log_callback::<Boolean>(info, c"named setter".as_ptr());
        Intercepted::No
    }

    pub unsafe fn named_property_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::named_property_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
    }

    #[inline]
    pub unsafe fn named_property_query(name: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
        Self::log_callback::<Integer>(info, c"named query".as_ptr());
        Intercepted::No
    }

    pub unsafe fn named_property_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::named_property_query(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_property_deleter(name: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
        Self::log_callback::<Boolean>(info, c"named deleter".as_ptr());
        Intercepted::No
    }

    pub unsafe fn named_property_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::named_property_deleter(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn named_property_enumerator(info: *const PropertyCallbackInfo<Array>) {
        Self::log_callback::<Array>(info, c"named enumerator".as_ptr());
    }

    #[inline]
    pub unsafe fn named_property_definer(
        name: Local<Name>,
        desc: *const PropertyDescriptor,
        info: *const PropertyCallbackInfo<Boolean>,
    ) -> Intercepted {
        Self::log_callback::<Boolean>(info, c"named definer".as_ptr());
        Intercepted::No
    }

    pub unsafe fn named_property_definer_plain(
        p0: usize,
        p1: *const PropertyDescriptor,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) -> u32 {
        Self::named_property_definer(rt::same_bytes(p0), p1, p2) as u32
    }

    #[inline]
    pub unsafe fn named_property_descriptor(
        name: Local<Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) -> Intercepted {
        Self::log_callback::<Value>(info, c"named descriptor".as_ptr());
        Intercepted::No
    }

    pub unsafe fn named_property_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::named_property_descriptor(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::log_callback::<Value>(info, c"indexed getter".as_ptr());
        Intercepted::No
    }

    pub unsafe fn indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_property_getter(p0, p1) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_setter(
        index: u32,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) -> Intercepted {
        Self::log_callback::<Boolean>(info, c"indexed setter".as_ptr());
        Intercepted::No
    }

    pub unsafe fn indexed_property_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::indexed_property_setter(p0, rt::same_bytes(p1), p2) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_query(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
        Self::log_callback::<Integer>(info, c"indexed query".as_ptr());
        Intercepted::No
    }

    pub unsafe fn indexed_property_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::indexed_property_query(p0, p1) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_deleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
        Self::log_callback::<Boolean>(info, c"indexed deleter".as_ptr());
        Intercepted::No
    }

    pub unsafe fn indexed_property_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::indexed_property_deleter(p0, p1) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_enumerator(info: *const PropertyCallbackInfo<Array>) {
        Self::log_callback::<Array>(info, c"indexed enumerator".as_ptr());
    }

    #[inline]
    pub unsafe fn indexed_property_definer(
        index: u32,
        desc: *const PropertyDescriptor,
        info: *const PropertyCallbackInfo<Boolean>,
    ) -> Intercepted {
        Self::log_callback::<Boolean>(info, c"indexed definer".as_ptr());
        Intercepted::No
    }

    pub unsafe fn indexed_property_definer_plain(
        p0: u32,
        p1: *const PropertyDescriptor,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) -> u32 {
        Self::indexed_property_definer(p0, p1, p2) as u32
    }

    #[inline]
    pub unsafe fn indexed_property_descriptor(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::log_callback::<Value>(info, c"indexed descriptor".as_ptr());
        Intercepted::No
    }

    pub unsafe fn indexed_property_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::indexed_property_descriptor(p0, p1) as u32
    }

    #[inline]
    pub unsafe fn log_callback<T: Copy>(info: *const PropertyCallbackInfo<T>, callback_name: *const i8)
    where
        PropertyCallbackInfo<T>: Holder,
    {
        let test = Object::get_aligned_pointer_from_internal_field(
            Local::<Object>::arrow(&<PropertyCallbackInfo<T> as Holder>::holder(info)),
            Self::TEST_INDEX,
            TEST_INTERCEPTOR_TAG,
        ) as *mut Self;
        Self::log(test, callback_name);
    }

    #[inline]
    pub unsafe fn log(this: *mut Self, callback_name: *const i8) {
        if (*this).log_is_empty {
            (*this).log_is_empty = false;
        } else {
            print_str(
                (&raw mut (*this).log as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c", ".as_ptr(),
            );
        }
        print_str(
            (&raw mut (*this).log as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            callback_name,
        );
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        // Set up the object that supports full interceptors.
        let templ = ObjectTemplate::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const templ), 1);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::named_property_getter_plain),
                Some(Self::named_property_setter_plain),
                Some(Self::named_property_query_plain),
                Some(Self::named_property_deleter_plain),
                Some(Self::named_property_enumerator),
                Some(Self::named_property_definer_plain),
                Some(Self::named_property_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        ObjectTemplate::set_handler_indexed_property_handler_configuration(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
                Some(Self::indexed_property_getter_plain),
                Some(Self::indexed_property_setter_plain),
                Some(Self::indexed_property_query_plain),
                Some(Self::indexed_property_deleter_plain),
                Some(Self::indexed_property_enumerator),
                Some(Self::indexed_property_definer_plain),
                Some(Self::indexed_property_descriptor_plain),
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        let instance = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        Object::set_aligned_pointer_in_internal_field(
            Local::<Object>::arrow(&raw const instance),
            Self::TEST_INDEX,
            this as *mut rt::c_void,
            TEST_INTERCEPTOR_TAG,
        );
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::set_global_property(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
            c"obj".as_ptr(),
            Local::<Value>::from_local_object(instance),
        );
    }

    #[inline]
    pub unsafe fn run(ret: *mut basic_string<i8>, this: *mut Self, script: *const i8) {
        (*this).log_is_empty = true;
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct(t.p());
            basic_stringstream::str_with_s(&raw mut (*this).log, t.live());
        }
        basic_ios::clear(
            rt::virtual_base::<basic_stringstream, basic_ios>(&raw mut (*this).log, -3),
            ios_base::GOODBIT,
        );
        WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, script);
        basic_stringstream::str(ret, &raw const (*this).log);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTestVtable {
    pub destroy: unsafe fn(*mut InterceptorLoggingTest),
    pub delete: unsafe fn(*mut InterceptorLoggingTest),
    pub set_up: unsafe fn(*mut InterceptorLoggingTest),
    pub tear_down: unsafe fn(*mut InterceptorLoggingTest),
    pub test_body: unsafe fn(*mut InterceptorLoggingTest),
    pub setup: unsafe fn(*mut InterceptorLoggingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_LOGGING_TEST_VTABLE: rt::Const<(rt::VTable<InterceptorLoggingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterceptorLoggingTestVtable {
            destroy: InterceptorLoggingTest::destroy,
            delete: |p0| unsafe {
                InterceptorLoggingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: InterceptorLoggingTest::set_up,
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTestDispatchTestTest {
    pub base: InterceptorLoggingTest,
}

impl InterceptorLoggingTestDispatchTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 37]>(
                    &raw mut gtest_ar,
                    c"Run(\"for (var p in obj) {}\")".as_ptr(),
                    c"\"indexed enumerator, named enumerator\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"for (var p in obj) {}".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"indexed enumerator, named enumerator\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 37]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.keys(obj)\")".as_ptr(),
                    c"\"indexed enumerator, named enumerator\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.keys(obj)".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"indexed enumerator, named enumerator\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 13]>(
                    &raw mut gtest_ar,
                    c"Run(\"obj.foo\")".as_ptr(),
                    c"\"named getter\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(t.p(), this as *mut InterceptorLoggingTest, c"obj.foo".as_ptr());
                        t.live()
                    },
                    rt::literal(b"named getter\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        654,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 15]>(
                    &raw mut gtest_ar,
                    c"Run(\"obj[42]\")".as_ptr(),
                    c"\"indexed getter\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(t.p(), this as *mut InterceptorLoggingTest, c"obj[42]".as_ptr());
                        t.live()
                    },
                    rt::literal(b"indexed getter\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        655,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 44]>(
                    &raw mut gtest_ar,
                    c"Run(\"obj.foo = null\")".as_ptr(),
                    c"\"named setter, named descriptor, named query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"obj.foo = null".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"named setter, named descriptor, named query\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 50]>(
                    &raw mut gtest_ar,
                    c"Run(\"obj[42] = null\")".as_ptr(),
                    c"\"indexed setter, indexed descriptor, indexed query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"obj[42] = null".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"indexed setter, indexed descriptor, indexed query\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        660,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 17]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.getOwnPropertyDescriptor(obj, 'foo')\")".as_ptr(),
                    c"\"named descriptor\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.getOwnPropertyDescriptor(obj, 'foo')".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"named descriptor\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        663,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 19]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.getOwnPropertyDescriptor(obj, 42)\")".as_ptr(),
                    c"\"indexed descriptor\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.getOwnPropertyDescriptor(obj, 42)".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"indexed descriptor\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 46]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 'foo', {value: 42})\")".as_ptr(),
                    c"\"named descriptor, named definer, named setter\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 'foo', {value: 42})".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"named descriptor, named definer, named setter\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 32]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 'foo', {get(){} })\")".as_ptr(),
                    c"\"named descriptor, named definer\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 'foo', {get(){} })".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"named descriptor, named definer\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 32]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 'foo', {set(value){}})\")".as_ptr(),
                    c"\"named descriptor, named definer\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 'foo', {set(value){}})".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"named descriptor, named definer\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 32]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 'foo', {get(){}, set(value){}})\")".as_ptr(),
                    c"\"named descriptor, named definer\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 'foo', {get(){}, set(value){}})".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"named descriptor, named definer\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        675,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 52]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 42, {value: 'foo'})\")".as_ptr(),
                    c"\"indexed descriptor, \" \"indexed definer, indexed setter\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 42, {value: 'foo'})".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"indexed descriptor, indexed definer, indexed setter\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                // then attempt definer first and fallback to setter.
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 12]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.prototype.propertyIsEnumerable.call(obj, 'a')\")".as_ptr(),
                    c"\"named query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.prototype.propertyIsEnumerable.call(obj, 'a')".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"named query\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        683,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 14]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.prototype.propertyIsEnumerable.call(obj, 42)\")".as_ptr(),
                    c"\"indexed query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.prototype.propertyIsEnumerable.call(obj, 42)".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"indexed query\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        685,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 12]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.prototype.hasOwnProperty.call(obj, 'a')\")".as_ptr(),
                    c"\"named query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.prototype.hasOwnProperty.call(obj, 'a')".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"named query\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        688,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 14]>(
                    &raw mut gtest_ar,
                    c"Run(\"Object.prototype.hasOwnProperty.call(obj, '42')\")".as_ptr(),
                    c"\"indexed query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::run(
                            t.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.prototype.hasOwnProperty.call(obj, '42')".as_ptr(),
                        );
                        t.live()
                    },
                    rt::literal(b"indexed query\0"),
                );
            }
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        690,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INTERCEPTOR_LOGGING_TEST_DISPATCH_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interceptor_logging_test_dispatch_test_test_test_info() {
    *INTERCEPTOR_LOGGING_TEST_DISPATCH_TEST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterceptorLoggingTestDispatchTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterceptorLoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    649,
                );
                t_2.live()
            },
            get_type_id_interceptor_logging_test(),
            SuiteApiResolver::<InterceptorLoggingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                649,
            ),
            SuiteApiResolver::<InterceptorLoggingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                649,
            ),
            UniquePtrInterceptorLoggingTestDispatchTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterceptorLoggingTestDispatchTestTest>>(TestFactoryImplVtable::<InterceptorLoggingTestDispatchTestTest>::new_interceptor_logging_test_dispatch_test_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorLoggingTestDispatchTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterceptorLoggingTest::construct(this as *mut InterceptorLoggingTest);
        *(this as *mut *const rt::Table) =
            &raw const INTERCEPTOR_LOGGING_TEST_DISPATCH_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterceptorLoggingTest::destroy(this as *mut InterceptorLoggingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTestDispatchTestTestVtable {
    pub destroy: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub delete: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub set_up: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub tear_down: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub test_body: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest),
    pub setup: unsafe fn(*mut InterceptorLoggingTestDispatchTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERCEPTOR_LOGGING_TEST_DISPATCH_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<InterceptorLoggingTestDispatchTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorLoggingTestDispatchTestTestVtable {
        destroy: InterceptorLoggingTestDispatchTestTest::destroy,
        delete: |p0| unsafe {
            InterceptorLoggingTestDispatchTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { InterceptorLoggingTest::set_up(p0 as *mut InterceptorLoggingTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterceptorLoggingTestDispatchTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
