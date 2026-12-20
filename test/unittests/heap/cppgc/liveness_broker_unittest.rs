// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/liveness-broker-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected_allocation_handle_3,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::lib::memory::{
    UniquePtrLivenessBrokerTestIsHeapObjectAliveForConstPointerTest,
    UniquePtrLivenessBrokerTestIsHeapObjectAliveNullptrTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_supporting_allocation_only;
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTestIsHeapObjectAliveForConstPointerTest {
    pub base: TestSupportingAllocationOnly,
}

impl LivenessBrokerTestIsHeapObjectAliveForConstPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test: http://crbug.com/661363.
        let object = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let header = HeapObjectHeader::from_object(object as *mut rt::c_void);
        let broker = LivenessBrokerFactory::create();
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
                            __data: c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        32,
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LivenessBroker::is_heap_object_alive::<GCed>(
                        &raw const broker,
                        object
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
                            __data: c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        33,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"broker.IsHeapObjectAlive(object)".as_ptr(),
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
        let const_object = object as *const GCed;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LivenessBroker::is_heap_object_alive::<GCed>(
                        &raw const broker,
                        const_object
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
                            __data: c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"broker.IsHeapObjectAlive(const_object)".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLivenessBrokerTestIsHeapObjectAliveForConstPointerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LivenessBrokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsHeapObjectAliveForConstPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_type_id_test_supporting_allocation_only(),
            SuiteApiResolver::<TestSupportingAllocationOnly>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<TestSupportingAllocationOnly>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrLivenessBrokerTestIsHeapObjectAliveForConstPointerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LivenessBrokerTestIsHeapObjectAliveForConstPointerTest>>(TestFactoryImplVtable::<LivenessBrokerTestIsHeapObjectAliveForConstPointerTest>::new_liveness_broker_test_is_heap_object_alive_for_const_pointer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LivenessBrokerTestIsHeapObjectAliveForConstPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestSupportingAllocationOnly::construct(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) =
            &raw const LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_FOR_CONST_POINTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestSupportingAllocationOnly::destroy(this as *mut TestSupportingAllocationOnly);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTestIsHeapObjectAliveForConstPointerTestVtable {
    pub destroy: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub delete: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub set_up: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub tear_down: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub test_body: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub setup:
        unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_FOR_CONST_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<LivenessBrokerTestIsHeapObjectAliveForConstPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LivenessBrokerTestIsHeapObjectAliveForConstPointerTestVtable {
        destroy: LivenessBrokerTestIsHeapObjectAliveForConstPointerTest::destroy,
        delete: |p0| unsafe {
            LivenessBrokerTestIsHeapObjectAliveForConstPointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LivenessBrokerTestIsHeapObjectAliveForConstPointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTestIsHeapObjectAliveNullptrTest {
    pub base: TestSupportingAllocationOnly,
}

impl LivenessBrokerTestIsHeapObjectAliveNullptrTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object: *mut GCed = std::ptr::null_mut::<GCed>();
        let broker = LivenessBrokerFactory::create();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LivenessBroker::is_heap_object_alive::<GCed>(
                        &raw const broker,
                        object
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
                            __data: c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"broker.IsHeapObjectAlive(object)".as_ptr(),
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

pub static LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_NULLPTR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liveness_broker_test_is_heap_object_alive_nullptr_test_test_info() {
    *LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_NULLPTR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLivenessBrokerTestIsHeapObjectAliveNullptrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LivenessBrokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsHeapObjectAliveNullptr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            get_type_id_test_supporting_allocation_only(),
            SuiteApiResolver::<TestSupportingAllocationOnly>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<TestSupportingAllocationOnly>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                38,
            ),
            UniquePtrLivenessBrokerTestIsHeapObjectAliveNullptrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LivenessBrokerTestIsHeapObjectAliveNullptrTest>>(TestFactoryImplVtable::<LivenessBrokerTestIsHeapObjectAliveNullptrTest>::new_liveness_broker_test_is_heap_object_alive_nullptr_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LivenessBrokerTestIsHeapObjectAliveNullptrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestSupportingAllocationOnly::construct(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) =
            &raw const LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_NULLPTR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestSupportingAllocationOnly::destroy(this as *mut TestSupportingAllocationOnly);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTestIsHeapObjectAliveNullptrTestVtable {
    pub destroy: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub delete: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub set_up: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub tear_down: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub test_body: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub setup: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_NULLPTR_TEST_VTABLE: rt::Const<(
    rt::VTable<LivenessBrokerTestIsHeapObjectAliveNullptrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LivenessBrokerTestIsHeapObjectAliveNullptrTestVtable {
        destroy: LivenessBrokerTestIsHeapObjectAliveNullptrTest::destroy,
        delete: |p0| unsafe {
            LivenessBrokerTestIsHeapObjectAliveNullptrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LivenessBrokerTestIsHeapObjectAliveNullptrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
