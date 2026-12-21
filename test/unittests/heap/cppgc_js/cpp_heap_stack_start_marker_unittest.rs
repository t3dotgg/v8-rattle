// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc

use std::ptr;
use crate::include::cppgc::common::StackStartScope;
use crate::include::cppgc::heap::StackStartMarker;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::lib::memory::{
    UniquePtrCppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest,
    UniquePtrCppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest,
    UniquePtrCppHeapStackStartMarkerTestStackStartMarkerIsUsedTest,
    UniquePtrCppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorCustomSpaceBase;
use crate::src::base::platform::platform::{Stack, StackSlot};
use crate::src::heap::cppgc_js::cpp_heap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_stack_slot, cmp_helper_lt_void,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_cpp_heap_stack_start_marker_test;
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest {
    pub base: TestWithPlatform,
}

rt::derives!(CppHeapStackStartMarkerTest, base: TestWithPlatform);

impl CppHeapStackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CPP_HEAP_STACK_START_MARKER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
        type_info: ptr::null(),
        slots: CppHeapStackStartMarkerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest {
    pub base: CppHeapStackStartMarkerTest,
}

rt::derives!(CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest, base: CppHeapStackStartMarkerTest);

impl CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest {
    pub unsafe fn test_body(&self) {
        let marker = StackStartMarker::new();
        rt::scoped!(
            CppHeapCreateParams,
            params = CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))
        );
        params.stack_start_marker.assign_value_3(marker);
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, cpp_heap = CppHeap::create(self.platform(), params.p()));
        let internal_heap = cpp_heap::CppHeap::from(cpp_heap.get());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"marker.stack_start()".p(), c"internal_heap->stack()->stack_start()".p(), Ptr::to(&mut marker.stack_start()), Ptr::to(&mut internal_heap.stack().stack_start())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
                        34,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"marker.stack_start()".p(), c"internal_heap->stack_start_marker()->stack_start()".p(), Ptr::to(&mut marker.stack_start()), Ptr::to(&mut Ptr::to(&mut internal_heap.stack_start_marker()).arrow_mut().stack_start())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
                        36,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_stack_slot(c"internal_heap->stack()->stack_start()".p(), c"v8::base::Stack::GetStackStart()".p(), Ptr::to(&mut internal_heap.stack().stack_start()), Ptr::to(&mut Stack::get_stack_start())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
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
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppHeapStackStartMarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackStartMarkerIsUsed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 26)).0), get_type_id_cpp_heap_stack_start_marker_test(), SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), 26), SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), 26), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppHeapStackStartMarkerTestStackStartMarkerIsUsedTest>(TestFactoryImpl::<CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest>::new_cpp_heap_stack_start_marker_test_stack_start_marker_is_used_test())).0).release().cast())
    };
}

impl CppHeapStackStartMarkerTestStackStartMarkerIsUsedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppHeapStackStartMarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_MARKER_IS_USED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppHeapStackStartMarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CppHeapStackStartMarkerTestStackStartMarkerIsUsedTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    pub base: CppHeapStackStartMarkerTest,
}

rt::derives!(CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest, base: CppHeapStackStartMarkerTest);

impl CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            CppHeapCreateParams,
            params = CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))
        );
        expect_false!(
            params.stack_start_marker.base.has_value(),
            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc",
            c"params.stack_start_marker.has_value()",
            43
        );
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, cpp_heap = CppHeap::create(self.platform(), params.p()));
        let internal_heap = cpp_heap::CppHeap::from(cpp_heap.get());
        // Without a marker, it should use the default stack start.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<StackSlot, Ptr<rt::c_void>, ()>(c"v8::base::Stack::GetStackStart()".p(), c"internal_heap->stack()->stack_start()".p(), Ptr::to(&mut Stack::get_stack_start()), Ptr::to(&mut internal_heap.stack().stack_start())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
                        50,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false_2!(
            internal_heap.stack_start_marker().base.has_value(),
            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc",
            c"internal_heap->stack_start_marker().has_value()",
            51
        );
    }
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cpp_heap_stack_start_marker_test_default_without_stack_start_marker_test_test_info() {
    *CPP_HEAP_STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppHeapStackStartMarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DefaultWithoutStackStartMarker".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_type_id_cpp_heap_stack_start_marker_test(), SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), 41), SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest>(TestFactoryImpl::<CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest>::new_cpp_heap_stack_start_marker_test_default_without_stack_start_marker_test())).0).release().cast())
    };
}

impl CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppHeapStackStartMarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPP_HEAP_STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppHeapStackStartMarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CppHeapStackStartMarkerTestDefaultWithoutStackStartMarkerTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest {
    pub base: CppHeapStackStartMarkerTest,
}

rt::derives!(CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest, base: CppHeapStackStartMarkerTest);

impl CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest {
    pub unsafe fn test_body(&self) {
        let marker = StackStartMarker::new();
        rt::scoped!(
            CppHeapCreateParams,
            params = CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))
        );
        params.stack_start_marker.assign_value_3(marker);
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, cpp_heap = CppHeap::create(self.platform(), params.p()));
        let expected_stack_start = marker.stack_start();
        IsolateWrapper::set_cpp_heap_for_next_isolate(unique_ptr::new_move(cpp_heap.p()));
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = isolate_wrapper.i_isolate();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"expected_stack_start".p(), c"i_isolate->heap()->stack().stack_start()".p(), expected_stack_start.p(), Ptr::to(&mut i_isolate.heap_mut().stack_mut().stack_start())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
                    66,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_ISOLATE_USES_STACK_START_MARKER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cpp_heap_stack_start_marker_test_isolate_uses_stack_start_marker_test_test_info() {
    *CPP_HEAP_STACK_START_MARKER_TEST_ISOLATE_USES_STACK_START_MARKER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppHeapStackStartMarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsolateUsesStackStartMarker".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_type_id_cpp_heap_stack_start_marker_test(), SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), 54), SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest>(TestFactoryImpl::<CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest>::new_cpp_heap_stack_start_marker_test_isolate_uses_stack_start_marker_test())).0).release().cast())
    };
}

impl CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppHeapStackStartMarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPP_HEAP_STACK_START_MARKER_TEST_ISOLATE_USES_STACK_START_MARKER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppHeapStackStartMarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CppHeapStackStartMarkerTestIsolateUsesStackStartMarkerTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest {
    pub base: CppHeapStackStartMarkerTest,
}

rt::derives!(CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest, base: CppHeapStackStartMarkerTest);

impl CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest {
    pub unsafe fn test_body(&self) {
        let original_stack_start = Stack::get_effective_stack_start().to_void_ptr();
        {
            rt::object!(scope = StackStartScope::construct(Ptr::new(rt::frame_address())));
            let scoped_stack_start = Stack::get_effective_stack_start().to_void_ptr();
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_void(c"scoped_stack_start".p(), c"original_stack_start".p(), scoped_stack_start.p(), original_stack_start.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
                            76,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::scoped!(
                CppHeapCreateParams,
                params = CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))
            );
            rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, cpp_heap = CppHeap::create(self.platform(), params.p()));
            let internal_heap = cpp_heap::CppHeap::from(cpp_heap.get());
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"scoped_stack_start".p(), c"internal_heap->stack()->stack_start()".p(), scoped_stack_start.p(), Ptr::to(&mut internal_heap.stack().stack_start())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
                            81,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            IsolateWrapper::set_cpp_heap_for_next_isolate(unique_ptr::new_move(cpp_heap.p()));
            rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
            let i_isolate = isolate_wrapper.i_isolate();
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"scoped_stack_start".p(), c"i_isolate->heap()->stack().stack_start()".p(), scoped_stack_start.p(), Ptr::to(&mut i_isolate.heap_mut().stack_mut().stack_start())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
                        87,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<rt::c_void>, StackSlot, ()>(c"original_stack_start".p(), c"v8::base::Stack::GetEffectiveStackStart()".p(), original_stack_start.p(), Ptr::to(&mut Stack::get_effective_stack_start())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(),
                    89,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_BY_CPP_HEAP_AND_ISOLATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_cpp_heap_stack_start_marker_test_stack_start_scope_is_used_by_cpp_heap_and_isolate_test_test_info()
{
    *CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_BY_CPP_HEAP_AND_ISOLATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppHeapStackStartMarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackStartScopeIsUsedByCppHeapAndIsolate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 71)).0), get_type_id_cpp_heap_stack_start_marker_test(), SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), 71), SuiteApiResolver::<CppHeapStackStartMarkerTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".p(), 71), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest>(TestFactoryImpl::<CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest>::new_cpp_heap_stack_start_marker_test_stack_start_scope_is_used_by_cpp_heap_and_isolate_test())).0).release().cast())
    };
}

impl CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppHeapStackStartMarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CPP_HEAP_STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_BY_CPP_HEAP_AND_ISOLATE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppHeapStackStartMarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CppHeapStackStartMarkerTestStackStartScopeIsUsedByCppHeapAndIsolateTestVtable {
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
