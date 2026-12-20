// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/persistent-unittest.cc

use crate::lib::map::{MapI32I32PairAllocator, __map_iterator, ne};
use crate::lib::memory::{UniquePtrPersistentMapTestRefTestTest, UniquePtrPersistentMapTestZipTest, allocator, make_unique};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeIteratorI32I32ValueType, TreeNodeI32I32, TreeNodeU32I32};
use crate::lib::tuple::{get_0_3, get_1_2, get_2_2};
use crate::lib::vector::{VectorI32MapAllocator, VectorI32PersistentMapAllocator};
use crate::src::base::hashing::hash_value_usize;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::persistent_map::{
    PersistentMapDoubleIteratorBadHash, PersistentMapIteratorBadHash, PersistentMapIteratorI32I32,
    PersistentMapZipIterableBadHash, PersistentMap_2,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneMapLess;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_persistent_map_test;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

/// A random distribution that produces both small values and arbitrary numbers.
pub unsafe fn small_big_distr(rand: *mut RandomNumberGenerator) -> i32 {
    rt::div(RandomNumberGenerator::next_int(rand), (RandomNumberGenerator::next_int(rand) / 100).max(1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl PersistentMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const PERSISTENT_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestVtable {
    pub destroy: unsafe fn(*mut PersistentMapTest),
    pub delete: unsafe fn(*mut PersistentMapTest),
    pub set_up: unsafe fn(*mut PersistentMapTest),
    pub tear_down: unsafe fn(*mut PersistentMapTest),
    pub test_body: unsafe fn(*mut PersistentMapTest),
    pub setup: unsafe fn(*mut PersistentMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_MAP_TEST_VTABLE: rt::Const<(rt::VTable<PersistentMapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentMapTestVtable {
            destroy: PersistentMapTest::destroy,
            delete: |p0| unsafe {
                PersistentMapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestRefTestTest {
    pub base: PersistentMapTest,
}

impl PersistentMapTestRefTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(rand = RandomNumberGenerator::construct_with_seed(92834738));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        rt::scoped!(VectorI32PersistentMapAllocator, pers_maps = VectorI32PersistentMapAllocator::new());
        VectorI32PersistentMapAllocator::emplace_back_zone(&raw mut pers_maps, zone);
        rt::object!(ref_maps = VectorI32MapAllocator::construct(1));
        for _ in 0..100000i32 {
            if RandomNumberGenerator::next_int_with_max(rand, 2) == 0 {
                // Read value;
                let key = small_big_distr(rand);
                if MapI32I32PairAllocator::count_i32(VectorI32MapAllocator::index(ref_maps, 0), &raw const key) > 0 {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"pers_maps[0].Get(key)".as_ptr(),
                            c"ref_maps[0][key]".as_ptr(),
                            <PersistentMap_2<i32>>::get(
                                VectorI32PersistentMapAllocator::index(&raw mut pers_maps, 0),
                                &raw const key,
                            ),
                            MapI32I32PairAllocator::index_5(VectorI32MapAllocator::index(ref_maps, 0), &raw const key),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    34,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                            return;
                        }
                    }
                } else {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"pers_maps[0].Get(key)".as_ptr(),
                            c"0".as_ptr(),
                            <PersistentMap_2<i32>>::get(
                                VectorI32PersistentMapAllocator::index(&raw mut pers_maps, 0),
                                &raw const key,
                            ),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    36,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                            return;
                        }
                    }
                }
            }
            if RandomNumberGenerator::next_int_with_max(rand, 2) == 0 {
                // Add value;
                let key = small_big_distr(rand);
                let value = small_big_distr(rand);
                <PersistentMap_2<i32>>::set(VectorI32PersistentMapAllocator::index(&raw mut pers_maps, 0), key, value);
                *MapI32I32PairAllocator::index_5(VectorI32MapAllocator::index(ref_maps, 0), &raw const key) = value;
            }
            if RandomNumberGenerator::next_int_with_max(rand, 1000) == 0 {
                // Create empty map.
                VectorI32PersistentMapAllocator::emplace_back_zone(&raw mut pers_maps, zone);
                VectorI32MapAllocator::emplace_back_i32_map(ref_maps);
            }
            if RandomNumberGenerator::next_int_with_max(rand, 100) == 0 {
                // Copy and move around maps.
                let num_maps = VectorI32PersistentMapAllocator::size(&raw const pers_maps) as i32;
                let source = RandomNumberGenerator::next_int_with_max(rand, num_maps.wrapping_sub(1)).wrapping_add(1);
                let target = RandomNumberGenerator::next_int_with_max(rand, num_maps.wrapping_sub(1)).wrapping_add(1);
                *VectorI32PersistentMapAllocator::index(&raw mut pers_maps, target as usize) =
                    *VectorI32PersistentMapAllocator::index(&raw mut pers_maps, 0);
                MapI32I32PairAllocator::assign_move(
                    VectorI32MapAllocator::index(ref_maps, target as usize),
                    VectorI32MapAllocator::index(ref_maps, 0),
                );
                *VectorI32PersistentMapAllocator::index(&raw mut pers_maps, 0) =
                    *VectorI32PersistentMapAllocator::index(&raw mut pers_maps, source as usize);
                MapI32I32PairAllocator::assign::<()>(
                    VectorI32MapAllocator::index(ref_maps, 0),
                    VectorI32MapAllocator::index(ref_maps, source as usize),
                );
            }
        }
        let mut i: usize = 0;
        while i < VectorI32PersistentMapAllocator::size(&raw const pers_maps) {
            {
                rt::object!(keys = SetI32Allocator::construct());
                let range = VectorI32PersistentMapAllocator::index(&raw mut pers_maps, i);
                let mut begin = <PersistentMap_2<i32>>::begin(range);
                let end = <PersistentMap_2<i32>>::end(range);
                while PersistentMapIteratorI32I32::ne(&raw const begin, &raw const end) {
                    let pair = PersistentMapIteratorI32I32::deref_2(&raw const begin);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"keys.count(pair.first)".as_ptr(),
                            c"0u".as_ptr(),
                            &SetI32Allocator::count_2(keys, &raw const pair.first),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    65,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                            return;
                        }
                    }
                    SetI32Allocator::insert_4(keys, &raw const pair.first);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"ref_maps[i][pair.first]".as_ptr(),
                            c"pair.second".as_ptr(),
                            MapI32I32PairAllocator::index_5(
                                VectorI32MapAllocator::index(ref_maps, i),
                                &raw const pair.first,
                            ),
                            &raw const pair.second,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    67,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                            return;
                        }
                    }
                    PersistentMapIteratorI32I32::inc_i32(&raw mut begin);
                }
                let range_2 = VectorI32MapAllocator::index(ref_maps, i);
                let mut begin_2 = MapI32I32PairAllocator::begin_2(range_2);
                let end_2 = MapI32I32PairAllocator::end_2(range_2);
                while ne::<i32, i32, TreeNodeI32I32>(begin_2, end_2) {
                    let pair = *__map_iterator::<TreeIteratorI32I32ValueType>::deref(&raw const begin_2);
                    let value = *<PersistentMap_2<i32>>::get(
                        VectorI32PersistentMapAllocator::index(&raw mut pers_maps, i),
                        &raw const pair.first,
                    );
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"pair.second".as_ptr(),
                            c"value".as_ptr(),
                            &raw const pair.second,
                            &raw const value,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    71,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                            return;
                        }
                    }
                    if value != 0 {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<usize, u32>(
                                &raw mut gtest_ar,
                                c"keys.count(pair.first)".as_ptr(),
                                c"1u".as_ptr(),
                                &SetI32Allocator::count_2(keys, &raw const pair.first),
                                &1,
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::FatalFailure,
                                        c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                        73,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                                return;
                            }
                        }
                        SetI32Allocator::erase_k_2(keys, &raw const pair.first);
                    }
                    __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut begin_2);
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(SetI32Allocator::empty(keys)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    __size: 52,
                                    _of: std::marker::PhantomData,
                                },
                                77,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"keys.empty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
            }
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPersistentMapTestRefTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PersistentMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RefTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            get_type_id_persistent_map_test(),
            SuiteApiResolver::<PersistentMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver::<PersistentMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                22,
            ),
            UniquePtrPersistentMapTestRefTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PersistentMapTestRefTestTest>>(
                    TestFactoryImplVtable::<PersistentMapTestRefTestTest>::new_persistent_map_test_ref_test_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentMapTestRefTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PersistentMapTest::construct(this as *mut PersistentMapTest);
        *(this as *mut *const rt::Table) =
            &raw const PERSISTENT_MAP_TEST_REF_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PersistentMapTest::destroy(this as *mut PersistentMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestRefTestTestVtable {
    pub destroy: unsafe fn(*mut PersistentMapTestRefTestTest),
    pub delete: unsafe fn(*mut PersistentMapTestRefTestTest),
    pub set_up: unsafe fn(*mut PersistentMapTestRefTestTest),
    pub tear_down: unsafe fn(*mut PersistentMapTestRefTestTest),
    pub test_body: unsafe fn(*mut PersistentMapTestRefTestTest),
    pub setup: unsafe fn(*mut PersistentMapTestRefTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_MAP_TEST_REF_TEST_TEST_VTABLE: rt::Const<(rt::VTable<PersistentMapTestRefTestTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentMapTestRefTestTestVtable {
            destroy: PersistentMapTestRefTestTest::destroy,
            delete: |p0| unsafe {
                PersistentMapTestRefTestTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PersistentMapTestRefTestTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestZipTest {
    pub base: PersistentMapTest,
}

impl PersistentMapTestZipTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(rand = RandomNumberGenerator::construct_with_seed(92834738));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        // Provoke hash collisions to stress the iterator.
        let mut a = PersistentMap_2::<u32, bad_hash>::new(zone, 0);
        let mut b = PersistentMap_2::<u32, bad_hash>::new(zone, 0);
        let mut sum_a: u32 = 0;
        let mut sum_b: u32 = 0;
        for _ in 0..30000i32 {
            let key = small_big_distr(rand);
            let value = small_big_distr(rand) as u32;
            if RandomNumberGenerator::next_bool(rand) {
                sum_a = sum_a.wrapping_add(value);
                PersistentMap_2::<u32, bad_hash>::set(
                    &raw mut a,
                    key,
                    (*PersistentMap_2::<u32, bad_hash>::get(&raw const a, &raw const key)).wrapping_add(value),
                );
            } else {
                sum_b = sum_b.wrapping_add(value);
                PersistentMap_2::<u32, bad_hash>::set(
                    &raw mut b,
                    key,
                    (*PersistentMap_2::<u32, bad_hash>::get(&raw const b, &raw const key)).wrapping_add(value),
                );
            }
        }
        let mut sum = sum_a.wrapping_add(sum_b);
        let mut begin = PersistentMap_2::<u32, bad_hash>::begin(&raw const a);
        let end = PersistentMap_2::<u32, bad_hash>::end(&raw const a);
        while PersistentMapIteratorBadHash::ne(&raw const begin, &raw const end) {
            let pair = PersistentMapIteratorBadHash::deref_2(&raw const begin);
            sum_a = sum_a.wrapping_sub(pair.second);
            PersistentMapIteratorBadHash::inc_u32(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"sum_a".as_ptr(), &0, &raw const sum_a);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        let mut begin_2 = PersistentMap_2::<u32, bad_hash>::begin(&raw const b);
        let end_2 = PersistentMap_2::<u32, bad_hash>::end(&raw const b);
        while PersistentMapIteratorBadHash::ne(&raw const begin_2, &raw const end_2) {
            let pair = PersistentMapIteratorBadHash::deref_2(&raw const begin_2);
            sum_b = sum_b.wrapping_sub(pair.second);
            PersistentMapIteratorBadHash::inc_u32(&raw mut begin_2);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"sum_b".as_ptr(), &0, &raw const sum_b);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        let mut range = PersistentMap_2::<u32, bad_hash>::zip(&raw const a, &raw const b);
        let mut begin_3 =
            PersistentMapZipIterableBadHash::begin::<TreeNodeU32I32, ZoneMapLess<i32, u32>, ()>(&raw mut range);
        let end_3 = PersistentMapZipIterableBadHash::end::<TreeNodeU32I32, ZoneMapLess<i32, u32>>(&raw mut range);
        while PersistentMapDoubleIteratorBadHash::ne(&raw mut begin_3, &raw const end_3) {
            let mut triple = PersistentMapDoubleIteratorBadHash::deref(&raw mut begin_3);
            let key = *get_0_3::<i32, u32, u32>(&raw mut triple);
            let value_a = *get_1_2::<i32, u32, u32>(&raw mut triple);
            let value_b = *get_2_2::<i32, u32, u32>(&raw mut triple);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"value_a".as_ptr(),
                    c"a.Get(key)".as_ptr(),
                    &raw const value_a,
                    PersistentMap_2::<u32, bad_hash>::get(&raw const a, &raw const key),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                            126,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"value_b".as_ptr(),
                    c"b.Get(key)".as_ptr(),
                    &raw const value_b,
                    PersistentMap_2::<u32, bad_hash>::get(&raw const b, &raw const key),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                            127,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                    return;
                }
            }
            sum = sum.wrapping_sub(value_a);
            sum = sum.wrapping_sub(value_b);
            PersistentMapDoubleIteratorBadHash::inc::<()>(&raw mut begin_3);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"sum".as_ptr(), &0, &raw const sum);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static PERSISTENT_MAP_TEST_ZIP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_persistent_map_test_zip_test_test_info() {
    *PERSISTENT_MAP_TEST_ZIP_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrPersistentMapTestZipTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"PersistentMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Zip".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        81,
                    );
                    t_2.live()
                },
                get_type_id_persistent_map_test(),
                SuiteApiResolver::<PersistentMapTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                    81,
                ),
                SuiteApiResolver::<PersistentMapTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                    81,
                ),
                UniquePtrPersistentMapTestZipTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<PersistentMapTestZipTest>>(
                        TestFactoryImplVtable::<PersistentMapTestZipTest>::new_persistent_map_test_zip_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

/// Provoke hash collisions to stress the iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_hash {
    pub _empty: u8,
}

impl bad_hash {
    #[inline]
    pub unsafe fn call(this: *mut Self, key: u32) -> usize { hash_value_usize(key as usize % 1000) }
}

impl PersistentMapTestZipTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PersistentMapTest::construct(this as *mut PersistentMapTest);
        *(this as *mut *const rt::Table) = &raw const PERSISTENT_MAP_TEST_ZIP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PersistentMapTest::destroy(this as *mut PersistentMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestZipTestVtable {
    pub destroy: unsafe fn(*mut PersistentMapTestZipTest),
    pub delete: unsafe fn(*mut PersistentMapTestZipTest),
    pub set_up: unsafe fn(*mut PersistentMapTestZipTest),
    pub tear_down: unsafe fn(*mut PersistentMapTestZipTest),
    pub test_body: unsafe fn(*mut PersistentMapTestZipTest),
    pub setup: unsafe fn(*mut PersistentMapTestZipTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_MAP_TEST_ZIP_TEST_VTABLE: rt::Const<(rt::VTable<PersistentMapTestZipTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentMapTestZipTestVtable {
            destroy: PersistentMapTestZipTest::destroy,
            delete: |p0| unsafe {
                PersistentMapTestZipTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PersistentMapTestZipTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
