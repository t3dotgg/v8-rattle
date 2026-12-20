// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc

use crate::include::cppgc::common::StackStartScope;
use crate::include::cppgc::heap::StackStartMarker;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::lib::memory::{
    UniquePtrCppHeap, UniquePtrCppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest,
    UniquePtrCppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest,
    UniquePtrCppHeapStackStartMarkerTestStackStartMarkerIsUsedTest,
    UniquePtrCppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorCustomSpaceBase;
use crate::src::base::platform::platform;
use crate::src::base::platform::platform::StackSlot;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::heap::Heap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_stack_slot, cmp_helper_lt_void,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_cpp_heap_stack_start_marker_test;
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper, WithDefaultPlatformMixinVtable};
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
pub struct CppHeapStackStartMarkerTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl CppHeapStackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const CPP_HEAP_STACK_START_MARKER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestVtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub set_up: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub tear_down: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub test_body: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub setup: unsafe fn(*mut CppHeapStackStartMarkerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_VTABLE: rt::Const<(rt::VTable<CppHeapStackStartMarkerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppHeapStackStartMarkerTestVtable {
            destroy: CppHeapStackStartMarkerTest::destroy,
            delete: |p0| unsafe {
                CppHeapStackStartMarkerTest::destroy(p0);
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
pub struct CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest {
    pub base: CppHeapStackStartMarkerTest,
}

impl CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let marker = StackStartMarker::new();
        rt::scoped!(
            CppHeapCreateParams,
            params = CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)
        );
        optional::<StackStartMarker>::assign_v(&raw mut params.stack_start_marker, marker);
        rt::scoped!(
            UniquePtrCppHeap,
            cpp_heap = CppHeap::create(
                WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
                &raw const params
            )
        );
        let internal_heap = cpp_heap::CppHeap::from(cpp_heap.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_2(
                &raw mut gtest_ar,
                c"marker.stack_start()".as_ptr(),
                c"internal_heap->stack()->stack_start()".as_ptr(),
                &marker.stack_start(),
                &Stack::stack_start(cpp_heap::CppHeap::stack(internal_heap)),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"marker.stack_start()".as_ptr(),
                c"internal_heap->stack_start_marker()->stack_start()".as_ptr(),
                &marker.stack_start(),
                &(*optional::<StackStartMarker>::arrow_mut_2(&mut HeapBase::stack_start_marker(
                    internal_heap as *mut HeapBase,
                )))
                .stack_start(),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        36,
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
                &Stack::stack_start(cpp_heap::CppHeap::stack(internal_heap)),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppHeapStackStartMarkerTestStackStartMarkerIsUsedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CppHeapStackStartMarkerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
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
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            get_type_id_cpp_heap_stack_start_marker_test(),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrCppHeapStackStartMarkerTestStackStartMarkerIsUsedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest>>(TestFactoryImplVtable::<CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest>::new_cpp_heap_stack_start_marker_test_stack_start_marker_is_used_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppHeapStackStartMarkerTest::construct(this as *mut CppHeapStackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_MARKER_IS_USED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppHeapStackStartMarkerTest::destroy(this as *mut CppHeapStackStartMarkerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestStackStartMarkerIsUsedTestVtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest),
    pub set_up: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest),
    pub tear_down: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest),
    pub test_body: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest),
    pub setup:
        unsafe fn(*mut CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_MARKER_IS_USED_TEST_VTABLE: rt::Const<(
    rt::VTable<CppHeapStackStartMarkerTestStackStartMarkerIsUsedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapStackStartMarkerTestStackStartMarkerIsUsedTestVtable {
        destroy: CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest::destroy,
        delete: |p0| unsafe {
            CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    pub base: CppHeapStackStartMarkerTest,
}

impl CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            CppHeapCreateParams,
            params = CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        params.stack_start_marker.base.base.base.base.base.has_value()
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
                            __data: c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc"
                                .as_ptr(),
                            __size: 74,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"params.stack_start_marker.has_value()".as_ptr(),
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
            UniquePtrCppHeap,
            cpp_heap = CppHeap::create(
                WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
                &raw const params
            )
        );
        let internal_heap = cpp_heap::CppHeap::from(cpp_heap.get());
        // Without a marker, it should use the default stack start.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<StackSlot, *const rt::c_void>(
                &raw mut gtest_ar,
                c"v8::base::Stack::GetStackStart()".as_ptr(),
                c"internal_heap->stack()->stack_start()".as_ptr(),
                &platform::Stack::get_stack_start(),
                &Stack::stack_start(cpp_heap::CppHeap::stack(internal_heap)),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        50,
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
                    assertion_result: AssertionResult::from_bool(
                        HeapBase::stack_start_marker(internal_heap as *mut HeapBase)
                            .base
                            .base
                            .base
                            .base
                            .base
                            .has_value()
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
                            __data: c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc"
                                .as_ptr(),
                            __size: 74,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internal_heap->stack_start_marker().has_value()".as_ptr(),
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

pub static CPP_HEAP_STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cpp_heap_stack_start_marker_test_default_without_stack_start_marker_test_test_info() {
    *CPP_HEAP_STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CppHeapStackStartMarkerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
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
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            get_type_id_cpp_heap_stack_start_marker_test(),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrCppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest>>(TestFactoryImplVtable::<CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest>::new_cpp_heap_stack_start_marker_test_default_without_stack_start_marker_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppHeapStackStartMarkerTest::construct(this as *mut CppHeapStackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const CPP_HEAP_STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppHeapStackStartMarkerTest::destroy(this as *mut CppHeapStackStartMarkerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTestVtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub set_up: unsafe fn(*mut CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub tear_down: unsafe fn(*mut CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub test_body: unsafe fn(*mut CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest),
    pub setup: unsafe fn(
        *mut CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_VTABLE: rt::Const<(
    rt::VTable<CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTestVtable {
        destroy: CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest::destroy,
        delete: |p0| unsafe {
            CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest {
    pub base: CppHeapStackStartMarkerTest,
}

impl CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let marker = StackStartMarker::new();
        rt::scoped!(
            CppHeapCreateParams,
            params = CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)
        );
        optional::<StackStartMarker>::assign_v(&raw mut params.stack_start_marker, marker);
        rt::scoped!(
            UniquePtrCppHeap,
            cpp_heap = CppHeap::create(
                WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
                &raw const params
            )
        );
        let expected_stack_start = marker.stack_start() as *const rt::c_void;
        IsolateWrapper::set_cpp_heap_for_next_isolate(UniquePtrCppHeap::new_move(&raw mut cpp_heap));
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void(
                &raw mut gtest_ar,
                c"expected_stack_start".as_ptr(),
                c"i_isolate->heap()->stack().stack_start()".as_ptr(),
                &raw const expected_stack_start,
                &Stack::stack_start(Heap::stack(Isolate::heap(i_isolate))),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_ISOLATE_USES_STACK_START_MARKER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cpp_heap_stack_start_marker_test_isolate_uses_stack_start_marker_test_test_info() {
    *CPP_HEAP_STACK_START_MARKER_TEST_ISOLATE_USES_STACK_START_MARKER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CppHeapStackStartMarkerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"IsolateUsesStackStartMarker".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            get_type_id_cpp_heap_stack_start_marker_test(),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrCppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest>,
                >(TestFactoryImplVtable::<
                    CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest,
                >::new_cpp_heap_stack_start_marker_test_isolate_uses_stack_start_marker_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppHeapStackStartMarkerTest::construct(this as *mut CppHeapStackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const CPP_HEAP_STACK_START_MARKER_TEST_ISOLATE_USES_STACK_START_MARKER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppHeapStackStartMarkerTest::destroy(this as *mut CppHeapStackStartMarkerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTestVtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest),
    pub set_up: unsafe fn(*mut CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest),
    pub tear_down: unsafe fn(*mut CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest),
    pub test_body: unsafe fn(*mut CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest),
    pub setup: unsafe fn(
        *mut CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_ISOLATE_USES_STACK_START_MARKER_TEST_VTABLE: rt::Const<(
    rt::VTable<CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTestVtable {
        destroy: CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest::destroy,
        delete: |p0| unsafe {
            CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest {
    pub base: CppHeapStackStartMarkerTest,
}

impl CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let original_stack_start = platform::Stack::get_effective_stack_start().to_void_ptr() as *const rt::c_void;
        {
            rt::object!(scope = StackStartScope::construct(rt::frame_address()));
            let scoped_stack_start = platform::Stack::get_effective_stack_start().to_void_ptr() as *const rt::c_void;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_lt_void(
                    &raw mut gtest_ar,
                    c"scoped_stack_start".as_ptr(),
                    c"original_stack_start".as_ptr(),
                    &raw const scoped_stack_start,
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
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            76,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            rt::scoped!(
                CppHeapCreateParams,
                params = CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)
            );
            rt::scoped!(
                UniquePtrCppHeap,
                cpp_heap = CppHeap::create(
                    WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
                    &raw const params
                )
            );
            let internal_heap = cpp_heap::CppHeap::from(cpp_heap.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_void_void(
                    &raw mut gtest_ar,
                    c"scoped_stack_start".as_ptr(),
                    c"internal_heap->stack()->stack_start()".as_ptr(),
                    &raw const scoped_stack_start,
                    &Stack::stack_start(cpp_heap::CppHeap::stack(internal_heap)),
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
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            IsolateWrapper::set_cpp_heap_for_next_isolate(UniquePtrCppHeap::new_move(&raw mut cpp_heap));
            rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
            let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_void_void(
                    &raw mut gtest_ar,
                    c"scoped_stack_start".as_ptr(),
                    c"i_isolate->heap()->stack().stack_start()".as_ptr(),
                    &raw const scoped_stack_start,
                    &Stack::stack_start(Heap::stack(Isolate::heap(i_isolate))),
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
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            87,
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_BY_CPP_HEAP_AND_ISOLATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_cpp_heap_stack_start_marker_test_stack_start_scope_is_used_by_cpp_heap_and_isolate_test_test_info()
{
    *CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_BY_CPP_HEAP_AND_ISOLATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CppHeapStackStartMarkerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"StackStartScopeIsUsedByCppHeapAndIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_type_id_cpp_heap_stack_start_marker_test(),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrCppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest>>(TestFactoryImplVtable::<CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest>::new_cpp_heap_stack_start_marker_test_stack_start_scope_is_used_by_cpp_heap_and_isolate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppHeapStackStartMarkerTest::construct(this as *mut CppHeapStackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_BY_CPP_HEAP_AND_ISOLATE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppHeapStackStartMarkerTest::destroy(this as *mut CppHeapStackStartMarkerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTestVtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest),
    pub set_up: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest),
    pub tear_down: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest),
    pub test_body: unsafe fn(*mut CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest),
    pub setup: unsafe fn(
        *mut CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_BY_CPP_HEAP_AND_ISOLATE_TEST_VTABLE: rt::Const<
    (rt::VTable<CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTestVtable {
        destroy: CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest::destroy,
        delete: |p0| unsafe {
            CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
