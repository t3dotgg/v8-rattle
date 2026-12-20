// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-unittest.cc

use crate::include::v8_platform;
use crate::include::v8_internal::{GB, NULL_ADDRESS_STATIC, SANDBOX_GUARD_REGION_SIZE, SANDBOX_SIZE};
use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, VirtualAddressSpaceVtable};
use crate::lib::memory::{
    UniquePtrSandboxTestContainsTest, UniquePtrSandboxTestInitializationTest,
    UniquePtrSandboxTestInitializationWithSizeTest, UniquePtrSandboxTestPageAllocationTest,
    UniquePtrSandboxTestPartiallyReservedSandboxTest, UniquePtrSandboxTestSandboxNameTest,
    UniquePtrVirtualAddressSpace, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::{CharTraitsI8, basic_string, strstr};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::src::base::platform::platform_linux::{MemoryRegion, SignalSafeMapsParser};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::src::sandbox::sandbox::{SANDBOX_ADDRESS_SPACE_NAME, Sandbox};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_usize_usize, cmp_helper_ne_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_sandbox_test;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_GTEST_RANDOM_SEED, get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl SandboxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const SANDBOX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        31,
                        <basic_string<i8>>::to_string_view({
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
            WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxTestInitializationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Initialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                25,
            ),
            UniquePtrSandboxTestInitializationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SandboxTestInitializationTest>>(
                    TestFactoryImplVtable::<SandboxTestInitializationTest>::new_sandbox_test_initialization_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTestInitializationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SANDBOX_TEST_INITIALIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
            WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        55,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        56,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxTestInitializationWithSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InitializationWithSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                45,
            ),
            UniquePtrSandboxTestInitializationWithSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SandboxTestInitializationWithSizeTest>>(TestFactoryImplVtable::<SandboxTestInitializationWithSizeTest>::new_sandbox_test_initialization_with_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTestInitializationWithSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxTestPartiallyReservedSandboxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PartiallyReservedSandbox".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrSandboxTestPartiallyReservedSandboxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SandboxTestPartiallyReservedSandboxTest>>(TestFactoryImplVtable::<SandboxTestPartiallyReservedSandboxTest>::new_sandbox_test_partially_reserved_sandbox_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTestPartiallyReservedSandboxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_VTABLE.0.0.slots as *const rt::Table;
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
            WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::contains(
                        &raw const sandbox,
                        base.wrapping_add(size).wrapping_sub(1)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.Contains(base + size - 1)".as_ptr(),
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
                        base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                __size: 48,
                                _of: std::marker::PhantomData,
                            },
                            113,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                __size: 48,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::contains(
                        &raw const sandbox,
                        base.wrapping_sub(1)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.Contains(base - 1)".as_ptr(),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Sandbox::reservation_contains(
                        &raw const sandbox,
                        base.wrapping_sub(1)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base - 1)".as_ptr(),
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
                        base.wrapping_sub(SANDBOX_GUARD_REGION_SIZE)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base - kSandboxGuardRegionSize)".as_ptr(),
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
                        base.wrapping_add(size)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base + size)".as_ptr(),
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
                        base.wrapping_sub(SANDBOX_GUARD_REGION_SIZE).wrapping_sub(1)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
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
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                    __size: 48,
                                    _of: std::marker::PhantomData,
                                },
                                131,
                                <basic_string<i8>>::to_string_view({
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
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                    __size: 48,
                                    _of: std::marker::PhantomData,
                                },
                                135,
                                <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxTestContainsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Contains".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrSandboxTestContainsTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<SandboxTestContainsTest>>(TestFactoryImplVtable::<
                        SandboxTestContainsTest,
                    >::new_sandbox_test_contains_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTestContainsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = &raw const SANDBOX_TEST_CONTAINS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
            WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
            &raw mut (*root_vas).base.base,
        );
        let num_allocations = rt::len(ALLOCATIN_SIZES_IN_PAGES.p()) as i32;
        let vas = Sandbox::address_space(&raw const sandbox);
        let allocation_granularity = v8_platform::VirtualAddressSpace::allocation_granularity(vas);
        rt::scoped!(
            VectorElementOfImplCorpusTypeAllocator,
            allocations = VectorElementOfImplCorpusTypeAllocator::new()
        );
        for i in 0..num_allocations {
            let length =
                allocation_granularity.wrapping_mul(*(ALLOCATIN_SIZES_IN_PAGES.p() as *const usize).offset(i as isize));
            let alignment = allocation_granularity;
            let ptr: usize = ((**(vas as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                vas,
                v8_platform::VirtualAddressSpace::NO_HINT,
                length,
                alignment,
                PagePermissions::NoAccess as i32,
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                __size: 48,
                                _of: std::marker::PhantomData,
                            },
                            159,
                            <basic_string<i8>>::to_string_view({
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
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut allocations, ptr);
        }
        for i in 0..num_allocations {
            let length =
                allocation_granularity.wrapping_mul(*(ALLOCATIN_SIZES_IN_PAGES.p() as *const usize).offset(i as isize));
            ((**(vas as *const *const VirtualAddressSpaceVtable)).free_pages)(
                vas,
                *VectorElementOfImplCorpusTypeAllocator::index(&raw mut allocations, i as usize),
                length,
            );
        }
        Sandbox::tear_down(&raw mut sandbox);
    }
}

pub static SANDBOX_TEST_PAGE_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_page_allocation_test_test_info() {
    *SANDBOX_TEST_PAGE_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxTestPageAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PageAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrSandboxTestPageAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SandboxTestPageAllocationTest>>(
                    TestFactoryImplVtable::<SandboxTestPageAllocationTest>::new_sandbox_test_page_allocation_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static ALLOCATIN_SIZES_IN_PAGES: rt::Const<[usize; 9]> = rt::Const::new([1, 1, 2, 3, 5, 8, 13, 21, 34]);

impl SandboxTestPageAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SANDBOX_TEST_PAGE_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
            WithDefaultPlatformMixinVtable::<Test>::platform(&raw const (*this).base.base),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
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
        rt::scoped!(
            UniquePtrVirtualAddressSpace,
            control_subspace = VirtualAddressSpace::allocate_subspace(
                vas,
                0,
                v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
                v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
                PagePermissions::ReadWrite,
                optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT),
                optional::<SharedMemoryHandle>::from_nullopt_t(NULLOPT)
            )
        );
        if {
            rt::temp!(t, basic_string<i8>);
            let object = control_subspace.arrow();
            !((**(object as *const *const VirtualAddressSpaceVtable)).set_name)(object, {
                <basic_string<i8>>::construct_with_s(t.p(), c"test-name".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        } {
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxTestSandboxNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SandboxName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                172,
            ),
            UniquePtrSandboxTestSandboxNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SandboxTestSandboxNameTest>>(
                    TestFactoryImplVtable::<SandboxTestSandboxNameTest>::new_sandbox_test_sandbox_name_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTestSandboxNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxTest::construct(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SANDBOX_TEST_SANDBOX_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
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
