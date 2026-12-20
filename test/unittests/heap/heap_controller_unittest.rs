// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-controller-unittest.cc

use crate::include::v8_internal::MB;
use crate::lib::memory::{
    UniquePtrMemoryControllerTestHeapGrowingFactorTest, UniquePtrMemoryControllerTestMaxHeapGrowingFactorTest,
    UniquePtrMemoryControllerTestOldGenerationAllocationLimitTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::src::common::globals::HeapGrowingMode;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_controller::{BaseControllerTrait, MemoryController, V8HeapTrait};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_floating_point_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn round(x: f64) -> f64 {
    // Round to three digits.
    rt::math::floor(x * 1e03 + 0.5) / 1e03
}

pub unsafe fn check_equal_rounded(mut expected: f64, mut actual: f64) {
    expected = round(expected);
    actual = round(actual);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_floating_point_eq(&raw mut gtest_ar, c"expected".as_ptr(), c"actual".as_ptr(), expected, actual);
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
                    c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                    32,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestHeapGrowingFactorTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MemoryControllerTestHeapGrowingFactorTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_equal_rounded(
            BaseControllerTrait::MAX_GROWING_FACTOR,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(34), 1.0, 4.0),
        );
        check_equal_rounded(
            3.553,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(45), 1.0, 4.0),
        );
        check_equal_rounded(
            2.830,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(50), 1.0, 4.0),
        );
        check_equal_rounded(
            1.478,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(100), 1.0, 4.0),
        );
        check_equal_rounded(
            1.193,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(200), 1.0, 4.0),
        );
        check_equal_rounded(
            1.121,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(300), 1.0, 4.0),
        );
        check_equal_rounded(
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(300), 1.0, 4.0),
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(600), 2.0, 4.0),
        );
        check_equal_rounded(
            BaseControllerTrait::MIN_GROWING_FACTOR,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional::<f64>::from_v_i32(400), 1.0, 4.0),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryControllerTestHeapGrowingFactorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryControllerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HeapGrowingFactor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrMemoryControllerTestHeapGrowingFactorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryControllerTestHeapGrowingFactorTest>>(TestFactoryImplVtable::<MemoryControllerTestHeapGrowingFactorTest>::new_memory_controller_test_heap_growing_factor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryControllerTestHeapGrowingFactorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MEMORY_CONTROLLER_TEST_HEAP_GROWING_FACTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestHeapGrowingFactorTestVtable {
    pub destroy: unsafe fn(*mut MemoryControllerTestHeapGrowingFactorTest),
    pub delete: unsafe fn(*mut MemoryControllerTestHeapGrowingFactorTest),
    pub set_up: unsafe fn(*mut MemoryControllerTestHeapGrowingFactorTest),
    pub tear_down: unsafe fn(*mut MemoryControllerTestHeapGrowingFactorTest),
    pub test_body: unsafe fn(*mut MemoryControllerTestHeapGrowingFactorTest),
    pub setup: unsafe fn(*mut MemoryControllerTestHeapGrowingFactorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_CONTROLLER_TEST_HEAP_GROWING_FACTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryControllerTestHeapGrowingFactorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryControllerTestHeapGrowingFactorTestVtable {
        destroy: MemoryControllerTestHeapGrowingFactorTest::destroy,
        delete: |p0| unsafe {
            MemoryControllerTestHeapGrowingFactorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryControllerTestHeapGrowingFactorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestMaxHeapGrowingFactorTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MemoryControllerTestMaxHeapGrowingFactorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let physical_memory: usize = 0;
        let min_heap_size = Heap::DEFAULT_MIN_HEAP_SIZE;
        let max_heap_size: usize =
            1024usize.wrapping_mul(Heap::heap_limit_multiplier(physical_memory)).wrapping_mul(MB as usize);
        check_equal_rounded(1.3, MemoryController::<V8HeapTrait>::max_growing_factor(physical_memory, min_heap_size));
        check_equal_rounded(
            if Heap::heap_limit_multiplier(physical_memory) > 1 { 1.6 } else { 1.533 },
            MemoryController::<V8HeapTrait>::max_growing_factor(physical_memory, max_heap_size / 2),
        );
        check_equal_rounded(
            2.0,
            MemoryController::<V8HeapTrait>::max_growing_factor(physical_memory, max_heap_size.wrapping_sub(1)),
        );
        check_equal_rounded(4.0, MemoryController::<V8HeapTrait>::max_growing_factor(physical_memory, max_heap_size));
        check_equal_rounded(
            4.0,
            MemoryController::<V8HeapTrait>::max_growing_factor(physical_memory, Heap::DEFAULT_MAX_HEAP_SIZE),
        );
    }
}

pub static MEMORY_CONTROLLER_TEST_MAX_HEAP_GROWING_FACTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_controller_test_max_heap_growing_factor_test_test_info() {
    *MEMORY_CONTROLLER_TEST_MAX_HEAP_GROWING_FACTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryControllerTestMaxHeapGrowingFactorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryControllerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaxHeapGrowingFactor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrMemoryControllerTestMaxHeapGrowingFactorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryControllerTestMaxHeapGrowingFactorTest>>(TestFactoryImplVtable::<MemoryControllerTestMaxHeapGrowingFactorTest>::new_memory_controller_test_max_heap_growing_factor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryControllerTestMaxHeapGrowingFactorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MEMORY_CONTROLLER_TEST_MAX_HEAP_GROWING_FACTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestMaxHeapGrowingFactorTestVtable {
    pub destroy: unsafe fn(*mut MemoryControllerTestMaxHeapGrowingFactorTest),
    pub delete: unsafe fn(*mut MemoryControllerTestMaxHeapGrowingFactorTest),
    pub set_up: unsafe fn(*mut MemoryControllerTestMaxHeapGrowingFactorTest),
    pub tear_down: unsafe fn(*mut MemoryControllerTestMaxHeapGrowingFactorTest),
    pub test_body: unsafe fn(*mut MemoryControllerTestMaxHeapGrowingFactorTest),
    pub setup: unsafe fn(*mut MemoryControllerTestMaxHeapGrowingFactorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_CONTROLLER_TEST_MAX_HEAP_GROWING_FACTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryControllerTestMaxHeapGrowingFactorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryControllerTestMaxHeapGrowingFactorTestVtable {
        destroy: MemoryControllerTestMaxHeapGrowingFactorTest::destroy,
        delete: |p0| unsafe {
            MemoryControllerTestMaxHeapGrowingFactorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryControllerTestMaxHeapGrowingFactorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestOldGenerationAllocationLimitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MemoryControllerTestOldGenerationAllocationLimitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let old_gen_size = (128 * MB) as usize;
        let max_old_generation_size = (512 * MB) as usize;
        let gc_speed: f64 = 1e02;
        let mutator_speed: f64 = 1.0;
        let new_space_capacity = (16 * MB) as usize;
        let mut factor = MemoryController::<V8HeapTrait>::growing_factor(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Heap::physical_memory(heap), max_old_generation_size, optional::<f64>::from_v_ref(gc_speed), mutator_speed, HeapGrowingMode::Default);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"static_cast<size_t>(old_gen_size * factor + new_space_capacity)".as_ptr(), c"V8HeapTrait::BoundAllocationLimit( old_gen_size, old_gen_size * factor, 0u, max_old_generation_size, new_space_capacity)".as_ptr(), &rt::f64_to_usize(old_gen_size as f64 * factor + new_space_capacity as f64), &V8HeapTrait::bound_allocation_limit(old_gen_size, rt::f64_to_usize(old_gen_size as f64 * factor), 0, max_old_generation_size, new_space_capacity));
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
                        c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        factor = BaseControllerTrait::MIN_GROWING_FACTOR;
        let min_old_generation_size: usize = 2usize.wrapping_mul(rt::f64_to_usize(old_gen_size as f64 * factor));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"min_old_generation_size".as_ptr(), c"V8HeapTrait::BoundAllocationLimit( old_gen_size, old_gen_size * factor, min_old_generation_size, max_old_generation_size, new_space_capacity)".as_ptr(), &raw const min_old_generation_size, &V8HeapTrait::bound_allocation_limit(old_gen_size, rt::f64_to_usize(old_gen_size as f64 * factor), min_old_generation_size, max_old_generation_size, new_space_capacity));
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
                        c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_CONTROLLER_TEST_OLD_GENERATION_ALLOCATION_LIMIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_controller_test_old_generation_allocation_limit_test_test_info() {
    *MEMORY_CONTROLLER_TEST_OLD_GENERATION_ALLOCATION_LIMIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryControllerTestOldGenerationAllocationLimitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryControllerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OldGenerationAllocationLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrMemoryControllerTestOldGenerationAllocationLimitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryControllerTestOldGenerationAllocationLimitTest>>(TestFactoryImplVtable::<MemoryControllerTestOldGenerationAllocationLimitTest>::new_memory_controller_test_old_generation_allocation_limit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryControllerTestOldGenerationAllocationLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MEMORY_CONTROLLER_TEST_OLD_GENERATION_ALLOCATION_LIMIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestOldGenerationAllocationLimitTestVtable {
    pub destroy: unsafe fn(*mut MemoryControllerTestOldGenerationAllocationLimitTest),
    pub delete: unsafe fn(*mut MemoryControllerTestOldGenerationAllocationLimitTest),
    pub set_up: unsafe fn(*mut MemoryControllerTestOldGenerationAllocationLimitTest),
    pub tear_down: unsafe fn(*mut MemoryControllerTestOldGenerationAllocationLimitTest),
    pub test_body: unsafe fn(*mut MemoryControllerTestOldGenerationAllocationLimitTest),
    pub setup:
        unsafe fn(*mut MemoryControllerTestOldGenerationAllocationLimitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_CONTROLLER_TEST_OLD_GENERATION_ALLOCATION_LIMIT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryControllerTestOldGenerationAllocationLimitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryControllerTestOldGenerationAllocationLimitTestVtable {
        destroy: MemoryControllerTestOldGenerationAllocationLimitTest::destroy,
        delete: |p0| unsafe {
            MemoryControllerTestOldGenerationAllocationLimitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryControllerTestOldGenerationAllocationLimitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
