// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/region-allocator-unittest.cc

use std::ptr;
use crate::include::v8_internal::{KB, MB};
use crate::lib::memory::{
    UniquePtrRegionAllocatorTestAllocatRegionWithGrowingHintTest, UniquePtrRegionAllocatorTestAllocateBigRegionsTest,
    UniquePtrRegionAllocatorTestAllocateExcludedTest, UniquePtrRegionAllocatorTestAllocateRegionRandomTest,
    UniquePtrRegionAllocatorTestFindRegionTest, UniquePtrRegionAllocatorTestFragmentationTest,
    UniquePtrRegionAllocatorTestFreeRegionReportsMergedFreeRegionTest,
    UniquePtrRegionAllocatorTestGetLargestFreeRegionSizeTest, UniquePtrRegionAllocatorTestInvalidAllocationSizesTest,
    UniquePtrRegionAllocatorTestInvalidTrimAndGrowTest,
    UniquePtrRegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest,
    UniquePtrRegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest,
    UniquePtrRegionAllocatorTestSimpleAllocateAlignedRegionTest,
    UniquePtrRegionAllocatorTestSimpleAllocateRegionAtTest, UniquePtrRegionAllocatorTestSimpleAllocateRegionTest,
    UniquePtrRegionAllocatorTestTrimRegionTest, UniquePtrRegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest,
    UniquePtrRegionAllocatorTestTryGrowRegionTest, allocator, make_unique,
};
use crate::lib::set::SetUsizeAllocator;
use crate::lib::string::string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{check, check_eq, check_eq_3, check_eq_6, check_le, check_lt, cmp_eq_impl_2, v8_fatal};
use crate::src::base::macros::{arraysize, is_aligned, round_down_usize};
use crate::src::base::region_allocator::{AllocationStrategy, RegionAllocator, RegionState};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::base::logging::cmp_eq_impl_lhs_address_region;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_region_allocator_region;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_GTEST_RANDOM_SEED, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestSimpleAllocateRegionAtTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestSimpleAllocateRegionAtTest, base: Test);

impl RegionAllocatorTestSimpleAllocateRegionAtTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 16;
        let size = page_size * page_count;
        let begin = page_size * 153;
        let end = begin + size;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the whole region.
        let mut address = begin;
        while address < end {
            check_eq!(ra.free_size(), end - address, c"ra.free_size() == kEnd - address");
            check!(
                ra.allocate_region_at(address, page_size, RegionState::Allocated),
                c"ra.AllocateRegionAt(address, kPageSize)"
            );
            address += page_size;
        }
        // No free regions left, the allocation should fail.
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
        check_eq_6!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure"
        );
        // Free one region and then the allocation should succeed.
        check_eq!(ra.free_region(begin, Ptr::null()), page_size, c"ra.FreeRegion(kBegin) == kPageSize");
        check_eq!(ra.free_size(), page_size, c"ra.free_size() == kPageSize");
        check!(
            ra.allocate_region_at(begin, page_size, RegionState::Allocated),
            c"ra.AllocateRegionAt(kBegin, kPageSize)"
        );
        // Free all the pages.
        let mut address = begin;
        while address < end {
            check_eq!(ra.free_region(address, Ptr::null()), page_size, c"ra.FreeRegion(address) == kPageSize");
            address += page_size;
        }
        // Check that the whole region is free and can be fully allocated.
        check_eq!(ra.free_size(), size, c"ra.free_size() == kSize");
        check_eq!(ra.allocate_region(size, AllocationStrategy::FirstFit), begin, c"ra.AllocateRegion(kSize) == kBegin");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleAllocateRegionAt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 20)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 20), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 20), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestSimpleAllocateRegionAtTest>(TestFactoryImpl::<RegionAllocatorTestSimpleAllocateRegionAtTest>::new_region_allocator_test_simple_allocate_region_at_test())).0).release().cast())
    };
}

impl RegionAllocatorTestSimpleAllocateRegionAtTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_REGION_AT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestSimpleAllocateRegionAtTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionAtTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionAtTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionAtTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionAtTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionAtTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionAtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_REGION_AT_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestSimpleAllocateRegionAtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestSimpleAllocateRegionAtTestVtable {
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
pub struct RegionAllocatorTestSimpleAllocateRegionTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestSimpleAllocateRegionTest, base: Test);

impl RegionAllocatorTestSimpleAllocateRegionTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 16;
        let size = page_size * page_count;
        let begin = page_size * 153;
        let end = begin + size;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the whole region.
        for i in 0..page_count {
            check_eq!(ra.free_size(), size - page_size * i, c"ra.free_size() == kSize - kPageSize * i");
            let mut address = ra.allocate_region(page_size, AllocationStrategy::FirstFit);
            let _cmp = address != RegionAllocator::ALLOCATION_FAILURE;
            rt::check!(_cmp, v8_fatal, c"address != RegionAllocator::kAllocationFailure");
            check_eq!(address, begin + page_size * i, c"address == kBegin + kPageSize * i");
        }
        // No free regions left, the allocation should fail.
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
        check_eq_6!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure"
        );
        // Try to free one page and ensure that we are able to allocate it again.
        let mut address = begin;
        while address < end {
            check_eq!(ra.free_region(address, Ptr::null()), page_size, c"ra.FreeRegion(address) == kPageSize");
            check_eq!(
                ra.allocate_region(page_size, AllocationStrategy::FirstFit),
                address,
                c"ra.AllocateRegion(kPageSize) == address"
            );
            address += page_size;
        }
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
    }
}

pub static REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_simple_allocate_region_test_test_info() {
    *REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleAllocateRegion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 54), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestSimpleAllocateRegionTest>(TestFactoryImpl::<RegionAllocatorTestSimpleAllocateRegionTest>::new_region_allocator_test_simple_allocate_region_test())).0).release().cast())
    };
}

impl RegionAllocatorTestSimpleAllocateRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestSimpleAllocateRegionTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestSimpleAllocateRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestSimpleAllocateRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestSimpleAllocateRegionTestVtable {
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
pub struct RegionAllocatorTestSimpleAllocateAlignedRegionTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestSimpleAllocateAlignedRegionTest, base: Test);

impl RegionAllocatorTestSimpleAllocateAlignedRegionTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 16;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate regions with different alignments and verify that they are
        // correctly aligned.
        for alignment in rt::values_in(TEST_BODY_ALIGNMENTS.p()) {
            let address = ra.allocate_aligned_region(page_size, alignment);
            let _cmp = address != RegionAllocator::ALLOCATION_FAILURE;
            rt::check!(_cmp, v8_fatal, c"address != RegionAllocator::kAllocationFailure");
            check!(is_aligned(address, alignment), c"IsAligned(address, alignment)");
        }
        check_eq!(ra.free_size(), 8 * page_size, c"ra.free_size() == 8 * kPageSize");
    }
}

pub static REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_ALIGNED_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_simple_allocate_aligned_region_test_test_info() {
    *REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_ALIGNED_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleAllocateAlignedRegion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 83)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 83), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 83), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestSimpleAllocateAlignedRegionTest>(TestFactoryImpl::<RegionAllocatorTestSimpleAllocateAlignedRegionTest>::new_region_allocator_test_simple_allocate_aligned_region_test())).0).release().cast())
    };
}

/// Allocate regions with different alignments and verify that they are
/// correctly aligned.
pub static TEST_BODY_ALIGNMENTS: rt::Const<[usize; 8]> =
    rt::Const::new([4096, 32768, 4096, 16384, 8192, 8192, 16384, 8192]);

impl RegionAllocatorTestSimpleAllocateAlignedRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_ALIGNED_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestSimpleAllocateAlignedRegionTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestSimpleAllocateAlignedRegionTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestSimpleAllocateAlignedRegionTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestSimpleAllocateAlignedRegionTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestSimpleAllocateAlignedRegionTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestSimpleAllocateAlignedRegionTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestSimpleAllocateAlignedRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_SIMPLE_ALLOCATE_ALIGNED_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestSimpleAllocateAlignedRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestSimpleAllocateAlignedRegionTestVtable {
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
pub struct RegionAllocatorTestAllocateRegionRandomTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestAllocateRegionRandomTest, base: Test);

impl RegionAllocatorTestAllocateRegionRandomTest {
    pub unsafe fn test_body(&self) {
        let page_size = (8 * KB) as usize;
        let page_count_log: usize = 16;
        let page_count: usize = 1 << page_count_log;
        let size = page_size * page_count;
        let begin = (153 * MB) as usize;
        let end = begin + size;
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize));
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        rt::object!(allocated_pages = SetUsizeAllocator::construct());
        // The page addresses must be randomized this number of allocated pages.
        let randomization_limit = ra.max_load_for_randomization / page_size;
        check_lt!(randomization_limit, page_count, c"kRandomizationLimit < kPageCount");
        let mut last_address = begin;
        let mut saw_randomized_pages = false;
        for i in 0..page_count {
            let address = ra.allocate_region_random_number_generator(rng, page_size);
            let _cmp = address != RegionAllocator::ALLOCATION_FAILURE;
            rt::check!(_cmp, v8_fatal, c"address != RegionAllocator::kAllocationFailure");
            check!(is_aligned(address, page_size), c"IsAligned(address, kPageSize)");
            check_le!(begin, address, c"kBegin <= address");
            check_lt!(address, end, c"address < kEnd");
            let _cmp = cmp_eq_impl_2(allocated_pages.find_mut(address.p()), allocated_pages.end_mut());
            rt::check!(_cmp, v8_fatal, c"allocated_pages.find(address) == allocated_pages.end()");
            allocated_pages.insert_copy_2(address.p());
            saw_randomized_pages |= address < last_address;
            last_address = address;
            if i == randomization_limit {
                // We must evidence allocation randomization till this point.
                // The rest of the allocations may still be randomized depending on
                // the free ranges distribution, however it is not guaranteed.
                check!(saw_randomized_pages, c"saw_randomized_pages");
            }
        }
        // No free regions left, the allocation should fail.
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
        check_eq_6!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure"
        );
    }
}

pub static REGION_ALLOCATOR_TEST_ALLOCATE_REGION_RANDOM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_allocate_region_random_test_test_info() {
    *REGION_ALLOCATOR_TEST_ALLOCATE_REGION_RANDOM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateRegionRandom".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 104), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestAllocateRegionRandomTest>(TestFactoryImpl::<RegionAllocatorTestAllocateRegionRandomTest>::new_region_allocator_test_allocate_region_random_test())).0).release().cast())
    };
}

impl RegionAllocatorTestAllocateRegionRandomTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_ALLOCATE_REGION_RANDOM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestAllocateRegionRandomTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestAllocateRegionRandomTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestAllocateRegionRandomTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestAllocateRegionRandomTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestAllocateRegionRandomTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestAllocateRegionRandomTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestAllocateRegionRandomTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_ALLOCATE_REGION_RANDOM_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestAllocateRegionRandomTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestAllocateRegionRandomTestVtable {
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
pub struct RegionAllocatorTestAllocateBigRegionsTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestAllocateBigRegionsTest, base: Test);

impl RegionAllocatorTestAllocateBigRegionsTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count_log: usize = 10;
        let page_count: usize = (1usize << page_count_log).wrapping_sub(1);
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the whole region.
        for i in 0..page_count_log {
            let address = ra.allocate_region(page_size.wrapping_mul(1 << i), AllocationStrategy::FirstFit);
            let _cmp = address != RegionAllocator::ALLOCATION_FAILURE;
            rt::check!(_cmp, v8_fatal, c"address != RegionAllocator::kAllocationFailure");
            check_eq!(
                address,
                begin.wrapping_add(page_size.wrapping_mul((1usize << i).wrapping_sub(1))),
                c"address == kBegin + kPageSize * ((size_t{1} << i) - 1)"
            );
        }
        // No free regions left, the allocation should fail.
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
        check_eq_6!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure"
        );
        // Try to free one page and ensure that we are able to allocate it again.
        for i in 0..page_count_log {
            let size_2 = page_size.wrapping_mul(1 << i);
            let address = begin.wrapping_add(page_size.wrapping_mul((1usize << i).wrapping_sub(1)));
            check_eq!(ra.free_region(address, Ptr::null()), size_2, c"ra.FreeRegion(address) == size");
            check_eq!(
                ra.allocate_region(size_2, AllocationStrategy::FirstFit),
                address,
                c"ra.AllocateRegion(size) == address"
            );
        }
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
    }
}

pub static REGION_ALLOCATOR_TEST_ALLOCATE_BIG_REGIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_allocate_big_regions_test_test_info() {
    *REGION_ALLOCATOR_TEST_ALLOCATE_BIG_REGIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateBigRegions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 148)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 148), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 148), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestAllocateBigRegionsTest>(TestFactoryImpl::<RegionAllocatorTestAllocateBigRegionsTest>::new_region_allocator_test_allocate_big_regions_test())).0).release().cast())
    };
}

impl RegionAllocatorTestAllocateBigRegionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_ALLOCATE_BIG_REGIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestAllocateBigRegionsTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestAllocateBigRegionsTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestAllocateBigRegionsTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestAllocateBigRegionsTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestAllocateBigRegionsTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestAllocateBigRegionsTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestAllocateBigRegionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_ALLOCATE_BIG_REGIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestAllocateBigRegionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestAllocateBigRegionsTestVtable {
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
pub struct RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest, base: Test);

impl RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count_log: usize = 10;
        let page_count: usize = 1 << page_count_log;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the whole region using the following page size pattern:
        // |0|1|22|3333|...
        check_eq!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            begin,
            c"ra.AllocateRegion(kPageSize) == kBegin"
        );
        for i in 0..page_count_log {
            let address = ra.allocate_region(page_size.wrapping_mul(1 << i), AllocationStrategy::FirstFit);
            let _cmp = address != RegionAllocator::ALLOCATION_FAILURE;
            rt::check!(_cmp, v8_fatal, c"address != RegionAllocator::kAllocationFailure");
            check_eq!(
                address,
                begin.wrapping_add(page_size.wrapping_mul(1 << i)),
                c"address == kBegin + kPageSize * (size_t{1} << i)"
            );
        }
        // No free regions left, the allocation should fail.
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
        check_eq_6!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure"
        );
        // Try to free two coalescing regions and ensure the new page of bigger size
        // can be allocated.
        let mut current_size = page_size;
        for _ in 0..page_count_log {
            check_eq!(ra.free_region(begin, Ptr::null()), current_size, c"ra.FreeRegion(kBegin) == current_size");
            check_eq!(
                ra.free_region(begin.wrapping_add(current_size), Ptr::null()),
                current_size,
                c"ra.FreeRegion(kBegin + current_size) == current_size"
            );
            current_size = current_size.wrapping_add(current_size);
            check_eq!(
                ra.allocate_region(current_size, AllocationStrategy::FirstFit),
                begin,
                c"ra.AllocateRegion(current_size) == kBegin"
            );
        }
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
    }
}

pub static REGION_ALLOCATOR_TEST_MERGE_LEFT_TO_RIGHT_COALECSING_REGIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_merge_left_to_right_coalecsing_regions_test_test_info() {
    *REGION_ALLOCATOR_TEST_MERGE_LEFT_TO_RIGHT_COALECSING_REGIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeLeftToRightCoalecsingRegions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 178), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest>(TestFactoryImpl::<RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest>::new_region_allocator_test_merge_left_to_right_coalecsing_regions_test())).0).release().cast())
    };
}

impl RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_MERGE_LEFT_TO_RIGHT_COALECSING_REGIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest),
    pub setup:
        unsafe fn(*mut RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_MERGE_LEFT_TO_RIGHT_COALECSING_REGIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestMergeLeftToRightCoalecsingRegionsTestVtable {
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
pub struct RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest, base: Test);

impl RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize));
        let page_size = (4 * KB) as usize;
        let page_count_log: usize = 10;
        let page_count: usize = 1 << page_count_log;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the whole region.
        for i in 0..page_count {
            let address = ra.allocate_region(page_size, AllocationStrategy::FirstFit);
            let _cmp = address != RegionAllocator::ALLOCATION_FAILURE;
            rt::check!(_cmp, v8_fatal, c"address != RegionAllocator::kAllocationFailure");
            check_eq!(address, begin + page_size * i, c"address == kBegin + kPageSize * i");
        }
        // No free regions left, the allocation should fail.
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
        check_eq_6!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure"
        );
        // Free pages with even indices left-to-right.
        let mut i: usize = 0;
        while i < page_count {
            let address = begin + page_size * i;
            check_eq!(ra.free_region(address, Ptr::null()), page_size, c"ra.FreeRegion(address) == kPageSize");
            i += 2;
        }
        // Free pages with odd indices right-to-left.
        let mut i: usize = 1;
        while i < page_count {
            let address = begin + page_size * (page_count - i);
            check_eq!(ra.free_region(address, Ptr::null()), page_size, c"ra.FreeRegion(address) == kPageSize");
            // Now we should be able to allocate a double-sized page.
            check_eq!(
                ra.allocate_region(page_size * 2, AllocationStrategy::FirstFit),
                address - page_size,
                c"ra.AllocateRegion(kPageSize * 2) == address - kPageSize"
            );
            // .. but there's a window for only one such page.
            check_eq_6!(
                ra.allocate_region(page_size * 2, AllocationStrategy::FirstFit),
                c"ra.AllocateRegion(kPageSize * 2) == RegionAllocator::kAllocationFailure"
            );
            i += 2;
        }
        // Free all the double-sized pages.
        let mut i: usize = 0;
        while i < page_count {
            let address = begin + page_size * i;
            check_eq!(ra.free_region(address, Ptr::null()), page_size * 2, c"ra.FreeRegion(address) == kPageSize * 2");
            i += 2;
        }
        // Check that the whole region is free and can be fully allocated.
        check_eq!(ra.free_size(), size, c"ra.free_size() == kSize");
        check_eq!(ra.allocate_region(size, AllocationStrategy::FirstFit), begin, c"ra.AllocateRegion(kSize) == kBegin");
    }
}

pub static REGION_ALLOCATOR_TEST_MERGE_RIGHT_TO_LEFT_COALECSING_REGIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_merge_right_to_left_coalecsing_regions_test_test_info() {
    *REGION_ALLOCATOR_TEST_MERGE_RIGHT_TO_LEFT_COALECSING_REGIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeRightToLeftCoalecsingRegions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 212)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 212), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 212), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest>(TestFactoryImpl::<RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest>::new_region_allocator_test_merge_right_to_left_coalecsing_regions_test())).0).release().cast())
    };
}

impl RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_MERGE_RIGHT_TO_LEFT_COALECSING_REGIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest),
    pub setup:
        unsafe fn(*mut RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_MERGE_RIGHT_TO_LEFT_COALECSING_REGIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestMergeRightToLeftCoalecsingRegionsTestVtable {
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
pub struct RegionAllocatorTestFragmentationTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestFragmentationTest, base: Test);

impl RegionAllocatorTestFragmentationTest {
    pub unsafe fn test_body(&self) {
        let page_size = (64 * KB) as usize;
        let page_count: usize = 9;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the whole region.
        for i in 0..page_count {
            let address = ra.allocate_region(page_size, AllocationStrategy::FirstFit);
            let _cmp = address != RegionAllocator::ALLOCATION_FAILURE;
            rt::check!(_cmp, v8_fatal, c"address != RegionAllocator::kAllocationFailure");
            check_eq!(address, begin + page_size * i, c"address == kBegin + kPageSize * i");
        }
        // No free regions left, the allocation should fail.
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
        check_eq_6!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure"
        );
        // Free pages in the following order and check the freed size.
        // .........
        let mut testcase: [RegionAllocatorTestFragmentationTestTestBodyStruct; 9] = [
            /* x........ */
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 0, expected_page_count: 9 },
            /* x.x...... */
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 2, expected_page_count: 9 },
            /* x.x.x.... */
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 4, expected_page_count: 9 },
            /* x.x.x.x.. */
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 6, expected_page_count: 9 },
            /* x.x.x.x.x */
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 8, expected_page_count: 9 },
            /* xxx.x.x.x */
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 1, expected_page_count: 7 },
            /* xxx.x.xxx */
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 7, expected_page_count: 5 },
            /* xxxxx.xxx */
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 3, expected_page_count: 3 },
            RegionAllocatorTestFragmentationTestTestBodyStruct { page_index_to_free: 5, expected_page_count: 1 },
        ]; // xxxxxxxxx
        check_eq!(page_count, arraysize!(testcase), c"kPageCount == (sizeof(ArraySizeHelper(testcase)))");
        check_eq!(ra.all_regions.size(), page_count, c"ra.all_regions_.size() == kPageCount");
        for i in 0..page_count {
            let address = begin.wrapping_add(page_size.wrapping_mul(
                testcase.p().cast::<RegionAllocatorTestFragmentationTestTestBodyStruct>().add(i).page_index_to_free,
            ));
            check_eq!(ra.free_region(address, Ptr::null()), page_size, c"ra.FreeRegion(address) == kPageSize");
            check_eq!(
                ra.all_regions.size(),
                testcase.p().cast::<RegionAllocatorTestFragmentationTestTestBodyStruct>().add(i).expected_page_count,
                c"ra.all_regions_.size() == testcase[i].expected_page_count"
            );
        }
        // Check that the whole region is free and can be fully allocated.
        check_eq!(ra.free_size(), size, c"ra.free_size() == kSize");
        check_eq!(ra.allocate_region(size, AllocationStrategy::FirstFit), begin, c"ra.AllocateRegion(kSize) == kBegin");
    }
}

pub static REGION_ALLOCATOR_TEST_FRAGMENTATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_fragmentation_test_test_info() {
    *REGION_ALLOCATOR_TEST_FRAGMENTATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"Fragmentation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 261), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestFragmentationTest>(TestFactoryImpl::<RegionAllocatorTestFragmentationTest>::new_region_allocator_test_fragmentation_test())).0).release().cast())
    };
}

/// Free pages in the following order and check the freed size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestFragmentationTestTestBodyStruct {
    pub page_index_to_free: usize,
    pub expected_page_count: usize,
}

impl RegionAllocatorTestFragmentationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_FRAGMENTATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestFragmentationTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestFragmentationTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestFragmentationTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestFragmentationTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestFragmentationTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestFragmentationTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestFragmentationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_FRAGMENTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestFragmentationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestFragmentationTestVtable {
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
pub struct RegionAllocatorTestFindRegionTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestFindRegionTest, base: Test);

impl RegionAllocatorTestFindRegionTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 16;
        let size = page_size * page_count;
        let begin = page_size * 153;
        let end = begin + size;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the whole region.
        let mut address = begin;
        while address < end {
            check_eq!(ra.free_size(), end - address, c"ra.free_size() == kEnd - address");
            check!(
                ra.allocate_region_at(address, page_size, RegionState::Allocated),
                c"ra.AllocateRegionAt(address, kPageSize)"
            );
            address += page_size;
        }
        // No free regions left, the allocation should fail.
        check_eq_3!(ra.free_size(), 0, c"ra.free_size() == 0");
        check_eq_6!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure"
        );
        // The out-of region requests must return end iterator.
        let _cmp = cmp_eq_impl_2(ra.find_region(begin - 1), ra.all_regions.end_mut());
        rt::check!(_cmp, v8_fatal, c"ra.FindRegion(kBegin - 1) == ra.all_regions_.end()");
        let _cmp = cmp_eq_impl_2(ra.find_region(begin - page_size), ra.all_regions.end_mut());
        rt::check!(_cmp, v8_fatal, c"ra.FindRegion(kBegin - kPageSize) == ra.all_regions_.end()");
        let _cmp = cmp_eq_impl_2(ra.find_region(begin / 2), ra.all_regions.end_mut());
        rt::check!(_cmp, v8_fatal, c"ra.FindRegion(kBegin / 2) == ra.all_regions_.end()");
        let _cmp = cmp_eq_impl_2(ra.find_region(end), ra.all_regions.end_mut());
        rt::check!(_cmp, v8_fatal, c"ra.FindRegion(kEnd) == ra.all_regions_.end()");
        let _cmp = cmp_eq_impl_2(ra.find_region(end + page_size), ra.all_regions.end_mut());
        rt::check!(_cmp, v8_fatal, c"ra.FindRegion(kEnd + kPageSize) == ra.all_regions_.end()");
        let _cmp = cmp_eq_impl_2(ra.find_region(end * 2), ra.all_regions.end_mut());
        rt::check!(_cmp, v8_fatal, c"ra.FindRegion(kEnd * 2) == ra.all_regions_.end()");
        let mut address = begin;
        while address < end {
            let region_iter = ra.find_region(address);
            let _cmp = cmp_ne_impl_region_allocator_region(region_iter, ra.all_regions.end_mut());
            rt::check!(_cmp, v8_fatal, c"region_iter != ra.all_regions_.end()");
            let region = *region_iter.deref();
            let region_start = round_down_usize(address, page_size as isize);
            check_eq!(region.begin(), region_start, c"region->begin() == region_start");
            check_le!(region.begin(), address, c"region->begin() <= address");
            check_lt!(address, region.end(), c"address < region->end()");
            address += page_size / 4;
        }
    }
}

pub static REGION_ALLOCATOR_TEST_FIND_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_find_region_test_test_info() {
    *REGION_ALLOCATOR_TEST_FIND_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FindRegion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/region-allocator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    308,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/region-allocator-unittest.cc".p(),
                308,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/region-allocator-unittest.cc".p(),
                308,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestFindRegionTest>(
                    TestFactoryImpl::<RegionAllocatorTestFindRegionTest>::new_region_allocator_test_find_region_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegionAllocatorTestFindRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_FIND_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestFindRegionTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestFindRegionTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestFindRegionTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestFindRegionTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestFindRegionTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestFindRegionTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestFindRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_FIND_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestFindRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestFindRegionTestVtable {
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
pub struct RegionAllocatorTestTrimRegionTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestTrimRegionTest, base: Test);

impl RegionAllocatorTestTrimRegionTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 64;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        let address = begin + 13 * page_size;
        let mut size_2: usize = 37 * page_size;
        let mut free_size = size.wrapping_sub(size_2);
        check!(ra.allocate_region_at(address, size_2, RegionState::Allocated), c"ra.AllocateRegionAt(address, size)");
        let mut trim_size = page_size;
        loop {
            check_eq!(ra.check_region(address), size_2, c"ra.CheckRegion(address) == size");
            check_eq!(ra.free_size(), free_size, c"ra.free_size() == free_size");
            trim_size = size_2.min(trim_size);
            size_2 = size_2.wrapping_sub(trim_size);
            free_size = free_size.wrapping_add(trim_size);
            check_eq!(
                ra.trim_region(address, size_2, Ptr::null()),
                trim_size,
                c"ra.TrimRegion(address, size) == trim_size"
            );
            trim_size = trim_size.wrapping_mul(2);
            if size_2 == 0 {
                break;
            }
        }
        // Check that the whole region is free and can be fully allocated.
        check_eq!(ra.free_size(), size, c"ra.free_size() == kSize");
        check_eq!(ra.allocate_region(size, AllocationStrategy::FirstFit), begin, c"ra.AllocateRegion(kSize) == kBegin");
    }
}

pub static REGION_ALLOCATOR_TEST_TRIM_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_trim_region_test_test_info() {
    *REGION_ALLOCATOR_TEST_TRIM_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TrimRegion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/region-allocator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    347,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/region-allocator-unittest.cc".p(),
                347,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/region-allocator-unittest.cc".p(),
                347,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestTrimRegionTest>(
                    TestFactoryImpl::<RegionAllocatorTestTrimRegionTest>::new_region_allocator_test_trim_region_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegionAllocatorTestTrimRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_TRIM_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestTrimRegionTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestTrimRegionTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestTrimRegionTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestTrimRegionTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestTrimRegionTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestTrimRegionTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestTrimRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_TRIM_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestTrimRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestTrimRegionTestVtable {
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
pub struct RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest, base: Test);

impl RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 8;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the whole region page by page.
        for i in 0..page_count {
            check_eq!(
                ra.allocate_region(page_size, AllocationStrategy::FirstFit),
                begin + page_size * i,
                c"ra.AllocateRegion(kPageSize) == kBegin + kPageSize * i"
            );
        }
        // A freed page with allocated neighbours is a free region of its own.
        let mut free_region = AddressRegion::new();
        check_eq!(
            ra.free_region(begin + 3 * page_size, free_region.p()),
            page_size,
            c"ra.FreeRegion(kBegin + 3 * kPageSize, &free_region) == kPageSize"
        );
        let _cmp =
            cmp_eq_impl_lhs_address_region(free_region, AddressRegion::with_address(begin + 3 * page_size, page_size));
        rt::check!(_cmp, v8_fatal, c"free_region == AddressRegion(kBegin + 3 * kPageSize, kPageSize)");
        // Freeing its neighbours merges them into it, on either side.
        check_eq!(
            ra.free_region(begin + 4 * page_size, free_region.p()),
            page_size,
            c"ra.FreeRegion(kBegin + 4 * kPageSize, &free_region) == kPageSize"
        );
        let _cmp = cmp_eq_impl_lhs_address_region(
            free_region,
            AddressRegion::with_address(begin + 3 * page_size, 2 * page_size),
        );
        rt::check!(_cmp, v8_fatal, c"free_region == AddressRegion(kBegin + 3 * kPageSize, 2 * kPageSize)");
        check_eq!(
            ra.free_region(begin + 2 * page_size, free_region.p()),
            page_size,
            c"ra.FreeRegion(kBegin + 2 * kPageSize, &free_region) == kPageSize"
        );
        let _cmp = cmp_eq_impl_lhs_address_region(
            free_region,
            AddressRegion::with_address(begin + 2 * page_size, 3 * page_size),
        );
        rt::check!(_cmp, v8_fatal, c"free_region == AddressRegion(kBegin + 2 * kPageSize, 3 * kPageSize)");
        // Freeing the page between two free regions merges all three.
        check_eq!(
            ra.free_region(begin + 6 * page_size, free_region.p()),
            page_size,
            c"ra.FreeRegion(kBegin + 6 * kPageSize, &free_region) == kPageSize"
        );
        let _cmp =
            cmp_eq_impl_lhs_address_region(free_region, AddressRegion::with_address(begin + 6 * page_size, page_size));
        rt::check!(_cmp, v8_fatal, c"free_region == AddressRegion(kBegin + 6 * kPageSize, kPageSize)");
        check_eq!(
            ra.free_region(begin + 5 * page_size, free_region.p()),
            page_size,
            c"ra.FreeRegion(kBegin + 5 * kPageSize, &free_region) == kPageSize"
        );
        let _cmp = cmp_eq_impl_lhs_address_region(
            free_region,
            AddressRegion::with_address(begin + 2 * page_size, 5 * page_size),
        );
        rt::check!(_cmp, v8_fatal, c"free_region == AddressRegion(kBegin + 2 * kPageSize, 5 * kPageSize)");
        // Nothing to free: the out parameter is left alone.
        check_eq_3!(
            ra.free_region(begin + 5 * page_size, free_region.p()),
            0,
            c"ra.FreeRegion(kBegin + 5 * kPageSize, &free_region) == 0"
        );
        let _cmp = cmp_eq_impl_lhs_address_region(
            free_region,
            AddressRegion::with_address(begin + 2 * page_size, 5 * page_size),
        );
        rt::check!(_cmp, v8_fatal, c"free_region == AddressRegion(kBegin + 2 * kPageSize, 5 * kPageSize)");
    }
}

pub static REGION_ALLOCATOR_TEST_FREE_REGION_REPORTS_MERGED_FREE_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_free_region_reports_merged_free_region_test_test_info() {
    *REGION_ALLOCATOR_TEST_FREE_REGION_REPORTS_MERGED_FREE_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreeRegionReportsMergedFreeRegion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 377)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 377), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 377), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestFreeRegionReportsMergedFreeRegionTest>(TestFactoryImpl::<RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest>::new_region_allocator_test_free_region_reports_merged_free_region_test())).0).release().cast())
    };
}

impl RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_FREE_REGION_REPORTS_MERGED_FREE_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestFreeRegionReportsMergedFreeRegionTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest),
    pub setup:
        unsafe fn(*mut RegionAllocatorTestFreeRegionReportsMergedFreeRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_FREE_REGION_REPORTS_MERGED_FREE_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestFreeRegionReportsMergedFreeRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestFreeRegionReportsMergedFreeRegionTestVtable {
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
pub struct RegionAllocatorTestTryGrowRegionTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestTryGrowRegionTest, base: Test);

impl RegionAllocatorTestTryGrowRegionTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 60;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the main region in the middle of the reservation initially.
        let address = begin + 10 * page_size;
        let size_2: usize = 10 * page_size;
        check!(ra.allocate_region_at(address, size_2, RegionState::Allocated), c"ra.AllocateRegionAt(address, size)");
        // Grow the allocation to 1 page before the end.
        check!(ra.try_grow_region(address, 49 * page_size), c"ra.TryGrowRegion(address, 49 * kPageSize)");
        check_eq!(ra.free_size(), 11 * page_size, c"ra.free_size() == 11 * kPageSize");
        // Allocate in the free regions before and after the main allocation.
        check_eq!(
            ra.allocate_region(10 * page_size, AllocationStrategy::FirstFit),
            begin,
            c"ra.AllocateRegion(10 * kPageSize) == kBegin"
        );
        check_eq!(
            ra.allocate_region(page_size, AllocationStrategy::FirstFit),
            begin + 59 * page_size,
            c"ra.AllocateRegion(kPageSize) == kBegin + 59 * kPageSize"
        );
        // Free the regions around the main region again.
        check_eq!(ra.free_region(begin, Ptr::null()), 10 * page_size, c"ra.FreeRegion(kBegin) == 10 * kPageSize");
        check_eq!(ra.free_size(), 10 * page_size, c"ra.free_size() == 10 * kPageSize");
        check_eq!(
            ra.free_region(begin + 59 * page_size, Ptr::null()),
            page_size,
            c"ra.FreeRegion(kBegin + 59 * kPageSize) == kPageSize"
        );
        check_eq!(ra.free_size(), 11 * page_size, c"ra.free_size() == 11 * kPageSize");
        // Try to grow the region on purpose beyond the reservation.
        check!(!ra.try_grow_region(address, 51 * page_size), c"!ra.TryGrowRegion(address, 51 * kPageSize)");
        check_eq!(ra.free_region(address, Ptr::null()), 49 * page_size, c"ra.FreeRegion(address) == 49 * kPageSize");
        check_eq!(ra.free_size(), 60 * page_size, c"ra.free_size() == 60 * kPageSize");
    }
}

pub static REGION_ALLOCATOR_TEST_TRY_GROW_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_try_grow_region_test_test_info() {
    *REGION_ALLOCATOR_TEST_TRY_GROW_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryGrowRegion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 412)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 412), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 412), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestTryGrowRegionTest>(TestFactoryImpl::<RegionAllocatorTestTryGrowRegionTest>::new_region_allocator_test_try_grow_region_test())).0).release().cast())
    };
}

impl RegionAllocatorTestTryGrowRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_TRY_GROW_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestTryGrowRegionTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestTryGrowRegionTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestTryGrowRegionTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestTryGrowRegionTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestTryGrowRegionTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestTryGrowRegionTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestTryGrowRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_TRY_GROW_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestTryGrowRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestTryGrowRegionTestVtable {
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
pub struct RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest, base: Test);

impl RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 60;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Allocate the main region in the middle of the reservation initially.
        let address = begin + 10 * page_size;
        let size_2: usize = 10 * page_size;
        check!(ra.allocate_region_at(address, size_2, RegionState::Allocated), c"ra.AllocateRegionAt(address, size)");
        // Place a barrier to growth, such that the previous region cannot be made
        // larger than 30 pages.
        check!(
            ra.allocate_region_at(begin + 40 * page_size, 10 * page_size, RegionState::Allocated),
            c"ra.AllocateRegionAt(kBegin + 40 * kPageSize, 10 * kPageSize)"
        );
        // Growing to 31 pages should fail.
        check!(!ra.try_grow_region(address, 31 * page_size), c"!ra.TryGrowRegion(address, 31 * kPageSize)");
        // Grow region to 30 pages.
        check!(ra.try_grow_region(address, 30 * page_size), c"ra.TryGrowRegion(address, 30 * kPageSize)");
        check_eq!(ra.free_region(address, Ptr::null()), 30 * page_size, c"ra.FreeRegion(address) == 30 * kPageSize");
        check_eq!(ra.free_size(), 50 * page_size, c"ra.free_size() == 50 * kPageSize");
    }
}

pub static REGION_ALLOCATOR_TEST_TRY_GROW_REGION_LIMITED_BY_OTHER_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_try_grow_region_limited_by_other_region_test_test_info() {
    *REGION_ALLOCATOR_TEST_TRY_GROW_REGION_LIMITED_BY_OTHER_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryGrowRegionLimitedByOtherRegion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 446)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 446), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 446), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest>(TestFactoryImpl::<RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest>::new_region_allocator_test_try_grow_region_limited_by_other_region_test())).0).release().cast())
    };
}

impl RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_TRY_GROW_REGION_LIMITED_BY_OTHER_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest),
    pub setup:
        unsafe fn(*mut RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_TRY_GROW_REGION_LIMITED_BY_OTHER_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestTryGrowRegionLimitedByOtherRegionTestVtable {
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
pub struct RegionAllocatorTestAllocatRegionWithGrowingHintTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestAllocatRegionWithGrowingHintTest, base: Test);

impl RegionAllocatorTestAllocatRegionWithGrowingHintTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 80;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        // Perform some allocations to split address space.
        // Address space: 10 free | 10 allocated | 20 free | 10 allocated | 30 free
        check!(
            ra.allocate_region_at(begin + 10 * page_size, 10 * page_size, RegionState::Allocated),
            c"ra.AllocateRegionAt(kBegin + 10 * kPageSize, 10 * kPageSize)"
        );
        check!(
            ra.allocate_region_at(begin + 40 * page_size, 10 * page_size, RegionState::Allocated),
            c"ra.AllocateRegionAt(kBegin + 40 * kPageSize, 10 * kPageSize)"
        );
        // Regular allocations will happen in the first large enough region.
        check_eq!(
            ra.allocate_region(10 * page_size, AllocationStrategy::FirstFit),
            begin,
            c"ra.AllocateRegion(10 * kPageSize) == kBegin"
        );
        check_eq!(ra.free_region(begin, Ptr::null()), 10 * page_size, c"ra.FreeRegion(kBegin) == 10 * kPageSize");
        // Now perform some allocation with growing hint to allocate in the largest
        // free region:
        check_eq!(ra.allocate_region(10 * page_size, AllocationStrategy::LargestFit), begin + 50 * page_size, c"ra.AllocateRegion(10 * kPageSize, RegionAllocator::AllocationStrategy::kLargestFit) == kBegin + 50 * kPageSize");
        check!(
            ra.try_grow_region(begin + 50 * page_size, 30 * page_size),
            c"ra.TryGrowRegion(kBegin + 50 * kPageSize, 30 * kPageSize)"
        );
        check!(
            !ra.try_grow_region(begin + 50 * page_size, 31 * page_size),
            c"!ra.TryGrowRegion(kBegin + 50 * kPageSize, 31 * kPageSize)"
        );
    }
}

pub static REGION_ALLOCATOR_TEST_ALLOCAT_REGION_WITH_GROWING_HINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_allocat_region_with_growing_hint_test_test_info() {
    *REGION_ALLOCATOR_TEST_ALLOCAT_REGION_WITH_GROWING_HINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocatRegionWithGrowingHint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 472)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 472), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 472), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestAllocatRegionWithGrowingHintTest>(TestFactoryImpl::<RegionAllocatorTestAllocatRegionWithGrowingHintTest>::new_region_allocator_test_allocat_region_with_growing_hint_test())).0).release().cast())
    };
}

impl RegionAllocatorTestAllocatRegionWithGrowingHintTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_ALLOCAT_REGION_WITH_GROWING_HINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestAllocatRegionWithGrowingHintTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestAllocatRegionWithGrowingHintTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestAllocatRegionWithGrowingHintTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestAllocatRegionWithGrowingHintTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestAllocatRegionWithGrowingHintTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestAllocatRegionWithGrowingHintTest),
    pub setup:
        unsafe fn(*mut RegionAllocatorTestAllocatRegionWithGrowingHintTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_ALLOCAT_REGION_WITH_GROWING_HINT_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestAllocatRegionWithGrowingHintTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestAllocatRegionWithGrowingHintTestVtable {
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
pub struct RegionAllocatorTestAllocateExcludedTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestAllocateExcludedTest, base: Test);

impl RegionAllocatorTestAllocateExcludedTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 64;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        let address = begin + 13 * page_size;
        let size_2: usize = 37 * page_size;
        check!(
            ra.allocate_region_at(address, size_2, RegionState::Excluded),
            c"ra.AllocateRegionAt(address, size, RegionState::kExcluded)"
        );
        // The region is not free and cannot be allocated at again.
        check!(!ra.is_free(address, size_2), c"!ra.IsFree(address, size)");
        check!(!ra.allocate_region_at(address, size_2, RegionState::Allocated), c"!ra.AllocateRegionAt(address, size)");
        let region_iter = ra.find_region(address);
        check!((*region_iter.deref()).is_excluded(), c"(*region_iter)->is_excluded()");
        // It's not possible to free or trim an excluded region.
        check_eq_3!(ra.free_region(address, Ptr::null()), 0, c"ra.FreeRegion(address) == 0");
        check_eq_3!(ra.trim_region(address, page_size, Ptr::null()), 0, c"ra.TrimRegion(address, kPageSize) == 0");
    }
}

pub static REGION_ALLOCATOR_TEST_ALLOCATE_EXCLUDED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_allocate_excluded_test_test_info() {
    *REGION_ALLOCATOR_TEST_ALLOCATE_EXCLUDED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateExcluded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 498)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 498), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 498), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestAllocateExcludedTest>(TestFactoryImpl::<RegionAllocatorTestAllocateExcludedTest>::new_region_allocator_test_allocate_excluded_test())).0).release().cast())
    };
}

impl RegionAllocatorTestAllocateExcludedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_ALLOCATE_EXCLUDED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestAllocateExcludedTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestAllocateExcludedTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestAllocateExcludedTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestAllocateExcludedTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestAllocateExcludedTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestAllocateExcludedTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestAllocateExcludedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_ALLOCATE_EXCLUDED_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestAllocateExcludedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestAllocateExcludedTestVtable {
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
pub struct RegionAllocatorTestGetLargestFreeRegionSizeTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestGetLargestFreeRegionSizeTest, base: Test);

impl RegionAllocatorTestGetLargestFreeRegionSizeTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 10;
        let size = page_size * page_count;
        let begin: usize = 0;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        check_eq!(
            ra.get_largest_free_region_size(),
            10 * page_size,
            c"ra.GetLargestFreeRegionSize() == 10 * kPageSize"
        );
        ra.allocate_region_at(8 * page_size, page_size, RegionState::Allocated);
        check_eq!(ra.get_largest_free_region_size(), 8 * page_size, c"ra.GetLargestFreeRegionSize() == 8 * kPageSize");
        ra.allocate_region_at(1 * page_size, page_size, RegionState::Allocated);
        check_eq!(ra.get_largest_free_region_size(), 6 * page_size, c"ra.GetLargestFreeRegionSize() == 6 * kPageSize");
        ra.allocate_region_at(5 * page_size, page_size, RegionState::Allocated);
        check_eq!(ra.get_largest_free_region_size(), 3 * page_size, c"ra.GetLargestFreeRegionSize() == 3 * kPageSize");
        ra.free_region(5 * page_size, Ptr::null());
        check_eq!(ra.get_largest_free_region_size(), 6 * page_size, c"ra.GetLargestFreeRegionSize() == 6 * kPageSize");
    }
}

pub static REGION_ALLOCATOR_TEST_GET_LARGEST_FREE_REGION_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_get_largest_free_region_size_test_test_info() {
    *REGION_ALLOCATOR_TEST_GET_LARGEST_FREE_REGION_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetLargestFreeRegionSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 522)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 522), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 522), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestGetLargestFreeRegionSizeTest>(TestFactoryImpl::<RegionAllocatorTestGetLargestFreeRegionSizeTest>::new_region_allocator_test_get_largest_free_region_size_test())).0).release().cast())
    };
}

impl RegionAllocatorTestGetLargestFreeRegionSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_GET_LARGEST_FREE_REGION_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestGetLargestFreeRegionSizeTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestGetLargestFreeRegionSizeTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestGetLargestFreeRegionSizeTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestGetLargestFreeRegionSizeTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestGetLargestFreeRegionSizeTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestGetLargestFreeRegionSizeTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestGetLargestFreeRegionSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_GET_LARGEST_FREE_REGION_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestGetLargestFreeRegionSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestGetLargestFreeRegionSizeTestVtable {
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
pub struct RegionAllocatorTestInvalidAllocationSizesTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestInvalidAllocationSizesTest, base: Test);

impl RegionAllocatorTestInvalidAllocationSizesTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 16;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(12345));
        for invalid_size in rt::values_in(INVALID_SIZES.p()) {
            check_eq_6!(
                ra.allocate_region(invalid_size, AllocationStrategy::FirstFit),
                c"ra.AllocateRegion(invalid_size) == RegionAllocator::kAllocationFailure"
            );
            check_eq_6!(
                ra.allocate_region_random_number_generator(rng, invalid_size),
                c"ra.AllocateRegion(&rng, invalid_size) == RegionAllocator::kAllocationFailure"
            );
            check!(
                !ra.allocate_region_at(begin, invalid_size, RegionState::Allocated),
                c"!ra.AllocateRegionAt(kBegin, invalid_size)"
            );
            check_eq_6!(
                ra.allocate_aligned_region(invalid_size, page_size),
                c"ra.AllocateAlignedRegion(invalid_size, kPageSize) == RegionAllocator::kAllocationFailure"
            );
            check_eq_6!(
                ra.allocate_region_usize(begin, invalid_size, page_size),
                c"ra.AllocateRegion(kBegin, invalid_size, kPageSize) == RegionAllocator::kAllocationFailure"
            );
        }
        // The allocator should remain fully functional and uncorrupted.
        check_eq!(ra.free_size(), size, c"ra.free_size() == kSize");
        let addr = ra.allocate_region(page_size, AllocationStrategy::FirstFit);
        let _cmp = addr != RegionAllocator::ALLOCATION_FAILURE;
        rt::check!(_cmp, v8_fatal, c"addr != RegionAllocator::kAllocationFailure");
        check_eq!(ra.free_region(addr, Ptr::null()), page_size, c"ra.FreeRegion(addr) == kPageSize");
    }
}

pub static REGION_ALLOCATOR_TEST_INVALID_ALLOCATION_SIZES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_invalid_allocation_sizes_test_test_info() {
    *REGION_ALLOCATOR_TEST_INVALID_ALLOCATION_SIZES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidAllocationSizes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 544)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 544), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 544), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestInvalidAllocationSizesTest>(TestFactoryImpl::<RegionAllocatorTestInvalidAllocationSizesTest>::new_region_allocator_test_invalid_allocation_sizes_test())).0).release().cast())
    };
}

pub static INVALID_SIZES: rt::Const<[usize; 4]> = rt::Const::new([0, 69632, usize::MAX, 0xfffffffffffff000]);

impl RegionAllocatorTestInvalidAllocationSizesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_INVALID_ALLOCATION_SIZES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestInvalidAllocationSizesTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestInvalidAllocationSizesTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestInvalidAllocationSizesTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestInvalidAllocationSizesTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestInvalidAllocationSizesTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestInvalidAllocationSizesTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestInvalidAllocationSizesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_INVALID_ALLOCATION_SIZES_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestInvalidAllocationSizesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestInvalidAllocationSizesTestVtable {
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
pub struct RegionAllocatorTestInvalidTrimAndGrowTest {
    pub base: Test,
}

rt::derives!(RegionAllocatorTestInvalidTrimAndGrowTest, base: Test);

impl RegionAllocatorTestInvalidTrimAndGrowTest {
    pub unsafe fn test_body(&self) {
        let page_size = (4 * KB) as usize;
        let page_count: usize = 16;
        let size = page_size * page_count;
        let begin = page_size * 153;
        rt::object!(ra = RegionAllocator::construct(begin, size, page_size));
        let addr = ra.allocate_region(4 * page_size, AllocationStrategy::FirstFit);
        let _cmp = addr != RegionAllocator::ALLOCATION_FAILURE;
        rt::check!(_cmp, v8_fatal, c"addr != RegionAllocator::kAllocationFailure");
        // Trimming to current or larger size should return 0.
        check_eq_3!(ra.trim_region(addr, 4 * page_size, Ptr::null()), 0, c"ra.TrimRegion(addr, 4 * kPageSize) == 0");
        check_eq_3!(ra.trim_region(addr, 5 * page_size, Ptr::null()), 0, c"ra.TrimRegion(addr, 5 * kPageSize) == 0");
        check_eq_3!(
            ra.trim_region(addr, size + page_size, Ptr::null()),
            0,
            c"ra.TrimRegion(addr, kSize + kPageSize) == 0"
        );
        check_eq_3!(
            ra.trim_region(addr, usize::MAX, Ptr::null()),
            0,
            c"ra.TrimRegion(addr, std::numeric_limits<size_t>::max()) == 0"
        );
        // Growing to current, smaller, or out-of-bounds size should return false.
        check!(!ra.try_grow_region(addr, 0), c"!ra.TryGrowRegion(addr, 0)");
        check!(!ra.try_grow_region(addr, 2 * page_size), c"!ra.TryGrowRegion(addr, 2 * kPageSize)");
        check!(!ra.try_grow_region(addr, 4 * page_size), c"!ra.TryGrowRegion(addr, 4 * kPageSize)");
        check!(!ra.try_grow_region(addr, size + page_size), c"!ra.TryGrowRegion(addr, kSize + kPageSize)");
        check!(!ra.try_grow_region(addr, usize::MAX), c"!ra.TryGrowRegion(addr, std::numeric_limits<size_t>::max())");
        // Valid trim and grow should still work.
        check_eq!(
            ra.trim_region(addr, 2 * page_size, Ptr::null()),
            2 * page_size,
            c"ra.TrimRegion(addr, 2 * kPageSize) == 2 * kPageSize"
        );
        check!(ra.try_grow_region(addr, 3 * page_size), c"ra.TryGrowRegion(addr, 3 * kPageSize)");
        check_eq!(ra.free_region(addr, Ptr::null()), 3 * page_size, c"ra.FreeRegion(addr) == 3 * kPageSize");
        check_eq!(ra.free_size(), size, c"ra.free_size() == kSize");
    }
}

pub static REGION_ALLOCATOR_TEST_INVALID_TRIM_AND_GROW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_region_allocator_test_invalid_trim_and_grow_test_test_info() {
    *REGION_ALLOCATOR_TEST_INVALID_TRIM_AND_GROW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegionAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidTrimAndGrow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/region-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 576)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 576), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/region-allocator-unittest.cc".p(), 576), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegionAllocatorTestInvalidTrimAndGrowTest>(TestFactoryImpl::<RegionAllocatorTestInvalidTrimAndGrowTest>::new_region_allocator_test_invalid_trim_and_grow_test())).0).release().cast())
    };
}

impl RegionAllocatorTestInvalidTrimAndGrowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REGION_ALLOCATOR_TEST_INVALID_TRIM_AND_GROW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTestInvalidTrimAndGrowTestVtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTestInvalidTrimAndGrowTest),
    pub delete: unsafe fn(*mut RegionAllocatorTestInvalidTrimAndGrowTest),
    pub set_up: unsafe fn(*mut RegionAllocatorTestInvalidTrimAndGrowTest),
    pub tear_down: unsafe fn(*mut RegionAllocatorTestInvalidTrimAndGrowTest),
    pub test_body: unsafe fn(*mut RegionAllocatorTestInvalidTrimAndGrowTest),
    pub setup: unsafe fn(*mut RegionAllocatorTestInvalidTrimAndGrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGION_ALLOCATOR_TEST_INVALID_TRIM_AND_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTestInvalidTrimAndGrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegionAllocatorTestInvalidTrimAndGrowTestVtable {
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
