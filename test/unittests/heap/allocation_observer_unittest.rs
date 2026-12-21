// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/allocation-observer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrAllocationObserverTestAddAndRemoveUnusedObserversTest, UniquePtrAllocationObserverTestRecursiveAddTest,
    UniquePtrAllocationObserverTestRecursiveRemoveTest, UniquePtrAllocationObserverTestStepTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_eq_3, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnusedObserver {
    pub base: AllocationObserver,
}

rt::derives!(UnusedObserver, base: AllocationObserver);

impl UnusedObserver {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }

    #[inline]
    pub unsafe fn new(step_size: usize) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size as isize) };
        this.vptr = Ptr::new(rt::table!(UNUSED_OBSERVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn step(&self, bytes_allocated: i32, soon_object: usize, size: usize) {
        check!(false, c"false");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnusedObserverVtable {
    pub destroy: unsafe fn(*mut UnusedObserver),
    pub delete: unsafe fn(*mut UnusedObserver),
    pub step: unsafe fn(*mut UnusedObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut UnusedObserver) -> isize,
}

pub static UNUSED_OBSERVER_VTABLE: rt::Const<(rt::VTable<UnusedObserverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnusedObserverVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
        get_next_step_size: |p0| unsafe { Ptr::new(p0 as *mut AllocationObserver).get_next_step_size() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestAddAndRemoveUnusedObserversTest {
    pub base: Test,
}

rt::derives!(AllocationObserverTestAddAndRemoveUnusedObserversTest, base: Test);

impl AllocationObserverTestAddAndRemoveUnusedObserversTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(AllocationCounter, counter = AllocationCounter::new());
        check_eq!(usize::MAX, counter.next_bytes(), c"(18446744073709551615UL) == counter.NextBytes()");
        let mut observer100 = UnusedObserver::new(100);
        let mut observer200 = UnusedObserver::new(200);
        counter.add_allocation_observer(observer200.p().cast());
        check_eq_3!(counter.next_bytes(), 200, c"counter.NextBytes() == 200");
        counter.add_allocation_observer(observer100.p().cast());
        check_eq_3!(counter.next_bytes(), 100, c"counter.NextBytes() == 100");
        counter.advance_allocation_observers(90);
        check_eq_3!(counter.next_bytes(), 10, c"counter.NextBytes() == 10");
        counter.remove_allocation_observer(observer100.p().cast());
        check_eq_3!(counter.next_bytes(), 110, c"counter.NextBytes() == 110");
        counter.remove_allocation_observer(observer200.p().cast());
        check_eq!(usize::MAX, counter.next_bytes(), c"(18446744073709551615UL) == counter.NextBytes()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AllocationObserverTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddAndRemoveUnusedObservers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 24)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), 24), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), 24), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAllocationObserverTestAddAndRemoveUnusedObserversTest>(TestFactoryImpl::<AllocationObserverTestAddAndRemoveUnusedObserversTest>::new_allocation_observer_test_add_and_remove_unused_observers_test())).0).release().cast())
    };
}

impl AllocationObserverTestAddAndRemoveUnusedObserversTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALLOCATION_OBSERVER_TEST_ADD_AND_REMOVE_UNUSED_OBSERVERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestAddAndRemoveUnusedObserversTestVtable {
    pub destroy: unsafe fn(*mut AllocationObserverTestAddAndRemoveUnusedObserversTest),
    pub delete: unsafe fn(*mut AllocationObserverTestAddAndRemoveUnusedObserversTest),
    pub set_up: unsafe fn(*mut AllocationObserverTestAddAndRemoveUnusedObserversTest),
    pub tear_down: unsafe fn(*mut AllocationObserverTestAddAndRemoveUnusedObserversTest),
    pub test_body: unsafe fn(*mut AllocationObserverTestAddAndRemoveUnusedObserversTest),
    pub setup:
        unsafe fn(*mut AllocationObserverTestAddAndRemoveUnusedObserversTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_OBSERVER_TEST_ADD_AND_REMOVE_UNUSED_OBSERVERS_TEST_VTABLE: rt::Const<(
    rt::VTable<AllocationObserverTestAddAndRemoveUnusedObserversTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AllocationObserverTestAddAndRemoveUnusedObserversTestVtable {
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
pub struct VerifyStepObserver {
    pub base: AllocationObserver,
    pub do_not_invoke: bool,
    pub invocations: i32,
    pub expected_bytes_allocated: i32,
    pub expected_size: usize,
}

rt::derives!(VerifyStepObserver, base: AllocationObserver);

impl VerifyStepObserver {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }

    #[inline]
    pub unsafe fn new(step_size: usize) -> Self {
        let mut this = Self {
            base: AllocationObserver::new(step_size as isize),
            do_not_invoke: false,
            invocations: 0,
            expected_bytes_allocated: 0,
            expected_size: 0,
        };
        this.vptr = Ptr::new(rt::table!(VERIFY_STEP_OBSERVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn step(&self, bytes_allocated: i32, soon_object: usize, size: usize) {
        check!(!self.do_not_invoke, c"!do_not_invoke_");
        self.m().invocations = self.invocations.wrapping_add(1);
        check_eq!(self.expected_bytes_allocated, bytes_allocated, c"expected_bytes_allocated_ == bytes_allocated");
        check_eq!(self.expected_size, size, c"expected_size_ == size");
    }

    #[inline]
    pub unsafe fn expect_no_invocation(&self) { self.m().do_not_invoke = true; }

    #[inline]
    pub unsafe fn expect(&self, expected_bytes_allocated: i32, expected_size: usize) {
        self.m().do_not_invoke = false;
        self.m().expected_bytes_allocated = expected_bytes_allocated;
        self.m().expected_size = expected_size;
    }

    #[inline]
    pub unsafe fn invocations(&self) -> i32 { self.invocations }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyStepObserverVtable {
    pub destroy: unsafe fn(*mut VerifyStepObserver),
    pub delete: unsafe fn(*mut VerifyStepObserver),
    pub step: unsafe fn(*mut VerifyStepObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut VerifyStepObserver) -> isize,
}

pub static VERIFY_STEP_OBSERVER_VTABLE: rt::Const<(rt::VTable<VerifyStepObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VerifyStepObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
            get_next_step_size: |p0| unsafe { Ptr::new(p0 as *mut AllocationObserver).get_next_step_size() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestStepTest {
    pub base: Test,
}

rt::derives!(AllocationObserverTestStepTest, base: Test);

impl AllocationObserverTestStepTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(AllocationCounter, counter = AllocationCounter::new());
        check_eq!(usize::MAX, counter.next_bytes(), c"(18446744073709551615UL) == counter.NextBytes()");
        let some_object_address: usize = 8;
        let mut observer100 = VerifyStepObserver::new(100);
        let mut observer200 = VerifyStepObserver::new(200);
        counter.add_allocation_observer(observer100.p().cast());
        counter.add_allocation_observer(observer200.p().cast());
        observer100.expect(90, 8);
        observer200.expect_no_invocation();
        counter.advance_allocation_observers(90);
        counter.invoke_allocation_observers(some_object_address, 8, 10);
        check_eq!(observer100.invocations(), 1, c"observer100.Invocations() == 1");
        check_eq!(observer200.invocations(), 0, c"observer200.Invocations() == 0");
        // aligned_object_size
        // smallest step size
        let _cmp = cmp_eq_impl_i32_lhs(counter.next_bytes(), 10 + 100);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 10 + 100");
        observer100.expect(90, 16);
        observer200.expect(180, 16);
        counter.advance_allocation_observers(90);
        counter.invoke_allocation_observers(some_object_address, 16, 20);
        check_eq!(observer100.invocations(), 2, c"observer100.Invocations() == 2");
        check_eq!(observer200.invocations(), 1, c"observer200.Invocations() == 1");
        // aligned_object_size
        // smallest step size
        let _cmp = cmp_eq_impl_i32_lhs(counter.next_bytes(), 20 + 100);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 20 + 100");
    }
}

pub static ALLOCATION_OBSERVER_TEST_STEP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_allocation_observer_test_step_test_test_info() {
    *ALLOCATION_OBSERVER_TEST_STEP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AllocationObserverTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Step".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/allocation-observer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    78,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".p(),
                78,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".p(),
                78,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAllocationObserverTestStepTest>(
                    TestFactoryImpl::<AllocationObserverTestStepTest>::new_allocation_observer_test_step_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AllocationObserverTestStepTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALLOCATION_OBSERVER_TEST_STEP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestStepTestVtable {
    pub destroy: unsafe fn(*mut AllocationObserverTestStepTest),
    pub delete: unsafe fn(*mut AllocationObserverTestStepTest),
    pub set_up: unsafe fn(*mut AllocationObserverTestStepTest),
    pub tear_down: unsafe fn(*mut AllocationObserverTestStepTest),
    pub test_body: unsafe fn(*mut AllocationObserverTestStepTest),
    pub setup: unsafe fn(*mut AllocationObserverTestStepTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_OBSERVER_TEST_STEP_TEST_VTABLE: rt::Const<(rt::VTable<AllocationObserverTestStepTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocationObserverTestStepTestVtable {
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
pub struct RecursiveAddObserver {
    pub base: AllocationObserver,
    pub counter: Ptr<AllocationCounter>,
    pub observer: Ptr<AllocationObserver>,
}

rt::derives!(RecursiveAddObserver, base: AllocationObserver);

impl RecursiveAddObserver {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }

    #[inline]
    pub unsafe fn new(step_size: usize, counter: Ptr<AllocationCounter>, observer: Ptr<AllocationObserver>) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size as isize), counter, observer };
        this.vptr = Ptr::new(rt::table!(RECURSIVE_ADD_OBSERVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn step(&self, bytes_allocated: i32, soon_object: usize, size: usize) {
        self.counter.add_allocation_observer(self.observer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveAddObserverVtable {
    pub destroy: unsafe fn(*mut RecursiveAddObserver),
    pub delete: unsafe fn(*mut RecursiveAddObserver),
    pub step: unsafe fn(*mut RecursiveAddObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut RecursiveAddObserver) -> isize,
}

pub static RECURSIVE_ADD_OBSERVER_VTABLE: rt::Const<(rt::VTable<RecursiveAddObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RecursiveAddObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
            get_next_step_size: |p0| unsafe { Ptr::new(p0 as *mut AllocationObserver).get_next_step_size() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestRecursiveAddTest {
    pub base: Test,
}

rt::derives!(AllocationObserverTestRecursiveAddTest, base: Test);

impl AllocationObserverTestRecursiveAddTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(AllocationCounter, counter = AllocationCounter::new());
        let some_object_address: usize = 8;
        let mut observer50 = UnusedObserver::new(50);
        let mut observer100 = RecursiveAddObserver::new(100, counter.p(), observer50.p().cast());
        counter.add_allocation_observer(observer100.p().cast());
        check_eq_3!(counter.next_bytes(), 100, c"counter.NextBytes() == 100");
        counter.advance_allocation_observers(90);
        counter.invoke_allocation_observers(some_object_address, 10, 10);
        // aligned_object_size
        // smallest step size
        let _cmp = cmp_eq_impl_i32_lhs(counter.next_bytes(), 10 + 50);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 10 + 50");
    }
}

pub static ALLOCATION_OBSERVER_TEST_RECURSIVE_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_allocation_observer_test_recursive_add_test_test_info() {
    *ALLOCATION_OBSERVER_TEST_RECURSIVE_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AllocationObserverTest".p(), rt::zeroed!(allocator<i8>))).0), c"RecursiveAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 127)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), 127), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), 127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAllocationObserverTestRecursiveAddTest>(TestFactoryImpl::<AllocationObserverTestRecursiveAddTest>::new_allocation_observer_test_recursive_add_test())).0).release().cast())
    };
}

impl AllocationObserverTestRecursiveAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALLOCATION_OBSERVER_TEST_RECURSIVE_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestRecursiveAddTestVtable {
    pub destroy: unsafe fn(*mut AllocationObserverTestRecursiveAddTest),
    pub delete: unsafe fn(*mut AllocationObserverTestRecursiveAddTest),
    pub set_up: unsafe fn(*mut AllocationObserverTestRecursiveAddTest),
    pub tear_down: unsafe fn(*mut AllocationObserverTestRecursiveAddTest),
    pub test_body: unsafe fn(*mut AllocationObserverTestRecursiveAddTest),
    pub setup: unsafe fn(*mut AllocationObserverTestRecursiveAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_OBSERVER_TEST_RECURSIVE_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<AllocationObserverTestRecursiveAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AllocationObserverTestRecursiveAddTestVtable {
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
pub struct RecursiveRemoveObserver {
    pub base: AllocationObserver,
    pub counter: Ptr<AllocationCounter>,
    pub observer: Ptr<AllocationObserver>,
}

rt::derives!(RecursiveRemoveObserver, base: AllocationObserver);

impl RecursiveRemoveObserver {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }

    #[inline]
    pub unsafe fn new(step_size: usize, counter: Ptr<AllocationCounter>, observer: Ptr<AllocationObserver>) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size as isize), counter, observer };
        this.vptr = Ptr::new(rt::table!(RECURSIVE_REMOVE_OBSERVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn step(&self, bytes_allocated: i32, soon_object: usize, size: usize) {
        self.counter.remove_allocation_observer(self.observer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveRemoveObserverVtable {
    pub destroy: unsafe fn(*mut RecursiveRemoveObserver),
    pub delete: unsafe fn(*mut RecursiveRemoveObserver),
    pub step: unsafe fn(*mut RecursiveRemoveObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut RecursiveRemoveObserver) -> isize,
}

pub static RECURSIVE_REMOVE_OBSERVER_VTABLE: rt::Const<(rt::VTable<RecursiveRemoveObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RecursiveRemoveObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
            get_next_step_size: |p0| unsafe { Ptr::new(p0 as *mut AllocationObserver).get_next_step_size() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestRecursiveRemoveTest {
    pub base: Test,
}

rt::derives!(AllocationObserverTestRecursiveRemoveTest, base: Test);

impl AllocationObserverTestRecursiveRemoveTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(AllocationCounter, counter = AllocationCounter::new());
        let some_object_address: usize = 8;
        let mut observer75 = UnusedObserver::new(75);
        let mut observer50 = RecursiveRemoveObserver::new(50, counter.p(), observer75.p().cast());
        counter.add_allocation_observer(observer50.p().cast());
        counter.add_allocation_observer(observer75.p().cast());
        check_eq_3!(counter.next_bytes(), 50, c"counter.NextBytes() == 50");
        counter.advance_allocation_observers(40);
        counter.invoke_allocation_observers(some_object_address, 10, 10);
        // aligned_object_size
        // smallest step size
        let _cmp = cmp_eq_impl_i32_lhs(counter.next_bytes(), 10 + 50);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 10 + 50");
    }
}

pub static ALLOCATION_OBSERVER_TEST_RECURSIVE_REMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_allocation_observer_test_recursive_remove_test_test_info() {
    *ALLOCATION_OBSERVER_TEST_RECURSIVE_REMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AllocationObserverTest".p(), rt::zeroed!(allocator<i8>))).0), c"RecursiveRemove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 161)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), 161), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/allocation-observer-unittest.cc".p(), 161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAllocationObserverTestRecursiveRemoveTest>(TestFactoryImpl::<AllocationObserverTestRecursiveRemoveTest>::new_allocation_observer_test_recursive_remove_test())).0).release().cast())
    };
}

impl AllocationObserverTestRecursiveRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALLOCATION_OBSERVER_TEST_RECURSIVE_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestRecursiveRemoveTestVtable {
    pub destroy: unsafe fn(*mut AllocationObserverTestRecursiveRemoveTest),
    pub delete: unsafe fn(*mut AllocationObserverTestRecursiveRemoveTest),
    pub set_up: unsafe fn(*mut AllocationObserverTestRecursiveRemoveTest),
    pub tear_down: unsafe fn(*mut AllocationObserverTestRecursiveRemoveTest),
    pub test_body: unsafe fn(*mut AllocationObserverTestRecursiveRemoveTest),
    pub setup: unsafe fn(*mut AllocationObserverTestRecursiveRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_OBSERVER_TEST_RECURSIVE_REMOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<AllocationObserverTestRecursiveRemoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AllocationObserverTestRecursiveRemoveTestVtable {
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
