// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-allocator-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_1ca8, unique_ptr_1f98, unique_ptr_5fdf, unique_ptr_8973, unique_ptr_a30f,
    unique_ptr_b521, unique_ptr_f7fa,
};
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_i32_50d3};
use crate::lib::__vector::vector::{vector_i32_RecyclingZoneAllocator_i32, vector_i32_ZoneIntAllocator};
use crate::lib::list::{
    __Cr_op_ne_T_T_62e59, __list_iterator, list_i32_RecyclingZoneAllocator_i32, list_i32_ZoneIntAllocator,
};
use crate::lib::set::{set_i32_less_i32_0a0e, set_i32_less_i32_ZoneIntAllocator};
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_a67a9, base_CmpNEImpl_T_T_425_71631,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithPlatform;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn TestWithStdContainers_RecyclingZoneAllocator() {
    rt::local!(accounting_allocator, AccountingAllocator);
    AccountingAllocator::ctor(accounting_allocator);
    let _accounting_allocator = rt::guard(accounting_allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, accounting_allocator, c"TestWithStdContainers".as_ptr());
    let _zone = rt::guard(zone);
    let zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
    // Vector does not require allocator rebinding, list and set do.
    {
        rt::local!(v, vector_i32_RecyclingZoneAllocator_i32);
        vector_i32_RecyclingZoneAllocator_i32::ctor_RecyclingZoneAllocator_i32_ref(v, 10, zone_allocator);
        let _v = rt::guard(v);
        let mut i: i32 = 1;
        while i <= 100 {
            vector_i32_RecyclingZoneAllocator_i32::__Cr_push_back_i32_ref_23fa6(v, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_v: i32 = 0;
        for i in rt::values(
            vector_i32_RecyclingZoneAllocator_i32::begin(v).__i_,
            vector_i32_RecyclingZoneAllocator_i32::end(v).__i_,
        ) {
            sum_of_v = sum_of_v.wrapping_add(i);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(5050, sum_of_v);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_v");
    }
    {
        rt::local!(l, list_i32_RecyclingZoneAllocator_i32);
        list_i32_RecyclingZoneAllocator_i32::ctor_RecyclingZoneAllocator_i32_ref(l, zone_allocator);
        let _l = rt::guard(l);
        let mut i: i32 = 1;
        while i <= 100 {
            list_i32_RecyclingZoneAllocator_i32::__Cr_push_back_i32_ref_a5b70(l, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_l: i32 = 0;
        let mut begin_2 = list_i32_RecyclingZoneAllocator_i32::begin(l);
        let end_2 = list_i32_RecyclingZoneAllocator_i32::end(l);
        while __Cr_op_ne_T_T_62e59::<i32>(begin_2, end_2) {
            let mut i = *begin_2.op_deref();
            sum_of_l = sum_of_l.wrapping_add(i);
            __list_iterator::<i32>::op_inc(&raw mut begin_2);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(5050, sum_of_l);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_l");
    }
    {
        rt::local!(s, set_i32_less_i32_0a0e);
        set_i32_less_i32_0a0e::ctor_RecyclingZoneAllocator_i32_ref(s, zone_allocator);
        let _s = rt::guard(s);
        let mut i: i32 = 1;
        while i <= 100 {
            set_i32_less_i32_0a0e::__Cr_insert_i32_ref_509ea(s, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_s: i32 = 0;
        let mut begin_3 = set_i32_less_i32_0a0e::__Cr_begin_7a6e7::<__Cr___tree_node_51565<i32>>(s);
        let end_3 = set_i32_less_i32_0a0e::__Cr_end_fab3b::<__Cr___tree_node_51565<i32>>(s);
        while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(begin_3, end_3) {
            let mut i = *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_3);
            sum_of_s = sum_of_s.wrapping_add(i);
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_3);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(5050, sum_of_s);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_s");
    }
}

pub unsafe fn TestWithStdContainers_ZoneAllocator() {
    rt::local!(accounting_allocator, AccountingAllocator);
    AccountingAllocator::ctor(accounting_allocator);
    let _accounting_allocator = rt::guard(accounting_allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, accounting_allocator, c"TestWithStdContainers".as_ptr());
    let _zone = rt::guard(zone);
    let zone_allocator = ZoneAllocator::<i32>::new(zone);
    // Vector does not require allocator rebinding, list and set do.
    {
        rt::local!(v, vector_i32_ZoneIntAllocator);
        vector_i32_ZoneIntAllocator::ctor(v, 10, zone_allocator);
        let _v = rt::guard(v);
        let mut i: i32 = 1;
        while i <= 100 {
            vector_i32_ZoneIntAllocator::__Cr_push_back_i32_ref_21c4a(v, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_v: i32 = 0;
        for i in rt::values(vector_i32_ZoneIntAllocator::begin(v).__i_, vector_i32_ZoneIntAllocator::end(v).__i_) {
            sum_of_v = sum_of_v.wrapping_add(i);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(5050, sum_of_v);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_v");
    }
    {
        rt::local!(l, list_i32_ZoneIntAllocator);
        list_i32_ZoneIntAllocator::ctor(l, zone_allocator);
        let _l = rt::guard(l);
        let mut i: i32 = 1;
        while i <= 100 {
            list_i32_ZoneIntAllocator::__Cr_push_back_i32_ref_a7d40(l, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_l: i32 = 0;
        let mut begin_2 = list_i32_ZoneIntAllocator::begin(l);
        let end_2 = list_i32_ZoneIntAllocator::end(l);
        while __Cr_op_ne_T_T_62e59::<i32>(begin_2, end_2) {
            let mut i = *begin_2.op_deref();
            sum_of_l = sum_of_l.wrapping_add(i);
            __list_iterator::<i32>::op_inc(&raw mut begin_2);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(5050, sum_of_l);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_l");
    }
    {
        rt::local!(s, set_i32_less_i32_ZoneIntAllocator);
        set_i32_less_i32_ZoneIntAllocator::ctor_ZoneIntAllocator_ref(s, zone_allocator);
        let _s = rt::guard(s);
        let mut i: i32 = 1;
        while i <= 100 {
            set_i32_less_i32_ZoneIntAllocator::__Cr_insert_i32_ref_c7de8(s, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_s: i32 = 0;
        let mut begin_3 = set_i32_less_i32_ZoneIntAllocator::__Cr_begin_7a6e7::<__Cr___tree_node_51565<i32>>(s);
        let end_3 = set_i32_less_i32_ZoneIntAllocator::__Cr_end_fab3b::<__Cr___tree_node_51565<i32>>(s);
        while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(begin_3, end_3) {
            let mut i = *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_3);
            sum_of_s = sum_of_s.wrapping_add(i);
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_3);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(5050, sum_of_s);
        rt::check!(_cmp, V8_Fatal, c"5050 == sum_of_s");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocatorTest_UseWithStdContainers_Test {
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const ZoneAllocatorTest_UseWithStdContainers_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneAllocatorTest_UseWithStdContainers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneAllocatorTest_UseWithStdContainers_Test_test_info_() {
    *ZoneAllocatorTest_UseWithStdContainers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f98);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UseWithStdContainers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_1f98::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneAllocatorTest_UseWithStdContainers_Test>>(
                    TestFactoryImpl::<ZoneAllocatorTest_UseWithStdContainers_Test>::internal_new_7d0c8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneAllocatorTest_UseWithStdContainers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseSameSize_Test {
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_ReuseSameSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(accounting_allocator, AccountingAllocator);
        AccountingAllocator::ctor(accounting_allocator);
        let _accounting_allocator = rt::guard(accounting_allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated, 10);
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10),
            allocated,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated");
    }
}

pub static RecyclingZoneAllocatorTest_ReuseSameSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_ReuseSameSize_Test_test_info_() {
    *RecyclingZoneAllocatorTest_ReuseSameSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseSameSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_f7fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RecyclingZoneAllocatorTest_ReuseSameSize_Test>>(
                    TestFactoryImpl::<RecyclingZoneAllocatorTest_ReuseSameSize_Test>::internal_new_877e4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_ReuseSameSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseSmallerSize_Test {
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(accounting_allocator, AccountingAllocator);
        AccountingAllocator::ctor(accounting_allocator);
        let _accounting_allocator = rt::guard(accounting_allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 100);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated, 100);
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10),
            allocated,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated");
    }
}

pub static RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_test_info_() {
    *RecyclingZoneAllocatorTest_ReuseSmallerSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b521);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseSmallerSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_b521::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RecyclingZoneAllocatorTest_ReuseSmallerSize_Test>>(
                    TestFactoryImpl::<RecyclingZoneAllocatorTest_ReuseSmallerSize_Test>::internal_new_aec35(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_ReuseSmallerSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test {
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(accounting_allocator, AccountingAllocator);
        AccountingAllocator::ctor(accounting_allocator);
        let _accounting_allocator = rt::guard(accounting_allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        // The sizeof(FreeBlock) will be larger than a single int, so we can't keep
        // store the free list in the deallocated block.
        let allocated = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 1);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated, 1);
        let _cmp = base_CmpNEImpl_T_T_425_71631::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 1),
            allocated,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(1) != allocated");
    }
}

pub static RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_test_info_() {
    *RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ca8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontReuseTooSmallSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                76,
            ),
            unique_ptr_1ca8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test>>(
                    TestFactoryImpl::<RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test>::internal_new_11a31(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_DontReuseTooSmallSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_ReuseMultipleSize_Test {
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(accounting_allocator, AccountingAllocator);
        AccountingAllocator::ctor(accounting_allocator);
        let _accounting_allocator = rt::guard(accounting_allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated1 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10);
        let allocated2 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 20);
        let allocated3 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 30);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated1, 10);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated2, 20);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated3, 30);
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10),
            allocated3,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated3");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10),
            allocated2,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated2");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10),
            allocated1,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(10) == allocated1");
    }
}

pub static RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_test_info_() {
    *RecyclingZoneAllocatorTest_ReuseMultipleSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8973);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseMultipleSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_8973::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RecyclingZoneAllocatorTest_ReuseMultipleSize_Test>>(
                    TestFactoryImpl::<RecyclingZoneAllocatorTest_ReuseMultipleSize_Test>::internal_new_5e7cc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_ReuseMultipleSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test {
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(accounting_allocator, AccountingAllocator);
        AccountingAllocator::ctor(accounting_allocator);
        let _accounting_allocator = rt::guard(accounting_allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, accounting_allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated1 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10);
        let allocated2 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 5);
        let allocated3 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated1, 10);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated2, 5);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated3, 10);
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 5),
            allocated3,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(5) == allocated3");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 5),
            allocated1,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(5) == allocated1");
        let _cmp = base_CmpNEImpl_T_T_425_71631::<i32>(
            RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 5),
            allocated2,
        );
        rt::check!(_cmp, V8_Fatal, c"zone_allocator.allocate(5) != allocated2");
    }
}

pub static RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_test_info_() {
    *RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5fdf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontChainSmallerSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_5fdf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test>>(
                    TestFactoryImpl::<RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test>::internal_new_161b9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_DontChainSmallerSizes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTest_UseWithStdContainers_Test {
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RecyclingZoneAllocatorTest_UseWithStdContainers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { TestWithStdContainers_RecyclingZoneAllocator(); }
}

pub static RecyclingZoneAllocatorTest_UseWithStdContainers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RecyclingZoneAllocatorTest_UseWithStdContainers_Test_test_info_() {
    *RecyclingZoneAllocatorTest_UseWithStdContainers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a30f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UseWithStdContainers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_a30f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RecyclingZoneAllocatorTest_UseWithStdContainers_Test>>(
                    TestFactoryImpl::<RecyclingZoneAllocatorTest_UseWithStdContainers_Test>::internal_new_87a60(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTest_UseWithStdContainers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}
