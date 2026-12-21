// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/mutex-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::atomic::atomic;
use crate::lib::memory::{
    UniquePtrMutexLockGuardLazyMutexTest, UniquePtrMutexLockGuardLazyRecursiveMutexTest,
    UniquePtrMutexLockGuardMutexTest, UniquePtrMutexLockGuardRecursiveMutexTest, UniquePtrMutexMultipleMutexesTest,
    UniquePtrMutexMultipleRecursiveMutexesTest, allocator, make_unique,
};
use crate::lib::optional::{OptionalMutexGuard, __optional_destruct_base, __optional_storage_base};
use crate::lib::string::string;
use crate::src::base::lazy_instance::{LazyMutex, LazyRecursiveMutex};
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLockGuardMutexTest {
    pub base: Test,
}

rt::derives!(MutexLockGuardMutexTest, base: Test);

impl MutexLockGuardMutexTest {
    pub unsafe fn test_body(&self) {
        rt::object!(mutex = Mutex::construct());
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
        }
        {
            let _lock_guard = rt::scoped(MutexGuard::new(mutex));
        }
        {
            rt::object!(OptionalMutexGuard, mut lock_guard1 = MutexGuard::try_lock(mutex));
            expect_true!(
                __optional_storage_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::has_value(
                    &lock_guard1.base
                ),
                c"../../test/unittests/base/platform/mutex-unittest.cc",
                c"lock_guard1.has_value()",
                26
            );
            rt::object!(OptionalMutexGuard, mut lock_guard2 = MutexGuard::try_lock(mutex));
            expect_false_2!(
                __optional_storage_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::has_value(
                    &lock_guard2.base
                ),
                c"../../test/unittests/base/platform/mutex-unittest.cc",
                c"lock_guard2.has_value()",
                28
            );
        }
        rt::object!(OptionalMutexGuard, mut lock_guard = MutexGuard::try_lock_mut(mutex));
        expect_true_2!(
            __optional_storage_base::<MutexGuard, __optional_destruct_base<MutexGuard>>::has_value(&lock_guard.base),
            c"../../test/unittests/base/platform/mutex-unittest.cc",
            c"lock_guard.has_value()",
            32
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Mutex".p(), rt::zeroed!(allocator<i8>))).0),
            c"LockGuardMutex".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    20,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                20,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMutexLockGuardMutexTest>(TestFactoryImpl::<
                    MutexLockGuardMutexTest,
                >::new_mutex_lock_guard_mutex_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MutexLockGuardMutexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MUTEX_LOCK_GUARD_MUTEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MutexLockGuardMutexTestVtable {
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
pub struct MutexLockGuardRecursiveMutexTest {
    pub base: Test,
}

rt::derives!(MutexLockGuardRecursiveMutexTest, base: Test);

impl MutexLockGuardRecursiveMutexTest {
    pub unsafe fn test_body(&self) {
        rt::object!(recursive_mutex = RecursiveMutex::construct());
        {
            let _lock_guard = rt::scoped(RecursiveMutexGuard::new(recursive_mutex));
        }
        let _lock_guard1 = rt::scoped(RecursiveMutexGuard::new(recursive_mutex));
        let _lock_guard2 = rt::scoped(RecursiveMutexGuard::new(recursive_mutex));
    }
}

pub static MUTEX_LOCK_GUARD_RECURSIVE_MUTEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mutex_lock_guard_recursive_mutex_test_test_info() {
    *MUTEX_LOCK_GUARD_RECURSIVE_MUTEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Mutex".p(), rt::zeroed!(allocator<i8>))).0),
            c"LockGuardRecursiveMutex".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    37,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                37,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                37,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMutexLockGuardRecursiveMutexTest>(
                    TestFactoryImpl::<MutexLockGuardRecursiveMutexTest>::new_mutex_lock_guard_recursive_mutex_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MutexLockGuardRecursiveMutexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MUTEX_LOCK_GUARD_RECURSIVE_MUTEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MutexLockGuardRecursiveMutexTestVtable {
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
pub struct MutexLockGuardLazyMutexTest {
    pub base: Test,
}

rt::derives!(MutexLockGuardLazyMutexTest, base: Test);

impl MutexLockGuardLazyMutexTest {
    pub unsafe fn test_body(&self) {
        let lazy_mutex = LazyMutex { once: atomic::from_value(0), storage: rt::bit_cast([0i8; 8]), _of: PhantomData };
        {
            let _lock_guard = rt::scoped(MutexGuard::new(lazy_mutex.pointer::<8>()));
        }
        let _lock_guard = rt::scoped(MutexGuard::new(lazy_mutex.pointer::<8>()));
    }
}

pub static MUTEX_LOCK_GUARD_LAZY_MUTEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mutex_lock_guard_lazy_mutex_test_test_info() {
    *MUTEX_LOCK_GUARD_LAZY_MUTEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Mutex".p(), rt::zeroed!(allocator<i8>))).0),
            c"LockGuardLazyMutex".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    47,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                47,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                47,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMutexLockGuardLazyMutexTest>(
                    TestFactoryImpl::<MutexLockGuardLazyMutexTest>::new_mutex_lock_guard_lazy_mutex_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MutexLockGuardLazyMutexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MUTEX_LOCK_GUARD_LAZY_MUTEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MutexLockGuardLazyMutexTestVtable {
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
pub struct MutexLockGuardLazyRecursiveMutexTest {
    pub base: Test,
}

rt::derives!(MutexLockGuardLazyRecursiveMutexTest, base: Test);

impl MutexLockGuardLazyRecursiveMutexTest {
    pub unsafe fn test_body(&self) {
        let lazy_recursive_mutex =
            LazyRecursiveMutex { once: atomic::from_value(0), storage: rt::bit_cast([0i8; 16]), _of: PhantomData };
        {
            let _lock_guard = rt::scoped(RecursiveMutexGuard::new(lazy_recursive_mutex.pointer::<16>()));
        }
        let _lock_guard1 = rt::scoped(RecursiveMutexGuard::new(lazy_recursive_mutex.pointer::<16>()));
        let _lock_guard2 = rt::scoped(RecursiveMutexGuard::new(lazy_recursive_mutex.pointer::<16>()));
    }
}

pub static MUTEX_LOCK_GUARD_LAZY_RECURSIVE_MUTEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mutex_lock_guard_lazy_recursive_mutex_test_test_info() {
    *MUTEX_LOCK_GUARD_LAZY_RECURSIVE_MUTEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Mutex".p(), rt::zeroed!(allocator<i8>))).0), c"LockGuardLazyRecursiveMutex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/mutex-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/mutex-unittest.cc".p(), 54), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/mutex-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMutexLockGuardLazyRecursiveMutexTest>(TestFactoryImpl::<MutexLockGuardLazyRecursiveMutexTest>::new_mutex_lock_guard_lazy_recursive_mutex_test())).0).release().cast())
    };
}

impl MutexLockGuardLazyRecursiveMutexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MUTEX_LOCK_GUARD_LAZY_RECURSIVE_MUTEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MutexLockGuardLazyRecursiveMutexTestVtable {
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
pub struct MutexMultipleMutexesTest {
    pub base: Test,
}

rt::derives!(MutexMultipleMutexesTest, base: Test);

impl MutexMultipleMutexesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(mutex1 = Mutex::construct());
        rt::object!(mutex2 = Mutex::construct());
        rt::object!(mutex3 = Mutex::construct());
        // Order 1
        Mutex::lock(mutex1.raw());
        Mutex::lock(mutex2.raw());
        Mutex::lock(mutex3.raw());
        Mutex::unlock(mutex1.raw());
        Mutex::unlock(mutex2.raw());
        Mutex::unlock(mutex3.raw());
        // Order 2
        Mutex::lock(mutex1.raw());
        Mutex::lock(mutex2.raw());
        Mutex::lock(mutex3.raw());
        Mutex::unlock(mutex3.raw());
        Mutex::unlock(mutex2.raw());
        Mutex::unlock(mutex1.raw());
    }
}

pub static MUTEX_MULTIPLE_MUTEXES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mutex_multiple_mutexes_test_test_info() {
    *MUTEX_MULTIPLE_MUTEXES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Mutex".p(), rt::zeroed!(allocator<i8>))).0),
            c"MultipleMutexes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    64,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                64,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                64,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMutexMultipleMutexesTest>(TestFactoryImpl::<
                    MutexMultipleMutexesTest,
                >::new_mutex_multiple_mutexes_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MutexMultipleMutexesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MUTEX_MULTIPLE_MUTEXES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MutexMultipleMutexesTestVtable {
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
pub struct MutexMultipleRecursiveMutexesTest {
    pub base: Test,
}

rt::derives!(MutexMultipleRecursiveMutexesTest, base: Test);

impl MutexMultipleRecursiveMutexesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(recursive_mutex1 = RecursiveMutex::construct());
        rt::object!(recursive_mutex2 = RecursiveMutex::construct());
        // Order 1
        recursive_mutex1.lock();
        recursive_mutex2.lock();
        expect_true!(
            recursive_mutex1.try_lock(),
            c"../../test/unittests/base/platform/mutex-unittest.cc",
            c"recursive_mutex1.TryLock()",
            91
        );
        expect_true!(
            recursive_mutex2.try_lock(),
            c"../../test/unittests/base/platform/mutex-unittest.cc",
            c"recursive_mutex2.TryLock()",
            92
        );
        recursive_mutex1.unlock();
        recursive_mutex1.unlock();
        recursive_mutex2.unlock();
        recursive_mutex2.unlock();
        // Order 2
        recursive_mutex1.lock();
        expect_true!(
            recursive_mutex1.try_lock(),
            c"../../test/unittests/base/platform/mutex-unittest.cc",
            c"recursive_mutex1.TryLock()",
            99
        );
        recursive_mutex2.lock();
        expect_true!(
            recursive_mutex2.try_lock(),
            c"../../test/unittests/base/platform/mutex-unittest.cc",
            c"recursive_mutex2.TryLock()",
            101
        );
        recursive_mutex2.unlock();
        recursive_mutex1.unlock();
        recursive_mutex2.unlock();
        recursive_mutex1.unlock();
    }
}

pub static MUTEX_MULTIPLE_RECURSIVE_MUTEXES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mutex_multiple_recursive_mutexes_test_test_info() {
    *MUTEX_MULTIPLE_RECURSIVE_MUTEXES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Mutex".p(), rt::zeroed!(allocator<i8>))).0),
            c"MultipleRecursiveMutexes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    85,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                85,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/mutex-unittest.cc".p(),
                85,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMutexMultipleRecursiveMutexesTest>(
                    TestFactoryImpl::<MutexMultipleRecursiveMutexesTest>::new_mutex_multiple_recursive_mutexes_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MutexMultipleRecursiveMutexesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MUTEX_MULTIPLE_RECURSIVE_MUTEXES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MutexMultipleRecursiveMutexesTestVtable {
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
