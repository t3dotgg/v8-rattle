// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/libcxx-hardening-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrLibcxxHardeningTestOptionalNullAccessTest,
    UniquePtrLibcxxHardeningTestSpanOutOfBoundsTest, UniquePtrLibcxxHardeningTestStringViewOutOfBoundsTest,
    UniquePtrLibcxxHardeningTestVectorOutOfBoundsTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorI32Allocator;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestVectorOutOfBoundsTest {
    pub base: Test,
}

impl LibcxxHardeningTestVectorOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(
            v = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32,
                __size: 3
            })
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"(void)v[3]".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        26,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                VectorI32Allocator::index(v, 3);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        26,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLibcxxHardeningTestVectorOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VectorOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrLibcxxHardeningTestVectorOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LibcxxHardeningTestVectorOutOfBoundsTest>>(TestFactoryImplVtable::<LibcxxHardeningTestVectorOutOfBoundsTest>::new_libcxx_hardening_test_vector_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LibcxxHardeningTestVectorOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LIBCXX_HARDENING_TEST_VECTOR_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestVectorOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub delete: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub set_up: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub test_body: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub setup: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIBCXX_HARDENING_TEST_VECTOR_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTestVectorOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LibcxxHardeningTestVectorOutOfBoundsTestVtable {
        destroy: LibcxxHardeningTestVectorOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            LibcxxHardeningTestVectorOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LibcxxHardeningTestVectorOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestSpanOutOfBoundsTest {
    pub base: Test,
}

impl LibcxxHardeningTestSpanOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut arr: [i32; 3] = [1, 2, 3];
        let s = <span<i32>>::from_arr_array_ref::<3>(&raw mut arr);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"(void)s[3]".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        32,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                s.index_2(3);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        32,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_libcxx_hardening_test_span_out_of_bounds_test_test_info() {
    *LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLibcxxHardeningTestSpanOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpanOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    29,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                29,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                29,
            ),
            UniquePtrLibcxxHardeningTestSpanOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LibcxxHardeningTestSpanOutOfBoundsTest>>(TestFactoryImplVtable::<LibcxxHardeningTestSpanOutOfBoundsTest>::new_libcxx_hardening_test_span_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LibcxxHardeningTestSpanOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestSpanOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub delete: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub set_up: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub test_body: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub setup: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTestSpanOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LibcxxHardeningTestSpanOutOfBoundsTestVtable {
        destroy: LibcxxHardeningTestSpanOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            LibcxxHardeningTestSpanOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LibcxxHardeningTestSpanOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestOptionalNullAccessTest {
    pub base: Test,
}

impl LibcxxHardeningTestOptionalNullAccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut o = optional::<i32>::new_2();
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"(void)*o".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        37,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                optional::<i32>::deref_mut(&raw mut o);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        37,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_libcxx_hardening_test_optional_null_access_test_test_info() {
    *LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLibcxxHardeningTestOptionalNullAccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OptionalNullAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrLibcxxHardeningTestOptionalNullAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LibcxxHardeningTestOptionalNullAccessTest>>(TestFactoryImplVtable::<LibcxxHardeningTestOptionalNullAccessTest>::new_libcxx_hardening_test_optional_null_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LibcxxHardeningTestOptionalNullAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestOptionalNullAccessTestVtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub delete: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub set_up: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub tear_down: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub test_body: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub setup: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTestOptionalNullAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LibcxxHardeningTestOptionalNullAccessTestVtable {
        destroy: LibcxxHardeningTestOptionalNullAccessTest::destroy,
        delete: |p0| unsafe {
            LibcxxHardeningTestOptionalNullAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LibcxxHardeningTestOptionalNullAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestStringViewOutOfBoundsTest {
    pub base: Test,
}

impl LibcxxHardeningTestStringViewOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let sv =
            basic_string_view::<i8, CharTraitsI8> { __data: c"abc".as_ptr(), __size: 3, _of: std::marker::PhantomData };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"(void)sv[3]".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        42,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                sv.index(3);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        42,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_libcxx_hardening_test_string_view_out_of_bounds_test_test_info() {
    *LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLibcxxHardeningTestStringViewOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringViewOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                40,
            ),
            UniquePtrLibcxxHardeningTestStringViewOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LibcxxHardeningTestStringViewOutOfBoundsTest>>(TestFactoryImplVtable::<LibcxxHardeningTestStringViewOutOfBoundsTest>::new_libcxx_hardening_test_string_view_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LibcxxHardeningTestStringViewOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestStringViewOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub delete: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub set_up: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub test_body: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub setup: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTestStringViewOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LibcxxHardeningTestStringViewOutOfBoundsTestVtable {
        destroy: LibcxxHardeningTestStringViewOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            LibcxxHardeningTestStringViewOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LibcxxHardeningTestStringViewOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
