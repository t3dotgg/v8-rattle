// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/dictionary-template-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Int32, Integer, Name, Number, String_, new_string_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{DictionaryTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_8462_58462, make_unique_T_712, unique_ptr_1bee, unique_ptr_2457, unique_ptr_441f, unique_ptr_d1ad,
    unique_ptr_f86c,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::span::{span_MaybeLocal_Value, span_const_string_view};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::common::globals::kHoleNanInt64_;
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

pub unsafe fn v8_str(isolate: *mut Isolate, x: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, x, new_string_type::kNormal, -1))
}

pub unsafe fn v8_int(isolate: *mut Isolate, x: i32) -> Local<Integer> { Integer::New(isolate, x) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_vtable {
        destroy: DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let tpl = DictionaryTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            span_const_string_view::__Cr_new_T_452_73aef::<2>(
                DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_TestBody_property_names.p(),
            ),
        );
        let mut values: [MaybeLocal<Value>; 2] = {
            let mut v_1 = rt::room!([MaybeLocal<Value>; 2]);
            rt::construct_array(&raw mut v_1 as *mut MaybeLocal<Value>, 2usize, |e_2| {
                *e_2 = MaybeLocal::<Value>::new()
            });
            v_1
        };
        let instance = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut values),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_ToChecked_const_dd023(
                    &Object::HasOwnProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const instance),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(v8_str(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"a".as_ptr(),
                        )),
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_ToChecked_const_dd023(
                    &Object::HasOwnProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const instance),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(v8_str(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"b".as_ptr(),
                        )),
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_test_info_() {
    *DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_441f);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetPropertiesAndInstantiateWithoutValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_441f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test>,
                >(TestFactoryImpl::<
                    DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test,
                >::internal_new_7f53a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_TestBody_property_names: rt::Const<
    [basic_string_view<i8, char_traits_i8>; 2],
> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"b".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_vtable {
        destroy: DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let tpl = DictionaryTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            span_const_string_view::__Cr_new_T_452_73aef::<2>(
                DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_TestBody_property_names.p(),
            ),
        );
        let mut values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::new(),
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"b_value".as_ptr(),
            )),
        ];
        let instance = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut values),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance.base.base.IsEmpty()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_ToChecked_const_dd023(
                    &Object::HasOwnProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const instance),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(v8_str(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"a".as_ptr(),
                        )),
                    ),
                )),
                expected_result: false,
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
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_ToChecked_const_dd023(
                    &Object::HasOwnProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const instance),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(v8_str(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"b".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_test_info_() {
    *DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8462_58462);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetPropertiesAndInstantiateWithSomeValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                42,
            ),
            __Cr_unique_ptr_8462_58462::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test>,
                >(TestFactoryImpl::<
                    DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test,
                >::internal_new_4a16f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_TestBody_property_names: rt::Const<
    [basic_string_view<i8, char_traits_i8>; 2],
> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"b".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_vtable {
        destroy: DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let tpl = DictionaryTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            span_const_string_view::__Cr_new_T_452_73aef::<2>(
                DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_TestBody_property_names.p(),
            ),
        );
        let mut values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"a_value".as_ptr(),
            )),
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"b_value".as_ptr(),
            )),
        ];
        let instance = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut values),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance.base.base.IsEmpty()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        66,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_ToChecked_const_dd023(
                    &Object::HasOwnProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const instance),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(v8_str(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"a".as_ptr(),
                        )),
                    ),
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
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        68,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_ToChecked_const_dd023(
                    &Object::HasOwnProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const instance),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(v8_str(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"b".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_test_info_() {
    *DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2457);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetPropertiesAndInstantiateWithAllValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_2457::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test>,
                >(TestFactoryImpl::<
                    DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test,
                >::internal_new_07f17());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_TestBody_property_names: rt::Const<
    [basic_string_view<i8, char_traits_i8>; 2],
> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"b".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_vtable {
        destroy: DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let tpl = DictionaryTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            span_const_string_view::__Cr_new_T_452_73aef::<2>(
                DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_TestBody_property_names
                    .p(),
            ),
        );
        let kBoxedInt: i32 = 1 << 31;
        let mut values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::new(),
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Integer>(v8_int(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                kBoxedInt,
            )),
        ];
        let instance1 = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut values),
        );
        let value1 = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const instance1),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"Int32::Cast(*value1)->Value()".as_ptr(),
                c"kBoxedInt".as_ptr(),
                &Int32::Value(Int32::Cast(Local::<Value>::op_deref(&raw const value1) as *mut Data)),
                &raw const kBoxedInt,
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
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Now transition from a boxed int to a SMI.
        let kSmi: i32 = 42;
        values[1] = MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Integer>(v8_int(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            kSmi,
        ));
        let instance2 = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut values),
        );
        let value2 = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const instance2),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"Int32::Cast(*value2)->Value()".as_ptr(),
                c"kSmi".as_ptr(),
                &Int32::Value(Int32::Cast(Local::<Value>::op_deref(&raw const value2) as *mut Data)),
                &raw const kSmi,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Now from SMI back to a boxed int again, just in case.
        values[1] = MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Integer>(v8_int(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            kBoxedInt,
        ));
        let instance3 = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut values),
        );
        let value3 = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const instance3),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"Int32::Cast(*value3)->Value()".as_ptr(),
                c"kBoxedInt".as_ptr(),
                &Int32::Value(Int32::Cast(Local::<Value>::op_deref(&raw const value3) as *mut Data)),
                &raw const kBoxedInt,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_test_info_() {
    *DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f86c);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestPropertyTransitionWithDifferentRepresentation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_f86c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test>,
                >(TestFactoryImpl::<
                    DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test,
                >::internal_new_55db1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_TestBody_property_names:
    rt::Const<[basic_string_view<i8, char_traits_i8>; 2]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"q".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_PrototypeContext_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_PrototypeContext_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub Setup: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_PrototypeContext_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_PrototypeContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_PrototypeContext_Test_vtable {
        destroy: DictionaryTemplateTest_PrototypeContext_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_PrototypeContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_PrototypeContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_PrototypeContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_PrototypeContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let tpl = DictionaryTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            span_const_string_view::__Cr_new_T_452_73aef::<2>(
                DictionaryTemplateTest_PrototypeContext_Test_TestBody_property_names.p(),
            ),
        );
        let mut fast_values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"a_value".as_ptr(),
            )),
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"b_value".as_ptr(),
            )),
        ];
        let mut slow_values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::new(),
            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"b_value".as_ptr(),
            )),
        ];
        let instance1 = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut fast_values),
        );
        let object1 = Object::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let instance2: Local<Object>;
        let instance3: Local<Object>;
        let object2: Local<Object>;
        {
            let context2 = Context::New(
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
            rt::local!(scope, Context_Scope);
            Context_Scope::ctor(scope, context2);
            let _scope = rt::guard(scope);
            instance2 = DictionaryTemplate::NewInstance(
                Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
                context2,
                span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut fast_values),
            );
            instance3 = DictionaryTemplate::NewInstance(
                Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
                context2,
                span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<2>(&raw mut slow_values),
            );
            object2 = Object::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Local::<Value>::op_eq::<Value>(
                    &Object::GetPrototype(Local::<Object>::op_arrow(&raw const instance1)),
                    &Object::GetPrototype(Local::<Object>::op_arrow(&raw const object1)),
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
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1->GetPrototype() == object1->GetPrototype()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Local::<Value>::op_eq::<Value>(
                    &Object::GetPrototype(Local::<Object>::op_arrow(&raw const instance2)),
                    &Object::GetPrototype(Local::<Object>::op_arrow(&raw const object2)),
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
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2->GetPrototype() == object2->GetPrototype()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Local::<Value>::op_eq::<Value>(
                    &Object::GetPrototype(Local::<Object>::op_arrow(&raw const instance1)),
                    &Object::GetPrototype(Local::<Object>::op_arrow(&raw const instance2)),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1->GetPrototype() == instance2->GetPrototype()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Local::<Value>::op_eq::<Value>(
                    &Object::GetPrototype(Local::<Object>::op_arrow(&raw const instance2)),
                    &Object::GetPrototype(Local::<Object>::op_arrow(&raw const instance3)),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2->GetPrototype() == instance3->GetPrototype()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_PrototypeContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_PrototypeContext_Test_test_info_() {
    *DictionaryTemplateTest_PrototypeContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d1ad);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrototypeContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_d1ad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DictionaryTemplateTest_PrototypeContext_Test>>(
                    TestFactoryImpl::<DictionaryTemplateTest_PrototypeContext_Test>::internal_new_69859(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_PrototypeContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static DictionaryTemplateTest_PrototypeContext_Test_TestBody_property_names: rt::Const<
    [basic_string_view<i8, char_traits_i8>; 2],
> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"b".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_HoleNanCanonicalization_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_HoleNanCanonicalization_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub Setup:
        unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_HoleNanCanonicalization_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_HoleNanCanonicalization_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_HoleNanCanonicalization_Test_vtable {
        destroy: DictionaryTemplateTest_HoleNanCanonicalization_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_HoleNanCanonicalization_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_HoleNanCanonicalization_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_HoleNanCanonicalization_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_HoleNanCanonicalization_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let tpl = DictionaryTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            span_const_string_view::__Cr_new_T_452_73aef::<1>(
                DictionaryTemplateTest_HoleNanCanonicalization_Test_TestBody_property_names.p(),
            ),
        );
        // 1. Create first instance with a normal double to seed the map cache with
        // double representation and const property details.
        let mut values1: [MaybeLocal<Value>; 1] = [MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Number>(Number::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            1.25,
        ))];
        let instance1 = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<1>(&raw mut values1),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance1.base.base.IsEmpty()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        149,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // 2. Create second instance reusing cached map with the hole-NaN bit pattern.
        let hole_nan = base_bit_cast_T_144_2b5b3::<usize, f64>(kHoleNanInt64_.p());
        let mut values2: [MaybeLocal<Value>; 1] = [MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Number>(Number::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            hole_nan,
        ))];
        let instance2 = DictionaryTemplate::NewInstance(
            Local::<DictionaryTemplate>::op_arrow(&raw const tpl),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            span_MaybeLocal_Value::__Cr_new_T_452_e3f5f::<1>(&raw mut values2),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance2.base.base.IsEmpty()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let value2 = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const instance2),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local::<Value>::op_arrow(
                    &raw const value2,
                ))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value2->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let val2 = Number::Value(Local::<Number>::op_arrow(&value2.v8_As_const_432_fa655::<Number>()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(isnan_f64(val2)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::isnan(val2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe::<bool>::v8_ToChecked_const_dd023(
                    &Object::Set_Local_Context_Local_Value_Local_Value(
                        Local::<Object>::op_arrow(&raw const instance2),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<String_>(v8_str(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"a".as_ptr(),
                        )),
                        Local::<Value>::new_T_373::<Number>(Number::New(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            42.5,
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"instance2 ->Set(context(), v8_str(isolate(), \"a\"), v8::Number::New(isolate(), 42.5)) .ToChecked()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let value2_mutated = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const instance2),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(v8_str(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"value2_mutated.As<v8::Number>()->Value()".as_ptr(),
                c"42.5".as_ptr(),
                &Number::Value(Local::<Number>::op_arrow(&value2_mutated.v8_As_const_432_fa655::<Number>())),
                &42.5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_HoleNanCanonicalization_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_HoleNanCanonicalization_Test_test_info_() {
    *DictionaryTemplateTest_HoleNanCanonicalization_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1bee);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HoleNanCanonicalization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                138,
            ),
            unique_ptr_1bee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DictionaryTemplateTest_HoleNanCanonicalization_Test>>(
                    TestFactoryImpl::<DictionaryTemplateTest_HoleNanCanonicalization_Test>::internal_new_97457(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_HoleNanCanonicalization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static DictionaryTemplateTest_HoleNanCanonicalization_Test_TestBody_property_names: rt::Const<
    [basic_string_view<i8, char_traits_i8>; 1],
> = rt::Const::new([basic_string_view::<i8, char_traits_i8> {
    __data_: c"a".as_ptr(),
    __size_: 1,
    _of: std::marker::PhantomData,
}]);
