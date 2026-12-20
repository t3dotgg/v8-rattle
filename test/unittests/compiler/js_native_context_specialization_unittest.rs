// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-native-context-specialization-unittest.cc

use crate::lib::memory::{UniquePtrJSNativeContextSpecializationTestGetMaxStringLengthOfStringTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::common::globals::MAX_DOUBLE_STRING_LENGTH;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::String;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_js_native_context_specialization_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTest {
    pub base: GraphTest,
    pub javascript: JSOperatorBuilder,
}

impl JSNativeContextSpecializationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_parameters: i32) {
        GraphTest::construct(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) =
            &raw const JS_NATIVE_CONTEXT_SPECIALIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        JSOperatorBuilder::construct(
            &raw mut (*this).javascript,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTestVtable {
    pub destroy: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub delete: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub set_up: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub tear_down: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub test_body: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub setup: unsafe fn(*mut JSNativeContextSpecializationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_NATIVE_CONTEXT_SPECIALIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<JSNativeContextSpecializationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSNativeContextSpecializationTestVtable {
        destroy: JSNativeContextSpecializationTest::destroy,
        delete: |p0| unsafe {
            JSNativeContextSpecializationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest {
    pub base: JSNativeContextSpecializationTest,
}

impl JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_len: usize = 3;
        let num_len = MAX_DOUBLE_STRING_LENGTH as usize;
        let str_node = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::heap_constant(
                GraphTest::common(this as *mut GraphTest),
                &Handle::<HeapObject>::from_handle::<String>(GraphTest::canonical_handle_handle::<String>(
                    this as *mut GraphTest,
                    Factory::internalize_utf8_string(
                        WithInternalIsolateMixinTestWithContext::factory(
                            this as *const WithInternalIsolateMixinTestWithContext,
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"str".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                )),
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_usize(
                &raw mut gtest_ar,
                c"JSNativeContextSpecialization::GetMaxStringLength(broker(), str_node)".as_ptr(),
                c"str_len".as_ptr(),
                &JSNativeContextSpecialization::get_max_string_length(
                    GraphTest::broker(this as *mut GraphTest),
                    str_node,
                ),
                &raw const str_len,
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
                        c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let num_node = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::number_constant(GraphTest::common(this as *mut GraphTest), 10.0 / 3.0),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_usize(
                &raw mut gtest_ar,
                c"JSNativeContextSpecialization::GetMaxStringLength(broker(), num_node)".as_ptr(),
                c"num_len".as_ptr(),
                &JSNativeContextSpecialization::get_max_string_length(
                    GraphTest::broker(this as *mut GraphTest),
                    num_node,
                ),
                &raw const num_len,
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
                        c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrJSNativeContextSpecializationTestGetMaxStringLengthOfStringTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"JSNativeContextSpecializationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"GetMaxStringLengthOfString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    28,
                );
                t_2.live()
            },
            get_type_id_js_native_context_specialization_test(),
            SuiteApiResolver::<JSNativeContextSpecializationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver::<JSNativeContextSpecializationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                28,
            ),
            UniquePtrJSNativeContextSpecializationTestGetMaxStringLengthOfStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest>>(TestFactoryImplVtable::<JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest>::new_js_native_context_specialization_test_get_max_string_length_of_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSNativeContextSpecializationTest::construct(this as *mut JSNativeContextSpecializationTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const JS_NATIVE_CONTEXT_SPECIALIZATION_TEST_GET_MAX_STRING_LENGTH_OF_STRING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JSNativeContextSpecializationTest::destroy(this as *mut JSNativeContextSpecializationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTestGetMaxStringLengthOfStringTestVtable {
    pub destroy: unsafe fn(*mut JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest),
    pub delete: unsafe fn(*mut JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest),
    pub set_up: unsafe fn(*mut JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest),
    pub tear_down: unsafe fn(*mut JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest),
    pub test_body: unsafe fn(*mut JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest),
    pub setup: unsafe fn(
        *mut JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_NATIVE_CONTEXT_SPECIALIZATION_TEST_GET_MAX_STRING_LENGTH_OF_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSNativeContextSpecializationTestGetMaxStringLengthOfStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSNativeContextSpecializationTestGetMaxStringLengthOfStringTestVtable {
        destroy: JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest::destroy,
        delete: |p0| unsafe {
            JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
