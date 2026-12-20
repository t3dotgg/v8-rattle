// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/atomic-utils-unittest.cc

use crate::lib::memory::{
    UniquePtrAsAtomic8CompareAndSwapConcurrentTest, UniquePtrAsAtomic8CompareAndSwapSequentialTest,
    UniquePtrAsAtomicWordRelaxedSetBitsByMaskSequentialTest, UniquePtrAsAtomicWordRelaxedSetBitsSequentialTest,
    UniquePtrAsAtomicWordReleaseSetBitsSequentialTest, UniquePtrAsAtomicWordSetBitsConcurrentTest,
    UniquePtrAtomicValueInitialTest, UniquePtrAtomicValueSetValueTest, UniquePtrAtomicValueWithVoidStarTest,
    UniquePtrRelaxedMemsetConstexprReplicatedWordTest, UniquePtrRelaxedMemsetVariousTypesAndAlignmentsTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::atomic_utils::{
    AsAtomicImpl, AsAtomicImplCastHelper, AtomicValue, AtomicValueCastHelper, AtomicValueCastHelperPtr,
};
use crate::src::base::logging::check;
use crate::src::base::memcopy::{RelaxedMemset, relaxed_memset};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::test_::unittests::copies::src::base::memcopy::{relaxed_memset_i8, relaxed_memset_u8, relaxed_memset_usize};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperEq, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

impl TestFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn test_flag(number: isize) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i64)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestFlag {
    A,
    B,
    C,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueInitialTest {
    pub base: Test,
}

impl AtomicValueInitialTest {
    pub unsafe fn test_body(this: *mut Self) {
        let a = AtomicValue::<TestFlag>::new::<AtomicValueCastHelper<TestFlag>>(TestFlag::A);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TestFlag, TestFlag>(
                &raw mut gtest_ar,
                c"TestFlag::kA".as_ptr(),
                c"a.Value()".as_ptr(),
                &TestFlag::A,
                &AtomicValue::<TestFlag>::value_2(&raw const a),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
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
        rt::temp!(t_4, UniquePtrAtomicValueInitialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AtomicValue".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Initial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                22,
            ),
            UniquePtrAtomicValueInitialTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicValueInitialTest>>(TestFactoryImplVtable::<
                    AtomicValueInitialTest,
                >::new_atomic_value_initial_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicValueInitialTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMIC_VALUE_INITIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueInitialTestVtable {
    pub destroy: unsafe fn(*mut AtomicValueInitialTest),
    pub delete: unsafe fn(*mut AtomicValueInitialTest),
    pub set_up: unsafe fn(*mut AtomicValueInitialTest),
    pub tear_down: unsafe fn(*mut AtomicValueInitialTest),
    pub test_body: unsafe fn(*mut AtomicValueInitialTest),
    pub setup: unsafe fn(*mut AtomicValueInitialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_VALUE_INITIAL_TEST_VTABLE: rt::Const<(rt::VTable<AtomicValueInitialTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicValueInitialTestVtable {
            destroy: AtomicValueInitialTest::destroy,
            delete: |p0| unsafe {
                AtomicValueInitialTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicValueInitialTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueSetValueTest {
    pub base: Test,
}

impl AtomicValueSetValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut a = AtomicValue::<TestFlag>::new::<AtomicValueCastHelper<TestFlag>>(TestFlag::B);
        AtomicValue::<TestFlag>::set_value::<AtomicValueCastHelper<TestFlag>>(&raw mut a, TestFlag::C);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TestFlag, TestFlag>(
                &raw mut gtest_ar,
                c"TestFlag::kC".as_ptr(),
                c"a.Value()".as_ptr(),
                &TestFlag::C,
                &AtomicValue::<TestFlag>::value_2(&raw const a),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static ATOMIC_VALUE_SET_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomic_value_set_value_test_test_info() {
    *ATOMIC_VALUE_SET_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicValueSetValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AtomicValue".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrAtomicValueSetValueTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<AtomicValueSetValueTest>>(TestFactoryImplVtable::<
                        AtomicValueSetValueTest,
                    >::new_atomic_value_set_value_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicValueSetValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMIC_VALUE_SET_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueSetValueTestVtable {
    pub destroy: unsafe fn(*mut AtomicValueSetValueTest),
    pub delete: unsafe fn(*mut AtomicValueSetValueTest),
    pub set_up: unsafe fn(*mut AtomicValueSetValueTest),
    pub tear_down: unsafe fn(*mut AtomicValueSetValueTest),
    pub test_body: unsafe fn(*mut AtomicValueSetValueTest),
    pub setup: unsafe fn(*mut AtomicValueSetValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_VALUE_SET_VALUE_TEST_VTABLE: rt::Const<(rt::VTable<AtomicValueSetValueTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicValueSetValueTestVtable {
            destroy: AtomicValueSetValueTest::destroy,
            delete: |p0| unsafe {
                AtomicValueSetValueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicValueSetValueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueWithVoidStarTest {
    pub base: Test,
}

impl AtomicValueWithVoidStarTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut a =
            AtomicValue::<*mut rt::c_void>::new::<AtomicValueCastHelperPtr<*mut rt::c_void>>(std::ptr::null_mut::<
                rt::c_void,
            >());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_void(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"a.Value()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                AtomicValue::<*mut rt::c_void>::value(&raw const a),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        AtomicValue::<*mut rt::c_void>::set_value::<AtomicValueCastHelperPtr<*mut rt::c_void>>(
            &raw mut a,
            &raw mut a as *mut rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<AtomicValue<*mut rt::c_void>>(
                &raw mut gtest_ar,
                c"&a".as_ptr(),
                c"a.Value()".as_ptr(),
                &&raw mut a,
                &AtomicValue::<*mut rt::c_void>::value(&raw const a),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static ATOMIC_VALUE_WITH_VOID_STAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomic_value_with_void_star_test_test_info() {
    *ATOMIC_VALUE_WITH_VOID_STAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicValueWithVoidStarTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AtomicValue".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WithVoidStar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrAtomicValueWithVoidStarTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicValueWithVoidStarTest>>(
                    TestFactoryImplVtable::<AtomicValueWithVoidStarTest>::new_atomic_value_with_void_star_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicValueWithVoidStarTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMIC_VALUE_WITH_VOID_STAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueWithVoidStarTestVtable {
    pub destroy: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub delete: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub set_up: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub tear_down: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub test_body: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub setup: unsafe fn(*mut AtomicValueWithVoidStarTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_VALUE_WITH_VOID_STAR_TEST_VTABLE: rt::Const<(rt::VTable<AtomicValueWithVoidStarTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicValueWithVoidStarTestVtable {
            destroy: AtomicValueWithVoidStarTest::destroy,
            delete: |p0| unsafe {
                AtomicValueWithVoidStarTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicValueWithVoidStarTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8CompareAndSwapSequentialTest {
    pub base: Test,
}

impl AsAtomic8CompareAndSwapSequentialTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(bytes, [u8; 8]);
        for i in 0..8i32 {
            *(bytes as *mut u8).offset(i as isize) = (0xF0 + i) as u8;
        }
        for i in 0..8i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, u8>(
                    &raw mut gtest_ar,
                    c"0xF0 + i".as_ptr(),
                    c"AsAtomic8::Release_CompareAndSwap(&bytes[i], i, 0xF7 + i)".as_ptr(),
                    &(0xF0 + i),
                    &AsAtomicImpl::<i8>::release_compare_and_swap::<u8, AsAtomicImplCastHelper<i8, u8>>(
                        (bytes as *mut u8).offset(i as isize),
                        i as u8,
                        (0xF7 + i) as u8,
                    ),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            49,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        for i in 0..8i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, u8>(
                    &raw mut gtest_ar,
                    c"0xF0 + i".as_ptr(),
                    c"AsAtomic8::Release_CompareAndSwap(&bytes[i], 0xF0 + i, 0xF7 + i)".as_ptr(),
                    &(0xF0 + i),
                    &AsAtomicImpl::<i8>::release_compare_and_swap::<u8, AsAtomicImplCastHelper<i8, u8>>(
                        (bytes as *mut u8).offset(i as isize),
                        (0xF0 + i) as u8,
                        (0xF7 + i) as u8,
                    ),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        for i in 0..8i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, u8>(
                    &raw mut gtest_ar,
                    c"0xF7 + i".as_ptr(),
                    c"bytes[i]".as_ptr(),
                    &(0xF7 + i),
                    (bytes as *mut u8).offset(i as isize),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            56,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static AS_ATOMIC8_COMPARE_AND_SWAP_SEQUENTIAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_as_atomic8_compare_and_swap_sequential_test_test_info() {
    *AS_ATOMIC8_COMPARE_AND_SWAP_SEQUENTIAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAsAtomic8CompareAndSwapSequentialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AsAtomic8".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareAndSwap_Sequential".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrAsAtomic8CompareAndSwapSequentialTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AsAtomic8CompareAndSwapSequentialTest>>(TestFactoryImplVtable::<AsAtomic8CompareAndSwapSequentialTest>::new_as_atomic8_compare_and_swap_sequential_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomic8CompareAndSwapSequentialTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const AS_ATOMIC8_COMPARE_AND_SWAP_SEQUENTIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8CompareAndSwapSequentialTestVtable {
    pub destroy: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub delete: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub set_up: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub tear_down: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub test_body: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub setup: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC8_COMPARE_AND_SWAP_SEQUENTIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomic8CompareAndSwapSequentialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomic8CompareAndSwapSequentialTestVtable {
        destroy: AsAtomic8CompareAndSwapSequentialTest::destroy,
        delete: |p0| unsafe {
            AsAtomic8CompareAndSwapSequentialTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AsAtomic8CompareAndSwapSequentialTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteIncrementingThread {
    pub base: Thread,
    pub byte_addr: *mut u8,
    pub increments: i32,
}

impl ByteIncrementingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ByteIncrementingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BYTE_INCREMENTING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_addr = std::ptr::null_mut::<u8>();
        (*this).increments = 0;
    }

    #[inline]
    pub unsafe fn initialize(this: *mut Self, byte_addr: *mut u8, increments: i32) {
        (*this).byte_addr = byte_addr;
        (*this).increments = increments;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let mut i: i32 = 0;
        while i < (*this).increments {
            Self::increment(this);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn increment(this: *mut Self) {
        let mut byte: u8 = 0;
        loop {
            byte = AsAtomicImpl::<i8>::relaxed_load_u8((*this).byte_addr);
            if AsAtomicImpl::<i8>::release_compare_and_swap::<u8, AsAtomicImplCastHelper<i8, u8>>(
                (*this).byte_addr,
                byte,
                byte.wrapping_add(1),
            ) == byte
            {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteIncrementingThreadVtable {
    pub destroy: unsafe fn(*mut ByteIncrementingThread),
    pub delete: unsafe fn(*mut ByteIncrementingThread),
    pub run: unsafe fn(*mut ByteIncrementingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ByteIncrementingThread),
    pub dispatch: unsafe fn(*mut ByteIncrementingThread),
}

impl rt::Destroy for ByteIncrementingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ByteIncrementingThread) { ByteIncrementingThread::destroy(this) }
}

pub static BYTE_INCREMENTING_THREAD_VTABLE: rt::Const<(rt::VTable<ByteIncrementingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ByteIncrementingThreadVtable {
            destroy: ByteIncrementingThread::destroy,
            delete: |p0| unsafe {
                ByteIncrementingThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ByteIncrementingThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8CompareAndSwapConcurrentTest {
    pub base: Test,
}

impl AsAtomic8CompareAndSwapConcurrentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let increments: i32 = 10;
        let byte_count: i32 = 8;
        rt::local!(bytes, [u8; 8]);
        let threads_per_byte: i32 = 4;
        let thread_count = byte_count * threads_per_byte;
        rt::local!(threads, [ByteIncrementingThread; 32]);
        rt::construct_array(threads as *mut ByteIncrementingThread, rt::len(threads), |e_1| {
            ByteIncrementingThread::construct(e_1)
        });
        let _threads = rt::guard(threads);
        for i in 0..byte_count {
            AsAtomicImpl::<i8>::relaxed_store::<u8, AsAtomicImplCastHelper<i8, u8>>(
                (bytes as *mut u8).offset(i as isize),
                i as u8,
            );
            for j in 0..threads_per_byte {
                ByteIncrementingThread::initialize(
                    (threads as *mut ByteIncrementingThread).offset((i * threads_per_byte + j) as isize),
                    (bytes as *mut u8).offset(i as isize),
                    increments,
                );
            }
        }
        for i in 0..thread_count {
            check!(
                Thread::start((threads as *mut ByteIncrementingThread).offset(i as isize) as *mut Thread),
                c"threads[i].Start()"
            );
        }
        for i in 0..thread_count {
            Thread::join((threads as *mut ByteIncrementingThread).offset(i as isize) as *mut Thread);
        }
        for i in 0..byte_count {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, u8>(
                    &raw mut gtest_ar,
                    c"i + kIncrements * kThreadsPerByte".as_ptr(),
                    c"AsAtomic8::Relaxed_Load(&bytes[i])".as_ptr(),
                    &(i + increments * threads_per_byte),
                    &AsAtomicImpl::<i8>::relaxed_load_u8((bytes as *mut u8).offset(i as isize)),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static AS_ATOMIC8_COMPARE_AND_SWAP_CONCURRENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_as_atomic8_compare_and_swap_concurrent_test_test_info() {
    *AS_ATOMIC8_COMPARE_AND_SWAP_CONCURRENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAsAtomic8CompareAndSwapConcurrentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AsAtomic8".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareAndSwap_Concurrent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrAsAtomic8CompareAndSwapConcurrentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AsAtomic8CompareAndSwapConcurrentTest>>(TestFactoryImplVtable::<AsAtomic8CompareAndSwapConcurrentTest>::new_as_atomic8_compare_and_swap_concurrent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomic8CompareAndSwapConcurrentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const AS_ATOMIC8_COMPARE_AND_SWAP_CONCURRENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8CompareAndSwapConcurrentTestVtable {
    pub destroy: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub delete: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub set_up: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub tear_down: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub test_body: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub setup: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC8_COMPARE_AND_SWAP_CONCURRENT_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomic8CompareAndSwapConcurrentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomic8CompareAndSwapConcurrentTestVtable {
        destroy: AsAtomic8CompareAndSwapConcurrentTest::destroy,
        delete: |p0| unsafe {
            AsAtomic8CompareAndSwapConcurrentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AsAtomic8CompareAndSwapConcurrentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordRelaxedSetBitsSequentialTest {
    pub base: Test,
}

impl AsAtomicWordRelaxedSetBitsSequentialTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0xF0u".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &0xF0,
                    &((word >> (i * 8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Set the i-th byte value to i.
        let mut mask: usize = 0xFF;
        for i in 0..size_of::<usize>() as u32 {
            let byte = (i as usize) << (i * 8);
            AsAtomicImpl::<isize>::relaxed_set_bits_with_mask(&raw mut word, byte, mask);
            mask <<= 8;
        }
        let mut i: u32 = 0;
        while (i as usize) < size_of::<usize>() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"i".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &raw const i,
                    &(word.wrapping_shr(i.wrapping_mul(8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            141,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static AS_ATOMIC_WORD_RELAXED_SET_BITS_SEQUENTIAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_as_atomic_word_relaxed_set_bits_sequential_test_test_info() {
    *AS_ATOMIC_WORD_RELAXED_SET_BITS_SEQUENTIAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAsAtomicWordRelaxedSetBitsSequentialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AsAtomicWord".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Relaxed_SetBits_Sequential".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrAsAtomicWordRelaxedSetBitsSequentialTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AsAtomicWordRelaxedSetBitsSequentialTest>>(TestFactoryImplVtable::<AsAtomicWordRelaxedSetBitsSequentialTest>::new_as_atomic_word_relaxed_set_bits_sequential_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomicWordRelaxedSetBitsSequentialTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const AS_ATOMIC_WORD_RELAXED_SET_BITS_SEQUENTIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordRelaxedSetBitsSequentialTestVtable {
    pub destroy: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub delete: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub set_up: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub tear_down: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub test_body: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub setup: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC_WORD_RELAXED_SET_BITS_SEQUENTIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWordRelaxedSetBitsSequentialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomicWordRelaxedSetBitsSequentialTestVtable {
        destroy: AsAtomicWordRelaxedSetBitsSequentialTest::destroy,
        delete: |p0| unsafe {
            AsAtomicWordRelaxedSetBitsSequentialTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AsAtomicWordRelaxedSetBitsSequentialTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordRelaxedSetBitsByMaskSequentialTest {
    pub base: Test,
}

impl AsAtomicWordRelaxedSetBitsByMaskSequentialTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0xF0u".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &0xF0,
                    &((word >> (i * 8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            153,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Set the i-th byte value to 0XF1.
        let mut mask: usize = 1;
        for _ in 0..size_of::<usize>() as u32 {
            AsAtomicImpl::<isize>::relaxed_set_bits(&raw mut word, mask);
            mask <<= 8;
        }
        for i in 0..size_of::<usize>() as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0xF1u".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &0xF1,
                    &((word >> (i * 8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            162,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static AS_ATOMIC_WORD_RELAXED_SET_BITS_BY_MASK_SEQUENTIAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_as_atomic_word_relaxed_set_bits_by_mask_sequential_test_test_info() {
    *AS_ATOMIC_WORD_RELAXED_SET_BITS_BY_MASK_SEQUENTIAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAsAtomicWordRelaxedSetBitsByMaskSequentialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AsAtomicWord".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Relaxed_SetBitsByMask_Sequential".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrAsAtomicWordRelaxedSetBitsByMaskSequentialTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AsAtomicWordRelaxedSetBitsByMaskSequentialTest>>(TestFactoryImplVtable::<AsAtomicWordRelaxedSetBitsByMaskSequentialTest>::new_as_atomic_word_relaxed_set_bits_by_mask_sequential_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomicWordRelaxedSetBitsByMaskSequentialTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const AS_ATOMIC_WORD_RELAXED_SET_BITS_BY_MASK_SEQUENTIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordRelaxedSetBitsByMaskSequentialTestVtable {
    pub destroy: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub delete: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub set_up: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub tear_down: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub test_body: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub setup: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC_WORD_RELAXED_SET_BITS_BY_MASK_SEQUENTIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWordRelaxedSetBitsByMaskSequentialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomicWordRelaxedSetBitsByMaskSequentialTestVtable {
        destroy: AsAtomicWordRelaxedSetBitsByMaskSequentialTest::destroy,
        delete: |p0| unsafe {
            AsAtomicWordRelaxedSetBitsByMaskSequentialTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AsAtomicWordRelaxedSetBitsByMaskSequentialTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordReleaseSetBitsSequentialTest {
    pub base: Test,
}

impl AsAtomicWordReleaseSetBitsSequentialTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0xF0u".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &0xF0,
                    &((word >> (i * 8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            174,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Set the i-th byte value to i.
        let mut mask: usize = 0xFF;
        for i in 0..size_of::<usize>() as u32 {
            let byte = (i as usize) << (i * 8);
            AsAtomicImpl::<isize>::release_set_bits(&raw mut word, byte, mask);
            mask <<= 8;
        }
        let mut i: u32 = 0;
        while (i as usize) < size_of::<usize>() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"i".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &raw const i,
                    &(word.wrapping_shr(i.wrapping_mul(8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            184,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static AS_ATOMIC_WORD_RELEASE_SET_BITS_SEQUENTIAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_as_atomic_word_release_set_bits_sequential_test_test_info() {
    *AS_ATOMIC_WORD_RELEASE_SET_BITS_SEQUENTIAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAsAtomicWordReleaseSetBitsSequentialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AsAtomicWord".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Release_SetBits_Sequential".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                166,
            ),
            UniquePtrAsAtomicWordReleaseSetBitsSequentialTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AsAtomicWordReleaseSetBitsSequentialTest>>(TestFactoryImplVtable::<AsAtomicWordReleaseSetBitsSequentialTest>::new_as_atomic_word_release_set_bits_sequential_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomicWordReleaseSetBitsSequentialTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const AS_ATOMIC_WORD_RELEASE_SET_BITS_SEQUENTIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordReleaseSetBitsSequentialTestVtable {
    pub destroy: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub delete: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub set_up: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub tear_down: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub test_body: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub setup: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC_WORD_RELEASE_SET_BITS_SEQUENTIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWordReleaseSetBitsSequentialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomicWordReleaseSetBitsSequentialTestVtable {
        destroy: AsAtomicWordReleaseSetBitsSequentialTest::destroy,
        delete: |p0| unsafe {
            AsAtomicWordReleaseSetBitsSequentialTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AsAtomicWordReleaseSetBitsSequentialTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSettingThread {
    pub base: Thread,
    pub word_addr: *mut usize,
    pub bit_index: i32,
}

impl BitSettingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"BitSettingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BIT_SETTING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).word_addr = std::ptr::null_mut::<usize>();
        (*this).bit_index = 0;
    }

    #[inline]
    pub unsafe fn initialize(this: *mut Self, word_addr: *mut usize, bit_index: i32) {
        (*this).word_addr = word_addr;
        (*this).bit_index = bit_index;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let mut bit: usize = 1;
        bit = bit.wrapping_shl((*this).bit_index as u32);
        AsAtomicImpl::<isize>::relaxed_set_bits_with_mask((*this).word_addr, bit, bit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSettingThreadVtable {
    pub destroy: unsafe fn(*mut BitSettingThread),
    pub delete: unsafe fn(*mut BitSettingThread),
    pub run: unsafe fn(*mut BitSettingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut BitSettingThread),
    pub dispatch: unsafe fn(*mut BitSettingThread),
}

impl rt::Destroy for BitSettingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitSettingThread) { BitSettingThread::destroy(this) }
}

pub static BIT_SETTING_THREAD_VTABLE: rt::Const<(rt::VTable<BitSettingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitSettingThreadVtable {
        destroy: BitSettingThread::destroy,
        delete: |p0| unsafe {
            BitSettingThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: BitSettingThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordSetBitsConcurrentTest {
    pub base: Test,
}

impl AsAtomicWordSetBitsConcurrentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let bit_count = (size_of::<usize>() * 8) as i32;
        let thread_count = bit_count / 2;
        rt::local!(threads, [BitSettingThread; 32]);
        rt::construct_array(threads as *mut BitSettingThread, rt::len(threads), |e_1| BitSettingThread::construct(e_1));
        let _threads = rt::guard(threads);
        let mut word: usize = 0;
        AsAtomicImpl::<isize>::relaxed_store::<usize, AsAtomicImplCastHelper<isize, usize>>(&raw mut word, 0);
        for i in 0..thread_count {
            // Thread i sets bit number i * 2.
            BitSettingThread::initialize((threads as *mut BitSettingThread).offset(i as isize), &raw mut word, i * 2);
        }
        for i in 0..thread_count {
            check!(
                Thread::start((threads as *mut BitSettingThread).offset(i as isize) as *mut Thread),
                c"threads[i].Start()"
            );
        }
        for i in 0..thread_count {
            Thread::join((threads as *mut BitSettingThread).offset(i as isize) as *mut Thread);
        }
        let mut actual_word = AsAtomicImpl::<isize>::relaxed_load_usize(&raw mut word);
        for i in 0..bit_count {
            // Every second bit must be set.
            let expected = (i % 2 == 0) as usize;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"actual_word & 1u".as_ptr(),
                    &raw const expected,
                    &(actual_word & 1),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            236,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            actual_word >>= 1;
        }
    }
}

pub static AS_ATOMIC_WORD_SET_BITS_CONCURRENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_as_atomic_word_set_bits_concurrent_test_test_info() {
    *AS_ATOMIC_WORD_SET_BITS_CONCURRENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAsAtomicWordSetBitsConcurrentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AsAtomicWord".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetBits_Concurrent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                215,
            ),
            UniquePtrAsAtomicWordSetBitsConcurrentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AsAtomicWordSetBitsConcurrentTest>>(TestFactoryImplVtable::<AsAtomicWordSetBitsConcurrentTest>::new_as_atomic_word_set_bits_concurrent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomicWordSetBitsConcurrentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const AS_ATOMIC_WORD_SET_BITS_CONCURRENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordSetBitsConcurrentTestVtable {
    pub destroy: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub delete: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub set_up: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub tear_down: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub test_body: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub setup: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC_WORD_SET_BITS_CONCURRENT_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWordSetBitsConcurrentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomicWordSetBitsConcurrentTestVtable {
        destroy: AsAtomicWordSetBitsConcurrentTest::destroy,
        delete: |p0| unsafe {
            AsAtomicWordSetBitsConcurrentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AsAtomicWordSetBitsConcurrentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_relaxed_memset_helper<T: Copy>(value: T, sentinel: T)
where
    *mut T: RelaxedMemset<T>,
    *mut AssertionResult: CmpHelperEq<T, T>,
{
    let buffer_size: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > buffer_size {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[T; 64]>);
                for i in 0..buffer_size {
                    *(&raw mut (*buffer).0 as *mut T).offset(i as isize) = sentinel;
                }
                <*mut T as RelaxedMemset<T>>::relaxed_memset(
                    (&raw mut (*buffer).0 as *mut T).offset(offset as isize),
                    value,
                    count as usize,
                );
                let mut i: i32 = 0;
                while i < buffer_size {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<T, T>(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (&raw mut (*buffer).0 as *mut T).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = Message::shl::<i32>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<8>(
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<8>(t.live(), rt::literal(b"offset=\0")),
                                                        offset,
                                                    ),
                                                    rt::literal(b" count=\0"),
                                                ),
                                                count,
                                            ),
                                            rt::literal(b" i=\0"),
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<T, T>(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (&raw mut (*buffer).0 as *mut T).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = Message::shl::<i32>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<8>(
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<8>(t.live(), rt::literal(b"offset=\0")),
                                                        offset,
                                                    ),
                                                    rt::literal(b" count=\0"),
                                                ),
                                                count,
                                            ),
                                            rt::literal(b" i=\0"),
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn test_relaxed_memset_helper_i8(value: i8, sentinel: i8) {
    let buffer_size: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > buffer_size {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[i8; 64]>);
                for i in 0..buffer_size {
                    *(&raw mut (*buffer).0 as *mut i8).offset(i as isize) = sentinel;
                }
                relaxed_memset_i8((&raw mut (*buffer).0 as *mut i8).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < buffer_size {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare_i8(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (&raw mut (*buffer).0 as *mut i8).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = Message::shl::<i32>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<8>(
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<8>(t.live(), rt::literal(b"offset=\0")),
                                                        offset,
                                                    ),
                                                    rt::literal(b" count=\0"),
                                                ),
                                                count,
                                            ),
                                            rt::literal(b" i=\0"),
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare_i8(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (&raw mut (*buffer).0 as *mut i8).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = Message::shl::<i32>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<8>(
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<8>(t.live(), rt::literal(b"offset=\0")),
                                                        offset,
                                                    ),
                                                    rt::literal(b" count=\0"),
                                                ),
                                                count,
                                            ),
                                            rt::literal(b" i=\0"),
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn test_relaxed_memset_helper_u32(value: u32, sentinel: u32) {
    let buffer_size: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > buffer_size {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[u32; 64]>);
                for i in 0..buffer_size {
                    *(&raw mut (*buffer).0 as *mut u32).offset(i as isize) = sentinel;
                }
                relaxed_memset((&raw mut (*buffer).0 as *mut u32).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < buffer_size {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare_u32(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (&raw mut (*buffer).0 as *mut u32).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = Message::shl::<i32>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<8>(
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<8>(t.live(), rt::literal(b"offset=\0")),
                                                        offset,
                                                    ),
                                                    rt::literal(b" count=\0"),
                                                ),
                                                count,
                                            ),
                                            rt::literal(b" i=\0"),
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare_u32(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (&raw mut (*buffer).0 as *mut u32).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = Message::shl::<i32>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<8>(
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<8>(t.live(), rt::literal(b"offset=\0")),
                                                        offset,
                                                    ),
                                                    rt::literal(b" count=\0"),
                                                ),
                                                count,
                                            ),
                                            rt::literal(b" i=\0"),
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn test_relaxed_memset_helper_usize(value: usize, sentinel: usize) {
    let buffer_size: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > buffer_size {
                    break 'next;
                }
                rt::local!(buffer, [usize; 64]);
                for i in 0..buffer_size {
                    *(buffer as *mut usize).offset(i as isize) = sentinel;
                }
                relaxed_memset_usize((buffer as *mut usize).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < buffer_size {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<usize, usize>(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (buffer as *mut usize).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = Message::shl::<i32>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<8>(
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<8>(t.live(), rt::literal(b"offset=\0")),
                                                        offset,
                                                    ),
                                                    rt::literal(b" count=\0"),
                                                ),
                                                count,
                                            ),
                                            rt::literal(b" i=\0"),
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<usize, usize>(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (buffer as *mut usize).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = Message::shl::<i32>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<8>(
                                                    Message::shl::<i32>(
                                                        Message::shl_i8_array::<8>(t.live(), rt::literal(b"offset=\0")),
                                                        offset,
                                                    ),
                                                    rt::literal(b" count=\0"),
                                                ),
                                                count,
                                            ),
                                            rt::literal(b" i=\0"),
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemsetVariousTypesAndAlignmentsTest {
    pub base: Test,
}

impl RelaxedMemsetVariousTypesAndAlignmentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_relaxed_memset_helper::<u8>(0xAB, 0x12);
        test_relaxed_memset_helper::<u16>(0xABCD, 0x1234);
        test_relaxed_memset_helper_u32(0xABCDEF01, 0x12345678);
        test_relaxed_memset_helper_usize(0xABCDEF0123456789, 0x1111222233334444);
        test_relaxed_memset_helper_i8(-1, 0);
        test_relaxed_memset_helper::<i32>(-123456, 789);
    }
}

pub static RELAXED_MEMSET_VARIOUS_TYPES_AND_ALIGNMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_relaxed_memset_various_types_and_alignments_test_test_info() {
    *RELAXED_MEMSET_VARIOUS_TYPES_AND_ALIGNMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRelaxedMemsetVariousTypesAndAlignmentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RelaxedMemset".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VariousTypesAndAlignments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    265,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                265,
            ),
            UniquePtrRelaxedMemsetVariousTypesAndAlignmentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RelaxedMemsetVariousTypesAndAlignmentsTest>>(TestFactoryImplVtable::<RelaxedMemsetVariousTypesAndAlignmentsTest>::new_relaxed_memset_various_types_and_alignments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RelaxedMemsetVariousTypesAndAlignmentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const RELAXED_MEMSET_VARIOUS_TYPES_AND_ALIGNMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemsetVariousTypesAndAlignmentsTestVtable {
    pub destroy: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub delete: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub set_up: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub tear_down: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub test_body: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub setup: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RELAXED_MEMSET_VARIOUS_TYPES_AND_ALIGNMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<RelaxedMemsetVariousTypesAndAlignmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RelaxedMemsetVariousTypesAndAlignmentsTestVtable {
        destroy: RelaxedMemsetVariousTypesAndAlignmentsTest::destroy,
        delete: |p0| unsafe {
            RelaxedMemsetVariousTypesAndAlignmentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RelaxedMemsetVariousTypesAndAlignmentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemsetConstexprReplicatedWordTest {
    pub base: Test,
}

impl RelaxedMemsetConstexprReplicatedWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        let buffer_size: i32 = 32;
        rt::local!(buffer, rt::Align8<[u8; 32]>);
        for i in 0..buffer_size {
            *(&raw mut (*buffer).0 as *mut u8).offset(i as isize) = 0xFF;
        }
        relaxed_memset_u8(&raw mut (*buffer).0[1], 0x42, 15);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0xFF".as_ptr(),
                c"buffer[0]".as_ptr(),
                &0xFF,
                &raw const (*buffer).0[0],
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
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 1..16i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, u8>(
                    &raw mut gtest_ar,
                    c"0x42".as_ptr(),
                    c"buffer[i]".as_ptr(),
                    &0x42,
                    (&raw mut (*buffer).0 as *mut u8).offset(i as isize),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            299,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        for i in 16..buffer_size {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, u8>(
                    &raw mut gtest_ar,
                    c"0xFF".as_ptr(),
                    c"buffer[i]".as_ptr(),
                    &0xFF,
                    (&raw mut (*buffer).0 as *mut u8).offset(i as isize),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            302,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static RELAXED_MEMSET_CONSTEXPR_REPLICATED_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_relaxed_memset_constexpr_replicated_word_test_test_info() {
    *RELAXED_MEMSET_CONSTEXPR_REPLICATED_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRelaxedMemsetConstexprReplicatedWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RelaxedMemset".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstexprReplicatedWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    275,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                275,
            ),
            UniquePtrRelaxedMemsetConstexprReplicatedWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RelaxedMemsetConstexprReplicatedWordTest>>(TestFactoryImplVtable::<RelaxedMemsetConstexprReplicatedWordTest>::new_relaxed_memset_constexpr_replicated_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RelaxedMemsetConstexprReplicatedWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const RELAXED_MEMSET_CONSTEXPR_REPLICATED_WORD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemsetConstexprReplicatedWordTestVtable {
    pub destroy: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub delete: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub set_up: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub tear_down: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub test_body: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub setup: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RELAXED_MEMSET_CONSTEXPR_REPLICATED_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RelaxedMemsetConstexprReplicatedWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RelaxedMemsetConstexprReplicatedWordTestVtable {
        destroy: RelaxedMemsetConstexprReplicatedWordTest::destroy,
        delete: |p0| unsafe {
            RelaxedMemsetConstexprReplicatedWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RelaxedMemsetConstexprReplicatedWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
