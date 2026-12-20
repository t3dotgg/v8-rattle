// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/resource-constraints-unittest.cc

use crate::include::v8_internal::{GB, MB};
use crate::include::v8_isolate::ResourceConstraints;
use crate::lib::memory::{
    UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest,
    UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest,
    UniquePtrResourceConstraintsConfigureDefaultsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::Heap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest {
    pub base: Test,
}

impl ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut constraints = ResourceConstraints::new();
        ResourceConstraints::configure_defaults_from_heap_size(
            &raw mut constraints,
            (1 * MB) as usize,
            (1 * MB) as usize,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"Heap::MinOldGenerationSize()".as_ptr(),
                c"constraints.max_old_generation_size_in_bytes()".as_ptr(),
                &Heap::min_old_generation_size(),
                &ResourceConstraints::max_old_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"Heap::MinYoungGenerationSize()".as_ptr(),
                c"constraints.max_young_generation_size_in_bytes()".as_ptr(),
                &Heap::min_young_generation_size(),
                &ResourceConstraints::max_young_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"constraints.initial_old_generation_size_in_bytes()".as_ptr(),
                &0,
                &ResourceConstraints::initial_old_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"constraints.initial_young_generation_size_in_bytes()".as_ptr(),
                &0,
                &ResourceConstraints::initial_young_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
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
        rt::temp!(t_4, UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ResourceConstraints".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConfigureDefaultsFromHeapSizeSmall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                13,
            ),
            UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest>,
                >(TestFactoryImplVtable::<
                    ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest,
                >::new_resource_constraints_configure_defaults_from_heap_size_small_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_SMALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTestVtable {
    pub destroy: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub delete: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub set_up: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub tear_down: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub test_body: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest),
    pub setup:
        unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_SMALL_TEST_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTestVtable {
        destroy: ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest::destroy,
        delete: |p0| unsafe {
            ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ResourceConstraintsConfigureDefaultsFromHeapSizeSmallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest {
    pub base: Test,
}

impl ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let physical_memory: usize = 0;
        let heap_max_size = Heap::DEFAULT_MAX_HEAP_SIZE;
        let mut constraints = ResourceConstraints::new();
        let expected_young_gen_max_size = Heap::default_max_semi_space_size(physical_memory)
            .wrapping_mul(if (*V8_FLAGS.p()).minor_ms.to_bool() { 2i32 } else { 3i32 } as usize);
        ResourceConstraints::configure_defaults_from_heap_size(
            &raw mut constraints,
            (8 * MB as u32) as usize,
            heap_max_size.wrapping_add(expected_young_gen_max_size),
        );
        // Check that for large heap sizes max semi space size is set to the maximum
        // supported capacity (i.e. 8MB with pointer compression and 16MB without;
        // MinorMS supports double capacity).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_young_gen_max_size".as_ptr(),
                c"constraints.max_young_generation_size_in_bytes()".as_ptr(),
                &raw const expected_young_gen_max_size,
                &ResourceConstraints::max_young_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"heap_max_size".as_ptr(),
                c"constraints.max_old_generation_size_in_bytes()".as_ptr(),
                &raw const heap_max_size,
                &ResourceConstraints::max_old_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Check that for small initial heap sizes initial semi space size is set to
        // the minimum supported capacity.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"(internal::v8_flags.minor_ms ? 2 : 3) * 2u * MB".as_ptr(),
                c"constraints.initial_young_generation_size_in_bytes()".as_ptr(),
                &(if (*V8_FLAGS.p()).minor_ms.to_bool() { 2i32 } else { 3i32 } as u32 * 2 * MB as u32),
                &ResourceConstraints::initial_young_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"8u * MB - (internal::v8_flags.minor_ms ? 2 : 3) * 2u * MB".as_ptr(),
                c"constraints.initial_old_generation_size_in_bytes()".as_ptr(),
                &(8 * MB as u32 - if (*V8_FLAGS.p()).minor_ms.to_bool() { 2i32 } else { 3i32 } as u32 * 2 * MB as u32),
                &ResourceConstraints::initial_old_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_resource_constraints_configure_defaults_from_heap_size_large_test_test_info() {
    *RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_LARGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ResourceConstraints".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConfigureDefaultsFromHeapSizeLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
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
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest>,
                >(TestFactoryImplVtable::<
                    ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest,
                >::new_resource_constraints_configure_defaults_from_heap_size_large_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_LARGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTestVtable {
    pub destroy: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub delete: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub set_up: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub tear_down: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub test_body: unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest),
    pub setup:
        unsafe fn(*mut ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_FROM_HEAP_SIZE_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTestVtable {
        destroy: ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest::destroy,
        delete: |p0| unsafe {
            ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ResourceConstraintsConfigureDefaultsFromHeapSizeLargeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsTest {
    pub base: Test,
}

impl ResourceConstraintsConfigureDefaultsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let physical_memory = (2 * GB as u32) as usize;
        let mut constraints = ResourceConstraints::new();
        ResourceConstraints::configure_defaults(&raw mut constraints, (2 * GB as u32) as usize, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u * GB".as_ptr(),
                c"constraints.max_old_generation_size_in_bytes()".as_ptr(),
                &(1 * GB as u32),
                &ResourceConstraints::max_old_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"constraints.initial_old_generation_size_in_bytes()".as_ptr(),
                &0,
                &ResourceConstraints::initial_old_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"Heap::DefaultMaxSemiSpaceSize(physical_memory) / 2 * (internal::v8_flags.minor_ms ? (2 * 2) : 3)"
                    .as_ptr(),
                c"constraints.max_young_generation_size_in_bytes()".as_ptr(),
                &(Heap::default_max_semi_space_size(physical_memory) / 2).wrapping_mul(if (*V8_FLAGS.p())
                    .minor_ms
                    .to_bool()
                {
                    2i32 * 2
                } else {
                    3i32
                } as usize),
                &ResourceConstraints::max_young_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"constraints.initial_young_generation_size_in_bytes()".as_ptr(),
                &0,
                &ResourceConstraints::initial_young_generation_size_in_bytes(&raw const constraints),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_resource_constraints_configure_defaults_test_test_info() {
    *RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrResourceConstraintsConfigureDefaultsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ResourceConstraints".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConfigureDefaults".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrResourceConstraintsConfigureDefaultsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ResourceConstraintsConfigureDefaultsTest>>(TestFactoryImplVtable::<ResourceConstraintsConfigureDefaultsTest>::new_resource_constraints_configure_defaults_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ResourceConstraintsConfigureDefaultsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraintsConfigureDefaultsTestVtable {
    pub destroy: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub delete: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub set_up: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub tear_down: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub test_body: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest),
    pub setup: unsafe fn(*mut ResourceConstraintsConfigureDefaultsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RESOURCE_CONSTRAINTS_CONFIGURE_DEFAULTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraintsConfigureDefaultsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ResourceConstraintsConfigureDefaultsTestVtable {
        destroy: ResourceConstraintsConfigureDefaultsTest::destroy,
        delete: |p0| unsafe {
            ResourceConstraintsConfigureDefaultsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ResourceConstraintsConfigureDefaultsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
