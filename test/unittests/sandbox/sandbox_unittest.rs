// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-unittest.cc

use crate::include::v8_platform;
use crate::include::v8_internal::{GB, NULL_ADDRESS_STATIC, SANDBOX_GUARD_REGION_SIZE, SANDBOX_SIZE};
use crate::include::v8_platform::PagePermissions;
use crate::lib::memory::{
    UniquePtrSandboxTestContainsTest, UniquePtrSandboxTestInitializationTest,
    UniquePtrSandboxTestInitializationWithSizeTest, UniquePtrSandboxTestPageAllocationTest,
    UniquePtrSandboxTestPartiallyReservedSandboxTest, UniquePtrSandboxTestSandboxNameTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, optional};
use crate::lib::string::{string, strstr};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::platform::platform_linux::{MemoryRegion, SignalSafeMapsParser};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::src::sandbox::sandbox::{SANDBOX_ADDRESS_SPACE_NAME, Sandbox};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_usize_usize, cmp_helper_ne_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_sandbox_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_true, expect_true_2,
    expect_true_3, expect_true_4,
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
    FLAGS_GTEST_RANDOM_SEED, get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest {
    pub base: TestWithPlatform,
}

impl SandboxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(SANDBOX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestVtable {
    pub destroy: unsafe fn(*mut SandboxTest),
    pub delete: unsafe fn(*mut SandboxTest),
    pub set_up: unsafe fn(*mut SandboxTest),
    pub tear_down: unsafe fn(*mut SandboxTest),
    pub test_body: unsafe fn(*mut SandboxTest),
    pub setup: unsafe fn(*mut SandboxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxTestVtable {
        destroy: SandboxTest::destroy,
        delete: |p0| unsafe {
            SandboxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestInitializationTest {
    pub base: SandboxTest,
}

impl SandboxTestInitializationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::is_initialized(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        30,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::is_partially_reserved(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        31,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_partially_reserved()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"sandbox.size()".as_ptr(),
                c"0UL".as_ptr(),
                &Sandbox::size(&raw const sandbox),
                &0,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Sandbox::initialize(
            &raw mut sandbox,
            TestWithPlatform::platform(&raw const (*this).base.base),
            &raw mut (*vas).base.base,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::is_initialized(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        36,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"sandbox.base()".as_ptr(),
                c"0UL".as_ptr(),
                &Sandbox::base(&raw const sandbox),
                &0,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_usize(
                &raw mut gtest_ar,
                c"sandbox.size()".as_ptr(),
                c"0UL".as_ptr(),
                &Sandbox::size(&raw const sandbox),
                &0,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Sandbox::tear_down(&raw mut sandbox);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::is_initialized(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        42,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Initialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                25,
            ))
            .0,
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                25,
            ),
            UniquePtrSandboxTestInitializationTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SandboxTestInitializationTest>,
                    UniquePtrSandboxTestInitializationTest,
                >(
                    TestFactoryImpl::<SandboxTestInitializationTest>::new_sandbox_test_initialization_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTestInitializationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = rt::table!(SANDBOX_TEST_INITIALIZATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxTest::destroy(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestInitializationTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestInitializationTest),
    pub delete: unsafe fn(*mut SandboxTestInitializationTest),
    pub set_up: unsafe fn(*mut SandboxTestInitializationTest),
    pub tear_down: unsafe fn(*mut SandboxTestInitializationTest),
    pub test_body: unsafe fn(*mut SandboxTestInitializationTest),
    pub setup: unsafe fn(*mut SandboxTestInitializationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_INITIALIZATION_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestInitializationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxTestInitializationTestVtable {
            destroy: SandboxTestInitializationTest::destroy,
            delete: |p0| unsafe {
                SandboxTestInitializationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SandboxTestInitializationTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestInitializationWithSizeTest {
    pub base: SandboxTest,
}

impl SandboxTestInitializationWithSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        // This test only works if virtual memory subspaces can be allocated.
        if !VirtualAddressSpace::can_allocate_subspaces(vas) {
            return;
        }
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        let size = (8 * GB as u64) as usize;
        let use_guard_regions = false;
        Sandbox::initialize_with_size(
            &raw mut sandbox,
            TestWithPlatform::platform(&raw const (*this).base.base),
            &raw mut (*vas).base.base,
            size,
            use_guard_regions,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::is_initialized(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        55,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Sandbox::is_partially_reserved(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        56,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_partially_reserved()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"sandbox.size()".as_ptr(),
                c"size".as_ptr(),
                &Sandbox::size(&raw const sandbox),
                &raw const size,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Sandbox::tear_down(&raw mut sandbox);
    }
}

pub static SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_initialization_with_size_test_test_info() {
    *SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InitializationWithSize".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 45)).0, get_type_id_sandbox_test(), SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(), 45), SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(), 45), UniquePtrSandboxTestInitializationWithSizeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SandboxTestInitializationWithSizeTest>, UniquePtrSandboxTestInitializationWithSizeTest>(TestFactoryImpl::<SandboxTestInitializationWithSizeTest>::new_sandbox_test_initialization_with_size_test())).0) as *mut TestFactoryBase)
    };
}

impl SandboxTestInitializationWithSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = rt::table!(SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxTest::destroy(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestInitializationWithSizeTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub delete: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub set_up: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub tear_down: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub test_body: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub setup: unsafe fn(*mut SandboxTestInitializationWithSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<SandboxTestInitializationWithSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxTestInitializationWithSizeTestVtable {
        destroy: SandboxTestInitializationWithSizeTest::destroy,
        delete: |p0| unsafe {
            SandboxTestInitializationWithSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SandboxTestInitializationWithSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestPartiallyReservedSandboxTest {
    pub base: SandboxTest,
}

impl SandboxTestPartiallyReservedSandboxTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        // Total size of the sandbox.
        let size = SANDBOX_SIZE;
        // Size of the virtual memory that is actually reserved at the start of the
        // sandbox.
        let reserved_size: usize =
            2usize.wrapping_mul(v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::initialize_as_partially_reserved_sandbox(
                        &raw mut sandbox,
                        TestWithPlatform::platform(&raw const (*this).base.base),
                        &raw mut (*vas).base.base,
                        size,
                        reserved_size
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        71,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.InitializeAsPartiallyReservedSandbox( platform(), &vas, size, reserved_size)"
                                    .as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Sandbox::is_initialized(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        73,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Sandbox::is_partially_reserved(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        74,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_partially_reserved()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"sandbox.base()".as_ptr(),
                c"0UL".as_ptr(),
                &Sandbox::base(&raw const sandbox),
                &0,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"sandbox.size()".as_ptr(),
                c"size".as_ptr(),
                &Sandbox::size(&raw const sandbox),
                &raw const size,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"sandbox.reservation_size()".as_ptr(),
                c"reserved_size".as_ptr(),
                &Sandbox::reservation_size(&raw const sandbox),
                &raw const reserved_size,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        Sandbox::base(&raw const sandbox).wrapping_sub(1)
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        79,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(sandbox.base() - 1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        Sandbox::base(&raw const sandbox)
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        80,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(sandbox.base())".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        Sandbox::base(&raw const sandbox).wrapping_add(reserved_size).wrapping_sub(1)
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        81,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(sandbox.base() + reserved_size - 1)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        Sandbox::base(&raw const sandbox).wrapping_add(reserved_size)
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        82,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(sandbox.base() + reserved_size)".as_ptr(),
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
        Sandbox::tear_down(&raw mut sandbox);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::is_initialized(&raw const sandbox)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        86,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
}

pub static SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_partially_reserved_sandbox_test_test_info() {
    *SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PartiallyReservedSandbox".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 62)).0, get_type_id_sandbox_test(), SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(), 62), SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(), 62), UniquePtrSandboxTestPartiallyReservedSandboxTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SandboxTestPartiallyReservedSandboxTest>, UniquePtrSandboxTestPartiallyReservedSandboxTest>(TestFactoryImpl::<SandboxTestPartiallyReservedSandboxTest>::new_sandbox_test_partially_reserved_sandbox_test())).0) as *mut TestFactoryBase)
    };
}

impl SandboxTestPartiallyReservedSandboxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = rt::table!(SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxTest::destroy(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestPartiallyReservedSandboxTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub delete: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub set_up: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub tear_down: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub test_body: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub setup: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_VTABLE: rt::Const<(
    rt::VTable<SandboxTestPartiallyReservedSandboxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxTestPartiallyReservedSandboxTestVtable {
        destroy: SandboxTestPartiallyReservedSandboxTest::destroy,
        delete: |p0| unsafe {
            SandboxTestPartiallyReservedSandboxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SandboxTestPartiallyReservedSandboxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestContainsTest {
    pub base: SandboxTest,
}

impl SandboxTestContainsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        Sandbox::initialize(
            &raw mut sandbox,
            TestWithPlatform::platform(&raw const (*this).base.base),
            &raw mut (*vas).base.base,
        );
        if Sandbox::is_partially_reserved(&raw const sandbox) {
            // If we couldn't create a "full" sandbox, this test will fail, so skip it.
            Sandbox::tear_down(&raw mut sandbox);
            return;
        }
        let base = Sandbox::base(&raw const sandbox);
        let size = Sandbox::size(&raw const sandbox);
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::contains(&raw const sandbox, base)),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        105,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.Contains(base)".as_ptr(),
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
        expect_true_3!(
            t,
            a,
            Sandbox::contains(&raw const sandbox, base.wrapping_add(size).wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.Contains(base + size - 1)"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        base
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        108,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        base.wrapping_add(size).wrapping_sub(1)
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        109,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base + size - 1)".as_ptr(),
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
        for _ in 0..10i32 {
            let offset: usize = rt::rem(RandomNumberGenerator::next_int64(rng) as usize, size);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Sandbox::contains(
                            &raw const sandbox,
                            base.wrapping_add(offset)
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
                            string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                            113,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sandbox.Contains(base + offset)".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                            &raw const sandbox,
                            base.wrapping_add(offset)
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
                            string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                            114,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sandbox.ReservationContains(base + offset)".as_ptr(),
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
        expect_false!(
            t,
            a,
            Sandbox::contains(&raw const sandbox, base.wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.Contains(base - 1)"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::contains(
                        &raw const sandbox,
                        base.wrapping_add(size)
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        118,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.Contains(base + size)".as_ptr(),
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
        // reservation_contains also takes the guard regions into account.
        expect_true!(
            t,
            a,
            Sandbox::reservation_contains(&raw const sandbox, base.wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base - 1)"
        );
        expect_true_4!(
            t,
            a,
            Sandbox::reservation_contains(&raw const sandbox, base.wrapping_sub(SANDBOX_GUARD_REGION_SIZE)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base - kSandboxGuardRegionSize)"
        );
        expect_true_2!(
            t,
            a,
            Sandbox::reservation_contains(&raw const sandbox, base.wrapping_add(size)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base + size)"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        base.wrapping_sub(SANDBOX_GUARD_REGION_SIZE).wrapping_sub(1)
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        124,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base - kSandboxGuardRegionSize - 1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        base.wrapping_add(size).wrapping_add(SANDBOX_GUARD_REGION_SIZE)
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        126,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base + size + kSandboxGuardRegionSize)".as_ptr(),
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
        for _ in 0..10i32 {
            let addr = RandomNumberGenerator::next_int64(rng) as usize;
            if addr < base || addr >= base.wrapping_add(size) {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Sandbox::contains(&raw const sandbox, addr)),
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
                                string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                                131,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"sandbox.Contains(addr)".as_ptr(),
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
            if addr < base.wrapping_sub(SANDBOX_GUARD_REGION_SIZE)
                || addr >= base.wrapping_add(size).wrapping_add(SANDBOX_GUARD_REGION_SIZE)
            {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                                &raw const sandbox,
                                addr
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
                                string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                                135,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"sandbox.ReservationContains(addr)".as_ptr(),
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
        }
        Sandbox::tear_down(&raw mut sandbox);
    }
}

pub static SANDBOX_TEST_CONTAINS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_contains_test_test_info() {
    *SANDBOX_TEST_CONTAINS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Contains".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                89,
            ))
            .0,
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrSandboxTestContainsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SandboxTestContainsTest>,
                    UniquePtrSandboxTestContainsTest,
                >(
                    TestFactoryImpl::<SandboxTestContainsTest>::new_sandbox_test_contains_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTestContainsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = rt::table!(SANDBOX_TEST_CONTAINS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxTest::destroy(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestContainsTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestContainsTest),
    pub delete: unsafe fn(*mut SandboxTestContainsTest),
    pub set_up: unsafe fn(*mut SandboxTestContainsTest),
    pub tear_down: unsafe fn(*mut SandboxTestContainsTest),
    pub test_body: unsafe fn(*mut SandboxTestContainsTest),
    pub setup: unsafe fn(*mut SandboxTestContainsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_CONTAINS_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestContainsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxTestContainsTestVtable {
            destroy: SandboxTestContainsTest::destroy,
            delete: |p0| unsafe {
                SandboxTestContainsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SandboxTestContainsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestPageAllocationTest {
    pub base: SandboxTest,
}

impl SandboxTestPageAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(root_vas = VirtualAddressSpace::construct());
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        Sandbox::initialize(
            &raw mut sandbox,
            TestWithPlatform::platform(&raw const (*this).base.base),
            &raw mut (*root_vas).base.base,
        );
        let num_allocations = rt::len(ALLOCATIN_SIZES_IN_PAGES.p()) as i32;
        let vas = Sandbox::address_space(&raw const sandbox);
        let allocation_granularity = v8_platform::VirtualAddressSpace::allocation_granularity(vas);
        rt::scoped!(vector<usize, allocator<usize>>, allocations = vector::<usize, allocator<usize>>::new());
        for i in 0..num_allocations {
            let length =
                allocation_granularity.wrapping_mul(*(ALLOCATIN_SIZES_IN_PAGES.p() as *const usize).offset(i as isize));
            let alignment = allocation_granularity;
            let ptr = v8_platform::VirtualAddressSpace::allocate_pages(
                vas,
                v8_platform::VirtualAddressSpace::NO_HINT,
                length,
                alignment,
                PagePermissions::NoAccess,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_usize(
                    &raw mut gtest_ar,
                    c"ptr".as_ptr(),
                    c"kNullAddress".as_ptr(),
                    &raw const ptr,
                    NULL_ADDRESS_STATIC.p(),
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
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            158,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Sandbox::contains(&raw const sandbox, ptr)),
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
                            string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                            159,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sandbox.Contains(ptr)".as_ptr(),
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
            vector::<usize, allocator<usize>>::push_back_copy_usize_2(&raw mut allocations, ptr);
        }
        for i in 0..num_allocations {
            let length =
                allocation_granularity.wrapping_mul(*(ALLOCATIN_SIZES_IN_PAGES.p() as *const usize).offset(i as isize));
            v8_platform::VirtualAddressSpace::free_pages(
                vas,
                *vector::<usize, allocator<usize>>::index_mut(&raw mut allocations, i as usize),
                length,
            );
        }
        Sandbox::tear_down(&raw mut sandbox);
    }
}

pub static SANDBOX_TEST_PAGE_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_page_allocation_test_test_info() {
    *SANDBOX_TEST_PAGE_ALLOCATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PageAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                142,
            ))
            .0,
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrSandboxTestPageAllocationTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SandboxTestPageAllocationTest>,
                    UniquePtrSandboxTestPageAllocationTest,
                >(
                    TestFactoryImpl::<SandboxTestPageAllocationTest>::new_sandbox_test_page_allocation_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static ALLOCATIN_SIZES_IN_PAGES: rt::Const<[usize; 9]> = rt::Const::new([1, 1, 2, 3, 5, 8, 13, 21, 34]);

impl SandboxTestPageAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = rt::table!(SANDBOX_TEST_PAGE_ALLOCATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxTest::destroy(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestPageAllocationTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub delete: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub set_up: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub tear_down: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub test_body: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub setup: unsafe fn(*mut SandboxTestPageAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_PAGE_ALLOCATION_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestPageAllocationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxTestPageAllocationTestVtable {
            destroy: SandboxTestPageAllocationTest::destroy,
            delete: |p0| unsafe {
                SandboxTestPageAllocationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SandboxTestPageAllocationTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestSandboxNameTest {
    pub base: SandboxTest,
}

impl SandboxTestSandboxNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        // This test only works if virtual memory subspaces can be allocated.
        if !VirtualAddressSpace::can_allocate_subspaces(vas) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    175,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        Sandbox::initialize(
            &raw mut sandbox,
            TestWithPlatform::platform(&raw const (*this).base.base),
            &raw mut (*vas).base.base,
        );
        rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SignalSafeMapsParser::is_valid(parser)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        181,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parser.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Check if the system supports naming.
        rt::scoped!(unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>>, control_subspace = VirtualAddressSpace::allocate_subspace(vas, 0, v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base), v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base), PagePermissions::ReadWrite, optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        if !v8_platform::VirtualAddressSpace::dyn_set_name(
            control_subspace.arrow(),
            &rt::scoped(string::with_s(c"test-name".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    187,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        // If so, we expect the sandbox mapping to be named.
        let mut found_sandbox_mapping = false;
        loop {
            let mut entry = SignalSafeMapsParser::next(parser);
            if !optional::<MemoryRegion>::to_bool_3(&raw const entry) {
                break;
            }
            if !strstr(
                &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).pathname as *mut i8,
                *SANDBOX_ADDRESS_SPACE_NAME.p(),
            )
            .is_null()
            {
                found_sandbox_mapping = true;
                break;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_sandbox_mapping),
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
                        string_view::of(c"../../test/unittests/sandbox/sandbox-unittest.cc"),
                        197,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_sandbox_mapping".as_ptr(),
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
        Sandbox::tear_down(&raw mut sandbox);
    }
}

pub static SANDBOX_TEST_SANDBOX_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_sandbox_name_test_test_info() {
    *SANDBOX_TEST_SANDBOX_NAME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SandboxName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                172,
            ))
            .0,
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                172,
            ),
            UniquePtrSandboxTestSandboxNameTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SandboxTestSandboxNameTest>,
                    UniquePtrSandboxTestSandboxNameTest,
                >(
                    TestFactoryImpl::<SandboxTestSandboxNameTest>::new_sandbox_test_sandbox_name_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTestSandboxNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = rt::table!(SANDBOX_TEST_SANDBOX_NAME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxTest::destroy(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestSandboxNameTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub delete: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub set_up: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub tear_down: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub test_body: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub setup: unsafe fn(*mut SandboxTestSandboxNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_SANDBOX_NAME_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestSandboxNameTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxTestSandboxNameTestVtable {
            destroy: SandboxTestSandboxNameTest::destroy,
            delete: |p0| unsafe {
                SandboxTestSandboxNameTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SandboxTestSandboxNameTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
