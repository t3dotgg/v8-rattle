// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/resource-constraints-unittest.cc

use crate::include::v8_internal::{GB, MB};
use crate::include::v8_isolate::ResourceConstraints;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_7b3b, unique_ptr_a7bb, unique_ptr_c745};
use crate::lib::string::basic_string;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::heap::Heap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test_vtable {
    pub destroy: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test),
    pub delete: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test),
    pub SetUp: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test),
    pub TearDown: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test),
    pub TestBody: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test),
    pub Setup: unsafe fn(
        *mut ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test_vtable {
        destroy: ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test::dtor,
        delete: |p0| unsafe {
            ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut constraints = ResourceConstraints::new();
        ResourceConstraints::ConfigureDefaultsFromHeapSize(&raw mut constraints, (1 * MB) as usize, (1 * MB) as usize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"Heap::MinOldGenerationSize()".as_ptr(),
                c"constraints.max_old_generation_size_in_bytes()".as_ptr(),
                &Heap::MinOldGenerationSize(),
                &ResourceConstraints::max_old_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"Heap::MinYoungGenerationSize()".as_ptr(),
                c"constraints.max_young_generation_size_in_bytes()".as_ptr(),
                &Heap::MinYoungGenerationSize(),
                &ResourceConstraints::max_young_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"constraints.initial_old_generation_size_in_bytes()".as_ptr(),
                &0,
                &ResourceConstraints::initial_old_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"constraints.initial_young_generation_size_in_bytes()".as_ptr(),
                &0,
                &ResourceConstraints::initial_young_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
    }
}

pub static ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test_test_info_() {
    *ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c745);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ResourceConstraints".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConfigureDefaultsFromHeapSizeSmall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                13,
            ),
            unique_ptr_c745::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test>,
                >(TestFactoryImpl::<
                    ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test,
                >::internal_new_f4ea0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ResourceConstraints_ConfigureDefaultsFromHeapSizeSmall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test_vtable {
    pub destroy: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test),
    pub delete: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test),
    pub SetUp: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test),
    pub TearDown: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test),
    pub TestBody: unsafe fn(*mut ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test),
    pub Setup: unsafe fn(
        *mut ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test_vtable {
        destroy: ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test::dtor,
        delete: |p0| unsafe {
            ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let physical_memory: usize = 0;
        let heap_max_size = Heap::kDefaultMaxHeapSize;
        let mut constraints = ResourceConstraints::new();
        let expected_young_gen_max_size = Heap::DefaultMaxSemiSpaceSize(physical_memory)
            .wrapping_mul(if (*v8_flags.p()).minor_ms.to_bool() { 2i32 } else { 3i32 } as usize);
        ResourceConstraints::ConfigureDefaultsFromHeapSize(
            &raw mut constraints,
            (8 * MB as u32) as usize,
            heap_max_size.wrapping_add(expected_young_gen_max_size),
        );
        // Check that for large heap sizes max semi space size is set to the maximum
        // supported capacity (i.e. 8MB with pointer compression and 16MB without;
        // MinorMS supports double capacity).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_young_gen_max_size".as_ptr(),
                c"constraints.max_young_generation_size_in_bytes()".as_ptr(),
                &raw const expected_young_gen_max_size,
                &ResourceConstraints::max_young_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"heap_max_size".as_ptr(),
                c"constraints.max_old_generation_size_in_bytes()".as_ptr(),
                &raw const heap_max_size,
                &ResourceConstraints::max_old_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        // Check that for small initial heap sizes initial semi space size is set to
        // the minimum supported capacity.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"(internal::v8_flags.minor_ms ? 2 : 3) * 2u * MB".as_ptr(),
                c"constraints.initial_young_generation_size_in_bytes()".as_ptr(),
                &(if (*v8_flags.p()).minor_ms.to_bool() { 2i32 } else { 3i32 } as u32)
                    .wrapping_mul(2)
                    .wrapping_mul(MB as u32),
                &ResourceConstraints::initial_young_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"8u * MB - (internal::v8_flags.minor_ms ? 2 : 3) * 2u * MB".as_ptr(),
                c"constraints.initial_old_generation_size_in_bytes()".as_ptr(),
                &(8 * MB as u32).wrapping_sub(
                    (if (*v8_flags.p()).minor_ms.to_bool() { 2i32 } else { 3i32 } as u32)
                        .wrapping_mul(2)
                        .wrapping_mul(MB as u32),
                ),
                &ResourceConstraints::initial_old_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
    }
}

pub static ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test_test_info_() {
    *ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7bb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ResourceConstraints".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConfigureDefaultsFromHeapSizeLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_a7bb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test>,
                >(TestFactoryImpl::<
                    ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test,
                >::internal_new_c2edc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ResourceConstraints_ConfigureDefaultsFromHeapSizeLarge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraints_ConfigureDefaults_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceConstraints_ConfigureDefaults_Test_vtable {
    pub destroy: unsafe fn(*mut ResourceConstraints_ConfigureDefaults_Test),
    pub delete: unsafe fn(*mut ResourceConstraints_ConfigureDefaults_Test),
    pub SetUp: unsafe fn(*mut ResourceConstraints_ConfigureDefaults_Test),
    pub TearDown: unsafe fn(*mut ResourceConstraints_ConfigureDefaults_Test),
    pub TestBody: unsafe fn(*mut ResourceConstraints_ConfigureDefaults_Test),
    pub Setup: unsafe fn(*mut ResourceConstraints_ConfigureDefaults_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ResourceConstraints_ConfigureDefaults_Test_VTABLE: rt::Const<(
    rt::VTable<ResourceConstraints_ConfigureDefaults_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ResourceConstraints_ConfigureDefaults_Test_vtable {
        destroy: ResourceConstraints_ConfigureDefaults_Test::dtor,
        delete: |p0| unsafe {
            ResourceConstraints_ConfigureDefaults_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ResourceConstraints_ConfigureDefaults_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ResourceConstraints_ConfigureDefaults_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ResourceConstraints_ConfigureDefaults_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let physical_memory = (2 * GB as u32) as usize;
        let mut constraints = ResourceConstraints::new();
        ResourceConstraints::ConfigureDefaults(&raw mut constraints, (2 * GB as u32) as usize, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u * GB".as_ptr(),
                c"constraints.max_old_generation_size_in_bytes()".as_ptr(),
                &(1 * GB as u32),
                &ResourceConstraints::max_old_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"constraints.initial_old_generation_size_in_bytes()".as_ptr(),
                &0,
                &ResourceConstraints::initial_old_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"Heap::DefaultMaxSemiSpaceSize(physical_memory) / 2 * (internal::v8_flags.minor_ms ? (2 * 2) : 3)"
                    .as_ptr(),
                c"constraints.max_young_generation_size_in_bytes()".as_ptr(),
                &(Heap::DefaultMaxSemiSpaceSize(physical_memory) / 2)
                    .wrapping_mul(if (*v8_flags.p()).minor_ms.to_bool() { 2i32 * 2 } else { 3i32 } as usize),
                &ResourceConstraints::max_young_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"constraints.initial_young_generation_size_in_bytes()".as_ptr(),
                &0,
                &ResourceConstraints::initial_young_generation_size_in_bytes(&raw const constraints),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
    }
}

pub static ResourceConstraints_ConfigureDefaults_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ResourceConstraints_ConfigureDefaults_Test_test_info_() {
    *ResourceConstraints_ConfigureDefaults_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ResourceConstraints".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConfigureDefaults".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/resource-constraints-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_7b3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ResourceConstraints_ConfigureDefaults_Test>>(
                    TestFactoryImpl::<ResourceConstraints_ConfigureDefaults_Test>::internal_new_f9f6a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ResourceConstraints_ConfigureDefaults_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
