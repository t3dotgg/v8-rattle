// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/testing-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected_allocation_handle_3,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::testing::{OverrideEmbedderStackStateScope, StandaloneTestingHeap};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrTestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest,
    UniquePtrTestingTestStandaloneTestingHeapTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_485_VALUE, SOURCE_LOCATION_IMPL_550_VALUE, SOURCE_LOCATION_IMPL_83_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_testing_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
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
pub struct TestingTest {
    pub base: TestWithHeap,
}

impl TestingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const TESTING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTestVtable {
    pub destroy: unsafe fn(*mut TestingTest),
    pub delete: unsafe fn(*mut TestingTest),
    pub set_up: unsafe fn(*mut TestingTest),
    pub tear_down: unsafe fn(*mut TestingTest),
    pub test_body: unsafe fn(*mut TestingTest),
    pub setup: unsafe fn(*mut TestingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TESTING_TEST_VTABLE: rt::Const<(rt::VTable<TestingTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestingTestVtable {
        destroy: TestingTest::destroy,
        delete: |p0| unsafe {
            TestingTest::destroy(p0);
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
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest {
    pub base: TestingTest,
}

impl TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let gced = make_garbage_collected_allocation_handle_3::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
            rt::object!(
                weak = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_550_VALUE.p() })
                )
            );
            heap::Heap::collect_garbage(
                heap::Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
                GCConfig::precise_atomic_config(),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(weak),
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
                                __data: c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            32,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak".as_ptr(),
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
        {
            let gced = make_garbage_collected_allocation_handle_3::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
            rt::object!(
                weak = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_485_VALUE.p() })
                )
            );
            rt::object!(
                override_stack = OverrideEmbedderStackStateScope::construct(
                    Heap::get_heap_handle(TestWithHeap::get_heap(&raw const (*this).base.base)),
                    EmbedderStackState::MayContainHeapPointers
                )
            );
            heap::Heap::collect_garbage(
                heap::Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
                GCConfig::precise_atomic_config(),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(weak),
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
                                __data: c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            42,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak".as_ptr(),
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
        {
            let gced = make_garbage_collected_allocation_handle_3::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
            rt::object!(
                weak = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_83_VALUE.p() })
                )
            );
            rt::object!(
                override_stack = OverrideEmbedderStackStateScope::construct(
                    Heap::get_heap_handle(TestWithHeap::get_heap(&raw const (*this).base.base)),
                    EmbedderStackState::NoHeapPointers
                )
            );
            heap::Heap::collect_garbage(
                heap::Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
                GCConfig::conservative_atomic_config(),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(weak),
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
                                __data: c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            51,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak".as_ptr(),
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
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            get_type_id_testing_test(),
            SuiteApiResolver::<TestingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<TestingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrTestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest,
                        >::new_testing_test_override_embeddertack_state_scope_does_not_override_explicit_calls_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestingTest::construct(this as *mut TestingTest);
        *(this as *mut *const rt::Table) =
            &raw const TESTING_TEST_OVERRIDE_EMBEDDERTACK_STATE_SCOPE_DOES_NOT_OVERRIDE_EXPLICIT_CALLS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestingTest::destroy(this as *mut TestingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTestVtable {
    pub destroy: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub delete: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub set_up: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub tear_down: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub test_body: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub setup: unsafe fn(
        *mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TESTING_TEST_OVERRIDE_EMBEDDERTACK_STATE_SCOPE_DOES_NOT_OVERRIDE_EXPLICIT_CALLS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTestVtable {
        destroy: TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest::destroy,
        delete: |p0| unsafe {
            TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTestStandaloneTestingHeapTest {
    pub base: TestingTest,
}

impl TestingTestStandaloneTestingHeapTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Perform garbage collection through the StandaloneTestingHeap API.
        rt::local!(
            heap = StandaloneTestingHeap::construct(Heap::get_heap_handle(TestWithHeap::get_heap(
                &raw const (*this).base.base
            )))
        );
        StandaloneTestingHeap::start_garbage_collection(heap);
        StandaloneTestingHeap::perform_marking_step(heap, EmbedderStackState::NoHeapPointers);
        StandaloneTestingHeap::finalize_garbage_collection(heap, EmbedderStackState::NoHeapPointers);
    }
}

pub static TESTING_TEST_STANDALONE_TESTING_HEAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_testing_test_standalone_testing_heap_test_test_info() {
    *TESTING_TEST_STANDALONE_TESTING_HEAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestingTestStandaloneTestingHeapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StandaloneTestingHeap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            get_type_id_testing_test(),
            SuiteApiResolver::<TestingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<TestingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrTestingTestStandaloneTestingHeapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestingTestStandaloneTestingHeapTest>>(TestFactoryImplVtable::<TestingTestStandaloneTestingHeapTest>::new_testing_test_standalone_testing_heap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestingTestStandaloneTestingHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestingTest::construct(this as *mut TestingTest);
        *(this as *mut *const rt::Table) =
            &raw const TESTING_TEST_STANDALONE_TESTING_HEAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestingTest::destroy(this as *mut TestingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTestStandaloneTestingHeapTestVtable {
    pub destroy: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub delete: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub set_up: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub tear_down: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub test_body: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub setup: unsafe fn(*mut TestingTestStandaloneTestingHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TESTING_TEST_STANDALONE_TESTING_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestingTestStandaloneTestingHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestingTestStandaloneTestingHeapTestVtable {
        destroy: TestingTestStandaloneTestingHeapTest::destroy,
        delete: |p0| unsafe {
            TestingTestStandaloneTestingHeapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestingTestStandaloneTestingHeapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
