// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-allocator-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::copies::lib::__tree::{__tree_const_iterator_i32_50d3, op_ne___tree_const_iterator_i32_50d3_ref};
use crate::src::copies::lib::set::set_i32_less_i32_ZoneIntAllocator;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator_i32, ZoneIntAllocator};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_197d, make_unique_1d60, make_unique_3440, make_unique_9388, make_unique_d597, make_unique_dde0,
    make_unique_e8dc, unique_ptr_1ca8, unique_ptr_1f98, unique_ptr_5fdf, unique_ptr_8973, unique_ptr_a30f,
    unique_ptr_b521, unique_ptr_f7fa,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_i32_RecyclingZoneAllocator_i32, vector_i32_ZoneIntAllocator,
};
use crate::test_::unittests::copies::lib::list::{
    __list_iterator_i32_void_ptr, list_i32_RecyclingZoneAllocator_i32, list_i32_ZoneIntAllocator,
    op_ne___list_iterator_i32_void_ptr_ref,
};
use crate::test_::unittests::copies::lib::set::set_i32_less_i32_0a0e;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_i32_ptr_i32_ptr, CmpNEImpl_i32_ptr_i32_ptr};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithPlatform, SuiteApiResolver_TestWithPlatform,
};
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn TestWithStdContainers_RecyclingZoneAllocator() {
    let mut accounting_allocator = rt::room!(AccountingAllocator);
    AccountingAllocator::ctor(&raw mut accounting_allocator);
    let _accounting_allocator = rt::guard(&raw mut accounting_allocator);
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, &raw mut accounting_allocator, c"TestWithStdContainers".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let zone_allocator = RecyclingZoneAllocator_i32::new(&raw mut zone);
    // Vector does not require allocator rebinding, list and set do.
    {
        let mut v = rt::room!(vector_i32_RecyclingZoneAllocator_i32);
        vector_i32_RecyclingZoneAllocator_i32::ctor(&raw mut v, 10, zone_allocator);
        let _v = rt::guard(&raw mut v);
        let mut i: i32 = 1;
        while i <= 100 {
            vector_i32_RecyclingZoneAllocator_i32::push_back(&raw mut v, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_v: i32 = 0;
        for i in rt::values(
            vector_i32_RecyclingZoneAllocator_i32::begin(&raw mut v).__i_,
            vector_i32_RecyclingZoneAllocator_i32::end(&raw mut v).__i_,
        ) {
            sum_of_v = sum_of_v.wrapping_add(i);
        }
        let _cmp = CmpEQImpl_i32_i32(5050, sum_of_v);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_v");
    }
    {
        let mut l = rt::room!(list_i32_RecyclingZoneAllocator_i32);
        list_i32_RecyclingZoneAllocator_i32::ctor(&raw mut l, zone_allocator);
        let _l = rt::guard(&raw mut l);
        let mut i: i32 = 1;
        while i <= 100 {
            list_i32_RecyclingZoneAllocator_i32::push_back(&raw mut l, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_l: i32 = 0;
        let mut begin_2 = list_i32_RecyclingZoneAllocator_i32::begin(&raw mut l);
        let end_2 = list_i32_RecyclingZoneAllocator_i32::end(&raw mut l);
        while op_ne___list_iterator_i32_void_ptr_ref(begin_2, end_2) {
            let mut i = *begin_2.op_deref();
            sum_of_l = sum_of_l.wrapping_add(i);
            __list_iterator_i32_void_ptr::op_inc(&raw mut begin_2);
        }
        let _cmp = CmpEQImpl_i32_i32(5050, sum_of_l);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_l");
    }
    {
        let mut s = rt::room!(set_i32_less_i32_0a0e);
        set_i32_less_i32_0a0e::ctor(&raw mut s, zone_allocator);
        let _s = rt::guard(&raw mut s);
        let mut i: i32 = 1;
        while i <= 100 {
            set_i32_less_i32_0a0e::insert(&raw mut s, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_s: i32 = 0;
        let mut begin_3 = set_i32_less_i32_0a0e::begin(&raw mut s);
        let end_3 = set_i32_less_i32_0a0e::end(&raw mut s);
        while op_ne___tree_const_iterator_i32_50d3_ref(begin_3, end_3) {
            let mut i = *__tree_const_iterator_i32_50d3::op_deref(&raw const begin_3);
            sum_of_s = sum_of_s.wrapping_add(i);
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_3);
        }
        let _cmp = CmpEQImpl_i32_i32(5050, sum_of_s);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_s");
    }
}

pub unsafe fn TestWithStdContainers_ZoneAllocator() {
    let mut accounting_allocator = rt::room!(AccountingAllocator);
    AccountingAllocator::ctor(&raw mut accounting_allocator);
    let _accounting_allocator = rt::guard(&raw mut accounting_allocator);
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, &raw mut accounting_allocator, c"TestWithStdContainers".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let zone_allocator = ZoneIntAllocator::new(&raw mut zone);
    // Vector does not require allocator rebinding, list and set do.
    {
        let mut v = rt::room!(vector_i32_ZoneIntAllocator);
        vector_i32_ZoneIntAllocator::ctor(&raw mut v, 10, zone_allocator);
        let _v = rt::guard(&raw mut v);
        let mut i: i32 = 1;
        while i <= 100 {
            vector_i32_ZoneIntAllocator::push_back(&raw mut v, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_v: i32 = 0;
        for i in rt::values(
            vector_i32_ZoneIntAllocator::begin(&raw mut v).__i_,
            vector_i32_ZoneIntAllocator::end(&raw mut v).__i_,
        ) {
            sum_of_v = sum_of_v.wrapping_add(i);
        }
        let _cmp = CmpEQImpl_i32_i32(5050, sum_of_v);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_v");
    }
    {
        let mut l = rt::room!(list_i32_ZoneIntAllocator);
        list_i32_ZoneIntAllocator::ctor(&raw mut l, zone_allocator);
        let _l = rt::guard(&raw mut l);
        let mut i: i32 = 1;
        while i <= 100 {
            list_i32_ZoneIntAllocator::push_back(&raw mut l, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_l: i32 = 0;
        let mut begin_2 = list_i32_ZoneIntAllocator::begin(&raw mut l);
        let end_2 = list_i32_ZoneIntAllocator::end(&raw mut l);
        while op_ne___list_iterator_i32_void_ptr_ref(begin_2, end_2) {
            let mut i = *begin_2.op_deref();
            sum_of_l = sum_of_l.wrapping_add(i);
            __list_iterator_i32_void_ptr::op_inc(&raw mut begin_2);
        }
        let _cmp = CmpEQImpl_i32_i32(5050, sum_of_l);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_l");
    }
    {
        let mut s = rt::room!(set_i32_less_i32_ZoneIntAllocator);
        set_i32_less_i32_ZoneIntAllocator::ctor(&raw mut s, zone_allocator);
        let _s = rt::guard(&raw mut s);
        let mut i: i32 = 1;
        while i <= 100 {
            set_i32_less_i32_ZoneIntAllocator::insert(&raw mut s, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_s: i32 = 0;
        let mut begin_3 = set_i32_less_i32_ZoneIntAllocator::begin(&raw mut s);
        let end_3 = set_i32_less_i32_ZoneIntAllocator::end(&raw mut s);
        while op_ne___tree_const_iterator_i32_50d3_ref(begin_3, end_3) {
            let mut i = *__tree_const_iterator_i32_50d3::op_deref(&raw const begin_3);
            sum_of_s = sum_of_s.wrapping_add(i);
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_3);
        }
        let _cmp = CmpEQImpl_i32_i32(5050, sum_of_s);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_s");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocatorTest_UseWithStdContainers_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocatorTest_UseWithStdContainers_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneAllocatorTest_UseWithStdContainers_Test),
    pub delete: unsafe fn(*mut ZoneAllocatorTest_UseWithStdContainers_Test),
    pub SetUp: unsafe fn(*mut ZoneAllocatorTest_UseWithStdContainers_Test),
    pub TearDown: unsafe fn(*mut ZoneAllocatorTest_UseWithStdContainers_Test),
    pub TestBody: unsafe fn(*mut ZoneAllocatorTest_UseWithStdContainers_Test),
    pub Setup: unsafe fn(*mut ZoneAllocatorTest_UseWithStdContainers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneAllocatorTest_UseWithStdContainers_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneAllocatorTest_UseWithStdContainers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneAllocatorTest_UseWithStdContainers_Test_vtable {
        destroy: ZoneAllocatorTest_UseWithStdContainers_Test::dtor,
        delete: |p0| unsafe {
            ZoneAllocatorTest_UseWithStdContainers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneAllocatorTest_UseWithStdContainers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ZoneAllocatorTest_UseWithStdContainers_Test {
    pub unsafe fn TestBody(this: *mut Self) { TestWithStdContainers_ZoneAllocator(); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const ZoneAllocatorTest_UseWithStdContainers_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneAllocatorTest_UseWithStdContainers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneAllocatorTest_UseWithStdContainers_Test_test_info_() {
    *ZoneAllocatorTest_UseWithStdContainers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f98);
        string::ctor_0(t_1.p(), c"ZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UseWithStdContainers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_1f98::release({
                *t_4.p() = make_unique_dde0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneAllocatorTest_UseWithStdContainers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseSameSize_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseSameSize_Test_vtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSameSize_Test),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSameSize_Test),
    pub SetUp: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSameSize_Test),
    pub TearDown: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSameSize_Test),
    pub TestBody: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSameSize_Test),
    pub Setup: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSameSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RecyclingZoneAllocatorTest_ReuseSameSize_Test_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTest_ReuseSameSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTest_ReuseSameSize_Test_vtable {
        destroy: RecyclingZoneAllocatorTest_ReuseSameSize_Test::dtor,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTest_ReuseSameSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RecyclingZoneAllocatorTest_ReuseSameSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RecyclingZoneAllocatorTest_ReuseSameSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_ReuseSameSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut accounting_allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut accounting_allocator);
        let _accounting_allocator = rt::guard(&raw mut accounting_allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut zone_allocator = RecyclingZoneAllocator_i32::new(&raw mut zone);
        let allocated = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated, 10);
        let _cmp =
            CmpEQImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10), allocated);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated");
    }
}

pub static RecyclingZoneAllocatorTest_ReuseSameSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_ReuseSameSize_Test_test_info_() {
    *RecyclingZoneAllocatorTest_ReuseSameSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7fa);
        string::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseSameSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_f7fa::release({
                *t_4.p() = make_unique_1d60();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_ReuseSameSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseSmallerSize_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_vtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSmallerSize_Test),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSmallerSize_Test),
    pub SetUp: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSmallerSize_Test),
    pub TearDown: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSmallerSize_Test),
    pub TestBody: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSmallerSize_Test),
    pub Setup:
        unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseSmallerSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_vtable {
        destroy: RecyclingZoneAllocatorTest_ReuseSmallerSize_Test::dtor,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTest_ReuseSmallerSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RecyclingZoneAllocatorTest_ReuseSmallerSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RecyclingZoneAllocatorTest_ReuseSmallerSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut accounting_allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut accounting_allocator);
        let _accounting_allocator = rt::guard(&raw mut accounting_allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut zone_allocator = RecyclingZoneAllocator_i32::new(&raw mut zone);
        let allocated = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 100);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated, 100);
        let _cmp =
            CmpEQImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10), allocated);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated");
    }
}

pub static RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_test_info_() {
    *RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b521);
        string::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseSmallerSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_b521::release({
                *t_4.p() = make_unique_3440();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_ReuseSmallerSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_vtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test),
    pub SetUp: unsafe fn(*mut RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test),
    pub TearDown: unsafe fn(*mut RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test),
    pub TestBody: unsafe fn(*mut RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test),
    pub Setup: unsafe fn(
        *mut RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_vtable {
        destroy: RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test::dtor,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut accounting_allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut accounting_allocator);
        let _accounting_allocator = rt::guard(&raw mut accounting_allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut zone_allocator = RecyclingZoneAllocator_i32::new(&raw mut zone);
        // The sizeof(FreeBlock) will be larger than a single int, so we can't keep
        // store the free list in the deallocated block.
        let allocated = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 1);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated, 1);
        let _cmp =
            CmpNEImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 1), allocated);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(1) != allocated");
    }
}

pub static RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_test_info_() {
    *RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ca8);
        string::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontReuseTooSmallSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                76,
            ),
            unique_ptr_1ca8::release({
                *t_4.p() = make_unique_e8dc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseMultipleSize_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_vtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseMultipleSize_Test),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseMultipleSize_Test),
    pub SetUp: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseMultipleSize_Test),
    pub TearDown: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseMultipleSize_Test),
    pub TestBody: unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseMultipleSize_Test),
    pub Setup:
        unsafe fn(*mut RecyclingZoneAllocatorTest_ReuseMultipleSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_vtable {
        destroy: RecyclingZoneAllocatorTest_ReuseMultipleSize_Test::dtor,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTest_ReuseMultipleSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RecyclingZoneAllocatorTest_ReuseMultipleSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RecyclingZoneAllocatorTest_ReuseMultipleSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut accounting_allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut accounting_allocator);
        let _accounting_allocator = rt::guard(&raw mut accounting_allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut zone_allocator = RecyclingZoneAllocator_i32::new(&raw mut zone);
        let allocated1 = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10);
        let allocated2 = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 20);
        let allocated3 = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 30);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated1, 10);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated2, 20);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated3, 30);
        let _cmp =
            CmpEQImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10), allocated3);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated3");
        let _cmp =
            CmpEQImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10), allocated2);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated2");
        let _cmp =
            CmpEQImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10), allocated1);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated1");
    }
}

pub static RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_test_info_() {
    *RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8973);
        string::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseMultipleSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_8973::release({
                *t_4.p() = make_unique_d597();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_ReuseMultipleSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_vtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test),
    pub SetUp: unsafe fn(*mut RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test),
    pub TearDown: unsafe fn(*mut RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test),
    pub TestBody: unsafe fn(*mut RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test),
    pub Setup: unsafe fn(
        *mut RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_vtable {
        destroy: RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test::dtor,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut accounting_allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut accounting_allocator);
        let _accounting_allocator = rt::guard(&raw mut accounting_allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut zone_allocator = RecyclingZoneAllocator_i32::new(&raw mut zone);
        let allocated1 = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10);
        let allocated2 = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 5);
        let allocated3 = RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 10);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated1, 10);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated2, 5);
        RecyclingZoneAllocator_i32::deallocate(&raw mut zone_allocator, allocated3, 10);
        let _cmp =
            CmpEQImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 5), allocated3);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(5) == allocated3");
        let _cmp =
            CmpEQImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 5), allocated1);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(5) == allocated1");
        let _cmp =
            CmpNEImpl_i32_ptr_i32_ptr(RecyclingZoneAllocator_i32::allocate(&raw mut zone_allocator, 5), allocated2);
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(5) != allocated2");
    }
}

pub static RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_test_info_() {
    *RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5fdf);
        string::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontChainSmallerSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_5fdf::release({
                *t_4.p() = make_unique_9388();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_UseWithStdContainers_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_UseWithStdContainers_Test_vtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTest_UseWithStdContainers_Test),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTest_UseWithStdContainers_Test),
    pub SetUp: unsafe fn(*mut RecyclingZoneAllocatorTest_UseWithStdContainers_Test),
    pub TearDown: unsafe fn(*mut RecyclingZoneAllocatorTest_UseWithStdContainers_Test),
    pub TestBody: unsafe fn(*mut RecyclingZoneAllocatorTest_UseWithStdContainers_Test),
    pub Setup:
        unsafe fn(*mut RecyclingZoneAllocatorTest_UseWithStdContainers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RecyclingZoneAllocatorTest_UseWithStdContainers_Test_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTest_UseWithStdContainers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTest_UseWithStdContainers_Test_vtable {
        destroy: RecyclingZoneAllocatorTest_UseWithStdContainers_Test::dtor,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTest_UseWithStdContainers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RecyclingZoneAllocatorTest_UseWithStdContainers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RecyclingZoneAllocatorTest_UseWithStdContainers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_UseWithStdContainers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { TestWithStdContainers_RecyclingZoneAllocator(); }
}

pub static RecyclingZoneAllocatorTest_UseWithStdContainers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_UseWithStdContainers_Test_test_info_() {
    *RecyclingZoneAllocatorTest_UseWithStdContainers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a30f);
        string::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UseWithStdContainers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_a30f::release({
                *t_4.p() = make_unique_197d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_UseWithStdContainers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}
