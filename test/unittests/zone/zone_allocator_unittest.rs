// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-allocator-unittest.cc

use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional::less;
use crate::lib::list::{CreateNodeI32, __list_imp_2, __list_node, list_2, ne};
use crate::lib::memory::{
    UniquePtrRecyclingZoneAllocatorTestDontChainSmallerSizesTest,
    UniquePtrRecyclingZoneAllocatorTestDontReuseTooSmallSizeTest,
    UniquePtrRecyclingZoneAllocatorTestReuseMultipleSizeTest, UniquePtrRecyclingZoneAllocatorTestReuseSameSizeTest,
    UniquePtrRecyclingZoneAllocatorTestReuseSmallerSizeTest,
    UniquePtrRecyclingZoneAllocatorTestUseWithStdContainersTest, UniquePtrZoneAllocatorTestUseWithStdContainersTest,
    allocator, allocator_traits, make_unique, unique_ptr_2,
};
use crate::lib::set::set;
use crate::lib::split_buffer::{AllocateAtLeast, __split_buffer_2};
use crate::lib::string::string;
use crate::lib::tree::{__tree_2, __tree_node_2, __tree_node_destructor, ne_tree_const_iterator};
use crate::lib::vector::{VectorConstructTransaction, vector_2};
use crate::src::base::logging::{check_eq, check_ne};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator, ZoneIntAllocator};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_platform_with_default_platform_mixin;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{Allocate, New};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn test_with_std_containers<T: Copy, U: Copy, V: Copy>()
where
    VectorConstructTransaction<i32, T, vector_2<i32, T>>: rt::Destroy,
    __split_buffer_2<i32, T>: rt::Destroy,
    unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<V>>: rt::Destroy,
    vector_2<i32, T>: rt::Destroy,
    list_2<i32, T, U>: rt::Destroy,
    set<i32, less<i32>, T, __tree_2<i32, less<i32>, T, V>>: rt::Destroy,
    T: NewWithZone<Ptr<Zone>, false, (), (), (), false>,
    Ptr<T>: AllocateAtLeast<i32, allocator_traits<T>>,
    U: New<T, i32>,
    __list_imp_2<i32, T, U>: CreateNodeI32<i32, Ptr<i32>>,
    V: New<T, i32>,
    allocator_traits<V>: Allocate<V, __tree_node_2<i32>>,
{
    rt::object!(accounting_allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(accounting_allocator, c"TestWithStdContainers".p()));
    let zone_allocator = <T as NewWithZone<Ptr<Zone>, false, (), (), (), false>>::new(zone);
    // Vector does not require allocator rebinding, list and set do.
    {
        rt::scoped!(vector_2<i32, T>, v = vector_2::<i32, T>::with_n(10, zone_allocator));
        let mut i: i32 = 1;
        while i <= 100 {
            v.push_back(i.p());
            i = i.wrapping_add(1);
        }
        let mut sum_of_v: i32 = 0;
        for i in rt::values(v.begin().__i, v.end().__i) {
            sum_of_v = sum_of_v.wrapping_add(i);
        }
        check_eq!(5050, sum_of_v, c"5050 == sum_of_v");
    }
    {
        rt::object!(l = list_2::<i32, T, U>::construct(zone_allocator));
        let mut i: i32 = 1;
        while i <= 100 {
            l.push_back(i.p());
            i = i.wrapping_add(1);
        }
        let mut sum_of_l: i32 = 0;
        let begin = l.begin();
        let end = l.end();
        while ne(begin, end) {
            let mut i = *begin.deref();
            sum_of_l = sum_of_l.wrapping_add(i);
            begin.inc();
        }
        check_eq!(5050, sum_of_l, c"5050 == sum_of_l");
    }
    rt::object!(s = set::<i32, less<i32>, T, __tree_2<i32, less<i32>, T, V>>::construct_with_value(zone_allocator));
    let mut i: i32 = 1;
    while i <= 100 {
        s.insert_copy_2(i.p());
        i = i.wrapping_add(1);
    }
    let mut sum_of_s: i32 = 0;
    let begin = s.begin_mut_2();
    let end = s.end_mut_2();
    while ne_tree_const_iterator(begin, end) {
        let mut i = *begin.deref();
        sum_of_s = sum_of_s.wrapping_add(i);
        begin.inc();
    }
    check_eq!(5050, sum_of_s, c"5050 == sum_of_s");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocatorTestUseWithStdContainersTest {
    pub base: TestWithPlatform,
}

rt::derives!(ZoneAllocatorTestUseWithStdContainersTest, base: TestWithPlatform);

impl ZoneAllocatorTestUseWithStdContainersTest {
    pub unsafe fn test_body(&self) {
        test_with_std_containers::<ZoneIntAllocator, ZoneAllocator<__list_node<i32>>, ZoneAllocator<__tree_node_2<i32>>>(
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"UseWithStdContainers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 50)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 50), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 50), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneAllocatorTestUseWithStdContainersTest>(TestFactoryImpl::<ZoneAllocatorTestUseWithStdContainersTest>::new_zone_allocator_test_use_with_std_containers_test())).0).release().cast())
    };
}

impl ZoneAllocatorTestUseWithStdContainersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: ZoneAllocatorTestUseWithStdContainersTestVtable {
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
pub struct RecyclingZoneAllocatorTestReuseSameSizeTest {
    pub base: TestWithPlatform,
}

rt::derives!(RecyclingZoneAllocatorTestReuseSameSizeTest, base: TestWithPlatform);

impl RecyclingZoneAllocatorTestReuseSameSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".p()));
        let zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated = zone_allocator.allocate(10);
        zone_allocator.deallocate(allocated, 10);
        check_eq!(zone_allocator.allocate(10), allocated, c"zone_allocator.allocate(10) == allocated");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SAME_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_reuse_same_size_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SAME_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RecyclingZoneAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReuseSameSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 56)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 56), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 56), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRecyclingZoneAllocatorTestReuseSameSizeTest>(TestFactoryImpl::<RecyclingZoneAllocatorTestReuseSameSizeTest>::new_recycling_zone_allocator_test_reuse_same_size_test())).0).release().cast())
    };
}

impl RecyclingZoneAllocatorTestReuseSameSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SAME_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RecyclingZoneAllocatorTestReuseSameSizeTestVtable {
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
pub struct RecyclingZoneAllocatorTestReuseSmallerSizeTest {
    pub base: TestWithPlatform,
}

rt::derives!(RecyclingZoneAllocatorTestReuseSmallerSizeTest, base: TestWithPlatform);

impl RecyclingZoneAllocatorTestReuseSmallerSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".p()));
        let zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated = zone_allocator.allocate(100);
        zone_allocator.deallocate(allocated, 100);
        check_eq!(zone_allocator.allocate(10), allocated, c"zone_allocator.allocate(10) == allocated");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SMALLER_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_reuse_smaller_size_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SMALLER_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RecyclingZoneAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReuseSmallerSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 66), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRecyclingZoneAllocatorTestReuseSmallerSizeTest>(TestFactoryImpl::<RecyclingZoneAllocatorTestReuseSmallerSizeTest>::new_recycling_zone_allocator_test_reuse_smaller_size_test())).0).release().cast())
    };
}

impl RecyclingZoneAllocatorTestReuseSmallerSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_SMALLER_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RecyclingZoneAllocatorTestReuseSmallerSizeTestVtable {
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
pub struct RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest {
    pub base: TestWithPlatform,
}

rt::derives!(RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest, base: TestWithPlatform);

impl RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".p()));
        let zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        // The sizeof(FreeBlock) will be larger than a single int, so we can't keep
        // store the free list in the deallocated block.
        let allocated = zone_allocator.allocate(1);
        zone_allocator.deallocate(allocated, 1);
        check_ne!(zone_allocator.allocate(1), allocated, c"zone_allocator.allocate(1) != allocated");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_DONT_REUSE_TOO_SMALL_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_dont_reuse_too_small_size_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_DONT_REUSE_TOO_SMALL_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RecyclingZoneAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontReuseTooSmallSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 76)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 76), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 76), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRecyclingZoneAllocatorTestDontReuseTooSmallSizeTest>(TestFactoryImpl::<RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest>::new_recycling_zone_allocator_test_dont_reuse_too_small_size_test())).0).release().cast())
    };
}

impl RecyclingZoneAllocatorTestDontReuseTooSmallSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RECYCLING_ZONE_ALLOCATOR_TEST_DONT_REUSE_TOO_SMALL_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RecyclingZoneAllocatorTestDontReuseTooSmallSizeTestVtable {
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
pub struct RecyclingZoneAllocatorTestReuseMultipleSizeTest {
    pub base: TestWithPlatform,
}

rt::derives!(RecyclingZoneAllocatorTestReuseMultipleSizeTest, base: TestWithPlatform);

impl RecyclingZoneAllocatorTestReuseMultipleSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".p()));
        let zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated1 = zone_allocator.allocate(10);
        let allocated2 = zone_allocator.allocate(20);
        let allocated3 = zone_allocator.allocate(30);
        zone_allocator.deallocate(allocated1, 10);
        zone_allocator.deallocate(allocated2, 20);
        zone_allocator.deallocate(allocated3, 30);
        check_eq!(zone_allocator.allocate(10), allocated3, c"zone_allocator.allocate(10) == allocated3");
        check_eq!(zone_allocator.allocate(10), allocated2, c"zone_allocator.allocate(10) == allocated2");
        check_eq!(zone_allocator.allocate(10), allocated1, c"zone_allocator.allocate(10) == allocated1");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_MULTIPLE_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_reuse_multiple_size_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_MULTIPLE_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RecyclingZoneAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReuseMultipleSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 88), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRecyclingZoneAllocatorTestReuseMultipleSizeTest>(TestFactoryImpl::<RecyclingZoneAllocatorTestReuseMultipleSizeTest>::new_recycling_zone_allocator_test_reuse_multiple_size_test())).0).release().cast())
    };
}

impl RecyclingZoneAllocatorTestReuseMultipleSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RECYCLING_ZONE_ALLOCATOR_TEST_REUSE_MULTIPLE_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RecyclingZoneAllocatorTestReuseMultipleSizeTestVtable {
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
pub struct RecyclingZoneAllocatorTestDontChainSmallerSizesTest {
    pub base: TestWithPlatform,
}

rt::derives!(RecyclingZoneAllocatorTestDontChainSmallerSizesTest, base: TestWithPlatform);

impl RecyclingZoneAllocatorTestDontChainSmallerSizesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(accounting_allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(accounting_allocator, c"TestBody".p()));
        let zone_allocator = RecyclingZoneAllocator::<i32>::new(zone);
        let allocated1 = zone_allocator.allocate(10);
        let allocated2 = zone_allocator.allocate(5);
        let allocated3 = zone_allocator.allocate(10);
        zone_allocator.deallocate(allocated1, 10);
        zone_allocator.deallocate(allocated2, 5);
        zone_allocator.deallocate(allocated3, 10);
        check_eq!(zone_allocator.allocate(5), allocated3, c"zone_allocator.allocate(5) == allocated3");
        check_eq!(zone_allocator.allocate(5), allocated1, c"zone_allocator.allocate(5) == allocated1");
        check_ne!(zone_allocator.allocate(5), allocated2, c"zone_allocator.allocate(5) != allocated2");
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_DONT_CHAIN_SMALLER_SIZES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_dont_chain_smaller_sizes_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_DONT_CHAIN_SMALLER_SIZES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RecyclingZoneAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontChainSmallerSizes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 104), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRecyclingZoneAllocatorTestDontChainSmallerSizesTest>(TestFactoryImpl::<RecyclingZoneAllocatorTestDontChainSmallerSizesTest>::new_recycling_zone_allocator_test_dont_chain_smaller_sizes_test())).0).release().cast())
    };
}

impl RecyclingZoneAllocatorTestDontChainSmallerSizesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RECYCLING_ZONE_ALLOCATOR_TEST_DONT_CHAIN_SMALLER_SIZES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RecyclingZoneAllocatorTestDontChainSmallerSizesTestVtable {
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
pub struct RecyclingZoneAllocatorTestUseWithStdContainersTest {
    pub base: TestWithPlatform,
}

rt::derives!(RecyclingZoneAllocatorTestUseWithStdContainersTest, base: TestWithPlatform);

impl RecyclingZoneAllocatorTestUseWithStdContainersTest {
    pub unsafe fn test_body(&self) {
        test_with_std_containers::<
            RecyclingZoneAllocator<i32>,
            RecyclingZoneAllocator<__list_node<i32>>,
            RecyclingZoneAllocator<__tree_node_2<i32>>,
        >();
    }
}

pub static RECYCLING_ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_recycling_zone_allocator_test_use_with_std_containers_test_test_info() {
    *RECYCLING_ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RecyclingZoneAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"UseWithStdContainers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 120)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 120), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-allocator-unittest.cc".p(), 120), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRecyclingZoneAllocatorTestUseWithStdContainersTest>(TestFactoryImpl::<RecyclingZoneAllocatorTestUseWithStdContainersTest>::new_recycling_zone_allocator_test_use_with_std_containers_test())).0).release().cast())
    };
}

impl RecyclingZoneAllocatorTestUseWithStdContainersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RECYCLING_ZONE_ALLOCATOR_TEST_USE_WITH_STD_CONTAINERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: RecyclingZoneAllocatorTestUseWithStdContainersTestVtable {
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
