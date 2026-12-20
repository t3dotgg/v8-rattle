// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-native-context-specialization-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_fe15_afe15, make_unique_T_712};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::common::globals::kMaxDoubleStringLength;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::String_;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_0e6d;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTest {
    pub base: GraphTest,
    pub javascript_: JSOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTest_vtable {
    pub destroy: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub delete: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub SetUp: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub TearDown: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub TestBody: unsafe fn(*mut JSNativeContextSpecializationTest),
    pub Setup: unsafe fn(*mut JSNativeContextSpecializationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSNativeContextSpecializationTest_VTABLE: rt::Const<
    (rt::VTable<JSNativeContextSpecializationTest_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSNativeContextSpecializationTest_vtable {
        destroy: JSNativeContextSpecializationTest::dtor,
        delete: |p0| unsafe {
            JSNativeContextSpecializationTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSNativeContextSpecializationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_parameters: i32) {
        GraphTest::ctor(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) =
            &raw const JSNativeContextSpecializationTest_VTABLE.0.0.slots as *const rt::Table;
        JSOperatorBuilder::ctor(
            &raw mut (*this).javascript_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test {
    pub base: JSNativeContextSpecializationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test_vtable {
    pub destroy: unsafe fn(*mut JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test),
    pub delete: unsafe fn(*mut JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test),
    pub SetUp: unsafe fn(*mut JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test),
    pub TearDown: unsafe fn(*mut JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test),
    pub TestBody: unsafe fn(*mut JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test),
    pub Setup: unsafe fn(
        *mut JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test_VTABLE: rt::Const<(
    rt::VTable<JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test_vtable {
        destroy: JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test::dtor,
        delete: |p0| unsafe {
            JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSNativeContextSpecializationTest::ctor(this as *mut JSNativeContextSpecializationTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_len: usize = 3;
        let num_len = kMaxDoubleStringLength as usize;
        let str_node = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::HeapConstant(
                GraphTest::common(this as *mut GraphTest),
                &Handle::<HeapObject>::new_T_172::<String_>(GraphTest::CanonicalHandle_83::<String_>(
                    this as *mut GraphTest,
                    Factory::InternalizeUtf8String(
                        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"str".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    ),
                )),
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_usize(
                &raw mut gtest_ar,
                c"JSNativeContextSpecialization::GetMaxStringLength(broker(), str_node)".as_ptr(),
                c"str_len".as_ptr(),
                &JSNativeContextSpecialization::GetMaxStringLength(GraphTest::broker(this as *mut GraphTest), str_node),
                &raw const str_len,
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
                        c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let num_node = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::NumberConstant(GraphTest::common(this as *mut GraphTest), 10.0 / 3.0),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_usize(
                &raw mut gtest_ar,
                c"JSNativeContextSpecialization::GetMaxStringLength(broker(), num_node)".as_ptr(),
                c"num_len".as_ptr(),
                &JSNativeContextSpecialization::GetMaxStringLength(GraphTest::broker(this as *mut GraphTest), num_node),
                &raw const num_len,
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
                        c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test_test_info_() {
    *JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fe15_afe15);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JSNativeContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetMaxStringLengthOfString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_0e6d(),
            SuiteApiResolver::<JSNativeContextSpecializationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver::<JSNativeContextSpecializationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/js-native-context-specialization-unittest.cc".as_ptr(),
                28,
            ),
            __Cr_unique_ptr_fe15_afe15::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test>,
                >(TestFactoryImpl::<
                    JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test,
                >::internal_new_1eee1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSNativeContextSpecializationTest_GetMaxStringLengthOfString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JSNativeContextSpecializationTest::dtor(this as *mut JSNativeContextSpecializationTest);
    }
}
