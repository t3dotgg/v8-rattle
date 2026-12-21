// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stack-start-marker-unittest.cc

use std::ptr;
use crate::include::cppgc::common::StackStartScope;
use crate::include::cppgc::heap::{Heap, HeapOptions, StackStartMarker};
use crate::include::cppgc::platform::Platform;
use crate::lib::memory::{
    UniquePtrStackStartMarkerTestDefaultWithoutStackStartMarkerTest,
    UniquePtrStackStartMarkerTestNestedStackStartScopesTest, UniquePtrStackStartMarkerTestStackStartMarkerIsUsedTest,
    UniquePtrStackStartMarkerTestStackStartScopeIsUsedTest, allocator, default_delete, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::platform::platform::{Stack, StackSlot};
use crate::src::heap::cppgc_internal::heap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_stack_slot, cmp_helper_lt_stack_slot, cmp_helper_lt_void,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_stack_start_marker_test;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_6, expect_false, expect_true_2,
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
pub struct StackStartMarkerTest {
    pub base: TestWithPlatform,
}

rt::derives!(StackStartMarkerTest, base: TestWithPlatform);

impl StackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STACK_START_MARKER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
        type_info: ptr::null(),
        slots: StackStartMarkerTestVtable {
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
pub struct StackStartMarkerTestStackStartMarkerIsUsedTest {
    pub base: StackStartMarkerTest,
}

rt::derives!(StackStartMarkerTestStackStartMarkerIsUsedTest, base: StackStartMarkerTest);

impl StackStartMarkerTestStackStartMarkerIsUsedTest {
    pub unsafe fn test_body(&self) {
        let marker = StackStartMarker::new();
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.stack_start_marker.assign_value_3(marker);
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap = Heap::create(shared_ptr::from_shared_ptr(Ptr::to(&mut rt::scoped(self.get_platform_handle()).0)), Ptr::to(&mut rt::scoped(HeapOptions::new_move(options.p())).0)));
        let internal_heap = heap::Heap::from_mut(heap.get());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"marker.stack_start()".p(), c"internal_heap->stack()->stack_start()".p(), Ptr::to(&mut marker.stack_start()), Ptr::to(&mut internal_heap.stack().stack_start())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                        30,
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
                    c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                    32,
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
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StackStartMarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackStartMarkerIsUsed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 22)).0), get_type_id_stack_start_marker_test(), SuiteApiResolver::<StackStartMarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), 22), SuiteApiResolver::<StackStartMarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), 22), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStackStartMarkerTestStackStartMarkerIsUsedTest>(TestFactoryImpl::<StackStartMarkerTestStackStartMarkerIsUsedTest>::new_stack_start_marker_test_stack_start_marker_is_used_test())).0).release().cast())
    };
}

impl StackStartMarkerTestStackStartMarkerIsUsedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StackStartMarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STACK_START_MARKER_TEST_STACK_START_MARKER_IS_USED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StackStartMarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: StackStartMarkerTestStackStartMarkerIsUsedTestVtable {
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
pub struct StackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    pub base: StackStartMarkerTest,
}

rt::derives!(StackStartMarkerTestDefaultWithoutStackStartMarkerTest, base: StackStartMarkerTest);

impl StackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        expect_false!(
            options.stack_start_marker.base.has_value(),
            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc",
            c"options.stack_start_marker.has_value()",
            37
        );
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap = Heap::create(shared_ptr::from_shared_ptr(Ptr::to(&mut rt::scoped(self.get_platform_handle()).0)), Ptr::to(&mut rt::scoped(HeapOptions::new_move(options.p())).0)));
        let internal_heap = heap::Heap::from_mut(heap.get());
        // Without a marker, it should use the default stack start.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<StackSlot, Ptr<rt::c_void>, ()>(c"v8::base::Stack::GetStackStart()".p(), c"internal_heap->stack()->stack_start()".p(), Ptr::to(&mut Stack::get_stack_start()), Ptr::to(&mut internal_heap.stack().stack_start())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                    44,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stack_start_marker_test_default_without_stack_start_marker_test_test_info() {
    *STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StackStartMarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DefaultWithoutStackStartMarker".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 35)).0), get_type_id_stack_start_marker_test(), SuiteApiResolver::<StackStartMarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), 35), SuiteApiResolver::<StackStartMarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), 35), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStackStartMarkerTestDefaultWithoutStackStartMarkerTest>(TestFactoryImpl::<StackStartMarkerTestDefaultWithoutStackStartMarkerTest>::new_stack_start_marker_test_default_without_stack_start_marker_test())).0).release().cast())
    };
}

impl StackStartMarkerTestDefaultWithoutStackStartMarkerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StackStartMarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STACK_START_MARKER_TEST_DEFAULT_WITHOUT_STACK_START_MARKER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StackStartMarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: StackStartMarkerTestDefaultWithoutStackStartMarkerTestVtable {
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
pub struct StackStartMarkerTestStackStartScopeIsUsedTest {
    pub base: StackStartMarkerTest,
}

rt::derives!(StackStartMarkerTestStackStartScopeIsUsedTest, base: StackStartMarkerTest);

impl StackStartMarkerTestStackStartScopeIsUsedTest {
    pub unsafe fn test_body(&self) {
        let original_stack_start = Stack::get_stack_start().to_void_ptr();
        expect_eq_6!(
            original_stack_start.p(),
            Ptr::to(&mut Stack::get_effective_stack_start()),
            StackSlot,
            c"original_stack_start",
            c"v8::base::Stack::GetEffectiveStackStart()",
            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc",
            49
        );
        {
            rt::object!(scope = StackStartScope::construct(Ptr::new(rt::frame_address())));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_stack_slot(c"original_stack_start".p(), c"v8::base::Stack::GetEffectiveStackStart()".p(), original_stack_start.p(), Ptr::to(&mut Stack::get_effective_stack_start())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                            52,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_6!(
                original_stack_start.p(),
                Ptr::to(&mut Stack::get_stack_start()),
                StackSlot,
                c"original_stack_start",
                c"v8::base::Stack::GetStackStart()",
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc",
                53
            );
            rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap = {
                rt::scoped!(shared_ptr<TestPlatform>, t = self.get_platform_handle());
                let a = <shared_ptr<Platform>>::from_shared_ptr(t.p());
                rt::object!(t_2 = HeapOptions::default());
                Heap::create(a, t_2)
            });
            let internal_heap = heap::Heap::from_mut(heap.get());
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<StackSlot, Ptr<rt::c_void>, ()>(c"v8::base::Stack::GetEffectiveStackStart()".p(), c"internal_heap->stack()->stack_start()".p(), Ptr::to(&mut Stack::get_effective_stack_start()), Ptr::to(&mut internal_heap.stack().stack_start())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                            59,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_true_2!(
                internal_heap.should_check_for_tls_on_stack(),
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc",
                c"internal_heap->ShouldCheckForTLSOnStack()",
                60
            );
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<rt::c_void>, StackSlot, ()>(c"original_stack_start".p(), c"v8::base::Stack::GetEffectiveStackStart()".p(), original_stack_start.p(), Ptr::to(&mut Stack::get_effective_stack_start())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                    62,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stack_start_marker_test_stack_start_scope_is_used_test_test_info() {
    *STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StackStartMarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackStartScopeIsUsed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 47)).0), get_type_id_stack_start_marker_test(), SuiteApiResolver::<StackStartMarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), 47), SuiteApiResolver::<StackStartMarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), 47), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStackStartMarkerTestStackStartScopeIsUsedTest>(TestFactoryImpl::<StackStartMarkerTestStackStartScopeIsUsedTest>::new_stack_start_marker_test_stack_start_scope_is_used_test())).0).release().cast())
    };
}

impl StackStartMarkerTestStackStartScopeIsUsedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StackStartMarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STACK_START_MARKER_TEST_STACK_START_SCOPE_IS_USED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StackStartMarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: StackStartMarkerTestStackStartScopeIsUsedTestVtable {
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

#[inline(never)]
pub unsafe fn test_nested_stack_start_scope(outer_stack_start: Ptr<rt::c_void>) {
    rt::object!(inner_scope = StackStartScope::construct(Ptr::new(rt::frame_address())));
    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_stack_slot(c"outer_stack_start".p(), c"v8::base::Stack::GetEffectiveStackStart()".p(), outer_stack_start.p(), Ptr::to(&mut Stack::get_effective_stack_start())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                67,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTestNestedStackStartScopesTest {
    pub base: StackStartMarkerTest,
}

rt::derives!(StackStartMarkerTestNestedStackStartScopesTest, base: StackStartMarkerTest);

impl StackStartMarkerTestNestedStackStartScopesTest {
    pub unsafe fn test_body(&self) {
        let original_stack_start = Stack::get_effective_stack_start().to_void_ptr();
        {
            rt::object!(outer_scope = StackStartScope::construct(Ptr::new(rt::frame_address())));
            let outer_stack_start = Stack::get_effective_stack_start().to_void_ptr();
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_void(c"outer_stack_start".p(), c"original_stack_start".p(), outer_stack_start.p(), original_stack_start.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                            75,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            test_nested_stack_start_scope(outer_stack_start);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<rt::c_void>, StackSlot, ()>(c"outer_stack_start".p(), c"v8::base::Stack::GetEffectiveStackStart()".p(), outer_stack_start.p(), Ptr::to(&mut Stack::get_effective_stack_start())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                        77,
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
                    c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(),
                    79,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STACK_START_MARKER_TEST_NESTED_STACK_START_SCOPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stack_start_marker_test_nested_stack_start_scopes_test_test_info() {
    *STACK_START_MARKER_TEST_NESTED_STACK_START_SCOPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StackStartMarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedStackStartScopes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 70)).0), get_type_id_stack_start_marker_test(), SuiteApiResolver::<StackStartMarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), 70), SuiteApiResolver::<StackStartMarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".p(), 70), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStackStartMarkerTestNestedStackStartScopesTest>(TestFactoryImpl::<StackStartMarkerTestNestedStackStartScopesTest>::new_stack_start_marker_test_nested_stack_start_scopes_test())).0).release().cast())
    };
}

impl StackStartMarkerTestNestedStackStartScopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StackStartMarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STACK_START_MARKER_TEST_NESTED_STACK_START_SCOPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StackStartMarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: StackStartMarkerTestNestedStackStartScopesTestVtable {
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
