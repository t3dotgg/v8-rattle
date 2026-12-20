// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-allocator-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::lib::functional::less;
use crate::lib::list::{CreateNode_2, __list_imp_2, __list_iterator, __list_node, list_2, ne};
use crate::lib::memory::{
    UniquePtrRecyclingZoneAllocatorTestDontChainSmallerSizesTest,
    UniquePtrRecyclingZoneAllocatorTestDontReuseTooSmallSizeTest,
    UniquePtrRecyclingZoneAllocatorTestReuseMultipleSizeTest, UniquePtrRecyclingZoneAllocatorTestReuseSameSizeTest,
    UniquePtrRecyclingZoneAllocatorTestReuseSmallerSizeTest,
    UniquePtrRecyclingZoneAllocatorTestUseWithStdContainersTest, UniquePtrZoneAllocatorTestUseWithStdContainersTest,
    allocator, make_unique, unique_ptr_2,
};
use crate::lib::set::set;
use crate::lib::split_buffer::__split_buffer_2;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeConstIteratorI32, __tree_2, __tree_node_2, __tree_node_destructor, ne_tree_const_iterator};
use crate::lib::vector::{VectorConstructTransaction, vector_2};
use crate::src::base::logging::{check_eq, cmp_eq_impl_ptr_2, cmp_ne_impl_ptr, v8_fatal};
use crate::src::common::code_memory_access;
use crate::src::common::code_memory_access::Allocate;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_platform_with_default_platform_mixin;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn test_with_std_containers<T: Copy, U: Copy, V: Copy>()
where
    VectorConstructTransaction<i32, T, vector_2<i32, T>>: rt::Destroy,
    __split_buffer_2<i32, T>: rt::Destroy,
    unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<V>>: rt::Destroy,
    vector_2<i32, T>: rt::Destroy,
    list_2<i32, T, U>: rt::Destroy,
    set<i32, less<i32>, T, __tree_2<i32, less<i32>, T, V>>: rt::Destroy,
    T: New<*mut Zone, false, (), (), (), false> + Allocate<i32>,
    U: code_memory_access::New<T, i32>,
    __list_imp_2<i32, T, U>: CreateNode_2<i32, *const i32>,
    V: code_memory_access::New<T, i32> + Allocate<__tree_node_2<i32>>,
{
    rt::object!(accounting_allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(accounting_allocator, c"TestWithStdContainers".as_ptr()));
    let zone_allocator = <T as New<*mut Zone, false, (), (), (), false>>::new(zone);
    // Vector does not require allocator rebinding, list and set do.
    {
        rt::object!(v = vector_2::<i32, T>::construct(10, zone_allocator));
        let mut i: i32 = 1;
        while i <= 100 {
            vector_2::<i32, T>::push_back(v, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_v: i32 = 0;
        for i in rt::values(vector_2::<i32, T>::begin(v).__i, vector_2::<i32, T>::end(v).__i) {
            sum_of_v = sum_of_v.wrapping_add(i);
        }
        check_eq!(5050, sum_of_v, c"5050 == sum_of_v");
    }
    {
        rt::object!(l = list_2::<i32, T, U>::construct(zone_allocator));
        let mut i: i32 = 1;
        while i <= 100 {
            list_2::<i32, T, U>::push_back(l, &raw const i);
            i = i.wrapping_add(1);
        }
        let mut sum_of_l: i32 = 0;
        let mut begin = list_2::<i32, T, U>::begin(l);
        let end = list_2::<i32, T, U>::end(l);
        while ne::<i32>(begin, end) {
            let mut i = *begin.deref();
            sum_of_l = sum_of_l.wrapping_add(i);
            __list_iterator::<i32>::inc(&raw mut begin);
        }
        check_eq!(5050, sum_of_l, c"5050 == sum_of_l");
    }
    {
        rt::object!(set<i32, less<i32>, T, __tree_2<i32, less<i32>, T, V>>, s = set::<i32, less<i32>, T, __tree_2<i32, less<i32>, T, V>>::construct_with_a::<T>(zone_allocator));
        let mut i: i32 = 1;
        while i <= 100 {
            set::<i32, less<i32>, T, __tree_2<i32, less<i32>, T, V>>::insert::<__tree_node_2<i32>, (), (), ()>(
                s,
                &raw const i,
            );
            i = i.wrapping_add(1);
        }
        let mut sum_of_s: i32 = 0;
        let mut begin = set::<i32, less<i32>, T, __tree_2<i32, less<i32>, T, V>>::begin_2(s);
        let end = set::<i32, less<i32>, T, __tree_2<i32, less<i32>, T, V>>::end_2(s);
        while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(begin, end) {
            let mut i = *TreeConstIteratorI32::deref::<i32>(&raw const begin);
            sum_of_s = sum_of_s.wrapping_add(i);
            TreeConstIteratorI32::inc(&raw mut begin);
        }
        check_eq!(5050, sum_of_s, c"5050 == sum_of_s");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocatorTestUseWithStdContainersTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl ZoneAllocatorTestUseWithStdContainersTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_with_std_containers::<
            ZoneAllocator<i32>,
            ZoneAllocator<__list_node<i32>>,
            ZoneAllocator<__tree_node_2<i32>>,
        >();
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneAllocatorTestUseWithStdContainersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UseWithStdContainers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrZoneAllocatorTestUseWithStdContainersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneAllocatorTestUseWithStdContainersTest>>(TestFactoryImplVtable::<ZoneAllocatorTestUseWithStdContainersTest>::new_zone_allocator_test_use_with_std_containers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneAllocatorTestUseWithStdContainersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocatorTestUseWithStdContainersTestVtable {
    pub destroy: unsafe fn(*mut ZoneAllocatorTestUseWithStdContainersTest),
    pub delete: unsafe fn(*mut ZoneAllocatorTestUseWithStdContainersTest),
    pub set_up: unsafe fn(*mut ZoneAllocatorTestUseWithStdContainersTest),
    pub tear_down: unsafe fn(*mut ZoneAllocatorTestUseWithStdContainersTest),
    pub test_body: unsafe fn(*mut ZoneAllocatorTestUseWithStdContainersTest),
    pub setup: unsafe fn(*mut ZoneAllocatorTestUseWithStdContainersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneAllocatorTestUseWithStdContainersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneAllocatorTestUseWithStdContainersTestVtable {
        destroy: ZoneAllocatorTestUseWithStdContainersTest::destroy,
        delete: |p0| unsafe {
            ZoneAllocatorTestUseWithStdContainersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneAllocatorTestUseWithStdContainersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestReuseSameSizeTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RecyclingZoneAllocatorTestReuseSameSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".as_ptr()));
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated, 10);
        let _cmp =
            cmp_eq_impl_ptr_2::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10), allocated);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(10) == allocated");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SAME_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_reuse_same_size_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SAME_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRecyclingZoneAllocatorTestReuseSameSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReuseSameSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrRecyclingZoneAllocatorTestReuseSameSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RecyclingZoneAllocatorTestReuseSameSizeTest>>(TestFactoryImplVtable::<RecyclingZoneAllocatorTestReuseSameSizeTest>::new_recycling_zone_allocator_test_reuse_same_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTestReuseSameSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SAME_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestReuseSameSizeTestVtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSameSizeTest),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSameSizeTest),
    pub set_up: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSameSizeTest),
    pub tear_down: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSameSizeTest),
    pub test_body: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSameSizeTest),
    pub setup: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSameSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SAME_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTestReuseSameSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTestReuseSameSizeTestVtable {
        destroy: RecyclingZoneAllocatorTestReuseSameSizeTest::destroy,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTestReuseSameSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RecyclingZoneAllocatorTestReuseSameSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestReuseSmallerSizeTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RecyclingZoneAllocatorTestReuseSmallerSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".as_ptr()));
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 100);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated, 100);
        let _cmp =
            cmp_eq_impl_ptr_2::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10), allocated);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(10) == allocated");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SMALLER_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_reuse_smaller_size_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SMALLER_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRecyclingZoneAllocatorTestReuseSmallerSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReuseSmallerSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrRecyclingZoneAllocatorTestReuseSmallerSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RecyclingZoneAllocatorTestReuseSmallerSizeTest>>(TestFactoryImplVtable::<RecyclingZoneAllocatorTestReuseSmallerSizeTest>::new_recycling_zone_allocator_test_reuse_smaller_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTestReuseSmallerSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SMALLER_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestReuseSmallerSizeTestVtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSmallerSizeTest),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSmallerSizeTest),
    pub set_up: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSmallerSizeTest),
    pub tear_down: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSmallerSizeTest),
    pub test_body: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSmallerSizeTest),
    pub setup: unsafe fn(*mut RecyclingZoneAllocatorTestReuseSmallerSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SMALLER_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTestReuseSmallerSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTestReuseSmallerSizeTestVtable {
        destroy: RecyclingZoneAllocatorTestReuseSmallerSizeTest::destroy,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTestReuseSmallerSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RecyclingZoneAllocatorTestReuseSmallerSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".as_ptr()));
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        // The sizeof(FreeBlock) will be larger than a single int, so we can't keep
        // store the free list in the deallocated block.
        let allocated = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 1);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated, 1);
        let _cmp =
            cmp_ne_impl_ptr::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 1), allocated);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(1) != allocated");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_DONT_REUSE_TOO_SMALL_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_dont_reuse_too_small_size_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_DONT_REUSE_TOO_SMALL_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRecyclingZoneAllocatorTestDontReuseTooSmallSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontReuseTooSmallSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrRecyclingZoneAllocatorTestDontReuseTooSmallSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest>>(TestFactoryImplVtable::<RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest>::new_recycling_zone_allocator_test_dont_reuse_too_small_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RECYCLING_ZONE_ALLOCATOR_TEST_DONT_REUSE_TOO_SMALL_SIZE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestDontReuseTooSmallSizeTestVtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest),
    pub set_up: unsafe fn(*mut RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest),
    pub tear_down: unsafe fn(*mut RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest),
    pub test_body: unsafe fn(*mut RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest),
    pub setup:
        unsafe fn(*mut RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_DONT_REUSE_TOO_SMALL_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTestDontReuseTooSmallSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTestDontReuseTooSmallSizeTestVtable {
        destroy: RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest::destroy,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestReuseMultipleSizeTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RecyclingZoneAllocatorTestReuseMultipleSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".as_ptr()));
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated1 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10);
        let allocated2 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 20);
        let allocated3 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 30);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated1, 10);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated2, 20);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated3, 30);
        let _cmp =
            cmp_eq_impl_ptr_2::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10), allocated3);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(10) == allocated3");
        let _cmp =
            cmp_eq_impl_ptr_2::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10), allocated2);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(10) == allocated2");
        let _cmp =
            cmp_eq_impl_ptr_2::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10), allocated1);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(10) == allocated1");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_MULTIPLE_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_reuse_multiple_size_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_MULTIPLE_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRecyclingZoneAllocatorTestReuseMultipleSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReuseMultipleSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrRecyclingZoneAllocatorTestReuseMultipleSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RecyclingZoneAllocatorTestReuseMultipleSizeTest>>(TestFactoryImplVtable::<RecyclingZoneAllocatorTestReuseMultipleSizeTest>::new_recycling_zone_allocator_test_reuse_multiple_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTestReuseMultipleSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_MULTIPLE_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestReuseMultipleSizeTestVtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTestReuseMultipleSizeTest),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTestReuseMultipleSizeTest),
    pub set_up: unsafe fn(*mut RecyclingZoneAllocatorTestReuseMultipleSizeTest),
    pub tear_down: unsafe fn(*mut RecyclingZoneAllocatorTestReuseMultipleSizeTest),
    pub test_body: unsafe fn(*mut RecyclingZoneAllocatorTestReuseMultipleSizeTest),
    pub setup: unsafe fn(*mut RecyclingZoneAllocatorTestReuseMultipleSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_MULTIPLE_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTestReuseMultipleSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTestReuseMultipleSizeTestVtable {
        destroy: RecyclingZoneAllocatorTestReuseMultipleSizeTest::destroy,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTestReuseMultipleSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RecyclingZoneAllocatorTestReuseMultipleSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestDontChainSmallerSizesTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RecyclingZoneAllocatorTestDontChainSmallerSizesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".as_ptr()));
        let mut zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated1 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10);
        let allocated2 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 5);
        let allocated3 = RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 10);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated1, 10);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated2, 5);
        RecyclingZoneAllocator::<i32>::deallocate(&raw mut zone_allocator, allocated3, 10);
        let _cmp =
            cmp_eq_impl_ptr_2::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 5), allocated3);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(5) == allocated3");
        let _cmp =
            cmp_eq_impl_ptr_2::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 5), allocated1);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(5) == allocated1");
        let _cmp =
            cmp_ne_impl_ptr::<i32>(RecyclingZoneAllocator::<i32>::allocate(&raw mut zone_allocator, 5), allocated2);
        rt::check!(_cmp, v8_fatal, c"zone_allocator.allocate(5) != allocated2");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_DONT_CHAIN_SMALLER_SIZES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_dont_chain_smaller_sizes_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_DONT_CHAIN_SMALLER_SIZES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRecyclingZoneAllocatorTestDontChainSmallerSizesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontChainSmallerSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrRecyclingZoneAllocatorTestDontChainSmallerSizesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RecyclingZoneAllocatorTestDontChainSmallerSizesTest>>(TestFactoryImplVtable::<RecyclingZoneAllocatorTestDontChainSmallerSizesTest>::new_recycling_zone_allocator_test_dont_chain_smaller_sizes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTestDontChainSmallerSizesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RECYCLING_ZONE_ALLOCATOR_TEST_DONT_CHAIN_SMALLER_SIZES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestDontChainSmallerSizesTestVtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTestDontChainSmallerSizesTest),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTestDontChainSmallerSizesTest),
    pub set_up: unsafe fn(*mut RecyclingZoneAllocatorTestDontChainSmallerSizesTest),
    pub tear_down: unsafe fn(*mut RecyclingZoneAllocatorTestDontChainSmallerSizesTest),
    pub test_body: unsafe fn(*mut RecyclingZoneAllocatorTestDontChainSmallerSizesTest),
    pub setup:
        unsafe fn(*mut RecyclingZoneAllocatorTestDontChainSmallerSizesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_DONT_CHAIN_SMALLER_SIZES_TEST_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTestDontChainSmallerSizesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTestDontChainSmallerSizesTestVtable {
        destroy: RecyclingZoneAllocatorTestDontChainSmallerSizesTest::destroy,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTestDontChainSmallerSizesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RecyclingZoneAllocatorTestDontChainSmallerSizesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestUseWithStdContainersTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RecyclingZoneAllocatorTestUseWithStdContainersTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_with_std_containers::<
            RecyclingZoneAllocator<i32>,
            RecyclingZoneAllocator<__list_node<i32>>,
            RecyclingZoneAllocator<__tree_node_2<i32>>,
        >();
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_use_with_std_containers_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRecyclingZoneAllocatorTestUseWithStdContainersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RecyclingZoneAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UseWithStdContainers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-allocator-unittest.cc".as_ptr(),
                120,
            ),
            UniquePtrRecyclingZoneAllocatorTestUseWithStdContainersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RecyclingZoneAllocatorTestUseWithStdContainersTest>>(TestFactoryImplVtable::<RecyclingZoneAllocatorTestUseWithStdContainersTest>::new_recycling_zone_allocator_test_use_with_std_containers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RecyclingZoneAllocatorTestUseWithStdContainersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RECYCLING_ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorTestUseWithStdContainersTestVtable {
    pub destroy: unsafe fn(*mut RecyclingZoneAllocatorTestUseWithStdContainersTest),
    pub delete: unsafe fn(*mut RecyclingZoneAllocatorTestUseWithStdContainersTest),
    pub set_up: unsafe fn(*mut RecyclingZoneAllocatorTestUseWithStdContainersTest),
    pub tear_down: unsafe fn(*mut RecyclingZoneAllocatorTestUseWithStdContainersTest),
    pub test_body: unsafe fn(*mut RecyclingZoneAllocatorTestUseWithStdContainersTest),
    pub setup: unsafe fn(*mut RecyclingZoneAllocatorTestUseWithStdContainersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RecyclingZoneAllocatorTestUseWithStdContainersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecyclingZoneAllocatorTestUseWithStdContainersTestVtable {
        destroy: RecyclingZoneAllocatorTestUseWithStdContainersTest::destroy,
        delete: |p0| unsafe {
            RecyclingZoneAllocatorTestUseWithStdContainersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RecyclingZoneAllocatorTestUseWithStdContainersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
