// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-controller-unittest.cc

use std::ptr;
use crate::include::v8_internal::MB;
use crate::lib::memory::{
    UniquePtrMemoryControllerTestHeapGrowingFactorTest, UniquePtrMemoryControllerTestMaxHeapGrowingFactorTest,
    UniquePtrMemoryControllerTestOldGenerationAllocationLimitTest, allocator, make_unique,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::src::common::globals::HeapGrowingMode;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_controller::{BaseControllerTrait, MemoryController, V8HeapTrait};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_double_eq_2, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn round(x: f64) -> f64 {
    // Round to three digits.
    rt::math::floor(x * 1e03 + 0.5) / 1e03
}

pub unsafe fn check_equal_rounded(mut expected: f64, mut actual: f64) {
    expected = round(expected);
    actual = round(actual);
    expect_double_eq_2!(
        expected,
        actual,
        c"expected",
        c"actual",
        c"../../test/unittests/heap/heap-controller-unittest.cc",
        32
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestHeapGrowingFactorTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MemoryControllerTestHeapGrowingFactorTest, base: InternalTestWithIsolate);

impl MemoryControllerTestHeapGrowingFactorTest {
    pub unsafe fn test_body(&self) {
        check_equal_rounded(
            BaseControllerTrait::MAX_GROWING_FACTOR,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(34), 1.0, 4.0),
        );
        check_equal_rounded(
            3.553,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(45), 1.0, 4.0),
        );
        check_equal_rounded(
            2.830,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(50), 1.0, 4.0),
        );
        check_equal_rounded(
            1.478,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(100), 1.0, 4.0),
        );
        check_equal_rounded(
            1.193,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(200), 1.0, 4.0),
        );
        check_equal_rounded(
            1.121,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(300), 1.0, 4.0),
        );
        check_equal_rounded(
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(300), 1.0, 4.0),
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(600), 2.0, 4.0),
        );
        check_equal_rounded(
            BaseControllerTrait::MIN_GROWING_FACTOR,
            MemoryController::<V8HeapTrait>::dynamic_growing_factor(optional_2::<f64>::from_value_i32(400), 1.0, 4.0),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryControllerTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeapGrowingFactor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), 41), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryControllerTestHeapGrowingFactorTest>(TestFactoryImpl::<MemoryControllerTestHeapGrowingFactorTest>::new_memory_controller_test_heap_growing_factor_test())).0).release().cast())
    };
}

impl MemoryControllerTestHeapGrowingFactorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_CONTROLLER_TEST_HEAP_GROWING_FACTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryControllerTestHeapGrowingFactorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestMaxHeapGrowingFactorTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MemoryControllerTestMaxHeapGrowingFactorTest, base: InternalTestWithIsolate);

impl MemoryControllerTestMaxHeapGrowingFactorTest {
    pub unsafe fn test_body(&self) {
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

pub static MEMORY_CONTROLLER_TEST_MAX_HEAP_GROWING_FACTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_controller_test_max_heap_growing_factor_test_test_info() {
    *MEMORY_CONTROLLER_TEST_MAX_HEAP_GROWING_FACTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryControllerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MaxHeapGrowingFactor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), 55), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryControllerTestMaxHeapGrowingFactorTest>(TestFactoryImpl::<MemoryControllerTestMaxHeapGrowingFactorTest>::new_memory_controller_test_max_heap_growing_factor_test())).0).release().cast())
    };
}

impl MemoryControllerTestMaxHeapGrowingFactorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_CONTROLLER_TEST_MAX_HEAP_GROWING_FACTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryControllerTestMaxHeapGrowingFactorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryControllerTestOldGenerationAllocationLimitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MemoryControllerTestOldGenerationAllocationLimitTest, base: InternalTestWithIsolate);

impl MemoryControllerTestOldGenerationAllocationLimitTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let old_gen_size = (128 * MB) as usize;
        let max_old_generation_size = (512 * MB) as usize;
        let gc_speed: f64 = 1e02;
        let mutator_speed: f64 = 1.0;
        let new_space_capacity = (16 * MB) as usize;
        let mut factor = MemoryController::<V8HeapTrait>::growing_factor(
            TestWithIsolate::i_isolate(self),
            heap.physical_memory(),
            max_old_generation_size,
            optional_2::from_value_2(gc_speed),
            mutator_speed,
            HeapGrowingMode::Default,
        );
        expect_eq!(Ptr::to(&mut rt::f64_to_usize(old_gen_size as f64 * factor + new_space_capacity as f64)), Ptr::to(&mut V8HeapTrait::bound_allocation_limit(old_gen_size, rt::f64_to_usize(old_gen_size as f64 * factor), 0, max_old_generation_size, new_space_capacity)), usize, usize, c"static_cast<size_t>(old_gen_size * factor + new_space_capacity)", c"V8HeapTrait::BoundAllocationLimit( old_gen_size, old_gen_size * factor, 0u, max_old_generation_size, new_space_capacity)", c"../../test/unittests/heap/heap-controller-unittest.cc", 89);
        factor = BaseControllerTrait::MIN_GROWING_FACTOR;
        let min_old_generation_size: usize = 2usize.wrapping_mul(rt::f64_to_usize(old_gen_size as f64 * factor));
        expect_eq_2!(min_old_generation_size.p(), Ptr::to(&mut V8HeapTrait::bound_allocation_limit(old_gen_size, rt::f64_to_usize(old_gen_size as f64 * factor), min_old_generation_size, max_old_generation_size, new_space_capacity)), usize, usize, c"min_old_generation_size", c"V8HeapTrait::BoundAllocationLimit( old_gen_size, old_gen_size * factor, min_old_generation_size, max_old_generation_size, new_space_capacity)", c"../../test/unittests/heap/heap-controller-unittest.cc", 97);
    }
}

pub static MEMORY_CONTROLLER_TEST_OLD_GENERATION_ALLOCATION_LIMIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_controller_test_old_generation_allocation_limit_test_test_info() {
    *MEMORY_CONTROLLER_TEST_OLD_GENERATION_ALLOCATION_LIMIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryControllerTest".p(), rt::zeroed!(allocator<i8>))).0), c"OldGenerationAllocationLimit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 74)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), 74), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/heap-controller-unittest.cc".p(), 74), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryControllerTestOldGenerationAllocationLimitTest>(TestFactoryImpl::<MemoryControllerTestOldGenerationAllocationLimitTest>::new_memory_controller_test_old_generation_allocation_limit_test())).0).release().cast())
    };
}

impl MemoryControllerTestOldGenerationAllocationLimitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_CONTROLLER_TEST_OLD_GENERATION_ALLOCATION_LIMIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryControllerTestOldGenerationAllocationLimitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
