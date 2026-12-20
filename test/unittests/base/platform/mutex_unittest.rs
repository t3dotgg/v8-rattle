// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/mutex-unittest.cc

use crate::lib::atomic::{AtomicBaseTrue, atomic};
use crate::lib::memory::{
    UniquePtrMutexLockGuardLazyMutexTest, UniquePtrMutexLockGuardLazyRecursiveMutexTest,
    UniquePtrMutexLockGuardMutexTest, UniquePtrMutexLockGuardRecursiveMutexTest, UniquePtrMutexMultipleMutexesTest,
    UniquePtrMutexMultipleRecursiveMutexesTest, allocator, make_unique,
};
use crate::lib::optional::{OptionalMutexGuard, __optional_destruct_base, __optional_storage_base};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::lazy_instance::{LazyMutex, LazyRecursiveMutex};
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardMutexTest {
    pub base: Test,
}

impl MutexLockGuardMutexTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(mutex = Mutex::construct());
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
        }
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
        }
        {
            let mut lock_guard1 = rt::room!(OptionalMutexGuard);
            MutexGuard::try_lock(&raw mut lock_guard1, mutex);
            let _lock_guard1 = rt::guard(&raw mut lock_guard1);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(__optional_storage_base::<
                            MutexGuard,
                            __optional_destruct_base<MutexGuard>,
                        >::has_value(
                            &raw const lock_guard1.base.base.base.base.base
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/base/platform/mutex-unittest.cc"),
                            26,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"lock_guard1.has_value()".as_ptr(),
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
            let mut lock_guard2 = rt::room!(OptionalMutexGuard);
            MutexGuard::try_lock(&raw mut lock_guard2, mutex);
            let _lock_guard2 = rt::guard(&raw mut lock_guard2);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(__optional_storage_base::<
                            MutexGuard,
                            __optional_destruct_base<MutexGuard>,
                        >::has_value(
                            &raw const lock_guard2.base.base.base.base.base
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/base/platform/mutex-unittest.cc"),
                            28,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"lock_guard2.has_value()".as_ptr(),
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
            let mut lock_guard = rt::room!(OptionalMutexGuard);
            MutexGuard::try_lock_mut(&raw mut lock_guard, mutex);
            let _lock_guard = rt::guard(&raw mut lock_guard);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(__optional_storage_base::<
                            MutexGuard,
                            __optional_destruct_base<MutexGuard>,
                        >::has_value(
                            &raw const lock_guard.base.base.base.base.base
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/base/platform/mutex-unittest.cc"),
                            32,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"lock_guard.has_value()".as_ptr(),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LockGuardMutex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                20,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrMutexLockGuardMutexTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MutexLockGuardMutexTest>,
                    UniquePtrMutexLockGuardMutexTest,
                >(
                    TestFactoryImpl::<MutexLockGuardMutexTest>::new_mutex_lock_guard_mutex_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MutexLockGuardMutexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MUTEX_LOCK_GUARD_MUTEX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardMutexTestVtable {
    pub destroy: unsafe fn(*mut MutexLockGuardMutexTest),
    pub delete: unsafe fn(*mut MutexLockGuardMutexTest),
    pub set_up: unsafe fn(*mut MutexLockGuardMutexTest),
    pub tear_down: unsafe fn(*mut MutexLockGuardMutexTest),
    pub test_body: unsafe fn(*mut MutexLockGuardMutexTest),
    pub setup: unsafe fn(*mut MutexLockGuardMutexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MUTEX_LOCK_GUARD_MUTEX_TEST_VTABLE: rt::Const<(rt::VTable<MutexLockGuardMutexTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MutexLockGuardMutexTestVtable {
            destroy: MutexLockGuardMutexTest::destroy,
            delete: |p0| unsafe {
                MutexLockGuardMutexTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MutexLockGuardMutexTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardRecursiveMutexTest {
    pub base: Test,
}

impl MutexLockGuardRecursiveMutexTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(recursive_mutex = RecursiveMutex::construct());
        {
            let _lock_guard = rt::scoped(RecursiveMutexGuard::new(recursive_mutex));
        }
        {
            let _lock_guard1 = rt::scoped(RecursiveMutexGuard::new(recursive_mutex));
            let _lock_guard2 = rt::scoped(RecursiveMutexGuard::new(recursive_mutex));
        }
    }
}

pub static MUTEX_LOCK_GUARD_RECURSIVE_MUTEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mutex_lock_guard_recursive_mutex_test_test_info() {
    *MUTEX_LOCK_GUARD_RECURSIVE_MUTEX_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LockGuardRecursiveMutex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                37,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrMutexLockGuardRecursiveMutexTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MutexLockGuardRecursiveMutexTest>,
                    UniquePtrMutexLockGuardRecursiveMutexTest,
                >(
                    TestFactoryImpl::<MutexLockGuardRecursiveMutexTest>::new_mutex_lock_guard_recursive_mutex_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MutexLockGuardRecursiveMutexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MUTEX_LOCK_GUARD_RECURSIVE_MUTEX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardRecursiveMutexTestVtable {
    pub destroy: unsafe fn(*mut MutexLockGuardRecursiveMutexTest),
    pub delete: unsafe fn(*mut MutexLockGuardRecursiveMutexTest),
    pub set_up: unsafe fn(*mut MutexLockGuardRecursiveMutexTest),
    pub tear_down: unsafe fn(*mut MutexLockGuardRecursiveMutexTest),
    pub test_body: unsafe fn(*mut MutexLockGuardRecursiveMutexTest),
    pub setup: unsafe fn(*mut MutexLockGuardRecursiveMutexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MUTEX_LOCK_GUARD_RECURSIVE_MUTEX_TEST_VTABLE: rt::Const<(
    rt::VTable<MutexLockGuardRecursiveMutexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MutexLockGuardRecursiveMutexTestVtable {
        destroy: MutexLockGuardRecursiveMutexTest::destroy,
        delete: |p0| unsafe {
            MutexLockGuardRecursiveMutexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MutexLockGuardRecursiveMutexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardLazyMutexTest {
    pub base: Test,
}

impl MutexLockGuardLazyMutexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut lazy_mutex = LazyMutex {
            once: atomic::<u8, AtomicBaseTrue<u8>>::from_d(0),
            storage: rt::bit_cast([0i8; 8]),
            _of: std::marker::PhantomData,
        };
        {
            let _lock_guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(&raw mut lazy_mutex)));
        }
        {
            let _lock_guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(&raw mut lazy_mutex)));
        }
    }
}

pub static MUTEX_LOCK_GUARD_LAZY_MUTEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mutex_lock_guard_lazy_mutex_test_test_info() {
    *MUTEX_LOCK_GUARD_LAZY_MUTEX_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LockGuardLazyMutex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                47,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrMutexLockGuardLazyMutexTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MutexLockGuardLazyMutexTest>,
                    UniquePtrMutexLockGuardLazyMutexTest,
                >(
                    TestFactoryImpl::<MutexLockGuardLazyMutexTest>::new_mutex_lock_guard_lazy_mutex_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MutexLockGuardLazyMutexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MUTEX_LOCK_GUARD_LAZY_MUTEX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardLazyMutexTestVtable {
    pub destroy: unsafe fn(*mut MutexLockGuardLazyMutexTest),
    pub delete: unsafe fn(*mut MutexLockGuardLazyMutexTest),
    pub set_up: unsafe fn(*mut MutexLockGuardLazyMutexTest),
    pub tear_down: unsafe fn(*mut MutexLockGuardLazyMutexTest),
    pub test_body: unsafe fn(*mut MutexLockGuardLazyMutexTest),
    pub setup: unsafe fn(*mut MutexLockGuardLazyMutexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MUTEX_LOCK_GUARD_LAZY_MUTEX_TEST_VTABLE: rt::Const<(rt::VTable<MutexLockGuardLazyMutexTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MutexLockGuardLazyMutexTestVtable {
            destroy: MutexLockGuardLazyMutexTest::destroy,
            delete: |p0| unsafe {
                MutexLockGuardLazyMutexTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MutexLockGuardLazyMutexTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardLazyRecursiveMutexTest {
    pub base: Test,
}

impl MutexLockGuardLazyRecursiveMutexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut lazy_recursive_mutex = LazyRecursiveMutex {
            once: atomic::<u8, AtomicBaseTrue<u8>>::from_d(0),
            storage: rt::bit_cast([0i8; 16]),
            _of: std::marker::PhantomData,
        };
        {
            let _lock_guard =
                rt::scoped(RecursiveMutexGuard::new(LazyRecursiveMutex::pointer::<16>(&raw mut lazy_recursive_mutex)));
        }
        {
            let _lock_guard1 =
                rt::scoped(RecursiveMutexGuard::new(LazyRecursiveMutex::pointer::<16>(&raw mut lazy_recursive_mutex)));
            let _lock_guard2 =
                rt::scoped(RecursiveMutexGuard::new(LazyRecursiveMutex::pointer::<16>(&raw mut lazy_recursive_mutex)));
        }
    }
}

pub static MUTEX_LOCK_GUARD_LAZY_RECURSIVE_MUTEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mutex_lock_guard_lazy_recursive_mutex_test_test_info() {
    *MUTEX_LOCK_GUARD_LAZY_RECURSIVE_MUTEX_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LockGuardLazyRecursiveMutex".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 54)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(), 54), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(), 54), UniquePtrMutexLockGuardLazyRecursiveMutexTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MutexLockGuardLazyRecursiveMutexTest>, UniquePtrMutexLockGuardLazyRecursiveMutexTest>(TestFactoryImpl::<MutexLockGuardLazyRecursiveMutexTest>::new_mutex_lock_guard_lazy_recursive_mutex_test())).0) as *mut TestFactoryBase)
    };
}

impl MutexLockGuardLazyRecursiveMutexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MUTEX_LOCK_GUARD_LAZY_RECURSIVE_MUTEX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardLazyRecursiveMutexTestVtable {
    pub destroy: unsafe fn(*mut MutexLockGuardLazyRecursiveMutexTest),
    pub delete: unsafe fn(*mut MutexLockGuardLazyRecursiveMutexTest),
    pub set_up: unsafe fn(*mut MutexLockGuardLazyRecursiveMutexTest),
    pub tear_down: unsafe fn(*mut MutexLockGuardLazyRecursiveMutexTest),
    pub test_body: unsafe fn(*mut MutexLockGuardLazyRecursiveMutexTest),
    pub setup: unsafe fn(*mut MutexLockGuardLazyRecursiveMutexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MUTEX_LOCK_GUARD_LAZY_RECURSIVE_MUTEX_TEST_VTABLE: rt::Const<(
    rt::VTable<MutexLockGuardLazyRecursiveMutexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MutexLockGuardLazyRecursiveMutexTestVtable {
        destroy: MutexLockGuardLazyRecursiveMutexTest::destroy,
        delete: |p0| unsafe {
            MutexLockGuardLazyRecursiveMutexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MutexLockGuardLazyRecursiveMutexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexMultipleMutexesTest {
    pub base: Test,
}

impl MutexMultipleMutexesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(mutex1 = Mutex::construct());
        rt::object!(mutex2 = Mutex::construct());
        rt::object!(mutex3 = Mutex::construct());
        // Order 1
        Mutex::lock(mutex1);
        Mutex::lock(mutex2);
        Mutex::lock(mutex3);
        Mutex::unlock(mutex1);
        Mutex::unlock(mutex2);
        Mutex::unlock(mutex3);
        // Order 2
        Mutex::lock(mutex1);
        Mutex::lock(mutex2);
        Mutex::lock(mutex3);
        Mutex::unlock(mutex3);
        Mutex::unlock(mutex2);
        Mutex::unlock(mutex1);
    }
}

pub static MUTEX_MULTIPLE_MUTEXES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mutex_multiple_mutexes_test_test_info() {
    *MUTEX_MULTIPLE_MUTEXES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MultipleMutexes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                64,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrMutexMultipleMutexesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MutexMultipleMutexesTest>,
                    UniquePtrMutexMultipleMutexesTest,
                >(
                    TestFactoryImpl::<MutexMultipleMutexesTest>::new_mutex_multiple_mutexes_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MutexMultipleMutexesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MUTEX_MULTIPLE_MUTEXES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexMultipleMutexesTestVtable {
    pub destroy: unsafe fn(*mut MutexMultipleMutexesTest),
    pub delete: unsafe fn(*mut MutexMultipleMutexesTest),
    pub set_up: unsafe fn(*mut MutexMultipleMutexesTest),
    pub tear_down: unsafe fn(*mut MutexMultipleMutexesTest),
    pub test_body: unsafe fn(*mut MutexMultipleMutexesTest),
    pub setup: unsafe fn(*mut MutexMultipleMutexesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MUTEX_MULTIPLE_MUTEXES_TEST_VTABLE: rt::Const<(rt::VTable<MutexMultipleMutexesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MutexMultipleMutexesTestVtable {
            destroy: MutexMultipleMutexesTest::destroy,
            delete: |p0| unsafe {
                MutexMultipleMutexesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MutexMultipleMutexesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexMultipleRecursiveMutexesTest {
    pub base: Test,
}

impl MutexMultipleRecursiveMutexesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(recursive_mutex1 = RecursiveMutex::construct());
        rt::object!(recursive_mutex2 = RecursiveMutex::construct());
        // Order 1
        RecursiveMutex::lock(recursive_mutex1);
        RecursiveMutex::lock(recursive_mutex2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecursiveMutex::try_lock(recursive_mutex1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/platform/mutex-unittest.cc"),
                        91,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recursive_mutex1.TryLock()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RecursiveMutex::try_lock(recursive_mutex2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/platform/mutex-unittest.cc"),
                        92,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recursive_mutex2.TryLock()".as_ptr(),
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
        RecursiveMutex::unlock(recursive_mutex1);
        RecursiveMutex::unlock(recursive_mutex1);
        RecursiveMutex::unlock(recursive_mutex2);
        RecursiveMutex::unlock(recursive_mutex2);
        // Order 2
        RecursiveMutex::lock(recursive_mutex1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecursiveMutex::try_lock(recursive_mutex1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/platform/mutex-unittest.cc"),
                        99,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recursive_mutex1.TryLock()".as_ptr(),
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
        RecursiveMutex::lock(recursive_mutex2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RecursiveMutex::try_lock(recursive_mutex2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/platform/mutex-unittest.cc"),
                        101,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recursive_mutex2.TryLock()".as_ptr(),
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
        RecursiveMutex::unlock(recursive_mutex2);
        RecursiveMutex::unlock(recursive_mutex1);
        RecursiveMutex::unlock(recursive_mutex2);
        RecursiveMutex::unlock(recursive_mutex1);
    }
}

pub static MUTEX_MULTIPLE_RECURSIVE_MUTEXES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mutex_multiple_recursive_mutexes_test_test_info() {
    *MUTEX_MULTIPLE_RECURSIVE_MUTEXES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MultipleRecursiveMutexes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                85,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrMutexMultipleRecursiveMutexesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MutexMultipleRecursiveMutexesTest>,
                    UniquePtrMutexMultipleRecursiveMutexesTest,
                >(
                    TestFactoryImpl::<MutexMultipleRecursiveMutexesTest>::new_mutex_multiple_recursive_mutexes_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MutexMultipleRecursiveMutexesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MUTEX_MULTIPLE_RECURSIVE_MUTEXES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexMultipleRecursiveMutexesTestVtable {
    pub destroy: unsafe fn(*mut MutexMultipleRecursiveMutexesTest),
    pub delete: unsafe fn(*mut MutexMultipleRecursiveMutexesTest),
    pub set_up: unsafe fn(*mut MutexMultipleRecursiveMutexesTest),
    pub tear_down: unsafe fn(*mut MutexMultipleRecursiveMutexesTest),
    pub test_body: unsafe fn(*mut MutexMultipleRecursiveMutexesTest),
    pub setup: unsafe fn(*mut MutexMultipleRecursiveMutexesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MUTEX_MULTIPLE_RECURSIVE_MUTEXES_TEST_VTABLE: rt::Const<(
    rt::VTable<MutexMultipleRecursiveMutexesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MutexMultipleRecursiveMutexesTestVtable {
        destroy: MutexMultipleRecursiveMutexesTest::destroy,
        delete: |p0| unsafe {
            MutexMultipleRecursiveMutexesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MutexMultipleRecursiveMutexesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
