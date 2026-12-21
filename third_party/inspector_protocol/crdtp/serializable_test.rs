// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/serializable_test.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrSerializableTestYieldsContentsTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::elements_are_i32;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_with_6_matchers, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(SimpleExample, base: Serializable);

impl SimpleExample {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SIMPLE_EXAMPLE_VTABLE));
        self.contents.destroy();
        Serializable::destroy(self);
    }

    #[inline]
    pub unsafe fn new(contents: Ptr<vector<u8, allocator<u8>>>) -> Self {
        let mut this = Self { base: Serializable::new(), contents: vector::new_copy(contents) };
        this.vptr = Ptr::new(rt::table!(SIMPLE_EXAMPLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        out.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(out.end_mut()),
            self.contents.begin(),
            self.contents.end(),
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
    unsafe fn destroy(this: *mut SimpleExample) { SimpleExample::destroy(&*this) }
}

pub static SIMPLE_EXAMPLE_VTABLE: rt::Const<(rt::VTable<SimpleExampleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimpleExampleVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableTestYieldsContentsTest {
    pub base: Test,
}

rt::derives!(SerializableTestYieldsContentsTest, base: Test);

impl SerializableTestYieldsContentsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, contents = vector::from_initializer_list(initializer_list::<u8>::of(&[1, 2, 3])));
        rt::scoped!(SimpleExample, foo = SimpleExample::new(contents.p()));
        foo.append_serialized(contents.p()); // Yields contents by appending.
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_6_matchers::<i32>(1, 2, 3, 1, 2, 3)).call_2::<vector<u8, allocator<u8>>, u8, (), 0>(c"contents".p(), contents.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".p(),
                        36,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Yields contents by returning.
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = make_predicate_formatter_from_matcher(elements_are_i32(1, 2, 3));
            rt::temp!(t, vector<u8, allocator<u8>>);
            foo.serialize(t.p());
            a.call_2::<vector<u8, allocator<u8>>, Matcher<Ptr<u8>, u8>, u8, 3>(
                gtest_ar.p(),
                c"foo.Serialize()".p(),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".p(),
                    38,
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
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SerializableTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"YieldsContents".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    32,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".p(),
                32,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/serializable_test.cc".p(),
                32,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSerializableTestYieldsContentsTest>(
                    TestFactoryImpl::<SerializableTestYieldsContentsTest>::new_serializable_test_yields_contents_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SerializableTestYieldsContentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SERIALIZABLE_TEST_YIELDS_CONTENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SerializableTestYieldsContentsTestVtable {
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
