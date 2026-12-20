// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/allocation-observer-unittest.cc

use crate::lib::memory::{
    UniquePtrAllocationObserverTestAddAndRemoveUnusedObserversTest, UniquePtrAllocationObserverTestRecursiveAddTest,
    UniquePtrAllocationObserverTestRecursiveRemoveTest, UniquePtrAllocationObserverTestStepTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq, check_eq_3, cmp_eq_impl_13, v8_fatal};
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnusedObserver {
    pub base: AllocationObserver,
}

impl UnusedObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: usize) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size as isize) };
        this.base.vptr = &raw const UNUSED_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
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
    type_info: std::ptr::null(),
    slots: UnusedObserverVtable {
        destroy: UnusedObserver::destroy,
        delete: |p0| unsafe {
            UnusedObserver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        step: UnusedObserver::step,
        get_next_step_size: |p0| unsafe { AllocationObserver::get_next_step_size(p0 as *mut AllocationObserver) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestAddAndRemoveUnusedObserversTest {
    pub base: Test,
}

impl AllocationObserverTestAddAndRemoveUnusedObserversTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(AllocationCounter, counter = AllocationCounter::new());
        check_eq_3!(
            usize::MAX,
            AllocationCounter::next_bytes(&raw const counter),
            c"(18446744073709551615UL) == counter.NextBytes()"
        );
        let mut observer100 = UnusedObserver::new(100);
        let mut observer200 = UnusedObserver::new(200);
        AllocationCounter::add_allocation_observer(&raw mut counter, &raw mut observer200 as *mut AllocationObserver);
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 200);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 200");
        AllocationCounter::add_allocation_observer(&raw mut counter, &raw mut observer100 as *mut AllocationObserver);
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 100);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 100");
        AllocationCounter::advance_allocation_observers(&raw mut counter, 90);
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 10);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 10");
        AllocationCounter::remove_allocation_observer(
            &raw mut counter,
            &raw mut observer100 as *mut AllocationObserver,
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 110);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 110");
        AllocationCounter::remove_allocation_observer(
            &raw mut counter,
            &raw mut observer200 as *mut AllocationObserver,
        );
        check_eq_3!(
            usize::MAX,
            AllocationCounter::next_bytes(&raw const counter),
            c"(18446744073709551615UL) == counter.NextBytes()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationObserverTestAddAndRemoveUnusedObserversTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationObserverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddAndRemoveUnusedObservers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrAllocationObserverTestAddAndRemoveUnusedObserversTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationObserverTestAddAndRemoveUnusedObserversTest>>(TestFactoryImplVtable::<AllocationObserverTestAddAndRemoveUnusedObserversTest>::new_allocation_observer_test_add_and_remove_unused_observers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationObserverTestAddAndRemoveUnusedObserversTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ALLOCATION_OBSERVER_TEST_ADD_AND_REMOVE_UNUSED_OBSERVERS_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AllocationObserverTestAddAndRemoveUnusedObserversTestVtable {
        destroy: AllocationObserverTestAddAndRemoveUnusedObserversTest::destroy,
        delete: |p0| unsafe {
            AllocationObserverTestAddAndRemoveUnusedObserversTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AllocationObserverTestAddAndRemoveUnusedObserversTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl VerifyStepObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: usize) -> Self {
        let mut this = Self {
            base: AllocationObserver::new(step_size as isize),
            do_not_invoke: false,
            invocations: 0,
            expected_bytes_allocated: 0,
            expected_size: 0,
        };
        this.base.vptr = &raw const VERIFY_STEP_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        check!(!(*this).do_not_invoke, c"!do_not_invoke_");
        (*this).invocations = (*this).invocations.wrapping_add(1);
        check_eq!((*this).expected_bytes_allocated, bytes_allocated, c"expected_bytes_allocated_ == bytes_allocated");
        check_eq_3!((*this).expected_size, size, c"expected_size_ == size");
    }

    #[inline]
    pub unsafe fn expect_no_invocation(this: *mut Self) { (*this).do_not_invoke = true; }

    #[inline]
    pub unsafe fn expect(this: *mut Self, expected_bytes_allocated: i32, expected_size: usize) {
        (*this).do_not_invoke = false;
        (*this).expected_bytes_allocated = expected_bytes_allocated;
        (*this).expected_size = expected_size;
    }

    #[inline]
    pub unsafe fn invocations(this: *mut Self) -> i32 { (*this).invocations }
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
        type_info: std::ptr::null(),
        slots: VerifyStepObserverVtable {
            destroy: VerifyStepObserver::destroy,
            delete: |p0| unsafe {
                VerifyStepObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            step: VerifyStepObserver::step,
            get_next_step_size: |p0| unsafe { AllocationObserver::get_next_step_size(p0 as *mut AllocationObserver) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestStepTest {
    pub base: Test,
}

impl AllocationObserverTestStepTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(AllocationCounter, counter = AllocationCounter::new());
        check_eq_3!(
            usize::MAX,
            AllocationCounter::next_bytes(&raw const counter),
            c"(18446744073709551615UL) == counter.NextBytes()"
        );
        let some_object_address: usize = 8;
        let mut observer100 = VerifyStepObserver::new(100);
        let mut observer200 = VerifyStepObserver::new(200);
        AllocationCounter::add_allocation_observer(&raw mut counter, &raw mut observer100 as *mut AllocationObserver);
        AllocationCounter::add_allocation_observer(&raw mut counter, &raw mut observer200 as *mut AllocationObserver);
        VerifyStepObserver::expect(&raw mut observer100, 90, 8);
        VerifyStepObserver::expect_no_invocation(&raw mut observer200);
        AllocationCounter::advance_allocation_observers(&raw mut counter, 90);
        AllocationCounter::invoke_allocation_observers(&raw mut counter, some_object_address, 8, 10);
        check_eq!(VerifyStepObserver::invocations(&raw mut observer100), 1, c"observer100.Invocations() == 1");
        check_eq!(VerifyStepObserver::invocations(&raw mut observer200), 0, c"observer200.Invocations() == 0");
        // aligned_object_size
        // smallest step size
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 10 + 100);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 10 + 100");
        VerifyStepObserver::expect(&raw mut observer100, 90, 16);
        VerifyStepObserver::expect(&raw mut observer200, 180, 16);
        AllocationCounter::advance_allocation_observers(&raw mut counter, 90);
        AllocationCounter::invoke_allocation_observers(&raw mut counter, some_object_address, 16, 20);
        check_eq!(VerifyStepObserver::invocations(&raw mut observer100), 2, c"observer100.Invocations() == 2");
        check_eq!(VerifyStepObserver::invocations(&raw mut observer200), 1, c"observer200.Invocations() == 1");
        // aligned_object_size
        // smallest step size
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 20 + 100);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 20 + 100");
    }
}

pub static ALLOCATION_OBSERVER_TEST_STEP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_allocation_observer_test_step_test_test_info() {
    *ALLOCATION_OBSERVER_TEST_STEP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationObserverTestStepTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationObserverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Step".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrAllocationObserverTestStepTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationObserverTestStepTest>>(
                    TestFactoryImplVtable::<AllocationObserverTestStepTest>::new_allocation_observer_test_step_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationObserverTestStepTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ALLOCATION_OBSERVER_TEST_STEP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: AllocationObserverTestStepTestVtable {
            destroy: AllocationObserverTestStepTest::destroy,
            delete: |p0| unsafe {
                AllocationObserverTestStepTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AllocationObserverTestStepTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveAddObserver {
    pub base: AllocationObserver,
    pub counter: *mut AllocationCounter,
    pub observer: *mut AllocationObserver,
}

impl RecursiveAddObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: usize, counter: *mut AllocationCounter, observer: *mut AllocationObserver) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size as isize), counter, observer };
        this.base.vptr = &raw const RECURSIVE_ADD_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        AllocationCounter::add_allocation_observer((*this).counter, (*this).observer);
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
        type_info: std::ptr::null(),
        slots: RecursiveAddObserverVtable {
            destroy: RecursiveAddObserver::destroy,
            delete: |p0| unsafe {
                RecursiveAddObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            step: RecursiveAddObserver::step,
            get_next_step_size: |p0| unsafe { AllocationObserver::get_next_step_size(p0 as *mut AllocationObserver) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestRecursiveAddTest {
    pub base: Test,
}

impl AllocationObserverTestRecursiveAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(AllocationCounter, counter = AllocationCounter::new());
        let some_object_address: usize = 8;
        let mut observer50 = UnusedObserver::new(50);
        let mut observer100 =
            RecursiveAddObserver::new(100, &raw mut counter, &raw mut observer50 as *mut AllocationObserver);
        AllocationCounter::add_allocation_observer(&raw mut counter, &raw mut observer100 as *mut AllocationObserver);
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 100);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 100");
        AllocationCounter::advance_allocation_observers(&raw mut counter, 90);
        AllocationCounter::invoke_allocation_observers(&raw mut counter, some_object_address, 10, 10);
        // aligned_object_size
        // smallest step size
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 10 + 50);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 10 + 50");
    }
}

pub static ALLOCATION_OBSERVER_TEST_RECURSIVE_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_allocation_observer_test_recursive_add_test_test_info() {
    *ALLOCATION_OBSERVER_TEST_RECURSIVE_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationObserverTestRecursiveAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationObserverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RecursiveAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrAllocationObserverTestRecursiveAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationObserverTestRecursiveAddTest>>(TestFactoryImplVtable::<AllocationObserverTestRecursiveAddTest>::new_allocation_observer_test_recursive_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationObserverTestRecursiveAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ALLOCATION_OBSERVER_TEST_RECURSIVE_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AllocationObserverTestRecursiveAddTestVtable {
        destroy: AllocationObserverTestRecursiveAddTest::destroy,
        delete: |p0| unsafe {
            AllocationObserverTestRecursiveAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AllocationObserverTestRecursiveAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveRemoveObserver {
    pub base: AllocationObserver,
    pub counter: *mut AllocationCounter,
    pub observer: *mut AllocationObserver,
}

impl RecursiveRemoveObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: usize, counter: *mut AllocationCounter, observer: *mut AllocationObserver) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size as isize), counter, observer };
        this.base.vptr = &raw const RECURSIVE_REMOVE_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        AllocationCounter::remove_allocation_observer((*this).counter, (*this).observer);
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
        type_info: std::ptr::null(),
        slots: RecursiveRemoveObserverVtable {
            destroy: RecursiveRemoveObserver::destroy,
            delete: |p0| unsafe {
                RecursiveRemoveObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            step: RecursiveRemoveObserver::step,
            get_next_step_size: |p0| unsafe { AllocationObserver::get_next_step_size(p0 as *mut AllocationObserver) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTestRecursiveRemoveTest {
    pub base: Test,
}

impl AllocationObserverTestRecursiveRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(AllocationCounter, counter = AllocationCounter::new());
        let some_object_address: usize = 8;
        let mut observer75 = UnusedObserver::new(75);
        let mut observer50 =
            RecursiveRemoveObserver::new(50, &raw mut counter, &raw mut observer75 as *mut AllocationObserver);
        AllocationCounter::add_allocation_observer(&raw mut counter, &raw mut observer50 as *mut AllocationObserver);
        AllocationCounter::add_allocation_observer(&raw mut counter, &raw mut observer75 as *mut AllocationObserver);
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 50);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 50");
        AllocationCounter::advance_allocation_observers(&raw mut counter, 40);
        AllocationCounter::invoke_allocation_observers(&raw mut counter, some_object_address, 10, 10);
        // aligned_object_size
        // smallest step size
        let _cmp = cmp_eq_impl_13::<usize, i32>(AllocationCounter::next_bytes(&raw const counter), 10 + 50);
        rt::check!(_cmp, v8_fatal, c"counter.NextBytes() == 10 + 50");
    }
}

pub static ALLOCATION_OBSERVER_TEST_RECURSIVE_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_allocation_observer_test_recursive_remove_test_test_info() {
    *ALLOCATION_OBSERVER_TEST_RECURSIVE_REMOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationObserverTestRecursiveRemoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationObserverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RecursiveRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                161,
            ),
            UniquePtrAllocationObserverTestRecursiveRemoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationObserverTestRecursiveRemoveTest>>(TestFactoryImplVtable::<AllocationObserverTestRecursiveRemoveTest>::new_allocation_observer_test_recursive_remove_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationObserverTestRecursiveRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ALLOCATION_OBSERVER_TEST_RECURSIVE_REMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AllocationObserverTestRecursiveRemoveTestVtable {
        destroy: AllocationObserverTestRecursiveRemoveTest::destroy,
        delete: |p0| unsafe {
            AllocationObserverTestRecursiveRemoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AllocationObserverTestRecursiveRemoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
