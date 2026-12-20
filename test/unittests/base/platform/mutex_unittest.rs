// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/mutex-unittest.cc

use crate::lib::__atomic::atomic::atomic_u8;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_5e66, unique_ptr_6067, unique_ptr_9c5d, unique_ptr_e74c, unique_ptr_f43c,
    unique_ptr_f9d3,
};
use crate::lib::__optional::optional::{__optional_storage_base_MutexGuard, optional_MutexGuard};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::lazy_instance::{LazyMutex, LazyRecursiveMutex};
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_LockGuardMutex_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_LockGuardMutex_Test_vtable {
    pub destroy: unsafe fn(*mut Mutex_LockGuardMutex_Test),
    pub delete: unsafe fn(*mut Mutex_LockGuardMutex_Test),
    pub SetUp: unsafe fn(*mut Mutex_LockGuardMutex_Test),
    pub TearDown: unsafe fn(*mut Mutex_LockGuardMutex_Test),
    pub TestBody: unsafe fn(*mut Mutex_LockGuardMutex_Test),
    pub Setup: unsafe fn(*mut Mutex_LockGuardMutex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Mutex_LockGuardMutex_Test_VTABLE: rt::Const<(rt::VTable<Mutex_LockGuardMutex_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Mutex_LockGuardMutex_Test_vtable {
            destroy: Mutex_LockGuardMutex_Test::dtor,
            delete: |p0| unsafe {
                Mutex_LockGuardMutex_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Mutex_LockGuardMutex_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Mutex_LockGuardMutex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Mutex_LockGuardMutex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(mutex, Mutex);
        Mutex::ctor(mutex);
        let _mutex = rt::guard(mutex);
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(mutex));
        }
        {
            let _lock_guard_2 = rt::scoped(LockGuard::<Mutex>::new(mutex));
        }
        {
            let mut lock_guard1 = rt::room!(optional_MutexGuard);
            LockGuard::<Mutex>::TryLock(&raw mut lock_guard1, mutex);
            let _lock_guard1 = rt::guard(&raw mut lock_guard1);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        __optional_storage_base_MutexGuard::__Cr_has_value_const_c7ad7(
                            &raw const lock_guard1.base.base.base.base.base,
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            26,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"lock_guard1.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let mut lock_guard2 = rt::room!(optional_MutexGuard);
            LockGuard::<Mutex>::TryLock(&raw mut lock_guard2, mutex);
            let _lock_guard2 = rt::guard(&raw mut lock_guard2);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        __optional_storage_base_MutexGuard::__Cr_has_value_const_c7ad7(
                            &raw const lock_guard2.base.base.base.base.base,
                        ),
                    ),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            28,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"lock_guard2.has_value()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        {
            let mut lock_guard = rt::room!(optional_MutexGuard);
            LockGuard::<Mutex>::TryLock_Mutex_ref(&raw mut lock_guard, mutex);
            let _lock_guard_3 = rt::guard(&raw mut lock_guard);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        __optional_storage_base_MutexGuard::__Cr_has_value_const_c7ad7(
                            &raw const lock_guard.base.base.base.base.base,
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            32,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"lock_guard.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }
}

pub static Mutex_LockGuardMutex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Mutex_LockGuardMutex_Test_test_info_() {
    *Mutex_LockGuardMutex_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9d3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LockGuardMutex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_f9d3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Mutex_LockGuardMutex_Test>>(TestFactoryImpl::<
                    Mutex_LockGuardMutex_Test,
                >::internal_new_29020(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Mutex_LockGuardMutex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_LockGuardRecursiveMutex_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_LockGuardRecursiveMutex_Test_vtable {
    pub destroy: unsafe fn(*mut Mutex_LockGuardRecursiveMutex_Test),
    pub delete: unsafe fn(*mut Mutex_LockGuardRecursiveMutex_Test),
    pub SetUp: unsafe fn(*mut Mutex_LockGuardRecursiveMutex_Test),
    pub TearDown: unsafe fn(*mut Mutex_LockGuardRecursiveMutex_Test),
    pub TestBody: unsafe fn(*mut Mutex_LockGuardRecursiveMutex_Test),
    pub Setup: unsafe fn(*mut Mutex_LockGuardRecursiveMutex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Mutex_LockGuardRecursiveMutex_Test_VTABLE: rt::Const<(
    rt::VTable<Mutex_LockGuardRecursiveMutex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mutex_LockGuardRecursiveMutex_Test_vtable {
        destroy: Mutex_LockGuardRecursiveMutex_Test::dtor,
        delete: |p0| unsafe {
            Mutex_LockGuardRecursiveMutex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Mutex_LockGuardRecursiveMutex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Mutex_LockGuardRecursiveMutex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Mutex_LockGuardRecursiveMutex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(recursive_mutex, RecursiveMutex);
        RecursiveMutex::ctor(recursive_mutex);
        let _recursive_mutex = rt::guard(recursive_mutex);
        {
            let _lock_guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(recursive_mutex));
        }
        {
            let _lock_guard1 = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(recursive_mutex));
            let _lock_guard2 = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(recursive_mutex));
        }
    }
}

pub static Mutex_LockGuardRecursiveMutex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Mutex_LockGuardRecursiveMutex_Test_test_info_() {
    *Mutex_LockGuardRecursiveMutex_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f43c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LockGuardRecursiveMutex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                37,
            ),
            unique_ptr_f43c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Mutex_LockGuardRecursiveMutex_Test>>(TestFactoryImpl::<
                    Mutex_LockGuardRecursiveMutex_Test,
                >::internal_new_94754(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Mutex_LockGuardRecursiveMutex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_LockGuardLazyMutex_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_LockGuardLazyMutex_Test_vtable {
    pub destroy: unsafe fn(*mut Mutex_LockGuardLazyMutex_Test),
    pub delete: unsafe fn(*mut Mutex_LockGuardLazyMutex_Test),
    pub SetUp: unsafe fn(*mut Mutex_LockGuardLazyMutex_Test),
    pub TearDown: unsafe fn(*mut Mutex_LockGuardLazyMutex_Test),
    pub TestBody: unsafe fn(*mut Mutex_LockGuardLazyMutex_Test),
    pub Setup: unsafe fn(*mut Mutex_LockGuardLazyMutex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Mutex_LockGuardLazyMutex_Test_VTABLE: rt::Const<(rt::VTable<Mutex_LockGuardLazyMutex_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Mutex_LockGuardLazyMutex_Test_vtable {
            destroy: Mutex_LockGuardLazyMutex_Test::dtor,
            delete: |p0| unsafe {
                Mutex_LockGuardLazyMutex_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Mutex_LockGuardLazyMutex_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Mutex_LockGuardLazyMutex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Mutex_LockGuardLazyMutex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut lazy_mutex = LazyMutex {
            once_: atomic_u8::__Cr_new_T_c444d(0),
            pad_1: [0; 7],
            storage_: [0, 0, 0, 0, 0, 0, 0, 0],
            _of: std::marker::PhantomData,
        };
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(&raw mut lazy_mutex)));
        }
        {
            let _lock_guard_2 = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(&raw mut lazy_mutex)));
        }
    }
}

pub static Mutex_LockGuardLazyMutex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Mutex_LockGuardLazyMutex_Test_test_info_() {
    *Mutex_LockGuardLazyMutex_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c5d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LockGuardLazyMutex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_9c5d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Mutex_LockGuardLazyMutex_Test>>(TestFactoryImpl::<
                    Mutex_LockGuardLazyMutex_Test,
                >::internal_new_85af4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Mutex_LockGuardLazyMutex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_LockGuardLazyRecursiveMutex_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_LockGuardLazyRecursiveMutex_Test_vtable {
    pub destroy: unsafe fn(*mut Mutex_LockGuardLazyRecursiveMutex_Test),
    pub delete: unsafe fn(*mut Mutex_LockGuardLazyRecursiveMutex_Test),
    pub SetUp: unsafe fn(*mut Mutex_LockGuardLazyRecursiveMutex_Test),
    pub TearDown: unsafe fn(*mut Mutex_LockGuardLazyRecursiveMutex_Test),
    pub TestBody: unsafe fn(*mut Mutex_LockGuardLazyRecursiveMutex_Test),
    pub Setup: unsafe fn(*mut Mutex_LockGuardLazyRecursiveMutex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Mutex_LockGuardLazyRecursiveMutex_Test_VTABLE: rt::Const<(
    rt::VTable<Mutex_LockGuardLazyRecursiveMutex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mutex_LockGuardLazyRecursiveMutex_Test_vtable {
        destroy: Mutex_LockGuardLazyRecursiveMutex_Test::dtor,
        delete: |p0| unsafe {
            Mutex_LockGuardLazyRecursiveMutex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Mutex_LockGuardLazyRecursiveMutex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Mutex_LockGuardLazyRecursiveMutex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Mutex_LockGuardLazyRecursiveMutex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut lazy_recursive_mutex = LazyRecursiveMutex {
            once_: atomic_u8::__Cr_new_T_c444d(0),
            pad_1: [0; 7],
            storage_: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            _of: std::marker::PhantomData,
        };
        {
            let _lock_guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
                LazyRecursiveMutex::base_Pointer_b39cb(&raw mut lazy_recursive_mutex),
            ));
        }
        {
            let _lock_guard1 = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
                LazyRecursiveMutex::base_Pointer_b39cb(&raw mut lazy_recursive_mutex),
            ));
            let _lock_guard2 = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
                LazyRecursiveMutex::base_Pointer_b39cb(&raw mut lazy_recursive_mutex),
            ));
        }
    }
}

pub static Mutex_LockGuardLazyRecursiveMutex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Mutex_LockGuardLazyRecursiveMutex_Test_test_info_() {
    *Mutex_LockGuardLazyRecursiveMutex_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5e66);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LockGuardLazyRecursiveMutex".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        54,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                    54,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                    54,
                ),
                unique_ptr_5e66::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<Mutex_LockGuardLazyRecursiveMutex_Test>>(
                        TestFactoryImpl::<Mutex_LockGuardLazyRecursiveMutex_Test>::internal_new_5c0e4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl Mutex_LockGuardLazyRecursiveMutex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_MultipleMutexes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_MultipleMutexes_Test_vtable {
    pub destroy: unsafe fn(*mut Mutex_MultipleMutexes_Test),
    pub delete: unsafe fn(*mut Mutex_MultipleMutexes_Test),
    pub SetUp: unsafe fn(*mut Mutex_MultipleMutexes_Test),
    pub TearDown: unsafe fn(*mut Mutex_MultipleMutexes_Test),
    pub TestBody: unsafe fn(*mut Mutex_MultipleMutexes_Test),
    pub Setup: unsafe fn(*mut Mutex_MultipleMutexes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Mutex_MultipleMutexes_Test_VTABLE: rt::Const<(rt::VTable<Mutex_MultipleMutexes_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Mutex_MultipleMutexes_Test_vtable {
            destroy: Mutex_MultipleMutexes_Test::dtor,
            delete: |p0| unsafe {
                Mutex_MultipleMutexes_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Mutex_MultipleMutexes_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Mutex_MultipleMutexes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Mutex_MultipleMutexes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(mutex1, Mutex);
        Mutex::ctor(mutex1);
        let _mutex1 = rt::guard(mutex1);
        rt::local!(mutex2, Mutex);
        Mutex::ctor(mutex2);
        let _mutex2 = rt::guard(mutex2);
        rt::local!(mutex3, Mutex);
        Mutex::ctor(mutex3);
        let _mutex3 = rt::guard(mutex3);
        // Order 1
        Mutex::Lock(mutex1);
        Mutex::Lock(mutex2);
        Mutex::Lock(mutex3);
        Mutex::Unlock(mutex1);
        Mutex::Unlock(mutex2);
        Mutex::Unlock(mutex3);
        // Order 2
        Mutex::Lock(mutex1);
        Mutex::Lock(mutex2);
        Mutex::Lock(mutex3);
        Mutex::Unlock(mutex3);
        Mutex::Unlock(mutex2);
        Mutex::Unlock(mutex1);
    }
}

pub static Mutex_MultipleMutexes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Mutex_MultipleMutexes_Test_test_info_() {
    *Mutex_MultipleMutexes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6067);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleMutexes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_6067::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Mutex_MultipleMutexes_Test>>(TestFactoryImpl::<
                    Mutex_MultipleMutexes_Test,
                >::internal_new_b70fa(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Mutex_MultipleMutexes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_MultipleRecursiveMutexes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex_MultipleRecursiveMutexes_Test_vtable {
    pub destroy: unsafe fn(*mut Mutex_MultipleRecursiveMutexes_Test),
    pub delete: unsafe fn(*mut Mutex_MultipleRecursiveMutexes_Test),
    pub SetUp: unsafe fn(*mut Mutex_MultipleRecursiveMutexes_Test),
    pub TearDown: unsafe fn(*mut Mutex_MultipleRecursiveMutexes_Test),
    pub TestBody: unsafe fn(*mut Mutex_MultipleRecursiveMutexes_Test),
    pub Setup: unsafe fn(*mut Mutex_MultipleRecursiveMutexes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Mutex_MultipleRecursiveMutexes_Test_VTABLE: rt::Const<(
    rt::VTable<Mutex_MultipleRecursiveMutexes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mutex_MultipleRecursiveMutexes_Test_vtable {
        destroy: Mutex_MultipleRecursiveMutexes_Test::dtor,
        delete: |p0| unsafe {
            Mutex_MultipleRecursiveMutexes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Mutex_MultipleRecursiveMutexes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Mutex_MultipleRecursiveMutexes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Mutex_MultipleRecursiveMutexes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(recursive_mutex1, RecursiveMutex);
        RecursiveMutex::ctor(recursive_mutex1);
        let _recursive_mutex1 = rt::guard(recursive_mutex1);
        rt::local!(recursive_mutex2, RecursiveMutex);
        RecursiveMutex::ctor(recursive_mutex2);
        let _recursive_mutex2 = rt::guard(recursive_mutex2);
        // Order 1
        RecursiveMutex::Lock(recursive_mutex1);
        RecursiveMutex::Lock(recursive_mutex2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecursiveMutex::TryLock(recursive_mutex1)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recursive_mutex1.TryLock()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecursiveMutex::TryLock(recursive_mutex2)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recursive_mutex2.TryLock()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        RecursiveMutex::Unlock(recursive_mutex1);
        RecursiveMutex::Unlock(recursive_mutex1);
        RecursiveMutex::Unlock(recursive_mutex2);
        RecursiveMutex::Unlock(recursive_mutex2);
        // Order 2
        RecursiveMutex::Lock(recursive_mutex1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecursiveMutex::TryLock(recursive_mutex1)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recursive_mutex1.TryLock()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        RecursiveMutex::Lock(recursive_mutex2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RecursiveMutex::TryLock(recursive_mutex2)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        101,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recursive_mutex2.TryLock()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        RecursiveMutex::Unlock(recursive_mutex2);
        RecursiveMutex::Unlock(recursive_mutex1);
        RecursiveMutex::Unlock(recursive_mutex2);
        RecursiveMutex::Unlock(recursive_mutex1);
    }
}

pub static Mutex_MultipleRecursiveMutexes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Mutex_MultipleRecursiveMutexes_Test_test_info_() {
    *Mutex_MultipleRecursiveMutexes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e74c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Mutex".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleRecursiveMutexes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/mutex-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_e74c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<Mutex_MultipleRecursiveMutexes_Test>>(TestFactoryImpl::<
                        Mutex_MultipleRecursiveMutexes_Test,
                    >::internal_new_2f102(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Mutex_MultipleRecursiveMutexes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
