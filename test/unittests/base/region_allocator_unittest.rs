// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/region-allocator-unittest.cc

use crate::include::v8_internal::{KB, MB};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_f0b4_ff0b4, make_unique_T_712, unique_ptr_2aeb, unique_ptr_4619, unique_ptr_4b1d, unique_ptr_5495,
    unique_ptr_5707, unique_ptr_5732, unique_ptr_6366, unique_ptr_646a, unique_ptr_7ca4, unique_ptr_b7af,
    unique_ptr_b905, unique_ptr_bb98, unique_ptr_d3c7, unique_ptr_d4b7, unique_ptr_e824, unique_ptr_ea1a,
    unique_ptr_f5a2,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_Region_ptr_f53d};
use crate::lib::set::{set_Region_ptr_AddressEndOrder, set_usize};
use crate::lib::string::basic_string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpLEImpl_usize_usize, CmpLTImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_cac85,
};
use crate::src::base::macros::{IsAligned_usize_usize, RoundDown_usize};
use crate::src::base::region_allocator::{
    RegionAllocator, RegionAllocator_Region, region_allocator_allocation_strategy, region_allocator_region_state,
};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::base::logging::{CmpEQImpl_d0a9, CmpEQImpl_usize_i32};
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_8ba2;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_gtest_random_seed, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_SimpleAllocateRegionAt_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_SimpleAllocateRegionAt_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegionAt_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegionAt_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegionAt_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegionAt_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegionAt_Test),
    pub Setup:
        unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegionAt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_SimpleAllocateRegionAt_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_SimpleAllocateRegionAt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_SimpleAllocateRegionAt_Test_vtable {
        destroy: RegionAllocatorTest_SimpleAllocateRegionAt_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_SimpleAllocateRegionAt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_SimpleAllocateRegionAt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_SimpleAllocateRegionAt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_SimpleAllocateRegionAt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 16;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        let kEnd = kBegin.wrapping_add(kSize);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the whole region.
        let mut address = kBegin;
        while address < kEnd {
            let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kEnd.wrapping_sub(address));
            rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kEnd - address");
            rt::check!(
                RegionAllocator::AllocateRegionAt(ra, address, kPageSize, region_allocator_region_state::kAllocated),
                V8_Fatal,
                c"ra.AllocateRegionAt(address, kPageSize)"
            );
            address = address.wrapping_add(kPageSize);
        }
        // No free regions left, the allocation should fail.
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            RegionAllocator::kAllocationFailure,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure");
        // Free one region and then the allocation should succeed.
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, kBegin, std::ptr::null_mut::<AddressRegion>()),
            kPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin) == kPageSize");
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kPageSize);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kPageSize");
        rt::check!(
            RegionAllocator::AllocateRegionAt(ra, kBegin, kPageSize, region_allocator_region_state::kAllocated),
            V8_Fatal,
            c"ra.AllocateRegionAt(kBegin, kPageSize)"
        );
        // Free all the pages.
        let mut address = kBegin;
        while address < kEnd {
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
                kPageSize,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == kPageSize");
            address = address.wrapping_add(kPageSize);
        }
        // Check that the whole region is free and can be fully allocated.
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kSize);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kSize");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kSize, region_allocator_allocation_strategy::kFirstFit),
            kBegin,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kSize) == kBegin");
    }
}

pub static RegionAllocatorTest_SimpleAllocateRegionAt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_SimpleAllocateRegionAt_Test_test_info_() {
    *RegionAllocatorTest_SimpleAllocateRegionAt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b905);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleAllocateRegionAt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_b905::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_SimpleAllocateRegionAt_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_SimpleAllocateRegionAt_Test>::internal_new_bb6ac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_SimpleAllocateRegionAt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_SimpleAllocateRegion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_SimpleAllocateRegion_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegion_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegion_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegion_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegion_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegion_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateRegion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_SimpleAllocateRegion_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_SimpleAllocateRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_SimpleAllocateRegion_Test_vtable {
        destroy: RegionAllocatorTest_SimpleAllocateRegion_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_SimpleAllocateRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_SimpleAllocateRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_SimpleAllocateRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_SimpleAllocateRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 16;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        let kEnd = kBegin.wrapping_add(kSize);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the whole region.
        for i in 0..kPageCount {
            let _cmp =
                CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kSize.wrapping_sub(kPageSize.wrapping_mul(i)));
            rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kSize - kPageSize * i");
            let mut address =
                RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit);
            let _cmp = CmpNEImpl_usize_usize(address, RegionAllocator::kAllocationFailure);
            rt::check!(_cmp, V8_Fatal, c"address != RegionAllocator::kAllocationFailure");
            let _cmp = CmpEQImpl_usize_usize(address, kBegin.wrapping_add(kPageSize.wrapping_mul(i)));
            rt::check!(_cmp, V8_Fatal, c"address == kBegin + kPageSize * i");
        }
        // No free regions left, the allocation should fail.
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            RegionAllocator::kAllocationFailure,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure");
        // Try to free one page and ensure that we are able to allocate it again.
        let mut address = kBegin;
        while address < kEnd {
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
                kPageSize,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == kPageSize");
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
                address,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == address");
            address = address.wrapping_add(kPageSize);
        }
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
    }
}

pub static RegionAllocatorTest_SimpleAllocateRegion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_SimpleAllocateRegion_Test_test_info_() {
    *RegionAllocatorTest_SimpleAllocateRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleAllocateRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_d3c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_SimpleAllocateRegion_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_SimpleAllocateRegion_Test>::internal_new_21e00(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_SimpleAllocateRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_SimpleAllocateAlignedRegion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateAlignedRegion_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateAlignedRegion_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateAlignedRegion_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateAlignedRegion_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_SimpleAllocateAlignedRegion_Test),
    pub Setup:
        unsafe fn(*mut RegionAllocatorTest_SimpleAllocateAlignedRegion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_vtable {
        destroy: RegionAllocatorTest_SimpleAllocateAlignedRegion_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_SimpleAllocateAlignedRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_SimpleAllocateAlignedRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_SimpleAllocateAlignedRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 16;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate regions with different alignments and verify that they are
        // correctly aligned.
        for alignment in rt::values_in(RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_TestBody_alignments.p()) {
            let address = RegionAllocator::AllocateAlignedRegion(ra, kPageSize, alignment);
            let _cmp = CmpNEImpl_usize_usize(address, RegionAllocator::kAllocationFailure);
            rt::check!(_cmp, V8_Fatal, c"address != RegionAllocator::kAllocationFailure");
            rt::check!(IsAligned_usize_usize(address, alignment), V8_Fatal, c"IsAligned(address, alignment)");
        }
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), 8usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 8 * kPageSize");
    }
}

pub static RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_test_info_() {
    *RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e824);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleAllocateAlignedRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                83,
            ),
            unique_ptr_e824::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_SimpleAllocateAlignedRegion_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_SimpleAllocateAlignedRegion_Test>::internal_new_0e5fe(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_SimpleAllocateAlignedRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// Allocate regions with different alignments and verify that they are
/// correctly aligned.
pub static RegionAllocatorTest_SimpleAllocateAlignedRegion_Test_TestBody_alignments: rt::Const<[usize; 8]> =
    rt::Const::new([4096, 32768, 4096, 16384, 8192, 8192, 16384, 8192]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_AllocateRegionRandom_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_AllocateRegionRandom_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_AllocateRegionRandom_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_AllocateRegionRandom_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_AllocateRegionRandom_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_AllocateRegionRandom_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_AllocateRegionRandom_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_AllocateRegionRandom_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_AllocateRegionRandom_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_AllocateRegionRandom_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_AllocateRegionRandom_Test_vtable {
        destroy: RegionAllocatorTest_AllocateRegionRandom_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_AllocateRegionRandom_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_AllocateRegionRandom_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_AllocateRegionRandom_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_AllocateRegionRandom_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (8 * KB) as usize;
        let kPageCountLog: usize = 16;
        let kPageCount: usize = 1usize.wrapping_shl(kPageCountLog as u32);
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = (153 * MB) as usize;
        let kEnd = kBegin.wrapping_add(kSize);
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *FLAGS_gtest_random_seed.p() as isize);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        rt::local!(allocated_pages, set_usize);
        set_usize::ctor(allocated_pages);
        let _allocated_pages = rt::guard(allocated_pages);
        // The page addresses must be randomized this number of allocated pages.
        let kRandomizationLimit = (*ra).max_load_for_randomization_ / kPageSize;
        let _cmp = CmpLTImpl_usize_usize(kRandomizationLimit, kPageCount);
        rt::check!(_cmp, V8_Fatal, c"kRandomizationLimit < kPageCount");
        let mut last_address = kBegin;
        let mut saw_randomized_pages = false;
        for i in 0..kPageCount {
            let address = RegionAllocator::AllocateRegion_RandomNumberGenerator_ptr(ra, rng, kPageSize);
            let _cmp = CmpNEImpl_usize_usize(address, RegionAllocator::kAllocationFailure);
            rt::check!(_cmp, V8_Fatal, c"address != RegionAllocator::kAllocationFailure");
            rt::check!(IsAligned_usize_usize(address, kPageSize), V8_Fatal, c"IsAligned(address, kPageSize)");
            let _cmp = CmpLEImpl_usize_usize(kBegin, address);
            rt::check!(_cmp, V8_Fatal, c"kBegin <= address");
            let _cmp = CmpLTImpl_usize_usize(address, kEnd);
            rt::check!(_cmp, V8_Fatal, c"address < kEnd");
            let _cmp = base_CmpEQImpl_T_T_424_cac85::<usize>(
                set_usize::find_usize_ref(allocated_pages, &raw const address),
                set_usize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<usize, usize>>(allocated_pages),
            );
            rt::check!(_cmp, V8_Fatal, c"allocated_pages.find(address) == allocated_pages.end()");
            set_usize::__Cr_insert_usize_ref_aaf95(allocated_pages, &raw const address);
            saw_randomized_pages |= address < last_address;
            last_address = address;
            if i == kRandomizationLimit {
                // We must evidence allocation randomization till this point.
                // The rest of the allocations may still be randomized depending on
                // the free ranges distribution, however it is not guaranteed.
                rt::check!(saw_randomized_pages, V8_Fatal, c"saw_randomized_pages");
            }
        }
        // No free regions left, the allocation should fail.
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            RegionAllocator::kAllocationFailure,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure");
    }
}

pub static RegionAllocatorTest_AllocateRegionRandom_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_AllocateRegionRandom_Test_test_info_() {
    *RegionAllocatorTest_AllocateRegionRandom_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb98);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateRegionRandom".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_bb98::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_AllocateRegionRandom_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_AllocateRegionRandom_Test>::internal_new_b8643(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_AllocateRegionRandom_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_AllocateBigRegions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_AllocateBigRegions_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_AllocateBigRegions_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_AllocateBigRegions_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_AllocateBigRegions_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_AllocateBigRegions_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_AllocateBigRegions_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_AllocateBigRegions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_AllocateBigRegions_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_AllocateBigRegions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_AllocateBigRegions_Test_vtable {
        destroy: RegionAllocatorTest_AllocateBigRegions_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_AllocateBigRegions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_AllocateBigRegions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_AllocateBigRegions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RegionAllocatorTest_AllocateBigRegions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCountLog: usize = 10;
        let kPageCount: usize = 1usize.wrapping_shl(kPageCountLog as u32).wrapping_sub(1);
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the whole region.
        for i in 0..kPageCountLog {
            let address = RegionAllocator::AllocateRegion(
                ra,
                kPageSize.wrapping_mul(1usize.wrapping_shl(i as u32)),
                region_allocator_allocation_strategy::kFirstFit,
            );
            let _cmp = CmpNEImpl_usize_usize(address, RegionAllocator::kAllocationFailure);
            rt::check!(_cmp, V8_Fatal, c"address != RegionAllocator::kAllocationFailure");
            let _cmp = CmpEQImpl_usize_usize(
                address,
                kBegin.wrapping_add(kPageSize.wrapping_mul(1usize.wrapping_shl(i as u32).wrapping_sub(1))),
            );
            rt::check!(_cmp, V8_Fatal, c"address == kBegin + kPageSize * ((size_t{1} << i) - 1)");
        }
        // No free regions left, the allocation should fail.
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            RegionAllocator::kAllocationFailure,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure");
        // Try to free one page and ensure that we are able to allocate it again.
        for i in 0..kPageCountLog {
            let size = kPageSize.wrapping_mul(1usize.wrapping_shl(i as u32));
            let address = kBegin.wrapping_add(kPageSize.wrapping_mul(1usize.wrapping_shl(i as u32).wrapping_sub(1)));
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
                size,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == size");
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion(ra, size, region_allocator_allocation_strategy::kFirstFit),
                address,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(size) == address");
        }
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
    }
}

pub static RegionAllocatorTest_AllocateBigRegions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_AllocateBigRegions_Test_test_info_() {
    *RegionAllocatorTest_AllocateBigRegions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ca4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateBigRegions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                148,
            ),
            unique_ptr_7ca4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_AllocateBigRegions_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_AllocateBigRegions_Test>::internal_new_e4524(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_AllocateBigRegions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test),
    pub Setup: unsafe fn(
        *mut RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test_vtable {
        destroy: RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCountLog: usize = 10;
        let kPageCount: usize = 1usize.wrapping_shl(kPageCountLog as u32);
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the whole region using the following page size pattern:
        // |0|1|22|3333|...
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            kBegin,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == kBegin");
        for i in 0..kPageCountLog {
            let address = RegionAllocator::AllocateRegion(
                ra,
                kPageSize.wrapping_mul(1usize.wrapping_shl(i as u32)),
                region_allocator_allocation_strategy::kFirstFit,
            );
            let _cmp = CmpNEImpl_usize_usize(address, RegionAllocator::kAllocationFailure);
            rt::check!(_cmp, V8_Fatal, c"address != RegionAllocator::kAllocationFailure");
            let _cmp = CmpEQImpl_usize_usize(
                address,
                kBegin.wrapping_add(kPageSize.wrapping_mul(1usize.wrapping_shl(i as u32))),
            );
            rt::check!(_cmp, V8_Fatal, c"address == kBegin + kPageSize * (size_t{1} << i)");
        }
        // No free regions left, the allocation should fail.
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            RegionAllocator::kAllocationFailure,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure");
        // Try to free two coalescing regions and ensure the new page of bigger size
        // can be allocated.
        let mut current_size = kPageSize;
        for _ in 0..kPageCountLog {
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(ra, kBegin, std::ptr::null_mut::<AddressRegion>()),
                current_size,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin) == current_size");
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(
                    ra,
                    kBegin.wrapping_add(current_size),
                    std::ptr::null_mut::<AddressRegion>(),
                ),
                current_size,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin + current_size) == current_size");
            current_size = current_size.wrapping_add(current_size);
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion(ra, current_size, region_allocator_allocation_strategy::kFirstFit),
                kBegin,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(current_size) == kBegin");
        }
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
    }
}

pub static RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test_test_info_() {
    *RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d4b7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeLeftToRightCoalecsingRegions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_d4b7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test>,
                >(TestFactoryImpl::<
                    RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test,
                >::internal_new_ed7c0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_MergeLeftToRightCoalecsingRegions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test),
    pub Setup: unsafe fn(
        *mut RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test_vtable {
        destroy: RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *FLAGS_gtest_random_seed.p() as isize);
        let kPageSize = (4 * KB) as usize;
        let kPageCountLog: usize = 10;
        let kPageCount: usize = 1usize.wrapping_shl(kPageCountLog as u32);
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the whole region.
        for i in 0..kPageCount {
            let address =
                RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit);
            let _cmp = CmpNEImpl_usize_usize(address, RegionAllocator::kAllocationFailure);
            rt::check!(_cmp, V8_Fatal, c"address != RegionAllocator::kAllocationFailure");
            let _cmp = CmpEQImpl_usize_usize(address, kBegin.wrapping_add(kPageSize.wrapping_mul(i)));
            rt::check!(_cmp, V8_Fatal, c"address == kBegin + kPageSize * i");
        }
        // No free regions left, the allocation should fail.
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            RegionAllocator::kAllocationFailure,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure");
        // Free pages with even indices left-to-right.
        let mut i: usize = 0;
        while i < kPageCount {
            let address = kBegin.wrapping_add(kPageSize.wrapping_mul(i));
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
                kPageSize,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == kPageSize");
            i = i.wrapping_add(2);
        }
        // Free pages with odd indices right-to-left.
        let mut i: usize = 1;
        while i < kPageCount {
            let address = kBegin.wrapping_add(kPageSize.wrapping_mul(kPageCount.wrapping_sub(i)));
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
                kPageSize,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == kPageSize");
            // Now we should be able to allocate a double-sized page.
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion(
                    ra,
                    kPageSize.wrapping_mul(2),
                    region_allocator_allocation_strategy::kFirstFit,
                ),
                address.wrapping_sub(kPageSize),
            );
            rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize * 2) == address - kPageSize");
            // .. but there's a window for only one such page.
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion(
                    ra,
                    kPageSize.wrapping_mul(2),
                    region_allocator_allocation_strategy::kFirstFit,
                ),
                RegionAllocator::kAllocationFailure,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize * 2) == RegionAllocator::kAllocationFailure");
            i = i.wrapping_add(2);
        }
        // Free all the double-sized pages.
        let mut i: usize = 0;
        while i < kPageCount {
            let address = kBegin.wrapping_add(kPageSize.wrapping_mul(i));
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
                kPageSize.wrapping_mul(2),
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == kPageSize * 2");
            i = i.wrapping_add(2);
        }
        // Check that the whole region is free and can be fully allocated.
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kSize);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kSize");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kSize, region_allocator_allocation_strategy::kFirstFit),
            kBegin,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kSize) == kBegin");
    }
}

pub static RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test_test_info_() {
    *RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea1a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeRightToLeftCoalecsingRegions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    212,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                212,
            ),
            unique_ptr_ea1a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test>,
                >(TestFactoryImpl::<
                    RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test,
                >::internal_new_d4df9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_MergeRightToLeftCoalecsingRegions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_Fragmentation_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_Fragmentation_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_Fragmentation_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_Fragmentation_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_Fragmentation_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_Fragmentation_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_Fragmentation_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_Fragmentation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_Fragmentation_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_Fragmentation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_Fragmentation_Test_vtable {
        destroy: RegionAllocatorTest_Fragmentation_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_Fragmentation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_Fragmentation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_Fragmentation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RegionAllocatorTest_Fragmentation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (64 * KB) as usize;
        let kPageCount: usize = 9;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the whole region.
        for i in 0..kPageCount {
            let address =
                RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit);
            let _cmp = CmpNEImpl_usize_usize(address, RegionAllocator::kAllocationFailure);
            rt::check!(_cmp, V8_Fatal, c"address != RegionAllocator::kAllocationFailure");
            let _cmp = CmpEQImpl_usize_usize(address, kBegin.wrapping_add(kPageSize.wrapping_mul(i)));
            rt::check!(_cmp, V8_Fatal, c"address == kBegin + kPageSize * i");
        }
        // No free regions left, the allocation should fail.
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            RegionAllocator::kAllocationFailure,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure");
        // Free pages in the following order and check the freed size.
        // .........
        let mut testcase: [RegionAllocatorTest_Fragmentation_Test_TestBody_Struct; 9] = [
            /* x........ */
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 0, expected_page_count: 9 },
            /* x.x...... */
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 2, expected_page_count: 9 },
            /* x.x.x.... */
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 4, expected_page_count: 9 },
            /* x.x.x.x.. */
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 6, expected_page_count: 9 },
            /* x.x.x.x.x */
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 8, expected_page_count: 9 },
            /* xxx.x.x.x */
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 1, expected_page_count: 7 },
            /* xxx.x.xxx */
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 7, expected_page_count: 5 },
            /* xxxxx.xxx */
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 3, expected_page_count: 3 },
            RegionAllocatorTest_Fragmentation_Test_TestBody_Struct { page_index_to_free: 5, expected_page_count: 1 },
        ]; // xxxxxxxxx
        let _cmp = CmpEQImpl_usize_usize(kPageCount, rt::len(&raw const testcase));
        rt::check!(_cmp, V8_Fatal, c"kPageCount == (sizeof(ArraySizeHelper(testcase)))");
        let _cmp = CmpEQImpl_usize_usize(
            set_Region_ptr_AddressEndOrder::__Cr_size_const_35003(&raw const (*ra).all_regions_),
            kPageCount,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.all_regions_.size() == kPageCount");
        for i in 0..kPageCount {
            let address = kBegin.wrapping_add(
                kPageSize.wrapping_mul(
                    (*(&raw mut testcase as *mut RegionAllocatorTest_Fragmentation_Test_TestBody_Struct).add(i))
                        .page_index_to_free,
                ),
            );
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
                kPageSize,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == kPageSize");
            let _cmp = CmpEQImpl_usize_usize(
                set_Region_ptr_AddressEndOrder::__Cr_size_const_35003(&raw const (*ra).all_regions_),
                (*(&raw mut testcase as *mut RegionAllocatorTest_Fragmentation_Test_TestBody_Struct).add(i))
                    .expected_page_count,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.all_regions_.size() == testcase[i].expected_page_count");
        }
        // Check that the whole region is free and can be fully allocated.
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kSize);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kSize");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kSize, region_allocator_allocation_strategy::kFirstFit),
            kBegin,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kSize) == kBegin");
    }
}

pub static RegionAllocatorTest_Fragmentation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_Fragmentation_Test_test_info_() {
    *RegionAllocatorTest_Fragmentation_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6366);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Fragmentation".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        261,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                    261,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                    261,
                ),
                unique_ptr_6366::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_Fragmentation_Test>>(
                        TestFactoryImpl::<RegionAllocatorTest_Fragmentation_Test>::internal_new_d16bf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RegionAllocatorTest_Fragmentation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// Free pages in the following order and check the freed size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_Fragmentation_Test_TestBody_Struct {
    pub page_index_to_free: usize,
    pub expected_page_count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_FindRegion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_FindRegion_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_FindRegion_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_FindRegion_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_FindRegion_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_FindRegion_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_FindRegion_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_FindRegion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_FindRegion_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_FindRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_FindRegion_Test_vtable {
        destroy: RegionAllocatorTest_FindRegion_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_FindRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_FindRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_FindRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RegionAllocatorTest_FindRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 16;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        let kEnd = kBegin.wrapping_add(kSize);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the whole region.
        let mut address = kBegin;
        while address < kEnd {
            let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kEnd.wrapping_sub(address));
            rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kEnd - address");
            rt::check!(
                RegionAllocator::AllocateRegionAt(ra, address, kPageSize, region_allocator_region_state::kAllocated),
                V8_Fatal,
                c"ra.AllocateRegionAt(address, kPageSize)"
            );
            address = address.wrapping_add(kPageSize);
        }
        // No free regions left, the allocation should fail.
        let _cmp = CmpEQImpl_usize_i32(RegionAllocator::free_size(ra), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            RegionAllocator::kAllocationFailure,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == RegionAllocator::kAllocationFailure");
        // The out-of region requests must return end iterator.
        let _cmp = base_CmpEQImpl_T_T_424_cac85::<*mut RegionAllocator_Region>(
            RegionAllocator::FindRegion(ra, kBegin.wrapping_sub(1)),
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*ra).all_regions_),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FindRegion(kBegin - 1) == ra.all_regions_.end()");
        let _cmp = base_CmpEQImpl_T_T_424_cac85::<*mut RegionAllocator_Region>(
            RegionAllocator::FindRegion(ra, kBegin.wrapping_sub(kPageSize)),
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*ra).all_regions_),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FindRegion(kBegin - kPageSize) == ra.all_regions_.end()");
        let _cmp = base_CmpEQImpl_T_T_424_cac85::<*mut RegionAllocator_Region>(
            RegionAllocator::FindRegion(ra, kBegin / 2),
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*ra).all_regions_),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FindRegion(kBegin / 2) == ra.all_regions_.end()");
        let _cmp = base_CmpEQImpl_T_T_424_cac85::<*mut RegionAllocator_Region>(
            RegionAllocator::FindRegion(ra, kEnd),
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*ra).all_regions_),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FindRegion(kEnd) == ra.all_regions_.end()");
        let _cmp = base_CmpEQImpl_T_T_424_cac85::<*mut RegionAllocator_Region>(
            RegionAllocator::FindRegion(ra, kEnd.wrapping_add(kPageSize)),
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*ra).all_regions_),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FindRegion(kEnd + kPageSize) == ra.all_regions_.end()");
        let _cmp = base_CmpEQImpl_T_T_424_cac85::<*mut RegionAllocator_Region>(
            RegionAllocator::FindRegion(ra, kEnd.wrapping_mul(2)),
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*ra).all_regions_),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FindRegion(kEnd * 2) == ra.all_regions_.end()");
        let mut address = kBegin;
        while address < kEnd {
            let region_iter = RegionAllocator::FindRegion(ra, address);
            let _cmp = CmpNEImpl_8ba2(
                region_iter,
                set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                    __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
                >(&raw mut (*ra).all_regions_),
            );
            rt::check!(_cmp, V8_Fatal, c"region_iter != ra.all_regions_.end()");
            let region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const region_iter);
            let region_start = RoundDown_usize(address, kPageSize as isize);
            let _cmp = CmpEQImpl_usize_usize((*region).base.begin(), region_start);
            rt::check!(_cmp, V8_Fatal, c"region->begin() == region_start");
            let _cmp = CmpLEImpl_usize_usize((*region).base.begin(), address);
            rt::check!(_cmp, V8_Fatal, c"region->begin() <= address");
            let _cmp = CmpLTImpl_usize_usize(address, (*region).base.end());
            rt::check!(_cmp, V8_Fatal, c"address < region->end()");
            address = address.wrapping_add(kPageSize / 4);
        }
    }
}

pub static RegionAllocatorTest_FindRegion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_FindRegion_Test_test_info_() {
    *RegionAllocatorTest_FindRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4619);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    308,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                308,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                308,
            ),
            unique_ptr_4619::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_FindRegion_Test>>(TestFactoryImpl::<
                        RegionAllocatorTest_FindRegion_Test,
                    >::internal_new_cc57d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_FindRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_TrimRegion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_TrimRegion_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_TrimRegion_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_TrimRegion_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_TrimRegion_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_TrimRegion_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_TrimRegion_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_TrimRegion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_TrimRegion_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_TrimRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_TrimRegion_Test_vtable {
        destroy: RegionAllocatorTest_TrimRegion_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_TrimRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_TrimRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_TrimRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RegionAllocatorTest_TrimRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 64;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        let address = kBegin.wrapping_add(13usize.wrapping_mul(kPageSize));
        let mut size: usize = 37usize.wrapping_mul(kPageSize);
        let mut free_size = kSize.wrapping_sub(size);
        rt::check!(
            RegionAllocator::AllocateRegionAt(ra, address, size, region_allocator_region_state::kAllocated),
            V8_Fatal,
            c"ra.AllocateRegionAt(address, size)"
        );
        let mut trim_size = kPageSize;
        loop {
            let _cmp = CmpEQImpl_usize_usize(RegionAllocator::CheckRegion(ra, address), size);
            rt::check!(_cmp, V8_Fatal, c"ra.CheckRegion(address) == size");
            let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), free_size);
            rt::check!(_cmp, V8_Fatal, c"ra.free_size() == free_size");
            trim_size = size.min(trim_size);
            size = size.wrapping_sub(trim_size);
            free_size = free_size.wrapping_add(trim_size);
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::TrimRegion(ra, address, size, std::ptr::null_mut::<AddressRegion>()),
                trim_size,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.TrimRegion(address, size) == trim_size");
            trim_size = trim_size.wrapping_mul(2);
            if size == 0 {
                break;
            }
        }
        // Check that the whole region is free and can be fully allocated.
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kSize);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kSize");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kSize, region_allocator_allocation_strategy::kFirstFit),
            kBegin,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kSize) == kBegin");
    }
}

pub static RegionAllocatorTest_TrimRegion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_TrimRegion_Test_test_info_() {
    *RegionAllocatorTest_TrimRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b7af);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrimRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_b7af::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_TrimRegion_Test>>(TestFactoryImpl::<
                        RegionAllocatorTest_TrimRegion_Test,
                    >::internal_new_5a893(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_TrimRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test),
    pub Setup: unsafe fn(
        *mut RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test_vtable {
        destroy: RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 8;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the whole region page by page.
        for i in 0..kPageCount {
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
                kBegin.wrapping_add(kPageSize.wrapping_mul(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == kBegin + kPageSize * i");
        }
        // A freed page with allocated neighbours is a free region of its own.
        let mut free_region = AddressRegion::new();
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, kBegin.wrapping_add(3usize.wrapping_mul(kPageSize)), &raw mut free_region),
            kPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin + 3 * kPageSize, &free_region) == kPageSize");
        let _cmp = CmpEQImpl_d0a9(
            free_region,
            AddressRegion::new_usize(kBegin.wrapping_add(3usize.wrapping_mul(kPageSize)), kPageSize),
        );
        rt::check!(_cmp, V8_Fatal, c"free_region == AddressRegion(kBegin + 3 * kPageSize, kPageSize)");
        // Freeing its neighbours merges them into it, on either side.
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, kBegin.wrapping_add(4usize.wrapping_mul(kPageSize)), &raw mut free_region),
            kPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin + 4 * kPageSize, &free_region) == kPageSize");
        let _cmp = CmpEQImpl_d0a9(
            free_region,
            AddressRegion::new_usize(
                kBegin.wrapping_add(3usize.wrapping_mul(kPageSize)),
                2usize.wrapping_mul(kPageSize),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"free_region == AddressRegion(kBegin + 3 * kPageSize, 2 * kPageSize)");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, kBegin.wrapping_add(2usize.wrapping_mul(kPageSize)), &raw mut free_region),
            kPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin + 2 * kPageSize, &free_region) == kPageSize");
        let _cmp = CmpEQImpl_d0a9(
            free_region,
            AddressRegion::new_usize(
                kBegin.wrapping_add(2usize.wrapping_mul(kPageSize)),
                3usize.wrapping_mul(kPageSize),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"free_region == AddressRegion(kBegin + 2 * kPageSize, 3 * kPageSize)");
        // Freeing the page between two free regions merges all three.
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, kBegin.wrapping_add(6usize.wrapping_mul(kPageSize)), &raw mut free_region),
            kPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin + 6 * kPageSize, &free_region) == kPageSize");
        let _cmp = CmpEQImpl_d0a9(
            free_region,
            AddressRegion::new_usize(kBegin.wrapping_add(6usize.wrapping_mul(kPageSize)), kPageSize),
        );
        rt::check!(_cmp, V8_Fatal, c"free_region == AddressRegion(kBegin + 6 * kPageSize, kPageSize)");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, kBegin.wrapping_add(5usize.wrapping_mul(kPageSize)), &raw mut free_region),
            kPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin + 5 * kPageSize, &free_region) == kPageSize");
        let _cmp = CmpEQImpl_d0a9(
            free_region,
            AddressRegion::new_usize(
                kBegin.wrapping_add(2usize.wrapping_mul(kPageSize)),
                5usize.wrapping_mul(kPageSize),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"free_region == AddressRegion(kBegin + 2 * kPageSize, 5 * kPageSize)");
        // Nothing to free: the out parameter is left alone.
        let _cmp = CmpEQImpl_usize_i32(
            RegionAllocator::FreeRegion(ra, kBegin.wrapping_add(5usize.wrapping_mul(kPageSize)), &raw mut free_region),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin + 5 * kPageSize, &free_region) == 0");
        let _cmp = CmpEQImpl_d0a9(
            free_region,
            AddressRegion::new_usize(
                kBegin.wrapping_add(2usize.wrapping_mul(kPageSize)),
                5usize.wrapping_mul(kPageSize),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"free_region == AddressRegion(kBegin + 2 * kPageSize, 5 * kPageSize)");
    }
}

pub static RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test_test_info_() {
    *RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b1d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreeRegionReportsMergedFreeRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    377,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                377,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                377,
            ),
            unique_ptr_4b1d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test>,
                >(TestFactoryImpl::<
                    RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test,
                >::internal_new_95464());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_FreeRegionReportsMergedFreeRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_TryGrowRegion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_TryGrowRegion_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_TryGrowRegion_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_TryGrowRegion_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_TryGrowRegion_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_TryGrowRegion_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_TryGrowRegion_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_TryGrowRegion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_TryGrowRegion_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_TryGrowRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_TryGrowRegion_Test_vtable {
        destroy: RegionAllocatorTest_TryGrowRegion_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_TryGrowRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_TryGrowRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_TryGrowRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RegionAllocatorTest_TryGrowRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 60;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the main region in the middle of the reservation initially.
        let address = kBegin.wrapping_add(10usize.wrapping_mul(kPageSize));
        let size: usize = 10usize.wrapping_mul(kPageSize);
        rt::check!(
            RegionAllocator::AllocateRegionAt(ra, address, size, region_allocator_region_state::kAllocated),
            V8_Fatal,
            c"ra.AllocateRegionAt(address, size)"
        );
        // Grow the allocation to 1 page before the end.
        rt::check!(
            RegionAllocator::TryGrowRegion(ra, address, 49usize.wrapping_mul(kPageSize)),
            V8_Fatal,
            c"ra.TryGrowRegion(address, 49 * kPageSize)"
        );
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), 11usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 11 * kPageSize");
        // Allocate in the free regions before and after the main allocation.
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(
                ra,
                10usize.wrapping_mul(kPageSize),
                region_allocator_allocation_strategy::kFirstFit,
            ),
            kBegin,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(10 * kPageSize) == kBegin");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit),
            kBegin.wrapping_add(59usize.wrapping_mul(kPageSize)),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(kPageSize) == kBegin + 59 * kPageSize");
        // Free the regions around the main region again.
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, kBegin, std::ptr::null_mut::<AddressRegion>()),
            10usize.wrapping_mul(kPageSize),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin) == 10 * kPageSize");
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), 10usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 10 * kPageSize");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(
                ra,
                kBegin.wrapping_add(59usize.wrapping_mul(kPageSize)),
                std::ptr::null_mut::<AddressRegion>(),
            ),
            kPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin + 59 * kPageSize) == kPageSize");
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), 11usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 11 * kPageSize");
        // Try to grow the region on purpose beyond the reservation.
        rt::check!(
            !RegionAllocator::TryGrowRegion(ra, address, 51usize.wrapping_mul(kPageSize)),
            V8_Fatal,
            c"!ra.TryGrowRegion(address, 51 * kPageSize)"
        );
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
            49usize.wrapping_mul(kPageSize),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == 49 * kPageSize");
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), 60usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 60 * kPageSize");
    }
}

pub static RegionAllocatorTest_TryGrowRegion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_TryGrowRegion_Test_test_info_() {
    *RegionAllocatorTest_TryGrowRegion_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2aeb);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TryGrowRegion".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        412,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                    412,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                    412,
                ),
                unique_ptr_2aeb::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_TryGrowRegion_Test>>(
                        TestFactoryImpl::<RegionAllocatorTest_TryGrowRegion_Test>::internal_new_4e34c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RegionAllocatorTest_TryGrowRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test),
    pub Setup: unsafe fn(
        *mut RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test_vtable {
        destroy: RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 60;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Allocate the main region in the middle of the reservation initially.
        let address = kBegin.wrapping_add(10usize.wrapping_mul(kPageSize));
        let size: usize = 10usize.wrapping_mul(kPageSize);
        rt::check!(
            RegionAllocator::AllocateRegionAt(ra, address, size, region_allocator_region_state::kAllocated),
            V8_Fatal,
            c"ra.AllocateRegionAt(address, size)"
        );
        // Place a barrier to growth, such that the previous region cannot be made
        // larger than 30 pages.
        rt::check!(
            RegionAllocator::AllocateRegionAt(
                ra,
                kBegin.wrapping_add(40usize.wrapping_mul(kPageSize)),
                10usize.wrapping_mul(kPageSize),
                region_allocator_region_state::kAllocated
            ),
            V8_Fatal,
            c"ra.AllocateRegionAt(kBegin + 40 * kPageSize, 10 * kPageSize)"
        );
        // Growing to 31 pages should fail.
        rt::check!(
            !RegionAllocator::TryGrowRegion(ra, address, 31usize.wrapping_mul(kPageSize)),
            V8_Fatal,
            c"!ra.TryGrowRegion(address, 31 * kPageSize)"
        );
        // Grow region to 30 pages.
        rt::check!(
            RegionAllocator::TryGrowRegion(ra, address, 30usize.wrapping_mul(kPageSize)),
            V8_Fatal,
            c"ra.TryGrowRegion(address, 30 * kPageSize)"
        );
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()),
            30usize.wrapping_mul(kPageSize),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == 30 * kPageSize");
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), 50usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == 50 * kPageSize");
    }
}

pub static RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test_test_info_() {
    *RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5732);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryGrowRegionLimitedByOtherRegion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                446,
            ),
            unique_ptr_5732::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test>,
                >(TestFactoryImpl::<
                    RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test,
                >::internal_new_cc8d3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_TryGrowRegionLimitedByOtherRegion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_AllocatRegionWithGrowingHint_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_AllocatRegionWithGrowingHint_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_AllocatRegionWithGrowingHint_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_AllocatRegionWithGrowingHint_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_AllocatRegionWithGrowingHint_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_AllocatRegionWithGrowingHint_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_AllocatRegionWithGrowingHint_Test),
    pub Setup: unsafe fn(
        *mut RegionAllocatorTest_AllocatRegionWithGrowingHint_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_AllocatRegionWithGrowingHint_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_AllocatRegionWithGrowingHint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_AllocatRegionWithGrowingHint_Test_vtable {
        destroy: RegionAllocatorTest_AllocatRegionWithGrowingHint_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_AllocatRegionWithGrowingHint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_AllocatRegionWithGrowingHint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_AllocatRegionWithGrowingHint_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_AllocatRegionWithGrowingHint_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 80;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        // Perform some allocations to split address space.
        // Address space: 10 free | 10 allocated | 20 free | 10 allocated | 30 free
        rt::check!(
            RegionAllocator::AllocateRegionAt(
                ra,
                kBegin.wrapping_add(10usize.wrapping_mul(kPageSize)),
                10usize.wrapping_mul(kPageSize),
                region_allocator_region_state::kAllocated
            ),
            V8_Fatal,
            c"ra.AllocateRegionAt(kBegin + 10 * kPageSize, 10 * kPageSize)"
        );
        rt::check!(
            RegionAllocator::AllocateRegionAt(
                ra,
                kBegin.wrapping_add(40usize.wrapping_mul(kPageSize)),
                10usize.wrapping_mul(kPageSize),
                region_allocator_region_state::kAllocated
            ),
            V8_Fatal,
            c"ra.AllocateRegionAt(kBegin + 40 * kPageSize, 10 * kPageSize)"
        );
        // Regular allocations will happen in the first large enough region.
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(
                ra,
                10usize.wrapping_mul(kPageSize),
                region_allocator_allocation_strategy::kFirstFit,
            ),
            kBegin,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(10 * kPageSize) == kBegin");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, kBegin, std::ptr::null_mut::<AddressRegion>()),
            10usize.wrapping_mul(kPageSize),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(kBegin) == 10 * kPageSize");
        // Now perform some allocation with growing hint to allocate in the largest
        // free region:
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::AllocateRegion(
                ra,
                10usize.wrapping_mul(kPageSize),
                region_allocator_allocation_strategy::kLargestFit,
            ),
            kBegin.wrapping_add(50usize.wrapping_mul(kPageSize)),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(10 * kPageSize, RegionAllocator::AllocationStrategy::kLargestFit) == kBegin + 50 * kPageSize");
        rt::check!(
            RegionAllocator::TryGrowRegion(
                ra,
                kBegin.wrapping_add(50usize.wrapping_mul(kPageSize)),
                30usize.wrapping_mul(kPageSize)
            ),
            V8_Fatal,
            c"ra.TryGrowRegion(kBegin + 50 * kPageSize, 30 * kPageSize)"
        );
        rt::check!(
            !RegionAllocator::TryGrowRegion(
                ra,
                kBegin.wrapping_add(50usize.wrapping_mul(kPageSize)),
                31usize.wrapping_mul(kPageSize)
            ),
            V8_Fatal,
            c"!ra.TryGrowRegion(kBegin + 50 * kPageSize, 31 * kPageSize)"
        );
    }
}

pub static RegionAllocatorTest_AllocatRegionWithGrowingHint_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_AllocatRegionWithGrowingHint_Test_test_info_() {
    *RegionAllocatorTest_AllocatRegionWithGrowingHint_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f5a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocatRegionWithGrowingHint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    472,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                472,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                472,
            ),
            unique_ptr_f5a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_AllocatRegionWithGrowingHint_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_AllocatRegionWithGrowingHint_Test>::internal_new_5b10f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_AllocatRegionWithGrowingHint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_AllocateExcluded_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_AllocateExcluded_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_AllocateExcluded_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_AllocateExcluded_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_AllocateExcluded_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_AllocateExcluded_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_AllocateExcluded_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_AllocateExcluded_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_AllocateExcluded_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_AllocateExcluded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_AllocateExcluded_Test_vtable {
        destroy: RegionAllocatorTest_AllocateExcluded_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_AllocateExcluded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_AllocateExcluded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_AllocateExcluded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RegionAllocatorTest_AllocateExcluded_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 64;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        let address = kBegin.wrapping_add(13usize.wrapping_mul(kPageSize));
        let size: usize = 37usize.wrapping_mul(kPageSize);
        rt::check!(
            RegionAllocator::AllocateRegionAt(ra, address, size, region_allocator_region_state::kExcluded),
            V8_Fatal,
            c"ra.AllocateRegionAt(address, size, RegionState::kExcluded)"
        );
        // The region is not free and cannot be allocated at again.
        rt::check!(!RegionAllocator::IsFree(ra, address, size), V8_Fatal, c"!ra.IsFree(address, size)");
        rt::check!(
            !RegionAllocator::AllocateRegionAt(ra, address, size, region_allocator_region_state::kAllocated),
            V8_Fatal,
            c"!ra.AllocateRegionAt(address, size)"
        );
        let region_iter = RegionAllocator::FindRegion(ra, address);
        rt::check!(
            RegionAllocator_Region::is_excluded(*__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(
                &raw const region_iter
            )),
            V8_Fatal,
            c"(*region_iter)->is_excluded()"
        );
        // It's not possible to free or trim an excluded region.
        let _cmp =
            CmpEQImpl_usize_i32(RegionAllocator::FreeRegion(ra, address, std::ptr::null_mut::<AddressRegion>()), 0);
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(address) == 0");
        let _cmp = CmpEQImpl_usize_i32(
            RegionAllocator::TrimRegion(ra, address, kPageSize, std::ptr::null_mut::<AddressRegion>()),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.TrimRegion(address, kPageSize) == 0");
    }
}

pub static RegionAllocatorTest_AllocateExcluded_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_AllocateExcluded_Test_test_info_() {
    *RegionAllocatorTest_AllocateExcluded_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5495);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AllocateExcluded".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        498,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                    498,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                    498,
                ),
                unique_ptr_5495::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_AllocateExcluded_Test>>(
                        TestFactoryImpl::<RegionAllocatorTest_AllocateExcluded_Test>::internal_new_3be2f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RegionAllocatorTest_AllocateExcluded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_GetLargestFreeRegionSize_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_GetLargestFreeRegionSize_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_GetLargestFreeRegionSize_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_GetLargestFreeRegionSize_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_GetLargestFreeRegionSize_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_GetLargestFreeRegionSize_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_GetLargestFreeRegionSize_Test),
    pub Setup:
        unsafe fn(*mut RegionAllocatorTest_GetLargestFreeRegionSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_GetLargestFreeRegionSize_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_GetLargestFreeRegionSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_GetLargestFreeRegionSize_Test_vtable {
        destroy: RegionAllocatorTest_GetLargestFreeRegionSize_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_GetLargestFreeRegionSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_GetLargestFreeRegionSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_GetLargestFreeRegionSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_GetLargestFreeRegionSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 10;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin: usize = 0;
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        let _cmp =
            CmpEQImpl_usize_usize(RegionAllocator::GetLargestFreeRegionSize(ra), 10usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.GetLargestFreeRegionSize() == 10 * kPageSize");
        RegionAllocator::AllocateRegionAt(
            ra,
            8usize.wrapping_mul(kPageSize),
            kPageSize,
            region_allocator_region_state::kAllocated,
        );
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::GetLargestFreeRegionSize(ra), 8usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.GetLargestFreeRegionSize() == 8 * kPageSize");
        RegionAllocator::AllocateRegionAt(
            ra,
            1usize.wrapping_mul(kPageSize),
            kPageSize,
            region_allocator_region_state::kAllocated,
        );
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::GetLargestFreeRegionSize(ra), 6usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.GetLargestFreeRegionSize() == 6 * kPageSize");
        RegionAllocator::AllocateRegionAt(
            ra,
            5usize.wrapping_mul(kPageSize),
            kPageSize,
            region_allocator_region_state::kAllocated,
        );
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::GetLargestFreeRegionSize(ra), 3usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.GetLargestFreeRegionSize() == 3 * kPageSize");
        RegionAllocator::FreeRegion(ra, 5usize.wrapping_mul(kPageSize), std::ptr::null_mut::<AddressRegion>());
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::GetLargestFreeRegionSize(ra), 6usize.wrapping_mul(kPageSize));
        rt::check!(_cmp, V8_Fatal, c"ra.GetLargestFreeRegionSize() == 6 * kPageSize");
    }
}

pub static RegionAllocatorTest_GetLargestFreeRegionSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_GetLargestFreeRegionSize_Test_test_info_() {
    *RegionAllocatorTest_GetLargestFreeRegionSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5707);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetLargestFreeRegionSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    522,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                522,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                522,
            ),
            unique_ptr_5707::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_GetLargestFreeRegionSize_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_GetLargestFreeRegionSize_Test>::internal_new_905b9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_GetLargestFreeRegionSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_InvalidAllocationSizes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_InvalidAllocationSizes_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_InvalidAllocationSizes_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_InvalidAllocationSizes_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_InvalidAllocationSizes_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_InvalidAllocationSizes_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_InvalidAllocationSizes_Test),
    pub Setup:
        unsafe fn(*mut RegionAllocatorTest_InvalidAllocationSizes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_InvalidAllocationSizes_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_InvalidAllocationSizes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_InvalidAllocationSizes_Test_vtable {
        destroy: RegionAllocatorTest_InvalidAllocationSizes_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_InvalidAllocationSizes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_InvalidAllocationSizes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_InvalidAllocationSizes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RegionAllocatorTest_InvalidAllocationSizes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 16;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, 12345);
        for invalid_size in rt::values_in(RegionAllocatorTest_InvalidAllocationSizes_Test_TestBody_invalid_sizes.p()) {
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion(ra, invalid_size, region_allocator_allocation_strategy::kFirstFit),
                RegionAllocator::kAllocationFailure,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(invalid_size) == RegionAllocator::kAllocationFailure");
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion_RandomNumberGenerator_ptr(ra, rng, invalid_size),
                RegionAllocator::kAllocationFailure,
            );
            rt::check!(_cmp, V8_Fatal, c"ra.AllocateRegion(&rng, invalid_size) == RegionAllocator::kAllocationFailure");
            rt::check!(
                !RegionAllocator::AllocateRegionAt(ra, kBegin, invalid_size, region_allocator_region_state::kAllocated),
                V8_Fatal,
                c"!ra.AllocateRegionAt(kBegin, invalid_size)"
            );
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateAlignedRegion(ra, invalid_size, kPageSize),
                RegionAllocator::kAllocationFailure,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"ra.AllocateAlignedRegion(invalid_size, kPageSize) == RegionAllocator::kAllocationFailure"
            );
            let _cmp = CmpEQImpl_usize_usize(
                RegionAllocator::AllocateRegion_usize(ra, kBegin, invalid_size, kPageSize),
                RegionAllocator::kAllocationFailure,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"ra.AllocateRegion(kBegin, invalid_size, kPageSize) == RegionAllocator::kAllocationFailure"
            );
        }
        // The allocator should remain fully functional and uncorrupted.
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kSize);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kSize");
        let addr = RegionAllocator::AllocateRegion(ra, kPageSize, region_allocator_allocation_strategy::kFirstFit);
        let _cmp = CmpNEImpl_usize_usize(addr, RegionAllocator::kAllocationFailure);
        rt::check!(_cmp, V8_Fatal, c"addr != RegionAllocator::kAllocationFailure");
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, addr, std::ptr::null_mut::<AddressRegion>()),
            kPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(addr) == kPageSize");
    }
}

pub static RegionAllocatorTest_InvalidAllocationSizes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_InvalidAllocationSizes_Test_test_info_() {
    *RegionAllocatorTest_InvalidAllocationSizes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_646a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidAllocationSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    544,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                544,
            ),
            unique_ptr_646a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_InvalidAllocationSizes_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_InvalidAllocationSizes_Test>::internal_new_06c37(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_InvalidAllocationSizes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static RegionAllocatorTest_InvalidAllocationSizes_Test_TestBody_invalid_sizes: rt::Const<[usize; 4]> =
    rt::Const::new([0, 69632, usize::MAX, 0xfffffffffffff000]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_InvalidTrimAndGrow_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorTest_InvalidTrimAndGrow_Test_vtable {
    pub destroy: unsafe fn(*mut RegionAllocatorTest_InvalidTrimAndGrow_Test),
    pub delete: unsafe fn(*mut RegionAllocatorTest_InvalidTrimAndGrow_Test),
    pub SetUp: unsafe fn(*mut RegionAllocatorTest_InvalidTrimAndGrow_Test),
    pub TearDown: unsafe fn(*mut RegionAllocatorTest_InvalidTrimAndGrow_Test),
    pub TestBody: unsafe fn(*mut RegionAllocatorTest_InvalidTrimAndGrow_Test),
    pub Setup: unsafe fn(*mut RegionAllocatorTest_InvalidTrimAndGrow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RegionAllocatorTest_InvalidTrimAndGrow_Test_VTABLE: rt::Const<(
    rt::VTable<RegionAllocatorTest_InvalidTrimAndGrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionAllocatorTest_InvalidTrimAndGrow_Test_vtable {
        destroy: RegionAllocatorTest_InvalidTrimAndGrow_Test::dtor,
        delete: |p0| unsafe {
            RegionAllocatorTest_InvalidTrimAndGrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegionAllocatorTest_InvalidTrimAndGrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RegionAllocatorTest_InvalidTrimAndGrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RegionAllocatorTest_InvalidTrimAndGrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPageSize = (4 * KB) as usize;
        let kPageCount: usize = 16;
        let kSize = kPageSize.wrapping_mul(kPageCount);
        let kBegin = kPageSize.wrapping_mul(153);
        rt::local!(ra, RegionAllocator);
        RegionAllocator::ctor(ra, kBegin, kSize, kPageSize);
        let _ra = rt::guard(ra);
        let addr = RegionAllocator::AllocateRegion(
            ra,
            4usize.wrapping_mul(kPageSize),
            region_allocator_allocation_strategy::kFirstFit,
        );
        let _cmp = CmpNEImpl_usize_usize(addr, RegionAllocator::kAllocationFailure);
        rt::check!(_cmp, V8_Fatal, c"addr != RegionAllocator::kAllocationFailure");
        // Trimming to current or larger size should return 0.
        let _cmp = CmpEQImpl_usize_i32(
            RegionAllocator::TrimRegion(
                ra,
                addr,
                4usize.wrapping_mul(kPageSize),
                std::ptr::null_mut::<AddressRegion>(),
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.TrimRegion(addr, 4 * kPageSize) == 0");
        let _cmp = CmpEQImpl_usize_i32(
            RegionAllocator::TrimRegion(
                ra,
                addr,
                5usize.wrapping_mul(kPageSize),
                std::ptr::null_mut::<AddressRegion>(),
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.TrimRegion(addr, 5 * kPageSize) == 0");
        let _cmp = CmpEQImpl_usize_i32(
            RegionAllocator::TrimRegion(ra, addr, kSize.wrapping_add(kPageSize), std::ptr::null_mut::<AddressRegion>()),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.TrimRegion(addr, kSize + kPageSize) == 0");
        let _cmp = CmpEQImpl_usize_i32(
            RegionAllocator::TrimRegion(ra, addr, usize::MAX, std::ptr::null_mut::<AddressRegion>()),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"ra.TrimRegion(addr, std::numeric_limits<size_t>::max()) == 0");
        // Growing to current, smaller, or out-of-bounds size should return false.
        rt::check!(!RegionAllocator::TryGrowRegion(ra, addr, 0), V8_Fatal, c"!ra.TryGrowRegion(addr, 0)");
        rt::check!(
            !RegionAllocator::TryGrowRegion(ra, addr, 2usize.wrapping_mul(kPageSize)),
            V8_Fatal,
            c"!ra.TryGrowRegion(addr, 2 * kPageSize)"
        );
        rt::check!(
            !RegionAllocator::TryGrowRegion(ra, addr, 4usize.wrapping_mul(kPageSize)),
            V8_Fatal,
            c"!ra.TryGrowRegion(addr, 4 * kPageSize)"
        );
        rt::check!(
            !RegionAllocator::TryGrowRegion(ra, addr, kSize.wrapping_add(kPageSize)),
            V8_Fatal,
            c"!ra.TryGrowRegion(addr, kSize + kPageSize)"
        );
        rt::check!(
            !RegionAllocator::TryGrowRegion(ra, addr, usize::MAX),
            V8_Fatal,
            c"!ra.TryGrowRegion(addr, std::numeric_limits<size_t>::max())"
        );
        // Valid trim and grow should still work.
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::TrimRegion(
                ra,
                addr,
                2usize.wrapping_mul(kPageSize),
                std::ptr::null_mut::<AddressRegion>(),
            ),
            2usize.wrapping_mul(kPageSize),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.TrimRegion(addr, 2 * kPageSize) == 2 * kPageSize");
        rt::check!(
            RegionAllocator::TryGrowRegion(ra, addr, 3usize.wrapping_mul(kPageSize)),
            V8_Fatal,
            c"ra.TryGrowRegion(addr, 3 * kPageSize)"
        );
        let _cmp = CmpEQImpl_usize_usize(
            RegionAllocator::FreeRegion(ra, addr, std::ptr::null_mut::<AddressRegion>()),
            3usize.wrapping_mul(kPageSize),
        );
        rt::check!(_cmp, V8_Fatal, c"ra.FreeRegion(addr) == 3 * kPageSize");
        let _cmp = CmpEQImpl_usize_usize(RegionAllocator::free_size(ra), kSize);
        rt::check!(_cmp, V8_Fatal, c"ra.free_size() == kSize");
    }
}

pub static RegionAllocatorTest_InvalidTrimAndGrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegionAllocatorTest_InvalidTrimAndGrow_Test_test_info_() {
    *RegionAllocatorTest_InvalidTrimAndGrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f0b4_ff0b4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegionAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidTrimAndGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    576,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                576,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/region-allocator-unittest.cc".as_ptr(),
                576,
            ),
            __Cr_unique_ptr_f0b4_ff0b4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegionAllocatorTest_InvalidTrimAndGrow_Test>>(
                    TestFactoryImpl::<RegionAllocatorTest_InvalidTrimAndGrow_Test>::internal_new_11e0b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegionAllocatorTest_InvalidTrimAndGrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
