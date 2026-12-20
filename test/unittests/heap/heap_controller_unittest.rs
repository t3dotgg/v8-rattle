// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-controller-unittest.cc

use crate::include::v8_internal::MB;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_5755, unique_ptr_de31, unique_ptr_e16b};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::string;
use crate::src::common::globals::heap_growing_mode;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_controller::{BaseControllerTrait, MemoryController, V8HeapTrait};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperFloatingPointEQ_f64, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn Round(x: f64) -> f64 {
    // Round to three digits.
    rt::math::floor(x * 1e03 + 0.5) / 1e03
}

pub unsafe fn CheckEqualRounded(mut expected: f64, mut actual: f64) {
    expected = Round(expected);
    actual = Round(actual);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperFloatingPointEQ_f64(&raw mut gtest_ar, c"expected".as_ptr(), c"actual".as_ptr(), expected, actual);
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                    32,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTest_HeapGrowingFactor_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTest_HeapGrowingFactor_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryControllerTest_HeapGrowingFactor_Test),
    pub delete: unsafe fn(*mut MemoryControllerTest_HeapGrowingFactor_Test),
    pub SetUp: unsafe fn(*mut MemoryControllerTest_HeapGrowingFactor_Test),
    pub TearDown: unsafe fn(*mut MemoryControllerTest_HeapGrowingFactor_Test),
    pub TestBody: unsafe fn(*mut MemoryControllerTest_HeapGrowingFactor_Test),
    pub Setup: unsafe fn(*mut MemoryControllerTest_HeapGrowingFactor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryControllerTest_HeapGrowingFactor_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryControllerTest_HeapGrowingFactor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryControllerTest_HeapGrowingFactor_Test_vtable {
        destroy: MemoryControllerTest_HeapGrowingFactor_Test::dtor,
        delete: |p0| unsafe {
            MemoryControllerTest_HeapGrowingFactor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryControllerTest_HeapGrowingFactor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryControllerTest_HeapGrowingFactor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MemoryControllerTest_HeapGrowingFactor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckEqualRounded(
            BaseControllerTrait::kMaxGrowingFactor,
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(34),
                1.0,
                4.0,
            ),
        );
        CheckEqualRounded(
            3.553,
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(45),
                1.0,
                4.0,
            ),
        );
        CheckEqualRounded(
            2.830,
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(50),
                1.0,
                4.0,
            ),
        );
        CheckEqualRounded(
            1.478,
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(100),
                1.0,
                4.0,
            ),
        );
        CheckEqualRounded(
            1.193,
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(200),
                1.0,
                4.0,
            ),
        );
        CheckEqualRounded(
            1.121,
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(300),
                1.0,
                4.0,
            ),
        );
        CheckEqualRounded(
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(300),
                1.0,
                4.0,
            ),
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(600),
                2.0,
                4.0,
            ),
        );
        CheckEqualRounded(
            BaseControllerTrait::kMinGrowingFactor,
            MemoryController::<V8HeapTrait>::DynamicGrowingFactor(
                __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(400),
                1.0,
                4.0,
            ),
        );
    }
}

pub static MemoryControllerTest_HeapGrowingFactor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryControllerTest_HeapGrowingFactor_Test_test_info_() {
    *MemoryControllerTest_HeapGrowingFactor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de31);
        string::ctor_0(t_1.p(), c"MemoryControllerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeapGrowingFactor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_de31::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryControllerTest_HeapGrowingFactor_Test>>(
                    TestFactoryImpl::<MemoryControllerTest_HeapGrowingFactor_Test>::internal_new_4e3cc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryControllerTest_HeapGrowingFactor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTest_MaxHeapGrowingFactor_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTest_MaxHeapGrowingFactor_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryControllerTest_MaxHeapGrowingFactor_Test),
    pub delete: unsafe fn(*mut MemoryControllerTest_MaxHeapGrowingFactor_Test),
    pub SetUp: unsafe fn(*mut MemoryControllerTest_MaxHeapGrowingFactor_Test),
    pub TearDown: unsafe fn(*mut MemoryControllerTest_MaxHeapGrowingFactor_Test),
    pub TestBody: unsafe fn(*mut MemoryControllerTest_MaxHeapGrowingFactor_Test),
    pub Setup:
        unsafe fn(*mut MemoryControllerTest_MaxHeapGrowingFactor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryControllerTest_MaxHeapGrowingFactor_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryControllerTest_MaxHeapGrowingFactor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryControllerTest_MaxHeapGrowingFactor_Test_vtable {
        destroy: MemoryControllerTest_MaxHeapGrowingFactor_Test::dtor,
        delete: |p0| unsafe {
            MemoryControllerTest_MaxHeapGrowingFactor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryControllerTest_MaxHeapGrowingFactor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryControllerTest_MaxHeapGrowingFactor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MemoryControllerTest_MaxHeapGrowingFactor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let physical_memory: usize = 0;
        let min_heap_size = Heap::kDefaultMinHeapSize;
        let max_heap_size: usize =
            1024usize.wrapping_mul(Heap::HeapLimitMultiplier(physical_memory)).wrapping_mul(MB as usize);
        CheckEqualRounded(1.3, MemoryController::<V8HeapTrait>::MaxGrowingFactor(physical_memory, min_heap_size));
        CheckEqualRounded(
            if Heap::HeapLimitMultiplier(physical_memory) > 1 { 1.6 } else { 1.533 },
            MemoryController::<V8HeapTrait>::MaxGrowingFactor(physical_memory, max_heap_size / 2),
        );
        CheckEqualRounded(
            2.0,
            MemoryController::<V8HeapTrait>::MaxGrowingFactor(physical_memory, max_heap_size.wrapping_sub(1)),
        );
        CheckEqualRounded(4.0, MemoryController::<V8HeapTrait>::MaxGrowingFactor(physical_memory, max_heap_size));
        CheckEqualRounded(
            4.0,
            MemoryController::<V8HeapTrait>::MaxGrowingFactor(physical_memory, Heap::kDefaultMaxHeapSize),
        );
    }
}

pub static MemoryControllerTest_MaxHeapGrowingFactor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryControllerTest_MaxHeapGrowingFactor_Test_test_info_() {
    *MemoryControllerTest_MaxHeapGrowingFactor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5755);
        string::ctor_0(t_1.p(), c"MemoryControllerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxHeapGrowingFactor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_5755::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryControllerTest_MaxHeapGrowingFactor_Test>>(
                    TestFactoryImpl::<MemoryControllerTest_MaxHeapGrowingFactor_Test>::internal_new_6114b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryControllerTest_MaxHeapGrowingFactor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTest_OldGenerationAllocationLimit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTest_OldGenerationAllocationLimit_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryControllerTest_OldGenerationAllocationLimit_Test),
    pub delete: unsafe fn(*mut MemoryControllerTest_OldGenerationAllocationLimit_Test),
    pub SetUp: unsafe fn(*mut MemoryControllerTest_OldGenerationAllocationLimit_Test),
    pub TearDown: unsafe fn(*mut MemoryControllerTest_OldGenerationAllocationLimit_Test),
    pub TestBody: unsafe fn(*mut MemoryControllerTest_OldGenerationAllocationLimit_Test),
    pub Setup: unsafe fn(
        *mut MemoryControllerTest_OldGenerationAllocationLimit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryControllerTest_OldGenerationAllocationLimit_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryControllerTest_OldGenerationAllocationLimit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryControllerTest_OldGenerationAllocationLimit_Test_vtable {
        destroy: MemoryControllerTest_OldGenerationAllocationLimit_Test::dtor,
        delete: |p0| unsafe {
            MemoryControllerTest_OldGenerationAllocationLimit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryControllerTest_OldGenerationAllocationLimit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryControllerTest_OldGenerationAllocationLimit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MemoryControllerTest_OldGenerationAllocationLimit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let old_gen_size = (128 * MB) as usize;
        let max_old_generation_size = (512 * MB) as usize;
        let gc_speed: f64 = 1e02;
        let mutator_speed: f64 = 1.0;
        let new_space_capacity = (16 * MB) as usize;
        let mut factor = MemoryController::<V8HeapTrait>::internal_GrowingFactor_Isolate_ptr_usize_usize_optional_f64_f64_HeapGr_73963(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), Heap::physical_memory(heap), max_old_generation_size, __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(gc_speed), mutator_speed, heap_growing_mode::kDefault);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(&raw mut gtest_ar, c"static_cast<size_t>(old_gen_size * factor + new_space_capacity)".as_ptr(), c"V8HeapTrait::BoundAllocationLimit( old_gen_size, old_gen_size * factor, 0u, max_old_generation_size, new_space_capacity)".as_ptr(), &rt::f64_to_usize(old_gen_size as f64 * factor + new_space_capacity as f64), &V8HeapTrait::BoundAllocationLimit(old_gen_size, rt::f64_to_usize(old_gen_size as f64 * factor), 0, max_old_generation_size, new_space_capacity));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        factor = BaseControllerTrait::kMinGrowingFactor;
        let min_old_generation_size: usize = 2usize.wrapping_mul(rt::f64_to_usize(old_gen_size as f64 * factor));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(&raw mut gtest_ar, c"min_old_generation_size".as_ptr(), c"V8HeapTrait::BoundAllocationLimit( old_gen_size, old_gen_size * factor, min_old_generation_size, max_old_generation_size, new_space_capacity)".as_ptr(), &raw const min_old_generation_size, &V8HeapTrait::BoundAllocationLimit(old_gen_size, rt::f64_to_usize(old_gen_size as f64 * factor), min_old_generation_size, max_old_generation_size, new_space_capacity));
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static MemoryControllerTest_OldGenerationAllocationLimit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryControllerTest_OldGenerationAllocationLimit_Test_test_info_() {
    *MemoryControllerTest_OldGenerationAllocationLimit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e16b);
        string::ctor_0(t_1.p(), c"MemoryControllerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OldGenerationAllocationLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/heap-controller-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_e16b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryControllerTest_OldGenerationAllocationLimit_Test>>(
                    TestFactoryImpl::<MemoryControllerTest_OldGenerationAllocationLimit_Test>::internal_new_118a8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryControllerTest_OldGenerationAllocationLimit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
