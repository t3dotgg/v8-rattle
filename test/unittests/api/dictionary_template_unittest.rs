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
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::HOLE_NAN_INT64_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2,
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

pub unsafe fn v8_str(isolate: *mut Isolate, x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1))
}

pub unsafe fn v8_int(isolate: *mut Isolate, x: i32) -> Local<Integer> { Integer::make(isolate, x) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
    pub base: TestWithContext,
}

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let tpl = DictionaryTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            span::<string_view, *const string_view>::from_arr::<2>(PROPERTY_NAMES.p()),
        );
        let mut values = rt::room!([MaybeLocal<Value>; 2]);
        rt::construct_array(&raw mut values as *mut MaybeLocal<Value>, rt::len(&raw const values), |e_1| {
            *e_1 = MaybeLocal::<Value>::new()
        });
        let instance = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut values),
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        35,
                        string::to_string_view({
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
                        TestWithContext::context(this as *const TestWithContext),
                        Local::<Name>::from_local(v8_str(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            c"a".as_ptr()
                        ))
                    ))),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        37,
                        string::to_string_view({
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
                        TestWithContext::context(this as *const TestWithContext),
                        Local::<Name>::from_local(v8_str(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            c"b".as_ptr()
                        ))
                    ))),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        39,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SetPropertiesAndInstantiateWithoutValues".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 27)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 27), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 27), UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest>, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest>(TestFactoryImpl::<DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_without_values_test())).0) as *mut TestFactoryBase)
    };
}

pub static PROPERTY_NAMES: rt::Const<[string_view; 2]> = rt::Const::new([string_view::of(c"a"), string_view::of(c"b")]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITHOUT_VALUES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let tpl = DictionaryTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            span::<string_view, *const string_view>::from_arr::<2>(TEST_BODY_PROPERTY_NAMES.p()),
        );
        let mut values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::new(),
            MaybeLocal::<Value>::from_local_2::<String>(v8_str(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"b_value".as_ptr(),
            )),
        ];
        let instance = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut values),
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        50,
                        string::to_string_view({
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
                        TestWithContext::context(this as *const TestWithContext),
                        Local::<Name>::from_local(v8_str(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            c"a".as_ptr()
                        ))
                    ))),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        52,
                        string::to_string_view({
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
                        TestWithContext::context(this as *const TestWithContext),
                        Local::<Name>::from_local(v8_str(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            c"b".as_ptr()
                        ))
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        54,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SetPropertiesAndInstantiateWithSomeValues".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 42)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 42), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 42), UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest>, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest>(TestFactoryImpl::<DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_with_some_values_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_PROPERTY_NAMES: rt::Const<[string_view; 2]> =
    rt::Const::new([string_view::of(c"a"), string_view::of(c"b")]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let tpl = DictionaryTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            span::<string_view, *const string_view>::from_arr::<2>(
                DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_BODY_PROPERTY_NAMES
                    .p(),
            ),
        );
        let mut values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::from_local_2::<String>(v8_str(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"a_value".as_ptr(),
            )),
            MaybeLocal::<Value>::from_local_2::<String>(v8_str(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"b_value".as_ptr(),
            )),
        ];
        let instance = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut values),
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        66,
                        string::to_string_view({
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
                        TestWithContext::context(this as *const TestWithContext),
                        Local::<Name>::from_local(v8_str(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            c"a".as_ptr()
                        ))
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        68,
                        string::to_string_view({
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
                        TestWithContext::context(this as *const TestWithContext),
                        Local::<Name>::from_local(v8_str(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            c"b".as_ptr()
                        ))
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        70,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SetPropertiesAndInstantiateWithAllValues".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 57)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 57), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 57), UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest>, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest>(TestFactoryImpl::<DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_with_all_values_test())).0) as *mut TestFactoryBase)
    };
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_BODY_PROPERTY_NAMES:
    rt::Const<[string_view; 2]> = rt::Const::new([string_view::of(c"a"), string_view::of(c"b")]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let tpl = DictionaryTemplate::make(TestWithIsolate::isolate(this as *const TestWithIsolate), span::<string_view, *const string_view>::from_arr::<2>(DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_BODY_PROPERTY_NAMES.p()));
        let boxed_int: i32 = 1 << 31;
        let mut values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::new(),
            MaybeLocal::<Value>::from_local_2::<Integer>(v8_int(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                boxed_int,
            )),
        ];
        let instance1 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut values),
        );
        let value1 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const instance1),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(v8_str(TestWithIsolate::isolate(this as *const TestWithIsolate), c"a".as_ptr())),
        ));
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
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            smi,
        ));
        let instance2 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut values),
        );
        let value2 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const instance2),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(v8_str(TestWithIsolate::isolate(this as *const TestWithIsolate), c"a".as_ptr())),
        ));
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
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            boxed_int,
        ));
        let instance3 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut values),
        );
        let value3 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const instance3),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(v8_str(TestWithIsolate::isolate(this as *const TestWithIsolate), c"a".as_ptr())),
        ));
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestPropertyTransitionWithDifferentRepresentation".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 74)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 74), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 74), UniquePtrDictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest>, UniquePtrDictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest>(TestFactoryImpl::<DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest>::new_dictionary_template_test_test_property_transition_with_different_representation_test())).0) as *mut TestFactoryBase)
    };
}

pub static DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<[string_view; 2]> = rt::Const::new([string_view::of(c"q"), string_view::of(c"a")]);

impl DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl DictionaryTemplateTestPrototypeContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let tpl = DictionaryTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            span::<string_view, *const string_view>::from_arr::<2>(
                DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_BODY_PROPERTY_NAMES.p(),
            ),
        );
        let mut fast_values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::from_local_2::<String>(v8_str(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"a_value".as_ptr(),
            )),
            MaybeLocal::<Value>::from_local_2::<String>(v8_str(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"b_value".as_ptr(),
            )),
        ];
        let mut slow_values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::new(),
            MaybeLocal::<Value>::from_local_2::<String>(v8_str(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"b_value".as_ptr(),
            )),
        ];
        let instance1 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut fast_values),
        );
        let object1 = Object::make(TestWithIsolate::isolate(this as *const TestWithIsolate));
        let instance2: Local<Object>;
        let instance3: Local<Object>;
        let object2: Local<Object>;
        {
            let context2 = Context::make(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(scope = ContextScope::construct(context2));
            instance2 = DictionaryTemplate::new_instance(
                Local::<DictionaryTemplate>::arrow(&raw const tpl),
                context2,
                <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut fast_values),
            );
            instance3 = DictionaryTemplate::new_instance(
                Local::<DictionaryTemplate>::arrow(&raw const tpl),
                context2,
                <span<MaybeLocal<Value>>>::from_arr::<2>(&raw mut slow_values),
            );
            object2 = Object::make(TestWithIsolate::isolate(this as *const TestWithIsolate));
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        131,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        132,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        134,
                        string::to_string_view({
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
        expect_true_2!(
            Local::<Value>::eq::<Value>(
                &Object::get_prototype(Local::<Object>::arrow(&raw const instance2)),
                &Object::get_prototype(Local::<Object>::arrow(&raw const instance3))
            ),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance2->GetPrototype() == instance3->GetPrototype()"
        );
    }
}

pub static DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_prototype_context_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PrototypeContext".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 106)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 106), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 106), UniquePtrDictionaryTemplateTestPrototypeContextTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DictionaryTemplateTestPrototypeContextTest>, UniquePtrDictionaryTemplateTestPrototypeContextTest>(TestFactoryImpl::<DictionaryTemplateTestPrototypeContextTest>::new_dictionary_template_test_prototype_context_test())).0) as *mut TestFactoryBase)
    };
}

pub static DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<[string_view; 2]> =
    rt::Const::new([string_view::of(c"a"), string_view::of(c"b")]);

impl DictionaryTemplateTestPrototypeContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl DictionaryTemplateTestHoleNanCanonicalizationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let tpl = DictionaryTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            span::<string_view, *const string_view>::from_arr::<1>(
                DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_BODY_PROPERTY_NAMES.p(),
            ),
        );
        // 1. Create first instance with a normal double to seed the map cache with
        // double representation and const property details.
        let mut values1: [MaybeLocal<Value>; 1] = [MaybeLocal::<Value>::from_local_2::<Number>(Number::make_f64(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            1.25,
        ))];
        let instance1 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<1>(&raw mut values1),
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        149,
                        string::to_string_view({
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
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            hole_nan,
        ))];
        let instance2 = DictionaryTemplate::new_instance(
            Local::<DictionaryTemplate>::arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            <span<MaybeLocal<Value>>>::from_arr::<1>(&raw mut values2),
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        155,
                        string::to_string_view({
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
        let value2 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const instance2),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(v8_str(TestWithIsolate::isolate(this as *const TestWithIsolate), c"a".as_ptr())),
        ));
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        159,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        161,
                        string::to_string_view({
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
                        TestWithContext::context(this as *const TestWithContext),
                        Local::<Value>::from_local(v8_str(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            c"a".as_ptr()
                        )),
                        Local::<Value>::from_local_number(Number::make_f64(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            42.5
                        ))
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/dictionary-template-unittest.cc"),
                        167,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"instance2 ->Set(context(), v8_str(isolate(), \"a\"), v8::Number::New(isolate(), 42.5)) .ToChecked()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let value2_mutated = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const instance2),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(v8_str(TestWithIsolate::isolate(this as *const TestWithIsolate), c"a".as_ptr())),
        ));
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HoleNanCanonicalization".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 138)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 138), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(), 138), UniquePtrDictionaryTemplateTestHoleNanCanonicalizationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DictionaryTemplateTestHoleNanCanonicalizationTest>, UniquePtrDictionaryTemplateTestHoleNanCanonicalizationTest>(TestFactoryImpl::<DictionaryTemplateTestHoleNanCanonicalizationTest>::new_dictionary_template_test_hole_nan_canonicalization_test())).0) as *mut TestFactoryBase)
    };
}

pub static DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<
    [string_view; 1],
> = rt::Const::new([string_view::of(c"a")]);

impl DictionaryTemplateTestHoleNanCanonicalizationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
