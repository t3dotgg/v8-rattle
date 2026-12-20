// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/serializable_test.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrSerializableTestYieldsContentsTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::tuple::{TupleI32I32I32, tuple};
use crate::lib::vector::vector;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::elements_are_i32;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, PredicateFormatterFromMatcher, PredicateFormatterFromMatcherI32, elements_are_2,
    make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;

// =============================================================================
// Serializable - An object to be emitted as a sequence of bytes.
// =============================================================================

/// Tests ::Serialize (which invokes ::AppendSerialized).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleExample {
    pub base: Serializable,
    pub contents: vector<u8, allocator<u8>>,
}

impl SimpleExample {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SIMPLE_EXAMPLE_VTABLE);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).contents);
        Serializable::destroy(this as *mut Serializable);
    }

    #[inline]
    pub unsafe fn new(contents: *const vector<u8, allocator<u8>>) -> Self {
        let mut this =
            Self { base: Serializable::new(), contents: vector::<u8, allocator<u8>>::new_copy_vector(contents) };
        this.base.vptr = rt::table!(SIMPLE_EXAMPLE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn append_serialized(this: *const Self, out: *mut vector<u8, allocator<u8>>) {
        vector::<u8, allocator<u8>>::insert_copy_with_last_str_wrap_iter_2(
            out,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(out)),
            vector::<u8, allocator<u8>>::begin(&raw const (*this).contents),
            vector::<u8, allocator<u8>>::end(&raw const (*this).contents),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleExampleVtable {
    pub append_serialized: unsafe fn(*const SimpleExample, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut SimpleExample),
    pub delete: unsafe fn(*mut SimpleExample),
}

impl rt::Destroy for SimpleExample {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleExample) { SimpleExample::destroy(this) }
}

pub static SIMPLE_EXAMPLE_VTABLE: rt::Const<(rt::VTable<SimpleExampleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleExampleVtable {
        append_serialized: SimpleExample::append_serialized,
        destroy: SimpleExample::destroy,
        delete: |p0| unsafe {
            SimpleExample::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableTestYieldsContentsTest {
    pub base: Test,
}

impl SerializableTestYieldsContentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<u8, allocator<u8>>, contents = vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(&[1, 2, 3])));
        rt::scoped!(SimpleExample, foo = SimpleExample::new(&raw const contents));
        SimpleExample::append_serialized(&raw const foo, &raw mut contents); // Yields contents by appending.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32>>::call::<
                vector<u8, allocator<u8>>,
                ElementsAreMatcher<TupleI32I32I32>,
                6,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32>>(elements_are_2::<i32>(
                    1, 2, 3, 1, 2, 3,
                )),
                c"contents".as_ptr(),
                &raw const contents,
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
                        c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Yields contents by returning.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, vector<u8, allocator<u8>>);
                PredicateFormatterFromMatcherI32::call::<
                    vector<u8, allocator<u8>>,
                    ElementsAreMatcher<tuple<i32, i32, i32>>,
                    3,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<i32, i32, i32>>>(
                        elements_are_i32(1, 2, 3),
                    ),
                    c"foo.Serialize()".as_ptr(),
                    {
                        Serializable::serialize(t.p(), &raw const foo.base);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                        38,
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SerializableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"YieldsContents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                32,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".as_ptr(),
                32,
            ),
            UniquePtrSerializableTestYieldsContentsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SerializableTestYieldsContentsTest>,
                    UniquePtrSerializableTestYieldsContentsTest,
                >(
                    TestFactoryImpl::<SerializableTestYieldsContentsTest>::new_serializable_test_yields_contents_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SerializableTestYieldsContentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SERIALIZABLE_TEST_YIELDS_CONTENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableTestYieldsContentsTestVtable {
    pub destroy: unsafe fn(*mut SerializableTestYieldsContentsTest),
    pub delete: unsafe fn(*mut SerializableTestYieldsContentsTest),
    pub set_up: unsafe fn(*mut SerializableTestYieldsContentsTest),
    pub tear_down: unsafe fn(*mut SerializableTestYieldsContentsTest),
    pub test_body: unsafe fn(*mut SerializableTestYieldsContentsTest),
    pub setup: unsafe fn(*mut SerializableTestYieldsContentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SERIALIZABLE_TEST_YIELDS_CONTENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SerializableTestYieldsContentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SerializableTestYieldsContentsTestVtable {
        destroy: SerializableTestYieldsContentsTest::destroy,
        delete: |p0| unsafe {
            SerializableTestYieldsContentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SerializableTestYieldsContentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
