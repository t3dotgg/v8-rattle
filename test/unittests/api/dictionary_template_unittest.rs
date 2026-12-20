// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/dictionary-template-unittest.cc

use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Int32, Integer, Name, NewStringType, Number, String};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{DictionaryTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    UniquePtrDictionaryTemplateTestHoleNanCanonicalizationTest, UniquePtrDictionaryTemplateTestPrototypeContextTest,
    UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest,
    UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest,
    UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest,
    UniquePtrDictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest, allocator, make_unique,
};
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::HOLE_NAN_INT64_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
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
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn v8_str(isolate: *mut Isolate, x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1))
}

pub unsafe fn v8_int(isolate: *mut Isolate, x: i32) -> Local<Integer> { Integer::make(isolate, x) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let tpl = DictionaryTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            SpanStringViewBasicStringViewConst::from_arr::<2>(PROPERTY_NAMES.p()),
        );
        let mut values = rt::room!([MaybeLocal<Value>; 2]);
        rt::construct_array(&raw mut values as *mut MaybeLocal<Value>, rt::len(&raw const values), |e_1| {
            *e_1 = MaybeLocal::<Value>::new()
        });
        let instance = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut values),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(instance.base.base.is_empty()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::to_checked(&Object::has_own_property(
                        Local::<Object>::arrow(&raw const instance),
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
                        Local::<Name>::from_local(v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            c"a".as_ptr()
                        ))
                    ))),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::to_checked(&Object::has_own_property(
                        Local::<Object>::arrow(&raw const instance),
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
                        Local::<Name>::from_local(v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            c"b".as_ptr()
                        ))
                    ))),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
        rt::temp!(t_4, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetPropertiesAndInstantiateWithoutValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest>>(TestFactoryImplVtable::<DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_without_values_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static PROPERTY_NAMES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 2]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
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
            &raw const DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITHOUT_VALUES_TEST_VTABLE.0.0.slots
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
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub setup: unsafe fn(
        *mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITHOUT_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTestVtable {
        destroy: DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest::destroy,
        delete: |p0| unsafe {
            DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let tpl = DictionaryTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            SpanStringViewBasicStringViewConst::from_arr::<2>(TEST_BODY_PROPERTY_NAMES.p()),
        );
        let mut values: [MaybeLocal<Value>; 2] = [MaybeLocal::<Value>::new(), MaybeLocal::<Value>::from_local_2::<String>(v8_str(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"b_value".as_ptr()))];
        let instance = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut values),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(instance.base.base.is_empty()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::to_checked(&Object::has_own_property(
                        Local::<Object>::arrow(&raw const instance),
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
                        Local::<Name>::from_local(v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            c"a".as_ptr()
                        ))
                    ))),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::to_checked(&Object::has_own_property(
                        Local::<Object>::arrow(&raw const instance),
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
                        Local::<Name>::from_local(v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            c"b".as_ptr()
                        ))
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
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

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_set_properties_and_instantiate_with_some_values_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetPropertiesAndInstantiateWithSomeValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest>>(TestFactoryImplVtable::<DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_with_some_values_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_PROPERTY_NAMES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 2]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest {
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
            &raw const DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_VTABLE.0.0.slots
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
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub setup: unsafe fn(
        *mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTestVtable {
        destroy: DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest::destroy,
        delete: |p0| unsafe {
            DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let tpl = DictionaryTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            SpanStringViewBasicStringViewConst::from_arr::<2>(
                DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_BODY_PROPERTY_NAMES
                    .p(),
            ),
        );
        let mut values: [MaybeLocal<Value>; 2] = [MaybeLocal::<Value>::from_local_2::<String>(v8_str(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"a_value".as_ptr())), MaybeLocal::<Value>::from_local_2::<String>(v8_str(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"b_value".as_ptr()))];
        let instance = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut values),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(instance.base.base.is_empty()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        66,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::to_checked(&Object::has_own_property(
                        Local::<Object>::arrow(&raw const instance),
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
                        Local::<Name>::from_local(v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            c"a".as_ptr()
                        ))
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        68,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::to_checked(&Object::has_own_property(
                        Local::<Object>::arrow(&raw const instance),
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
                        Local::<Name>::from_local(v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            c"b".as_ptr()
                        ))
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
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

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_set_properties_and_instantiate_with_all_values_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetPropertiesAndInstantiateWithAllValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest>>(TestFactoryImplVtable::<DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_with_all_values_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_BODY_PROPERTY_NAMES:
    rt::Const<[basic_string_view<i8, CharTraitsI8>; 2]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest {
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
            &raw const DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_VTABLE.0.0.slots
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
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub setup: unsafe fn(
        *mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTestVtable {
        destroy: DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest::destroy,
        delete: |p0| unsafe {
            DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let tpl = DictionaryTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), SpanStringViewBasicStringViewConst::from_arr::<2>(DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_BODY_PROPERTY_NAMES.p()));
        let boxed_int: i32 = 1 << 31;
        let mut values: [MaybeLocal<Value>; 2] = [MaybeLocal::<Value>::new(), MaybeLocal::<Value>::from_local_2::<Integer>(v8_int(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), boxed_int))];
        let instance1 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut values),
        );
        let value1 =
            MaybeLocal::<Value>::to_local_checked(
                &mut Object::get(
                    Local::<Object>::arrow(&raw const instance1),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(
                        v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            c"a".as_ptr(),
                        ),
                    ),
                ),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"Int32::Cast(*value1)->Value()".as_ptr(),
                c"kBoxedInt".as_ptr(),
                &Int32::value(Int32::cast(Local::<Value>::deref(&raw const value1) as *mut Data)),
                &raw const boxed_int,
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
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Now transition from a boxed int to a SMI.
        let smi: i32 = 42;
        values[1] = MaybeLocal::<Value>::from_local_2::<Integer>(v8_int(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            smi,
        ));
        let instance2 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut values),
        );
        let value2 =
            MaybeLocal::<Value>::to_local_checked(
                &mut Object::get(
                    Local::<Object>::arrow(&raw const instance2),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(
                        v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            c"a".as_ptr(),
                        ),
                    ),
                ),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"Int32::Cast(*value2)->Value()".as_ptr(),
                c"kSmi".as_ptr(),
                &Int32::value(Int32::cast(Local::<Value>::deref(&raw const value2) as *mut Data)),
                &raw const smi,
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
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Now from SMI back to a boxed int again, just in case.
        values[1] = MaybeLocal::<Value>::from_local_2::<Integer>(v8_int(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            boxed_int,
        ));
        let instance3 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut values),
        );
        let value3 =
            MaybeLocal::<Value>::to_local_checked(
                &mut Object::get(
                    Local::<Object>::arrow(&raw const instance3),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(
                        v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            c"a".as_ptr(),
                        ),
                    ),
                ),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"Int32::Cast(*value3)->Value()".as_ptr(),
                c"kBoxedInt".as_ptr(),
                &Int32::value(Int32::cast(Local::<Value>::deref(&raw const value3) as *mut Data)),
                &raw const boxed_int,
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
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_test_property_transition_with_different_representation_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestPropertyTransitionWithDifferentRepresentation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrDictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest,
                        >::new_dictionary_template_test_test_property_transition_with_different_representation_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 2]> = rt::Const::new([basic_string_view::<i8, CharTraitsI8> { __data: c"q".as_ptr(), __size: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData }]);

impl DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest {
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
            &raw const DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_VTABLE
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
pub struct DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub setup: unsafe fn(
        *mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTestVtable {
        destroy: DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest::destroy,
        delete: |p0| unsafe {
            DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestPrototypeContextTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DictionaryTemplateTestPrototypeContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let tpl = DictionaryTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            SpanStringViewBasicStringViewConst::from_arr::<2>(
                DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_BODY_PROPERTY_NAMES.p(),
            ),
        );
        let mut fast_values: [MaybeLocal<Value>; 2] = [MaybeLocal::<Value>::from_local_2::<String>(v8_str(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"a_value".as_ptr())), MaybeLocal::<Value>::from_local_2::<String>(v8_str(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"b_value".as_ptr()))];
        let mut slow_values: [MaybeLocal<Value>; 2] = [MaybeLocal::<Value>::new(), MaybeLocal::<Value>::from_local_2::<String>(v8_str(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"b_value".as_ptr()))];
        let instance1 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut fast_values),
        );
        let object1 = Object::make(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let instance2: Local<Object>;
        let instance3: Local<Object>;
        let object2: Local<Object>;
        {
            let context2 = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            rt::object!(scope = ContextScope::construct(context2));
            instance2 = DictionaryTemplate::new_instance(
                Local::<DictionaryTemplate>::arrow(&raw const tpl),
                context2,
                <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut fast_values),
            );
            instance3 = DictionaryTemplate::new_instance(
                Local::<DictionaryTemplate>::arrow(&raw const tpl),
                context2,
                <span<MaybeLocal<Value>>>::from_arr_array_ref::<2>(&raw mut slow_values),
            );
            object2 = Object::make(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ));
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Local::<Value>::eq::<Value>(
                        &Object::get_prototype(Local::<Object>::arrow(&raw const instance1)),
                        &Object::get_prototype(Local::<Object>::arrow(&raw const object1))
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
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1->GetPrototype() == object1->GetPrototype()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Local::<Value>::eq::<Value>(
                        &Object::get_prototype(Local::<Object>::arrow(&raw const instance2)),
                        &Object::get_prototype(Local::<Object>::arrow(&raw const object2))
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
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2->GetPrototype() == object2->GetPrototype()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Local::<Value>::eq::<Value>(
                        &Object::get_prototype(Local::<Object>::arrow(&raw const instance1)),
                        &Object::get_prototype(Local::<Object>::arrow(&raw const instance2))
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1->GetPrototype() == instance2->GetPrototype()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Local::<Value>::eq::<Value>(
                        &Object::get_prototype(Local::<Object>::arrow(&raw const instance2)),
                        &Object::get_prototype(Local::<Object>::arrow(&raw const instance3))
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
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2->GetPrototype() == instance3->GetPrototype()".as_ptr(),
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

pub static DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_prototype_context_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDictionaryTemplateTestPrototypeContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrototypeContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                106,
            ),
            UniquePtrDictionaryTemplateTestPrototypeContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTemplateTestPrototypeContextTest>>(TestFactoryImplVtable::<DictionaryTemplateTestPrototypeContextTest>::new_dictionary_template_test_prototype_context_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<
    [basic_string_view<i8, CharTraitsI8>; 2],
> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
]);

impl DictionaryTemplateTestPrototypeContextTest {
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
            &raw const DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct DictionaryTemplateTestPrototypeContextTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub setup: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestPrototypeContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTestPrototypeContextTestVtable {
        destroy: DictionaryTemplateTestPrototypeContextTest::destroy,
        delete: |p0| unsafe {
            DictionaryTemplateTestPrototypeContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DictionaryTemplateTestPrototypeContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestHoleNanCanonicalizationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DictionaryTemplateTestHoleNanCanonicalizationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let tpl = DictionaryTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            SpanStringViewBasicStringViewConst::from_arr::<1>(
                DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_BODY_PROPERTY_NAMES.p(),
            ),
        );
        // 1. Create first instance with a normal double to seed the map cache with
        // double representation and const property details.
        let mut values1: [MaybeLocal<Value>; 1] = [MaybeLocal::<Value>::from_local_2::<Number>(Number::make_f64(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            1.25,
        ))];
        let instance1 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<1>(&raw mut values1),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(instance1.base.base.is_empty()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        149,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // 2. Create second instance reusing cached map with the hole-NaN bit pattern.
        let hole_nan = bit_cast::<usize, f64>(HOLE_NAN_INT64_STATIC.p());
        let mut values2: [MaybeLocal<Value>; 1] = [MaybeLocal::<Value>::from_local_2::<Number>(Number::make_f64(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            hole_nan,
        ))];
        let instance2 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <span<MaybeLocal<Value>>>::from_arr_array_ref::<1>(&raw mut values2),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(instance2.base.base.is_empty()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let value2 =
            MaybeLocal::<Value>::to_local_checked(
                &mut Object::get(
                    Local::<Object>::arrow(&raw const instance2),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(
                        v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            c"a".as_ptr(),
                        ),
                    ),
                ),
            );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_number(Local::<Value>::arrow(
                        &raw const value2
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value2->IsNumber()".as_ptr(),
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
        let val2 = Number::value(Local::<Number>::arrow(&value2.as_number()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(isnan_f64(val2)),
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
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::isnan(val2)".as_ptr(),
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
        // The property must be mutable and not in Read-Only space.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::to_checked(&Object::set(
                        Local::<Object>::arrow(&raw const instance2),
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
                        Local::<Value>::from_local(v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            c"a".as_ptr()
                        )),
                        Local::<Value>::from_local_number(Number::make_f64(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            42.5
                        ))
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"instance2 ->Set(context(), v8_str(isolate(), \"a\"), v8::Number::New(isolate(), 42.5)) .ToChecked()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let value2_mutated =
            MaybeLocal::<Value>::to_local_checked(
                &mut Object::get(
                    Local::<Object>::arrow(&raw const instance2),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(
                        v8_str(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            c"a".as_ptr(),
                        ),
                    ),
                ),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"value2_mutated.As<v8::Number>()->Value()".as_ptr(),
                c"42.5".as_ptr(),
                &Number::value(Local::<Number>::arrow(&value2_mutated.as_number())),
                &42.5,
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
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_hole_nan_canonicalization_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDictionaryTemplateTestHoleNanCanonicalizationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HoleNanCanonicalization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                138,
            ),
            UniquePtrDictionaryTemplateTestHoleNanCanonicalizationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTemplateTestHoleNanCanonicalizationTest>>(TestFactoryImplVtable::<DictionaryTemplateTestHoleNanCanonicalizationTest>::new_dictionary_template_test_hole_nan_canonicalization_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<
    [basic_string_view<i8, CharTraitsI8>; 1],
> = rt::Const::new([basic_string_view::<i8, CharTraitsI8> {
    __data: c"a".as_ptr(),
    __size: 1,
    _of: std::marker::PhantomData,
}]);

impl DictionaryTemplateTestHoleNanCanonicalizationTest {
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
            &raw const DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct DictionaryTemplateTestHoleNanCanonicalizationTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub setup: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestHoleNanCanonicalizationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTestHoleNanCanonicalizationTestVtable {
        destroy: DictionaryTemplateTestHoleNanCanonicalizationTest::destroy,
        delete: |p0| unsafe {
            DictionaryTemplateTestHoleNanCanonicalizationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DictionaryTemplateTestHoleNanCanonicalizationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
