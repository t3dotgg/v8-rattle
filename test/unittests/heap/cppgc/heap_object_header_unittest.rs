// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-object-header-unittest.cc

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, atomic_ref};
use crate::lib::memory::{
    UniquePtrHeapObjectHeaderTestAllocatedSizeTest,
    UniquePtrHeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest,
    UniquePtrHeapObjectHeaderTestConstructorTest, UniquePtrHeapObjectHeaderTestGetGCInfoIndexTest,
    UniquePtrHeapObjectHeaderTestIsLargeObjectTest, UniquePtrHeapObjectHeaderTestMarkObjectAsFullyConstructedTest,
    UniquePtrHeapObjectHeaderTestPayloadEndTest, UniquePtrHeapObjectHeaderTestPayloadTest,
    UniquePtrHeapObjectHeaderTestTryMarkTest, UniquePtrHeapObjectHeaderTestUnmarkTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, ALLOCATION_MASK, AccessMode};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestConstructorTest {
    pub base: Test,
}

impl HeapObjectHeaderTestConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"header.AllocatedSize()".as_ptr(),
                &raw const size,
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const gc_info_index,
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_in_construction::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        26,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsInConstruction()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrHeapObjectHeaderTestConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestConstructorTest>>(TestFactoryImplVtable::<HeapObjectHeaderTestConstructorTest>::new_heap_object_header_test_constructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_OBJECT_HEADER_TEST_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestConstructorTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestConstructorTestVtable {
        destroy: HeapObjectHeaderTestConstructorTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestPayloadTest {
    pub base: Test,
}

impl HeapObjectHeaderTestPayloadTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_str_u8(
                &raw mut gtest_ar,
                c"reinterpret_cast<ConstAddress>(&header) + sizeof(HeapObjectHeader)".as_ptr(),
                c"header.ObjectStart()".as_ptr(),
                &(header as *const u8).add(size_of::<HeapObjectHeader>()),
                &HeapObjectHeader::object_start(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_OBJECT_HEADER_TEST_PAYLOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_payload_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_PAYLOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestPayloadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Payload".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrHeapObjectHeaderTestPayloadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestPayloadTest>>(
                    TestFactoryImplVtable::<HeapObjectHeaderTestPayloadTest>::new_heap_object_header_test_payload_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestPayloadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_OBJECT_HEADER_TEST_PAYLOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestPayloadTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestPayloadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_PAYLOAD_TEST_VTABLE: rt::Const<
    (rt::VTable<HeapObjectHeaderTestPayloadTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestPayloadTestVtable {
        destroy: HeapObjectHeaderTestPayloadTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestPayloadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestPayloadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestPayloadEndTest {
    pub base: Test,
}

impl HeapObjectHeaderTestPayloadEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_str_u8(
                &raw mut gtest_ar,
                c"reinterpret_cast<ConstAddress>(&header) + kSize".as_ptr(),
                c"header.ObjectEnd()".as_ptr(),
                &(header as *const u8).add(size),
                &HeapObjectHeader::object_end(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_OBJECT_HEADER_TEST_PAYLOAD_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_payload_end_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_PAYLOAD_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestPayloadEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PayloadEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                38,
            ),
            UniquePtrHeapObjectHeaderTestPayloadEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestPayloadEndTest>>(TestFactoryImplVtable::<HeapObjectHeaderTestPayloadEndTest>::new_heap_object_header_test_payload_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestPayloadEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_OBJECT_HEADER_TEST_PAYLOAD_END_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestPayloadEndTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_PAYLOAD_END_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestPayloadEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestPayloadEndTestVtable {
        destroy: HeapObjectHeaderTestPayloadEndTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestPayloadEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestPayloadEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestGetGCInfoIndexTest {
    pub base: Test,
}

impl HeapObjectHeaderTestGetGCInfoIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const gc_info_index,
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex<AccessMode::kAtomic>()".as_ptr(),
                &raw const gc_info_index,
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::Atomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_OBJECT_HEADER_TEST_GET_GC_INFO_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_get_gc_info_index_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_GET_GC_INFO_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestGetGCInfoIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetGCInfoIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrHeapObjectHeaderTestGetGCInfoIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestGetGCInfoIndexTest>>(TestFactoryImplVtable::<HeapObjectHeaderTestGetGCInfoIndexTest>::new_heap_object_header_test_get_gc_info_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestGetGCInfoIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HEAP_OBJECT_HEADER_TEST_GET_GC_INFO_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestGetGCInfoIndexTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_GET_GC_INFO_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestGetGCInfoIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestGetGCInfoIndexTestVtable {
        destroy: HeapObjectHeaderTestGetGCInfoIndexTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestGetGCInfoIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestGetGCInfoIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestAllocatedSizeTest {
    pub base: Test,
}

impl HeapObjectHeaderTestAllocatedSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY * 23;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"header.AllocatedSize()".as_ptr(),
                &raw const size,
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        58,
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
                c"kSize".as_ptr(),
                c"header.AllocatedSize<AccessMode::kAtomic>()".as_ptr(),
                &raw const size,
                &HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_OBJECT_HEADER_TEST_ALLOCATED_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_allocated_size_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_ALLOCATED_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestAllocatedSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocatedSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrHeapObjectHeaderTestAllocatedSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestAllocatedSizeTest>>(TestFactoryImplVtable::<HeapObjectHeaderTestAllocatedSizeTest>::new_heap_object_header_test_allocated_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestAllocatedSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_OBJECT_HEADER_TEST_ALLOCATED_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestAllocatedSizeTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_ALLOCATED_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestAllocatedSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestAllocatedSizeTestVtable {
        destroy: HeapObjectHeaderTestAllocatedSizeTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestAllocatedSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestAllocatedSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestIsLargeObjectTest {
    pub base: Test,
}

impl HeapObjectHeaderTestIsLargeObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY * 23;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"header.IsLargeObject()".as_ptr(),
                &false,
                &HeapObjectHeader::is_large_object::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"header.IsLargeObject<AccessMode::kAtomic>()".as_ptr(),
                &false,
                &HeapObjectHeader::is_large_object::<{ AccessMode::Atomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(large_header = HeapObjectHeader::construct(0, (17i32 + 1) as u16));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"large_header.IsLargeObject()".as_ptr(),
                &true,
                &HeapObjectHeader::is_large_object::<{ AccessMode::NonAtomic as u8 }>(large_header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"large_header.IsLargeObject<AccessMode::kAtomic>()".as_ptr(),
                &true,
                &HeapObjectHeader::is_large_object::<{ AccessMode::Atomic as u8 }>(large_header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_OBJECT_HEADER_TEST_IS_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_is_large_object_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_IS_LARGE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestIsLargeObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsLargeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrHeapObjectHeaderTestIsLargeObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestIsLargeObjectTest>>(TestFactoryImplVtable::<HeapObjectHeaderTestIsLargeObjectTest>::new_heap_object_header_test_is_large_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestIsLargeObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HEAP_OBJECT_HEADER_TEST_IS_LARGE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestIsLargeObjectTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_IS_LARGE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestIsLargeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestIsLargeObjectTestVtable {
        destroy: HeapObjectHeaderTestIsLargeObjectTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestIsLargeObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestIsLargeObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestMarkObjectAsFullyConstructedTest {
    pub base: Test,
}

impl HeapObjectHeaderTestMarkObjectAsFullyConstructedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_in_construction::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsInConstruction()".as_ptr(),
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
        HeapObjectHeader::mark_as_fully_constructed(header);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_in_construction::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsInConstruction()".as_ptr(),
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
        // Size shares the same bitfield and should be unaffected by
        // mark_object_as_fully_constructed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"header.AllocatedSize()".as_ptr(),
                &raw const size,
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_OBJECT_HEADER_TEST_MARK_OBJECT_AS_FULLY_CONSTRUCTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_mark_object_as_fully_constructed_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_MARK_OBJECT_AS_FULLY_CONSTRUCTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestMarkObjectAsFullyConstructedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkObjectAsFullyConstructed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrHeapObjectHeaderTestMarkObjectAsFullyConstructedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestMarkObjectAsFullyConstructedTest>>(TestFactoryImplVtable::<HeapObjectHeaderTestMarkObjectAsFullyConstructedTest>::new_heap_object_header_test_mark_object_as_fully_constructed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestMarkObjectAsFullyConstructedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_OBJECT_HEADER_TEST_MARK_OBJECT_AS_FULLY_CONSTRUCTED_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestMarkObjectAsFullyConstructedTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub setup:
        unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_MARK_OBJECT_AS_FULLY_CONSTRUCTED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestMarkObjectAsFullyConstructedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestMarkObjectAsFullyConstructedTestVtable {
        destroy: HeapObjectHeaderTestMarkObjectAsFullyConstructedTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestMarkObjectAsFullyConstructedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestMarkObjectAsFullyConstructedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestTryMarkTest {
    pub base: Test,
}

impl HeapObjectHeaderTestTryMarkTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY * 7;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.TryMarkAtomic()".as_ptr(),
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
        // GCInfoIndex shares the same bitfield and should be unaffected by
        // try_mark_atomic.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const gc_info_index,
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        94,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.TryMarkAtomic()".as_ptr(),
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
        // GCInfoIndex shares the same bitfield and should be unaffected by
        // try_mark_atomic.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const gc_info_index,
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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

pub static HEAP_OBJECT_HEADER_TEST_TRY_MARK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_try_mark_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_TRY_MARK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestTryMarkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryMark".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrHeapObjectHeaderTestTryMarkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestTryMarkTest>>(
                    TestFactoryImplVtable::<HeapObjectHeaderTestTryMarkTest>::new_heap_object_header_test_try_mark_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestTryMarkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_OBJECT_HEADER_TEST_TRY_MARK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestTryMarkTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_TRY_MARK_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestTryMarkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestTryMarkTestVtable {
        destroy: HeapObjectHeaderTestTryMarkTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestTryMarkTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestTryMarkTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestUnmarkTest {
    pub base: Test,
}

impl HeapObjectHeaderTestUnmarkTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY * 7;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.TryMarkAtomic()".as_ptr(),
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
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const gc_info_index,
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        HeapObjectHeader::unmark::<{ AccessMode::NonAtomic as u8 }>(header);
        // GCInfoIndex shares the same bitfield and should be unaffected by Unmark.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const gc_info_index,
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        rt::local!(header2 = HeapObjectHeader::construct(size, gc_info_index));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header2)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header2.IsMarked()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(header2)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header2.TryMarkAtomic()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header2)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header2.IsMarked()".as_ptr(),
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
        HeapObjectHeader::unmark::<{ AccessMode::Atomic as u8 }>(header2);
        // GCInfoIndex shares the same bitfield and should be unaffected by Unmark.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header2.GetGCInfoIndex()".as_ptr(),
                &raw const gc_info_index,
                &HeapObjectHeader::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(header2),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header2)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header2.IsMarked()".as_ptr(),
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

pub static HEAP_OBJECT_HEADER_TEST_UNMARK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_unmark_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_UNMARK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestUnmarkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unmark".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrHeapObjectHeaderTestUnmarkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestUnmarkTest>>(
                    TestFactoryImplVtable::<HeapObjectHeaderTestUnmarkTest>::new_heap_object_header_test_unmark_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestUnmarkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_OBJECT_HEADER_TEST_UNMARK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestUnmarkTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_UNMARK_TEST_VTABLE: rt::Const<(rt::VTable<HeapObjectHeaderTestUnmarkTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapObjectHeaderTestUnmarkTestVtable {
            destroy: HeapObjectHeaderTestUnmarkTest::destroy,
            delete: |p0| unsafe {
                HeapObjectHeaderTestUnmarkTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HeapObjectHeaderTestUnmarkTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload {
    pub value: usize,
}

impl Payload {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 5 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentGCThread {
    pub base: Thread,
    pub header: *mut HeapObjectHeader,
    pub payload: *mut Payload,
}

impl ConcurrentGCThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, header: *mut HeapObjectHeader, payload: *mut Payload) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"Thread accessing object.".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_GC_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).header = header;
        (*this).payload = payload;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        while HeapObjectHeader::is_in_construction::<{ AccessMode::Atomic as u8 }>((*this).header) {}
        use_2!(Use::new::<usize>(
            &mut atomic_ref::<usize>::new::<8>(&raw mut (*(*this).payload).value).base.load(MEMORY_ORDER_RELAXED)
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentGCThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentGCThread),
    pub delete: unsafe fn(*mut ConcurrentGCThread),
    pub run: unsafe fn(*mut ConcurrentGCThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentGCThread),
    pub dispatch: unsafe fn(*mut ConcurrentGCThread),
}

impl rt::Destroy for ConcurrentGCThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentGCThread) { ConcurrentGCThread::destroy(this) }
}

pub static CONCURRENT_GC_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentGCThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentGCThreadVtable {
            destroy: ConcurrentGCThread::destroy,
            delete: |p0| unsafe {
                ConcurrentGCThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentGCThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest {
    pub base: Test,
}

impl HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Object publishing: Test checks that non-atomic stores in the payload can be
        // guarded using MarkObjectAsFullyConstructed/IsInConstruction. The test
        // relies on TSAN to find data races.
        let size: usize = (size_of::<HeapObjectHeader>() + size_of::<Payload>() + ALLOCATION_MASK) & !ALLOCATION_MASK;
        rt::local!(data, rt::Align8<[i8; 16]>);
        let header = &raw mut (*data).0 as *mut HeapObjectHeader;
        HeapObjectHeader::construct(header, size, 1);
        rt::object!(
            gc_thread = ConcurrentGCThread::construct(header, HeapObjectHeader::object_start(header) as *mut Payload)
        );
        check!(Thread::start(gc_thread as *mut Thread), c"gc_thread.Start()");
        rt::new_at(HeapObjectHeader::object_start(header) as *mut Payload, Payload::new());
        HeapObjectHeader::mark_as_fully_constructed(header);
        Thread::join(gc_thread as *mut Thread);
    }
}

pub static HEAP_OBJECT_HEADER_TEST_CONSTRUCTION_BIT_PROTECTS_NON_ATOMIC_WRITES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_construction_bit_protects_non_atomic_writes_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_CONSTRUCTION_BIT_PROTECTS_NON_ATOMIC_WRITES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstructionBitProtectsNonAtomicWrites".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrHeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest>>(TestFactoryImplVtable::<HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest>::new_heap_object_header_test_construction_bit_protects_non_atomic_writes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HEAP_OBJECT_HEADER_TEST_CONSTRUCTION_BIT_PROTECTS_NON_ATOMIC_WRITES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub setup: unsafe fn(
        *mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_CONSTRUCTION_BIT_PROTECTS_NON_ATOMIC_WRITES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTestVtable {
        destroy: HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
