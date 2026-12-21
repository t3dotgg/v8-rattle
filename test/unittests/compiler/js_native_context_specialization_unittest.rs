// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-native-context-specialization-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrJSNativeContextSpecializationTestGetMaxStringLengthOfStringTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::common::globals::MAX_DOUBLE_STRING_LENGTH;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::String;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_js_native_context_specialization_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTest {
    pub base: GraphTest,
    pub javascript: JSOperatorBuilder,
}

rt::derives!(JSNativeContextSpecializationTest, base: GraphTest);

impl JSNativeContextSpecializationTest {
    #[inline]
    pub unsafe fn construct(&self, num_parameters: i32) {
        GraphTest::construct(self, num_parameters);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_NATIVE_CONTEXT_SPECIALIZATION_TEST_VTABLE));
        self.javascript.construct(self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSNativeContextSpecializationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest {
    pub base: JSNativeContextSpecializationTest,
}

rt::derives!(JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest, base: JSNativeContextSpecializationTest);

impl JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest {
    pub unsafe fn test_body(&self) {
        let str_len: usize = 3;
        let num_len = MAX_DOUBLE_STRING_LENGTH as usize;
        let str_node = self.graph().new_node_2(self.common().heap_constant(Ptr::to(
            &mut Handle_2::<HeapObject>::from_handle(self.canonical_handle_handle::<String>(
                TestWithNativeContext::factory(self).internalize_utf8_string(string_view::of(c"str")),
            )),
        )));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"JSNativeContextSpecialization::GetMaxStringLength(broker(), str_node)".p(), c"str_len".p(), Ptr::to(&mut JSNativeContextSpecialization::get_max_string_length(self.broker(), str_node)), str_len.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".p(),
                        36,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let num_node = self.graph().new_node_2(self.common().number_constant(10.0 / 3.0));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"JSNativeContextSpecialization::GetMaxStringLength(broker(), num_node)".p(), c"num_len".p(), Ptr::to(&mut JSNativeContextSpecialization::get_max_string_length(self.broker(), num_node)), num_len.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".p(),
                    41,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSNativeContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetMaxStringLengthOfString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 28)).0), get_type_id_js_native_context_specialization_test(), SuiteApiResolver::<JSNativeContextSpecializationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".p(), 28), SuiteApiResolver::<JSNativeContextSpecializationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".p(), 28), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSNativeContextSpecializationTestGetMaxStringLengthOfStringTest>(TestFactoryImpl::<JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest>::new_js_native_context_specialization_test_get_max_string_length_of_string_test())).0).release().cast())
    };
}

impl JSNativeContextSpecializationTestGetMaxStringLengthOfStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSNativeContextSpecializationTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_NATIVE_CONTEXT_SPECIALIZATION_TEST_GET_MAX_STRING_LENGTH_OF_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSNativeContextSpecializationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSNativeContextSpecializationTestGetMaxStringLengthOfStringTestVtable {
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
