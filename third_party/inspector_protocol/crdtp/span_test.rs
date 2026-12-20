// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/span_test.cc

use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrSpanComparisonsByteWiseLexicographicalOrderTest, UniquePtrSpanFromTestFromConstCharAndLiteralTest,
    UniquePtrSpanFromTestFromVectorImplicitTest, UniquePtrSpanFromTestFromVectorUint8AndUint16Test, allocator,
    make_unique,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorU16Allocator, VectorWasmType};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, TypeParameterizedTestU8, generate_names,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::span::{
    span_equals, span_from, span_from_string, span_from_vector, span_less_than,
};

/// =============================================================================
/// span - sequence of bytes
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

impl SpanTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SPAN_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl SpanTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SPAN_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest_2<T> {
    pub destroy: unsafe fn(*mut SpanTest<T>),
    pub delete: unsafe fn(*mut SpanTest<T>),
    pub set_up: unsafe fn(*mut SpanTest<T>),
    pub tear_down: unsafe fn(*mut SpanTest<T>),
    pub test_body: unsafe fn(*mut SpanTest<T>),
    pub setup: unsafe fn(*mut SpanTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static SPAN_TEST_U8_VTABLE: rt::Const<(rt::VTable<SpanTest_2<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanTest_2::<u8> {
        destroy: SpanTest::<u8>::destroy,
        delete: |p0| unsafe {
            SpanTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SPAN_TEST_U16_VTABLE: rt::Const<(rt::VTable<SpanTest_2<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanTest_2::<u16> {
        destroy: SpanTest::<u16>::destroy,
        delete: |p0| unsafe {
            SpanTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestEmptyTestVtable<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl SpanTestEmptyTestVtable<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SpanTest::<u8>::construct(this as *mut SpanTest<u8>);
        (*this).base.base.vptr = &raw const SPAN_TEST_EMPTY_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let empty = span::<u8, *const u8>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(empty.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"empty.size()".as_ptr(),
                &0,
                &empty.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"empty.size_bytes()".as_ptr(),
                &0,
                &empty.size_bytes_u8(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*const u8>, __wrap_iter<*const u8>>(
                &raw mut gtest_ar,
                c"empty.begin()".as_ptr(),
                c"empty.end()".as_ptr(),
                &empty.begin(),
                &empty.end(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SpanTest::<u8>::destroy(this as *mut SpanTest<u8>); }
}

impl SpanTestEmptyTestVtable<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SpanTest::<u16>::construct(this as *mut SpanTest<u16>);
        (*this).base.base.vptr = &raw const SPAN_TEST_EMPTY_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let empty = span::<u16, *const u16>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(empty.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"empty.size()".as_ptr(),
                &0,
                &empty.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"empty.size_bytes()".as_ptr(),
                &0,
                &empty.size_bytes(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*const u16>, __wrap_iter<*const u16>>(
                &raw mut gtest_ar,
                c"empty.begin()".as_ptr(),
                c"empty.end()".as_ptr(),
                &empty.begin(),
                &empty.end(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SpanTest::<u16>::destroy(this as *mut SpanTest<u16>); }
}

pub static GTEST_SPAN_TEST_EMPTY_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_span_test_empty_registered() {
    *GTEST_SPAN_TEST_EMPTY_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTestU8::register_str::<SpanTestEmptyTestVtable<u8>, SpanTestEmptyTestVtable<u16>>(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    21,
                );
                t_2.live()
            },
            c"SpanTest".as_ptr(),
            c"Empty".as_ptr(),
            0,
            {
                generate_names::<u8, u16>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestEmptyTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTestEmptyTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTestEmptyTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SpanTestEmptyTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SpanTestEmptyTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SpanTestEmptyTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SpanTestEmptyTestVtable<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SPAN_TEST_EMPTY_TEST_U8_VTABLE: rt::Const<(rt::VTable<SpanTestEmptyTestVtable_2<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTestEmptyTestVtable_2::<u8> {
            destroy: SpanTestEmptyTestVtable::<u8>::destroy,
            delete: |p0| unsafe {
                SpanTestEmptyTestVtable::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpanTestEmptyTestVtable::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static SPAN_TEST_EMPTY_TEST_U16_VTABLE: rt::Const<(rt::VTable<SpanTestEmptyTestVtable_2<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTestEmptyTestVtable_2::<u16> {
            destroy: SpanTestEmptyTestVtable::<u16>::destroy,
            delete: |p0| unsafe {
                SpanTestEmptyTestVtable::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpanTestEmptyTestVtable::<u16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestSingleItemTestVtable<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl SpanTestSingleItemTestVtable<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SpanTest::<u8>::construct(this as *mut SpanTest<u8>);
        (*this).base.base.vptr = &raw const SPAN_TEST_SINGLE_ITEM_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut single_item: u8 = 42;
        let singular = span::<u8, *const u8>::with_first_ptr_2(&raw mut single_item, 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(singular.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"singular.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"singular.size()".as_ptr(),
                &1,
                &singular.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"sizeof(TypeParam)".as_ptr(),
                c"singular.size_bytes()".as_ptr(),
                &size_of::<u8>(),
                &singular.size_bytes_u8(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*const u8>, __wrap_iter<*const u8>>(
                &raw mut gtest_ar,
                c"singular.begin() + 1".as_ptr(),
                c"singular.end()".as_ptr(),
                &singular.begin().add(1),
                &singular.end(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"singular[0]".as_ptr(),
                &42,
                singular.index(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SpanTest::<u8>::destroy(this as *mut SpanTest<u8>); }
}

impl SpanTestSingleItemTestVtable<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SpanTest::<u16>::construct(this as *mut SpanTest<u16>);
        (*this).base.base.vptr = &raw const SPAN_TEST_SINGLE_ITEM_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut single_item: u16 = 42;
        let singular = span::<u16, *const u16>::with_first_ptr_2(&raw mut single_item, 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(singular.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"singular.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"singular.size()".as_ptr(),
                &1,
                &singular.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"sizeof(TypeParam)".as_ptr(),
                c"singular.size_bytes()".as_ptr(),
                &size_of::<u16>(),
                &singular.size_bytes(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*const u16>, __wrap_iter<*const u16>>(
                &raw mut gtest_ar,
                c"singular.begin() + 1".as_ptr(),
                c"singular.end()".as_ptr(),
                &singular.begin().add(1),
                &singular.end(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"singular[0]".as_ptr(),
                &42,
                singular.index(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SpanTest::<u16>::destroy(this as *mut SpanTest<u16>); }
}

pub static GTEST_SPAN_TEST_SINGLE_ITEM_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_span_test_single_item_registered() {
    *GTEST_SPAN_TEST_SINGLE_ITEM_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTestU8::register_str::<SpanTestSingleItemTestVtable<u8>, SpanTestSingleItemTestVtable<u16>>(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    29,
                );
                t_2.live()
            },
            c"SpanTest".as_ptr(),
            c"SingleItem".as_ptr(),
            0,
            {
                generate_names::<u8, u16>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestSingleItemTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTestSingleItemTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTestSingleItemTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SpanTestSingleItemTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SpanTestSingleItemTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SpanTestSingleItemTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SpanTestSingleItemTestVtable<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SPAN_TEST_SINGLE_ITEM_TEST_U8_VTABLE: rt::Const<(rt::VTable<SpanTestSingleItemTestVtable_2<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTestSingleItemTestVtable_2::<u8> {
            destroy: SpanTestSingleItemTestVtable::<u8>::destroy,
            delete: |p0| unsafe {
                SpanTestSingleItemTestVtable::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpanTestSingleItemTestVtable::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static SPAN_TEST_SINGLE_ITEM_TEST_U16_VTABLE: rt::Const<(rt::VTable<SpanTestSingleItemTestVtable_2<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTestSingleItemTestVtable_2::<u16> {
            destroy: SpanTestSingleItemTestVtable::<u16>::destroy,
            delete: |p0| unsafe {
                SpanTestSingleItemTestVtable::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpanTestSingleItemTestVtable::<u16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestFiveItemsTestVtable<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl SpanTestFiveItemsTestVtable<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SpanTest::<u8>::construct(this as *mut SpanTest<u8>);
        (*this).base.base.vptr = &raw const SPAN_TEST_FIVE_ITEMS_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            test_input = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[31u8, 32, 33, 34, 35] as *const [u8; 5] as *const u8,
                __size: 5
            })
        );
        let five_items = span::<u8, *const u8>::with_first_ptr_2(VectorWasmType::data(test_input), 5);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(five_items.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"five_items.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"five_items.size()".as_ptr(),
                &5,
                &five_items.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"sizeof(TypeParam) * 5".as_ptr(),
                c"five_items.size_bytes()".as_ptr(),
                &(size_of::<u8>() * 5),
                &five_items.size_bytes_u8(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*const u8>, __wrap_iter<*const u8>>(
                &raw mut gtest_ar,
                c"five_items.begin() + 5".as_ptr(),
                c"five_items.end()".as_ptr(),
                &five_items.begin().add(5),
                &five_items.end(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"31".as_ptr(),
                c"five_items[0]".as_ptr(),
                &31,
                five_items.index(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"32".as_ptr(),
                c"five_items[1]".as_ptr(),
                &32,
                five_items.index(1),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"five_items[2]".as_ptr(),
                &33,
                five_items.index(2),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"five_items[3]".as_ptr(),
                &34,
                five_items.index(3),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"35".as_ptr(),
                c"five_items[4]".as_ptr(),
                &35,
                five_items.index(4),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let three_items = five_items.subspan(2, DYNAMIC_EXTENT);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"three_items.size()".as_ptr(),
                &3,
                &three_items.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"three_items[0]".as_ptr(),
                &33,
                three_items.index(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"three_items[1]".as_ptr(),
                &34,
                three_items.index(1),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"35".as_ptr(),
                c"three_items[2]".as_ptr(),
                &35,
                three_items.index(2),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let two_items = five_items.subspan(2, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"two_items.size()".as_ptr(),
                &2,
                &two_items.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"two_items[0]".as_ptr(),
                &33,
                two_items.index(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"two_items[1]".as_ptr(),
                &34,
                two_items.index(1),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SpanTest::<u8>::destroy(this as *mut SpanTest<u8>); }
}

impl SpanTestFiveItemsTestVtable<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SpanTest::<u16>::construct(this as *mut SpanTest<u16>);
        (*this).base.base.vptr = &raw const SPAN_TEST_FIVE_ITEMS_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            test_input = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[31u16, 32, 33, 34, 35] as *const [u16; 5] as *const u16,
                __size: 5
            })
        );
        let five_items = span::<u16, *const u16>::with_first_ptr_2(VectorU16Allocator::data(test_input), 5);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(five_items.empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"five_items.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"five_items.size()".as_ptr(),
                &5,
                &five_items.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"sizeof(TypeParam) * 5".as_ptr(),
                c"five_items.size_bytes()".as_ptr(),
                &(size_of::<u16>() * 5),
                &five_items.size_bytes(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*const u16>, __wrap_iter<*const u16>>(
                &raw mut gtest_ar,
                c"five_items.begin() + 5".as_ptr(),
                c"five_items.end()".as_ptr(),
                &five_items.begin().add(5),
                &five_items.end(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"31".as_ptr(),
                c"five_items[0]".as_ptr(),
                &31,
                five_items.index(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"32".as_ptr(),
                c"five_items[1]".as_ptr(),
                &32,
                five_items.index(1),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"five_items[2]".as_ptr(),
                &33,
                five_items.index(2),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"five_items[3]".as_ptr(),
                &34,
                five_items.index(3),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"35".as_ptr(),
                c"five_items[4]".as_ptr(),
                &35,
                five_items.index(4),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let three_items = five_items.subspan(2, DYNAMIC_EXTENT);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"three_items.size()".as_ptr(),
                &3,
                &three_items.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"three_items[0]".as_ptr(),
                &33,
                three_items.index(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"three_items[1]".as_ptr(),
                &34,
                three_items.index(1),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"35".as_ptr(),
                c"three_items[2]".as_ptr(),
                &35,
                three_items.index(2),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let two_items = five_items.subspan(2, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"two_items.size()".as_ptr(),
                &2,
                &two_items.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"two_items[0]".as_ptr(),
                &33,
                two_items.index(0),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"two_items[1]".as_ptr(),
                &34,
                two_items.index(1),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SpanTest::<u16>::destroy(this as *mut SpanTest<u16>); }
}

pub static GTEST_SPAN_TEST_FIVE_ITEMS_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_span_test_five_items_registered() {
    *GTEST_SPAN_TEST_FIVE_ITEMS_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTestU8::register_str::<SpanTestFiveItemsTestVtable<u8>, SpanTestFiveItemsTestVtable<u16>>(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    39,
                );
                t_2.live()
            },
            c"SpanTest".as_ptr(),
            c"FiveItems".as_ptr(),
            0,
            {
                generate_names::<u8, u16>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestFiveItemsTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTestFiveItemsTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTestFiveItemsTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SpanTestFiveItemsTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SpanTestFiveItemsTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SpanTestFiveItemsTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SpanTestFiveItemsTestVtable<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SPAN_TEST_FIVE_ITEMS_TEST_U8_VTABLE: rt::Const<(rt::VTable<SpanTestFiveItemsTestVtable_2<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTestFiveItemsTestVtable_2::<u8> {
            destroy: SpanTestFiveItemsTestVtable::<u8>::destroy,
            delete: |p0| unsafe {
                SpanTestFiveItemsTestVtable::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpanTestFiveItemsTestVtable::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static SPAN_TEST_FIVE_ITEMS_TEST_U16_VTABLE: rt::Const<(rt::VTable<SpanTestFiveItemsTestVtable_2<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpanTestFiveItemsTestVtable_2::<u16> {
            destroy: SpanTestFiveItemsTestVtable::<u16>::destroy,
            delete: |p0| unsafe {
                SpanTestFiveItemsTestVtable::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpanTestFiveItemsTestVtable::<u16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromConstCharAndLiteralTest {
    pub base: Test,
}

impl SpanFromTestFromConstCharAndLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Testing this is useful because strlen(nullptr) is undefined.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_u8_const(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"SpanFrom(nullptr).data()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                span_from(std::ptr::null::<i8>()).data(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"SpanFrom(nullptr).size()".as_ptr(),
                &0,
                &span_from(std::ptr::null::<i8>()).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let empty: *const i8 = rt::EMPTY.as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_str_str(
                &raw mut gtest_ar,
                c"kEmpty".as_ptr(),
                c"reinterpret_cast<const char*>(SpanFrom(kEmpty).data())".as_ptr(),
                &raw const empty,
                &(span_from(empty).data() as *const i8),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"SpanFrom(kEmpty).size()".as_ptr(),
                &0,
                &span_from(empty).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let foo: *const i8 = c"foo".as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_str_str(
                &raw mut gtest_ar,
                c"kFoo".as_ptr(),
                c"reinterpret_cast<const char*>(SpanFrom(kFoo).data())".as_ptr(),
                &raw const foo,
                &(span_from(foo).data() as *const i8),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"SpanFrom(kFoo).size()".as_ptr(),
                &3,
                &span_from(foo).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"SpanFrom(\"foo\").size()".as_ptr(),
                &3,
                &span_from(c"foo".as_ptr()).size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        75,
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
        rt::temp!(t_4, UniquePtrSpanFromTestFromConstCharAndLiteralTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpanFromTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromConstCharAndLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                62,
            ),
            UniquePtrSpanFromTestFromConstCharAndLiteralTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SpanFromTestFromConstCharAndLiteralTest>>(TestFactoryImplVtable::<SpanFromTestFromConstCharAndLiteralTest>::new_span_from_test_from_const_char_and_literal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpanFromTestFromConstCharAndLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const SPAN_FROM_TEST_FROM_CONST_CHAR_AND_LITERAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromConstCharAndLiteralTestVtable {
    pub destroy: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub delete: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub set_up: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub tear_down: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub test_body: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub setup: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPAN_FROM_TEST_FROM_CONST_CHAR_AND_LITERAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SpanFromTestFromConstCharAndLiteralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanFromTestFromConstCharAndLiteralTestVtable {
        destroy: SpanFromTestFromConstCharAndLiteralTest::destroy,
        delete: |p0| unsafe {
            SpanFromTestFromConstCharAndLiteralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpanFromTestFromConstCharAndLiteralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromVectorUint8AndUint16Test {
    pub base: Test,
}

impl SpanFromTestFromVectorUint8AndUint16Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            foo = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[b'f', b'o', b'o'] as *const [u8; 3] as *const u8,
                __size: 3
            })
        );
        let foo_span = span_from_vector::<u8>(foo);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"foo.size()".as_ptr(),
                c"foo_span.size()".as_ptr(),
                &VectorWasmType::size(foo),
                &foo_span.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(
            bar = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[0xffu16, 0xef, 0xeb] as *const [u16; 3] as *const u16,
                __size: 3
            })
        );
        let bar_span = span_from_vector::<u16>(bar);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"bar.size()".as_ptr(),
                c"bar_span.size()".as_ptr(),
                &VectorU16Allocator::size(bar),
                &bar_span.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SPAN_FROM_TEST_FROM_VECTOR_UINT8_AND_UINT16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_span_from_test_from_vector_uint8_and_uint16_test_test_info() {
    *SPAN_FROM_TEST_FROM_VECTOR_UINT8_AND_UINT16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpanFromTestFromVectorUint8AndUint16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpanFromTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromVectorUint8AndUint16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                78,
            ),
            UniquePtrSpanFromTestFromVectorUint8AndUint16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SpanFromTestFromVectorUint8AndUint16Test>>(TestFactoryImplVtable::<SpanFromTestFromVectorUint8AndUint16Test>::new_span_from_test_from_vector_uint8_and_uint16_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpanFromTestFromVectorUint8AndUint16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const SPAN_FROM_TEST_FROM_VECTOR_UINT8_AND_UINT16_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromVectorUint8AndUint16TestVtable {
    pub destroy: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub delete: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub set_up: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub tear_down: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub test_body: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub setup: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPAN_FROM_TEST_FROM_VECTOR_UINT8_AND_UINT16_TEST_VTABLE: rt::Const<(
    rt::VTable<SpanFromTestFromVectorUint8AndUint16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanFromTestFromVectorUint8AndUint16TestVtable {
        destroy: SpanFromTestFromVectorUint8AndUint16Test::destroy,
        delete: |p0| unsafe {
            SpanFromTestFromVectorUint8AndUint16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpanFromTestFromVectorUint8AndUint16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromVectorImplicitTest {
    pub base: Test,
}

impl SpanFromTestFromVectorImplicitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            foo = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[b'f', b'o', b'o'] as *const [u8; 3] as *const u8,
                __size: 3
            })
        );
        let foo_span = span::<u8, *const u8>::from_r_vector_ref(foo);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"foo.size()".as_ptr(),
                c"foo_span.size()".as_ptr(),
                &VectorWasmType::size(foo),
                &foo_span.size(),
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
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SPAN_FROM_TEST_FROM_VECTOR_IMPLICIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_span_from_test_from_vector_implicit_test_test_info() {
    *SPAN_FROM_TEST_FROM_VECTOR_IMPLICIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpanFromTestFromVectorImplicitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpanFromTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromVectorImplicit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                88,
            ),
            UniquePtrSpanFromTestFromVectorImplicitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SpanFromTestFromVectorImplicitTest>>(TestFactoryImplVtable::<SpanFromTestFromVectorImplicitTest>::new_span_from_test_from_vector_implicit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpanFromTestFromVectorImplicitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SPAN_FROM_TEST_FROM_VECTOR_IMPLICIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromVectorImplicitTestVtable {
    pub destroy: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub delete: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub set_up: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub tear_down: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub test_body: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub setup: unsafe fn(*mut SpanFromTestFromVectorImplicitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPAN_FROM_TEST_FROM_VECTOR_IMPLICIT_TEST_VTABLE: rt::Const<(
    rt::VTable<SpanFromTestFromVectorImplicitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanFromTestFromVectorImplicitTestVtable {
        destroy: SpanFromTestFromVectorImplicitTest::destroy,
        delete: |p0| unsafe {
            SpanFromTestFromVectorImplicitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpanFromTestFromVectorImplicitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanComparisonsByteWiseLexicographicalOrderTest {
    pub base: Test,
}

impl SpanComparisonsByteWiseLexicographicalOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Compare the empty span.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(span_less_than(
                        span::<u8, *const u8>::new(),
                        span::<u8, *const u8>::new()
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(span<uint8_t>(), span<uint8_t>())".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(span_equals(
                        span::<u8, *const u8>::new(),
                        span::<u8, *const u8>::new()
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanEquals(span<uint8_t>(), span<uint8_t>())".as_ptr(),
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
        // Compare message with itself.
        rt::object!(
            basic_string<i8>,
            msg = <basic_string<i8>>::construct_with_s(c"Hello, world".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(span_less_than(
                        span_from_string(msg),
                        span_from_string(msg)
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        101,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(SpanFrom(msg), SpanFrom(msg))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(span_equals(
                        span_from_string(msg),
                        span_from_string(msg)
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanEquals(SpanFrom(msg), SpanFrom(msg))".as_ptr(),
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
        // Compare message and copy.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(span_less_than(
                            span_from_string(msg),
                            span_from_string({
                                <basic_string<i8>>::construct_copy(t.p(), msg);
                                t.live()
                            }),
                        )),
                        expected_result: false,
                    }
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(SpanFrom(msg), SpanFrom(std::string(msg)))".as_ptr(),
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
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(span_equals(
                            span_from_string(msg),
                            span_from_string({
                                <basic_string<i8>>::construct_copy(t.p(), msg);
                                t.live()
                            }),
                        )),
                        expected_result: true,
                    }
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanEquals(SpanFrom(msg), SpanFrom(std::string(msg)))".as_ptr(),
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
        // Compare two messages. |lesser_msg| < |msg| because of the first
        // byte ('A' < 'H').
        rt::object!(
            basic_string<i8>,
            lesser_msg =
                <basic_string<i8>>::construct_with_s(c"A lesser message.".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(span_less_than(
                        span_from_string(lesser_msg),
                        span_from_string(msg)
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(SpanFrom(lesser_msg), SpanFrom(msg))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(span_less_than(
                        span_from_string(msg),
                        span_from_string(lesser_msg)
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanLessThan(SpanFrom(msg), SpanFrom(lesser_msg))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(span_equals(
                        span_from_string(msg),
                        span_from_string(lesser_msg)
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
                            __data: c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        113,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SpanEquals(SpanFrom(msg), SpanFrom(lesser_msg))".as_ptr(),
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

pub static SPAN_COMPARISONS_BYTE_WISE_LEXICOGRAPHICAL_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_span_comparisons_byte_wise_lexicographical_order_test_test_info() {
    *SPAN_COMPARISONS_BYTE_WISE_LEXICOGRAPHICAL_ORDER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpanComparisonsByteWiseLexicographicalOrderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpanComparisons".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ByteWiseLexicographicalOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".as_ptr(),
                94,
            ),
            UniquePtrSpanComparisonsByteWiseLexicographicalOrderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SpanComparisonsByteWiseLexicographicalOrderTest>>(TestFactoryImplVtable::<SpanComparisonsByteWiseLexicographicalOrderTest>::new_span_comparisons_byte_wise_lexicographical_order_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpanComparisonsByteWiseLexicographicalOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const SPAN_COMPARISONS_BYTE_WISE_LEXICOGRAPHICAL_ORDER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanComparisonsByteWiseLexicographicalOrderTestVtable {
    pub destroy: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub delete: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub set_up: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub tear_down: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub test_body: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub setup: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPAN_COMPARISONS_BYTE_WISE_LEXICOGRAPHICAL_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<SpanComparisonsByteWiseLexicographicalOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpanComparisonsByteWiseLexicographicalOrderTestVtable {
        destroy: SpanComparisonsByteWiseLexicographicalOrderTest::destroy,
        delete: |p0| unsafe {
            SpanComparisonsByteWiseLexicographicalOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpanComparisonsByteWiseLexicographicalOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
