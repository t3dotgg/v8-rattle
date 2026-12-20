// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stack-start-marker-unittest.cc

use crate::include::cppgc::common::StackStartScope;
use crate::include::cppgc::heap::{Heap, HeapOptions, StackStartMarker};
use crate::include::cppgc::platform::Platform;
use crate::lib::memory::{
    UniquePtrHeap, UniquePtrStackStartMarkerTestDefaultWithoutStackStartMarkerTest,
    UniquePtrStackStartMarkerTestNestedStackStartScopesTest, UniquePtrStackStartMarkerTestStackStartMarkerIsUsedTest,
    UniquePtrStackStartMarkerTestStackStartScopeIsUsedTest, allocator, make_unique, shared_ptr,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::platform;
use crate::src::base::platform::platform::StackSlot;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_stack_slot, cmp_helper_lt_stack_slot, cmp_helper_lt_void,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_stack_start_marker_test;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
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
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest {
    pub base: TestWithPlatform,
}

impl StackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const STACK_START_MARKER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestVtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTest),
    pub delete: unsafe fn(*mut StackStartMarkerTest),
    pub set_up: unsafe fn(*mut StackStartMarkerTest),
    pub tear_down: unsafe fn(*mut StackStartMarkerTest),
    pub test_body: unsafe fn(*mut StackStartMarkerTest),
    pub setup: unsafe fn(*mut StackStartMarkerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STACK_START_MARKER_TEST_VTABLE: rt::Const<(rt::VTable<StackStartMarkerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackStartMarkerTestVtable {
            destroy: StackStartMarkerTest::destroy,
            delete: |p0| unsafe {
                StackStartMarkerTest::destroy(p0);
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
pub struct StackStartMarkerTestStackStartMarkerIsUsedTest {
    pub base: StackStartMarkerTest,
}

impl StackStartMarkerTestStackStartMarkerIsUsedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let marker = StackStartMarker::new();
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        optional::<StackStartMarker>::assign_v(&raw mut options.stack_start_marker, marker);
        rt::scoped!(
            UniquePtrHeap,
            heap = Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_move_test_platform(
                    &mut rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base)).0
                ),
                &mut rt::scoped(HeapOptions::new_move(&raw mut options)).0
            )
        );
        let internal_heap = heap::Heap::from(heap.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_2(
                &raw mut gtest_ar,
                c"marker.stack_start()".as_ptr(),
                c"internal_heap->stack()->stack_start()".as_ptr(),
                &marker.stack_start(),
                &Stack::stack_start(HeapBase::stack(internal_heap as *mut HeapBase)),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_stack_slot(
                &raw mut gtest_ar,
                c"internal_heap->stack()->stack_start()".as_ptr(),
                c"v8::base::Stack::GetStackStart()".as_ptr(),
                &Stack::stack_start(HeapBase::stack(internal_heap as *mut HeapBase)),
                &platform::Stack::get_stack_start(),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        32,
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
        rt::temp!(t_4, UniquePtrStackStartMarkerTestStackStartMarkerIsUsedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackStartMarkerIsUsed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            get_type_id_stack_start_marker_test(),
            SuiteApiResolver::<StackStartMarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver::<StackStartMarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                22,
            ),
            UniquePtrStackStartMarkerTestStackStartMarkerIsUsedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StackStartMarkerTestStackStartMarkerIsUsedTest>>(TestFactoryImplVtable::<StackStartMarkerTestStackStartMarkerIsUsedTest>::new_stack_start_marker_test_stack_start_marker_is_used_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackStartMarkerTestStackStartMarkerIsUsedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StackStartMarkerTest::construct(this as *mut StackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const STACK_START_MARKER_TEST_STACK_START_MARKER_IS_USED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StackStartMarkerTest::destroy(this as *mut StackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestStackStartMarkerIsUsedTestVtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTestStackStartMarkerIsUsedTest),
    pub delete: unsafe fn(*mut StackStartMarkerTestStackStartMarkerIsUsedTest),
    pub set_up: unsafe fn(*mut StackStartMarkerTestStackStartMarkerIsUsedTest),
    pub tear_down: unsafe fn(*mut StackStartMarkerTestStackStartMarkerIsUsedTest),
    pub test_body: unsafe fn(*mut StackStartMarkerTestStackStartMarkerIsUsedTest),
    pub setup: unsafe fn(*mut StackStartMarkerTestStackStartMarkerIsUsedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STACK_START_MARKER_TEST_STACK_START_MARKER_IS_USED_TEST_VTABLE: rt::Const<(
    rt::VTable<StackStartMarkerTestStackStartMarkerIsUsedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackStartMarkerTestStackStartMarkerIsUsedTestVtable {
        destroy: StackStartMarkerTestStackStartMarkerIsUsedTest::destroy,
        delete: |p0| unsafe {
            StackStartMarkerTestStackStartMarkerIsUsedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StackStartMarkerTestStackStartMarkerIsUsedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    pub base: StackStartMarkerTest,
}

impl StackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        options.stack_start_marker.base.base.base.base.base.has_value()
                    ),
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
                            __data: c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"options.stack_start_marker.has_value()".as_ptr(),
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
        rt::scoped!(
            UniquePtrHeap,
            heap = Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_move_test_platform(
                    &mut rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base)).0
                ),
                &mut rt::scoped(HeapOptions::new_move(&raw mut options)).0
            )
        );
        let internal_heap = heap::Heap::from(heap.get());
        // Without a marker, it should use the default stack start.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<StackSlot, *const rt::c_void>(
                &raw mut gtest_ar,
                c"v8::base::Stack::GetStackStart()".as_ptr(),
                c"internal_heap->stack()->stack_start()".as_ptr(),
                &platform::Stack::get_stack_start(),
                &Stack::stack_start(HeapBase::stack(internal_heap as *mut HeapBase)),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stack_start_marker_test_default_without_stack_start_marker_test_test_info() {
    *STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStackStartMarkerTestDefaultWithoutStackStartMarkerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DefaultWithoutStackStartMarker".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_stack_start_marker_test(),
            SuiteApiResolver::<StackStartMarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<StackStartMarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrStackStartMarkerTestDefaultWithoutStackStartMarkerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StackStartMarkerTestDefaultWithoutStackStartMarkerTest>>(TestFactoryImplVtable::<StackStartMarkerTestDefaultWithoutStackStartMarkerTest>::new_stack_start_marker_test_default_without_stack_start_marker_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StackStartMarkerTest::construct(this as *mut StackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StackStartMarkerTest::destroy(this as *mut StackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestDefaultWithoutStackStartMarkerTestVtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub delete: unsafe fn(*mut StackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub set_up: unsafe fn(*mut StackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub tear_down: unsafe fn(*mut StackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub test_body: unsafe fn(*mut StackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub setup:
        unsafe fn(*mut StackStartMarkerTestDefaultWithoutStackStartMarkerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_VTABLE: rt::Const<(
    rt::VTable<StackStartMarkerTestDefaultWithoutStackStartMarkerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackStartMarkerTestDefaultWithoutStackStartMarkerTestVtable {
        destroy: StackStartMarkerTestDefaultWithoutStackStartMarkerTest::destroy,
        delete: |p0| unsafe {
            StackStartMarkerTestDefaultWithoutStackStartMarkerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StackStartMarkerTestDefaultWithoutStackStartMarkerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestStackStartScopeIsUsedTest {
    pub base: StackStartMarkerTest,
}

impl StackStartMarkerTestStackStartScopeIsUsedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let original_stack_start = platform::Stack::get_stack_start().to_void_ptr() as *const rt::c_void;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const rt::c_void, StackSlot>(
                &raw mut gtest_ar,
                c"original_stack_start".as_ptr(),
                c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                &raw const original_stack_start,
                &platform::Stack::get_effective_stack_start(),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::object!(scope = StackStartScope::construct(rt::frame_address()));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_gt_stack_slot(
                    &raw mut gtest_ar,
                    c"original_stack_start".as_ptr(),
                    c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                    &raw const original_stack_start,
                    &platform::Stack::get_effective_stack_start(),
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*const rt::c_void, StackSlot>(
                    &raw mut gtest_ar,
                    c"original_stack_start".as_ptr(),
                    c"v8::base::Stack::GetStackStart()".as_ptr(),
                    &raw const original_stack_start,
                    &platform::Stack::get_stack_start(),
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            rt::scoped!(
                UniquePtrHeap,
                heap = {
                    rt::temp!(t, shared_ptr<TestPlatform>);
                    rt::temp!(t_2, HeapOptions);
                    *t.p() = TestWithPlatform::get_platform_handle(&raw const (*this).base.base);
                    Heap::create(<shared_ptr<Platform>>::from_shared_ptr_move_test_platform(t.live()), {
                        HeapOptions::default(t_2.p());
                        t_2.live()
                    })
                }
            );
            let internal_heap = heap::Heap::from(heap.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<StackSlot, *const rt::c_void>(
                    &raw mut gtest_ar,
                    c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                    c"internal_heap->stack()->stack_start()".as_ptr(),
                    &platform::Stack::get_effective_stack_start(),
                    &Stack::stack_start(HeapBase::stack(internal_heap as *mut HeapBase)),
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            59,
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
                        assertion_result: AssertionResult::from_bool(HeapBase::should_check_for_tls_on_stack(
                            internal_heap as *const HeapBase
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
                                __data: c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            60,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"internal_heap->ShouldCheckForTLSOnStack()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const rt::c_void, StackSlot>(
                &raw mut gtest_ar,
                c"original_stack_start".as_ptr(),
                c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                &raw const original_stack_start,
                &platform::Stack::get_effective_stack_start(),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stack_start_marker_test_stack_start_scope_is_used_test_test_info() {
    *STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStackStartMarkerTestStackStartScopeIsUsedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackStartScopeIsUsed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            get_type_id_stack_start_marker_test(),
            SuiteApiResolver::<StackStartMarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<StackStartMarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrStackStartMarkerTestStackStartScopeIsUsedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StackStartMarkerTestStackStartScopeIsUsedTest>>(TestFactoryImplVtable::<StackStartMarkerTestStackStartScopeIsUsedTest>::new_stack_start_marker_test_stack_start_scope_is_used_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackStartMarkerTestStackStartScopeIsUsedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StackStartMarkerTest::construct(this as *mut StackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StackStartMarkerTest::destroy(this as *mut StackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestStackStartScopeIsUsedTestVtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTestStackStartScopeIsUsedTest),
    pub delete: unsafe fn(*mut StackStartMarkerTestStackStartScopeIsUsedTest),
    pub set_up: unsafe fn(*mut StackStartMarkerTestStackStartScopeIsUsedTest),
    pub tear_down: unsafe fn(*mut StackStartMarkerTestStackStartScopeIsUsedTest),
    pub test_body: unsafe fn(*mut StackStartMarkerTestStackStartScopeIsUsedTest),
    pub setup: unsafe fn(*mut StackStartMarkerTestStackStartScopeIsUsedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_TEST_VTABLE: rt::Const<(
    rt::VTable<StackStartMarkerTestStackStartScopeIsUsedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackStartMarkerTestStackStartScopeIsUsedTestVtable {
        destroy: StackStartMarkerTestStackStartScopeIsUsedTest::destroy,
        delete: |p0| unsafe {
            StackStartMarkerTestStackStartScopeIsUsedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StackStartMarkerTestStackStartScopeIsUsedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[inline(never)]
pub unsafe fn test_nested_stack_start_scope(outer_stack_start: *const rt::c_void) {
    rt::object!(inner_scope = StackStartScope::construct(rt::frame_address()));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_gt_stack_slot(
            &raw mut gtest_ar,
            c"outer_stack_start".as_ptr(),
            c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
            &raw const outer_stack_start,
            &platform::Stack::get_effective_stack_start(),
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
                    c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                    67,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestNestedStackStartScopesTest {
    pub base: StackStartMarkerTest,
}

impl StackStartMarkerTestNestedStackStartScopesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let original_stack_start = platform::Stack::get_effective_stack_start().to_void_ptr() as *const rt::c_void;
        {
            rt::object!(outer_scope = StackStartScope::construct(rt::frame_address()));
            let outer_stack_start = platform::Stack::get_effective_stack_start().to_void_ptr() as *const rt::c_void;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_lt_void(
                    &raw mut gtest_ar,
                    c"outer_stack_start".as_ptr(),
                    c"original_stack_start".as_ptr(),
                    &raw const outer_stack_start,
                    &raw const original_stack_start,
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            75,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            test_nested_stack_start_scope(outer_stack_start);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*const rt::c_void, StackSlot>(
                    &raw mut gtest_ar,
                    c"outer_stack_start".as_ptr(),
                    c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                    &raw const outer_stack_start,
                    &platform::Stack::get_effective_stack_start(),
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            77,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const rt::c_void, StackSlot>(
                &raw mut gtest_ar,
                c"original_stack_start".as_ptr(),
                c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                &raw const original_stack_start,
                &platform::Stack::get_effective_stack_start(),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STACK_START_MARKER_TEST_NESTED_STACK_START_SCOPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stack_start_marker_test_nested_stack_start_scopes_test_test_info() {
    *STACK_START_MARKER_TEST_NESTED_STACK_START_SCOPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStackStartMarkerTestNestedStackStartScopesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedStackStartScopes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            get_type_id_stack_start_marker_test(),
            SuiteApiResolver::<StackStartMarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<StackStartMarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrStackStartMarkerTestNestedStackStartScopesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StackStartMarkerTestNestedStackStartScopesTest>>(TestFactoryImplVtable::<StackStartMarkerTestNestedStackStartScopesTest>::new_stack_start_marker_test_nested_stack_start_scopes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackStartMarkerTestNestedStackStartScopesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StackStartMarkerTest::construct(this as *mut StackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const STACK_START_MARKER_TEST_NESTED_STACK_START_SCOPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StackStartMarkerTest::destroy(this as *mut StackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestNestedStackStartScopesTestVtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTestNestedStackStartScopesTest),
    pub delete: unsafe fn(*mut StackStartMarkerTestNestedStackStartScopesTest),
    pub set_up: unsafe fn(*mut StackStartMarkerTestNestedStackStartScopesTest),
    pub tear_down: unsafe fn(*mut StackStartMarkerTestNestedStackStartScopesTest),
    pub test_body: unsafe fn(*mut StackStartMarkerTestNestedStackStartScopesTest),
    pub setup: unsafe fn(*mut StackStartMarkerTestNestedStackStartScopesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STACK_START_MARKER_TEST_NESTED_STACK_START_SCOPES_TEST_VTABLE: rt::Const<(
    rt::VTable<StackStartMarkerTestNestedStackStartScopesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackStartMarkerTestNestedStackStartScopesTestVtable {
        destroy: StackStartMarkerTestNestedStackStartScopesTest::destroy,
        delete: |p0| unsafe {
            StackStartMarkerTestNestedStackStartScopesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StackStartMarkerTestNestedStackStartScopesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
