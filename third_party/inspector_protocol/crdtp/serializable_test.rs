// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/serializable_test.cc

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_e43e};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::tuple::{tuple_i32_i32_i32, tuple_i32_i32_i32_i32_i32_i32};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre_i32_i32_i32, ElementsAre_i32_i32_i32_i32_i32_i32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, PredicateFormatterFromMatcher, internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;

// =============================================================================
// Serializable - An object to be emitted as a sequence of bytes.
// =============================================================================

/// Tests ::Serialize (which invokes ::AppendSerialized).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleExample_vtable {
    pub AppendSerialized: unsafe fn(*const SimpleExample, *mut vector_JsType),
    pub destroy: unsafe fn(*mut SimpleExample),
    pub delete: unsafe fn(*mut SimpleExample),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleExample {
    pub base: Serializable,
    pub contents_: vector_JsType,
}

impl rt::Destroy for SimpleExample {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleExample) { SimpleExample::dtor(this) }
}

pub static SimpleExample_VTABLE: rt::Const<(rt::VTable<SimpleExample_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleExample_vtable {
        AppendSerialized: SimpleExample::AppendSerialized,
        destroy: SimpleExample::dtor,
        delete: |p0| unsafe {
            SimpleExample::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl SimpleExample {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SimpleExample_VTABLE.0.0.slots as *const rt::Table;
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).contents_);
        Serializable::dtor(this as *mut Serializable);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, contents: *const vector_JsType) {
        *(this as *mut Serializable) = Serializable::new();
        (*this).base.vptr = &raw const SimpleExample_VTABLE.0.0.slots as *const rt::Table;
        vector_JsType::__Cr_ctor_T_02379(&raw mut (*this).contents_, contents);
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_JsType) {
        vector_JsType::insert___wrap_iter_const_u8_ptr_0(
            out,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(out)),
            vector_JsType::begin_const(&raw const (*this).contents_),
            vector_JsType::end_const(&raw const (*this).contents_),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableTest_YieldsContents_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableTest_YieldsContents_Test_vtable {
    pub destroy: unsafe fn(*mut SerializableTest_YieldsContents_Test),
    pub delete: unsafe fn(*mut SerializableTest_YieldsContents_Test),
    pub SetUp: unsafe fn(*mut SerializableTest_YieldsContents_Test),
    pub TearDown: unsafe fn(*mut SerializableTest_YieldsContents_Test),
    pub TestBody: unsafe fn(*mut SerializableTest_YieldsContents_Test),
    pub Setup: unsafe fn(*mut SerializableTest_YieldsContents_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SerializableTest_YieldsContents_Test_VTABLE: rt::Const<(
    rt::VTable<SerializableTest_YieldsContents_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SerializableTest_YieldsContents_Test_vtable {
        destroy: SerializableTest_YieldsContents_Test::dtor,
        delete: |p0| unsafe {
            SerializableTest_YieldsContents_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SerializableTest_YieldsContents_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SerializableTest_YieldsContents_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SerializableTest_YieldsContents_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(contents, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(
            contents,
            initializer_list::<u8> { __begin_: &[1u8, 2, 3] as *const [u8; 3] as *const u8, __size_: 3 },
        );
        let _contents = rt::guard(contents);
        rt::local!(foo, SimpleExample);
        SimpleExample::ctor(foo, contents);
        let _foo = rt::guard(foo);
        SimpleExample::AppendSerialized(foo, contents); // Yields contents by appending.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32_i32_i32_i32_i32>>::internal_call_vector_u8_i8_ptr_vector_u8_ref_const_1693_c086b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32_i32_i32_i32_i32>>(ElementsAre_i32_i32_i32_i32_i32_i32(1, 2, 3, 1, 2, 3)), c"contents".as_ptr(), contents);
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
                        c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Yields contents by returning.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_4, vector_JsType);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32_i32>>::internal_call_vector_u8_i8_ptr_vector_u8_ref_const_1693_e92e3(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32_i32>>(ElementsAre_i32_i32_i32(1, 2, 3)), c"foo.Serialize()".as_ptr(), {
                    Serializable::Serialize(t_4.p(), foo as *const Serializable);
                    t_4.live()
                });
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SerializableTest_YieldsContents_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SerializableTest_YieldsContents_Test_test_info_() {
    *SerializableTest_YieldsContents_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e43e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SerializableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"YieldsContents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                32,
            ),
            unique_ptr_e43e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SerializableTest_YieldsContents_Test>>(TestFactoryImpl::<
                        SerializableTest_YieldsContents_Test,
                    >::internal_new_d70ef(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SerializableTest_YieldsContents_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
