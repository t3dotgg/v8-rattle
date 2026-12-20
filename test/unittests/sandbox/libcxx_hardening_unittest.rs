// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/libcxx-hardening-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrLibcxxHardeningTestOptionalNullAccessTest, UniquePtrLibcxxHardeningTestSpanOutOfBoundsTest,
    UniquePtrLibcxxHardeningTestStringViewOutOfBoundsTest, UniquePtrLibcxxHardeningTestVectorOutOfBoundsTest,
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, get_type_id_test,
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
        rt::scoped!(vector<i32, allocator<i32>>, v = vector::<i32, allocator<i32>>::from_initializer_list(initializer_list::<i32>::of(&[1, 2, 3])));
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                vector::<i32, allocator<i32>>::index_mut(&raw mut v, 3);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorOutOfBounds".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 24)).0, get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), 24), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), 24), UniquePtrLibcxxHardeningTestVectorOutOfBoundsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LibcxxHardeningTestVectorOutOfBoundsTest>, UniquePtrLibcxxHardeningTestVectorOutOfBoundsTest>(TestFactoryImpl::<LibcxxHardeningTestVectorOutOfBoundsTest>::new_libcxx_hardening_test_vector_out_of_bounds_test())).0) as *mut TestFactoryBase)
    };
}

impl LibcxxHardeningTestVectorOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIBCXX_HARDENING_TEST_VECTOR_OUT_OF_BOUNDS_TEST_VTABLE);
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
        let s = <span<i32>>::from_arr::<3>(&raw mut arr);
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                s.index(3);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SpanOutOfBounds".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 29)).0, get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), 29), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), 29), UniquePtrLibcxxHardeningTestSpanOutOfBoundsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LibcxxHardeningTestSpanOutOfBoundsTest>, UniquePtrLibcxxHardeningTestSpanOutOfBoundsTest>(TestFactoryImpl::<LibcxxHardeningTestSpanOutOfBoundsTest>::new_libcxx_hardening_test_span_out_of_bounds_test())).0) as *mut TestFactoryBase)
    };
}

impl LibcxxHardeningTestSpanOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_VTABLE);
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OptionalNullAccess".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 35)).0, get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), 35), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), 35), UniquePtrLibcxxHardeningTestOptionalNullAccessTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LibcxxHardeningTestOptionalNullAccessTest>, UniquePtrLibcxxHardeningTestOptionalNullAccessTest>(TestFactoryImpl::<LibcxxHardeningTestOptionalNullAccessTest>::new_libcxx_hardening_test_optional_null_access_test())).0) as *mut TestFactoryBase)
    };
}

impl LibcxxHardeningTestOptionalNullAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_VTABLE);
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
        let sv = string_view::of(c"abc");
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StringViewOutOfBounds".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 40)).0, get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), 40), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(), 40), UniquePtrLibcxxHardeningTestStringViewOutOfBoundsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LibcxxHardeningTestStringViewOutOfBoundsTest>, UniquePtrLibcxxHardeningTestStringViewOutOfBoundsTest>(TestFactoryImpl::<LibcxxHardeningTestStringViewOutOfBoundsTest>::new_libcxx_hardening_test_string_view_out_of_bounds_test())).0) as *mut TestFactoryBase)
    };
}

impl LibcxxHardeningTestStringViewOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_VTABLE);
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
