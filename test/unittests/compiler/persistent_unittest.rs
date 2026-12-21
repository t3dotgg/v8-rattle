// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/persistent-unittest.cc

use crate::src::base::hashing::hash_value_usize;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, assert_true, expect_true,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrPersistentMapTestForEachDifferenceTest, UniquePtrPersistentMapTestIterationOrderTest,
    UniquePtrPersistentMapTestRefTestTest, UniquePtrPersistentMapTestZipTest,
};
#[cfg(feature = "unittests")]
use crate::lib::set::SetI32AllocatorIterationOrder;
#[cfg(feature = "unittests")]
use crate::lib::vector::{VectorI32PersistentMapBadHash, VectorI32PersistentMapI32};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_persistent_map_test;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::TestWithPlatform;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    assert_eq, assert_eq_2, assert_eq_3, assert_false, assert_true_2, expect_le,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::{MapI32I32Allocator, MapI32Pair, ne};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetI32AllocatorI32;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{TreeNodeI32Pair, __tree_node_2, eq_tree_const_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{get_mut_0, get_mut_1, get_mut_2_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::persistent_map::PersistentMapI32;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::accounting_allocator::AccountingAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{EqHelper, TestSetupShouldBeSpelledSetUp};
#[cfg(not(feature = "libv8.so"))]
use std::ptr;

/// A random distribution that produces both small values and arbitrary numbers.
pub unsafe fn small_big_distr(rand: Ptr<RandomNumberGenerator>) -> i32 {
    rt::div(rand.next_int(), (rand.next_int() / 100).max(1))
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest {
    pub base: TestWithPlatform,
}

#[cfg(feature = "unittests")]
rt::derives!(PersistentMapTest, base: TestWithPlatform);

#[cfg(feature = "unittests")]
impl PersistentMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PERSISTENT_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static PERSISTENT_MAP_TEST_VTABLE: rt::Const<(rt::VTable<PersistentMapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentMapTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestRefTestTest {
    pub base: PersistentMapTest,
}

#[cfg(feature = "unittests")]
rt::derives!(PersistentMapTestRefTestTest, base: PersistentMapTest);

#[cfg(feature = "unittests")]
impl PersistentMapTestRefTestTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rand = RandomNumberGenerator::construct_with_seed(92834738));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        rt::scoped!(VectorI32PersistentMapI32, pers_maps = VectorI32PersistentMapI32::new());
        pers_maps.emplace_back_with_arg::<Ptr<Zone>, _>(zone);
        rt::scoped!(vector<MapI32I32Allocator, allocator<MapI32I32Allocator>>, ref_maps = vector::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::with_n_2(1));
        for _ in 0..100000i32 {
            if rand.next_int_with_max(2) == 0 {
                // Read value;
                let key = small_big_distr(rand);
                if ref_maps.index_mut(0).count_i32(key.p()) > 0 {
                    assert_eq_2!(
                        pers_maps.index_mut(0).get(key.p()),
                        ref_maps.index_mut(0).index_copy_2(key.p()),
                        i32,
                        i32,
                        c"pers_maps[0].Get(key)",
                        c"ref_maps[0][key]",
                        c"../../test/unittests/compiler/persistent-unittest.cc",
                        34
                    );
                } else {
                    assert_eq_2!(
                        pers_maps.index_mut(0).get(key.p()),
                        Ptr::to(&mut 0),
                        i32,
                        i32,
                        c"pers_maps[0].Get(key)",
                        c"0",
                        c"../../test/unittests/compiler/persistent-unittest.cc",
                        36
                    );
                }
            }
            if rand.next_int_with_max(2) == 0 {
                // Add value;
                let key = small_big_distr(rand);
                let value = small_big_distr(rand);
                pers_maps.index_mut(0).set(key, value);
                *ref_maps.index_mut(0).index_copy_2(key.p()).m() = value;
            }
            if rand.next_int_with_max(1000) == 0 {
                // Create empty map.
                pers_maps.emplace_back_with_arg::<Ptr<Zone>, _>(zone);
                ref_maps.emplace_back_3();
            }
            if rand.next_int_with_max(100) == 0 {
                // Copy and move around maps.
                let num_maps = pers_maps.size() as i32;
                let source = rand.next_int_with_max(num_maps.wrapping_sub(1)).wrapping_add(1);
                let target = rand.next_int_with_max(num_maps.wrapping_sub(1)).wrapping_add(1);
                *pers_maps.index_mut(target as usize).m() = *pers_maps.index_mut(0);
                ref_maps.index_mut(target as usize).assign_move::<()>(ref_maps.index_mut(0));
                *pers_maps.index_mut(0).m() = *pers_maps.index_mut(source as usize);
                ref_maps.index_mut(0).assign::<()>(ref_maps.index_mut(source as usize));
            }
        }
        let mut i: usize = 0;
        while i < pers_maps.size() {
            {
                rt::object!(keys = SetI32AllocatorI32::construct());
                let range = pers_maps.index_mut(i);
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end.p()) {
                    {
                        let pair = begin.deref();
                        assert_eq!(
                            Ptr::to(&mut keys.count(pair.first.p())),
                            Ptr::to(&mut 0),
                            usize,
                            u32,
                            c"keys.count(pair.first)",
                            c"0u",
                            c"../../test/unittests/compiler/persistent-unittest.cc",
                            65
                        );
                        keys.insert_copy(pair.first.p());
                        assert_eq_2!(
                            ref_maps.index_mut(i).index_copy_2(pair.first.p()),
                            pair.second.p(),
                            i32,
                            i32,
                            c"ref_maps[i][pair.first]",
                            c"pair.second",
                            c"../../test/unittests/compiler/persistent-unittest.cc",
                            67
                        );
                    }
                    begin.inc();
                }
                let range_2 = ref_maps.index_mut(i);
                let begin_2 = range_2.begin_mut_2();
                let end_2 = range_2.end_mut_3();
                while ne(begin_2, end_2) {
                    let pair = *begin_2.deref();
                    let value = *pers_maps.index_mut(i).get(pair.first.p());
                    assert_eq!(
                        pair.second.p(),
                        value.p(),
                        i32,
                        i32,
                        c"pair.second",
                        c"value",
                        c"../../test/unittests/compiler/persistent-unittest.cc",
                        71
                    );
                    if value != 0 {
                        assert_eq!(
                            Ptr::to(&mut keys.count(pair.first.p())),
                            Ptr::to(&mut 1),
                            usize,
                            u32,
                            c"keys.count(pair.first)",
                            c"1u",
                            c"../../test/unittests/compiler/persistent-unittest.cc",
                            73
                        );
                        keys.erase_value::<__tree_node_2<i32>>(pair.first.p());
                    }
                    begin_2.inc();
                }
                assert_true_2!(
                    keys.empty(),
                    c"../../test/unittests/compiler/persistent-unittest.cc",
                    c"keys.empty()",
                    77
                );
            }
            i += 1;
        }
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RefTest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/persistent-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    22,
                ))
                .0,
            ),
            get_type_id_persistent_map_test(),
            SuiteApiResolver::<PersistentMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/persistent-unittest.cc".p(),
                22,
            ),
            SuiteApiResolver::<PersistentMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/persistent-unittest.cc".p(),
                22,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentMapTestRefTestTest>(
                    TestFactoryImpl::<PersistentMapTestRefTestTest>::new_persistent_map_test_ref_test_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl PersistentMapTestRefTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_MAP_TEST_REF_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentMapTest::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static PERSISTENT_MAP_TEST_REF_TEST_TEST_VTABLE: rt::Const<(rt::VTable<PersistentMapTestRefTestTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentMapTestRefTestTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestZipTest {
    pub base: PersistentMapTest,
}

#[cfg(feature = "unittests")]
rt::derives!(PersistentMapTestZipTest, base: PersistentMapTest);

#[cfg(feature = "unittests")]
impl PersistentMapTestZipTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rand = RandomNumberGenerator::construct_with_seed(92834738));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        // Provoke hash collisions to stress the iterator.
        let a = PersistentMapI32::<u32, PersistentMapTestZipTestTestBodyBadHash>::new(zone, 0);
        let b = PersistentMapI32::<u32, PersistentMapTestZipTestTestBodyBadHash>::new(zone, 0);
        let mut sum_a: u32 = 0;
        let mut sum_b: u32 = 0;
        for _ in 0..30000i32 {
            let key = small_big_distr(rand);
            let value = small_big_distr(rand) as u32;
            if rand.next_bool() {
                sum_a = sum_a.wrapping_add(value);
                a.set(key, (*a.get(key.p())).wrapping_add(value));
            } else {
                sum_b = sum_b.wrapping_add(value);
                b.set(key, (*b.get(key.p())).wrapping_add(value));
            }
        }
        let mut sum = sum_a.wrapping_add(sum_b);
        let begin = a.begin();
        let end = a.end();
        while begin.ne(end.p()) {
            let pair = begin.deref();
            sum_a = sum_a.wrapping_sub(pair.second);
            begin.inc();
        }
        assert_eq_3!(
            Ptr::to(&mut 0),
            sum_a.p(),
            c"0u",
            c"sum_a",
            c"../../test/unittests/compiler/persistent-unittest.cc",
            115
        );
        let begin_2 = b.begin();
        let end_2 = b.end();
        while begin_2.ne(end_2.p()) {
            let pair = begin_2.deref();
            sum_b = sum_b.wrapping_sub(pair.second);
            begin_2.inc();
        }
        assert_eq_3!(
            Ptr::to(&mut 0),
            sum_b.p(),
            c"0u",
            c"sum_b",
            c"../../test/unittests/compiler/persistent-unittest.cc",
            120
        );
        let range = a.zip(b.p());
        let begin_3 = range.begin();
        let end_3 = range.end();
        while begin_3.ne(end_3.p()) {
            let mut triple = begin_3.deref();
            let key = *get_mut_0(triple.p());
            let value_a = *get_mut_1(triple.p());
            let value_b = *get_mut_2_2(triple.p());
            assert_eq_3!(
                value_a.p(),
                a.get(key.p()),
                c"value_a",
                c"a.Get(key)",
                c"../../test/unittests/compiler/persistent-unittest.cc",
                126
            );
            assert_eq_3!(
                value_b.p(),
                b.get(key.p()),
                c"value_b",
                c"b.Get(key)",
                c"../../test/unittests/compiler/persistent-unittest.cc",
                127
            );
            sum = sum.wrapping_sub(value_a);
            sum = sum.wrapping_sub(value_b);
            begin_3.inc();
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"0u".p(), c"sum".p(), Ptr::to(&mut 0), sum.p()));
        if !gtest_ar.to_bool() {
            {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/persistent-unittest.cc".p(),
                        131,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
            return;
        }
    }
}

#[cfg(feature = "unittests")]
pub static PERSISTENT_MAP_TEST_ZIP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_persistent_map_test_zip_test_test_info() {
    *PERSISTENT_MAP_TEST_ZIP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Zip".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/persistent-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    81,
                ))
                .0,
            ),
            get_type_id_persistent_map_test(),
            SuiteApiResolver::<PersistentMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/persistent-unittest.cc".p(),
                81,
            ),
            SuiteApiResolver::<PersistentMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/persistent-unittest.cc".p(),
                81,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentMapTestZipTest>(TestFactoryImpl::<
                    PersistentMapTestZipTest,
                >::new_persistent_map_test_zip_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// Provoke hash collisions to stress the iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestZipTestTestBodyBadHash {
    pub _empty: u8,
}

impl PersistentMapTestZipTestTestBodyBadHash {
    #[inline]
    pub unsafe fn call(&self, key: u32) -> usize { hash_value_usize(key as usize % 1000) }
}

#[cfg(feature = "unittests")]
impl PersistentMapTestZipTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_MAP_TEST_ZIP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentMapTest::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static PERSISTENT_MAP_TEST_ZIP_TEST_VTABLE: rt::Const<(rt::VTable<PersistentMapTestZipTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentMapTestZipTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestForEachDifferenceTest {
    pub base: PersistentMapTest,
}

#[cfg(feature = "unittests")]
rt::derives!(PersistentMapTestForEachDifferenceTest, base: PersistentMapTest);

#[cfg(feature = "unittests")]
impl PersistentMapTestForEachDifferenceTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rand = RandomNumberGenerator::construct_with_seed(92834738));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        // Provoke hash collisions.
        rt::scoped!(
            VectorI32PersistentMapBadHash,
            maps = VectorI32PersistentMapBadHash::with_n_and_value_3(
                8,
                Ptr::to(&mut PersistentMapI32::<i32, PersistentMapTestForEachDifferenceTestTestBodyBadHash>::new(
                    zone, 0
                ))
            )
        );
        for _ in 0..20000i32 {
            // Change one of the maps, or make it a copy of another one.
            let map = maps.index_mut(rand.next_int_with_max(8) as usize);
            if rand.next_int_with_max(50) == 0 {
                *map.m() = *maps.index_mut(rand.next_int_with_max(8) as usize);
            } else {
                map.set(rand.next_int_with_max(300), rand.next_int_with_max(4));
            }
            let a = maps.index_mut(rand.next_int_with_max(8) as usize);
            let b = maps.index_mut(rand.next_int_with_max(8) as usize);
            rt::object!(expected = MapI32Pair::construct());
            let range = a.zip(b);
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end.p()) {
                let (key, value_a, value_b) = begin.deref().parts();
                if value_a != value_b {
                    let mut t_2 = pair::with_u1(value_a, value_b);
                    expected.index_copy_5(key.p()).assign_move(t_2.p());
                }
                begin.inc();
            }
            assert_eq!(
                Ptr::to(&mut expected.empty()),
                Ptr::to(&mut (*a).eq(b)),
                bool,
                bool,
                c"expected.empty()",
                c"a == b",
                c"../../test/unittests/compiler/persistent-unittest.cc",
                163
            );
            rt::object!(differences = MapI32Pair::construct());
            let mut last_hash: usize = 0;
            let last_hash = last_hash.p();
            let add = move |key: i32, value_a: i32, value_b: i32| -> bool {
                expect_true!(
                    differences
                        .insert_pair_move::<TreeNodeI32Pair, ()>(Ptr::to(&mut pair::with_t1(
                            key,
                            pair::with_u1(value_a, value_b)
                        )))
                        .second,
                    c"../../test/unittests/compiler/persistent-unittest.cc",
                    c"differences.insert({key, {value_a, value_b}}).second",
                    168
                );
                let hash = Ptr::to(&mut rt::zeroed!(PersistentMapTestForEachDifferenceTestTestBodyBadHash))
                    .call(key as u32) as u32 as usize;
                expect_le!(
                    last_hash,
                    hash.p(),
                    c"last_hash",
                    c"hash",
                    c"../../test/unittests/compiler/persistent-unittest.cc",
                    170
                );
                *last_hash.m() = hash;
                true
            };
            assert_true!(
                a.for_each_difference(b, add),
                c"../../test/unittests/compiler/persistent-unittest.cc",
                c"a.ForEachDifference(b, add)",
                174
            );
            assert_eq!(
                expected, differences,
                MapI32Pair,
                MapI32Pair, c"expected", c"differences", c"../../test/unittests/compiler/persistent-unittest.cc", 175
            );
            // Stop at one of them.
            if !expected.empty() {
                let mut count = rand.next_int_with_max(expected.size() as i32).wrapping_add(1);
                assert_false!(
                    a.for_each_difference::<i32>(b, {
                        let count = count.p();
                        move |_: i32, _: i32, _: i32| -> bool {
                            *count.m() = (*count).wrapping_sub(1);
                            *count > 0
                        }
                    }),
                    c"../../test/unittests/compiler/persistent-unittest.cc",
                    c"a.ForEachDifference(b, [&](int, int, int) { return --count > 0; })",
                    181
                );
                assert_eq_2!(
                    Ptr::to(&mut 0),
                    count.p(),
                    i32,
                    i32,
                    c"0",
                    c"count",
                    c"../../test/unittests/compiler/persistent-unittest.cc",
                    182
                );
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static PERSISTENT_MAP_TEST_FOR_EACH_DIFFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_persistent_map_test_for_each_difference_test_test_info() {
    *PERSISTENT_MAP_TEST_FOR_EACH_DIFFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForEachDifference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/persistent-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 134)).0), get_type_id_persistent_map_test(), SuiteApiResolver::<PersistentMapTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/persistent-unittest.cc".p(), 134), SuiteApiResolver::<PersistentMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/persistent-unittest.cc".p(), 134), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentMapTestForEachDifferenceTest>(TestFactoryImpl::<PersistentMapTestForEachDifferenceTest>::new_persistent_map_test_for_each_difference_test())).0).release().cast())
    };
}

/// Provoke hash collisions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestForEachDifferenceTestTestBodyBadHash {
    pub _empty: u8,
}

impl PersistentMapTestForEachDifferenceTestTestBodyBadHash {
    #[inline]
    pub unsafe fn call(&self, key: u32) -> usize { hash_value_usize(key as usize % 100) }
}

#[cfg(feature = "unittests")]
impl PersistentMapTestForEachDifferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_MAP_TEST_FOR_EACH_DIFFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentMapTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestForEachDifferenceTestVtable {
    pub destroy: unsafe fn(*mut PersistentMapTestForEachDifferenceTest),
    pub delete: unsafe fn(*mut PersistentMapTestForEachDifferenceTest),
    pub set_up: unsafe fn(*mut PersistentMapTestForEachDifferenceTest),
    pub tear_down: unsafe fn(*mut PersistentMapTestForEachDifferenceTest),
    pub test_body: unsafe fn(*mut PersistentMapTestForEachDifferenceTest),
    pub setup: unsafe fn(*mut PersistentMapTestForEachDifferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static PERSISTENT_MAP_TEST_FOR_EACH_DIFFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentMapTestForEachDifferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentMapTestForEachDifferenceTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestIterationOrderTest {
    pub base: PersistentMapTest,
}

#[cfg(feature = "unittests")]
rt::derives!(PersistentMapTestIterationOrderTest, base: PersistentMapTest);

#[cfg(feature = "unittests")]
impl PersistentMapTestIterationOrderTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rand = RandomNumberGenerator::construct_with_seed(92834738));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        let map = PersistentMapI32::<i32, PersistentMapTestIterationOrderTestTestBodyBadHash>::new(zone, 0);
        rt::object!(keys = SetI32AllocatorIterationOrder::construct());
        for _ in 0..300i32 {
            let key = rand.next_int_with_max(1000);
            map.set(key, 1);
            keys.insert_copy(key.p());
        }
        let it = keys.begin_mut_2();
        let begin = map.begin();
        let end = map.end();
        while begin.ne(end.p()) {
            {
                let pair = begin.deref();
                assert_eq_2!(
                    it.post_inc(0).deref(),
                    pair.first.p(),
                    i32,
                    i32,
                    c"*it++",
                    c"pair.first",
                    c"../../test/unittests/compiler/persistent-unittest.cc",
                    205
                );
            }
            begin.inc();
        }
        assert_true_2!(
            eq_tree_const_iterator(it, keys.end_mut_2()),
            c"../../test/unittests/compiler/persistent-unittest.cc",
            c"it == keys.end()",
            206
        );
    }
}

#[cfg(feature = "unittests")]
pub static PERSISTENT_MAP_TEST_ITERATION_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_persistent_map_test_iteration_order_test_test_info() {
    *PERSISTENT_MAP_TEST_ITERATION_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IterationOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/persistent-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 187)).0), get_type_id_persistent_map_test(), SuiteApiResolver::<PersistentMapTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/persistent-unittest.cc".p(), 187), SuiteApiResolver::<PersistentMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/persistent-unittest.cc".p(), 187), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentMapTestIterationOrderTest>(TestFactoryImpl::<PersistentMapTestIterationOrderTest>::new_persistent_map_test_iteration_order_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestIterationOrderTestTestBodyBadHash {
    pub _empty: u8,
}

impl PersistentMapTestIterationOrderTestTestBodyBadHash {
    #[inline]
    pub unsafe fn call(&self, key: u32) -> usize { hash_value_usize(key as usize % 100) }
}

#[cfg(feature = "unittests")]
impl PersistentMapTestIterationOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_MAP_TEST_ITERATION_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentMapTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTestIterationOrderTestVtable {
    pub destroy: unsafe fn(*mut PersistentMapTestIterationOrderTest),
    pub delete: unsafe fn(*mut PersistentMapTestIterationOrderTest),
    pub set_up: unsafe fn(*mut PersistentMapTestIterationOrderTest),
    pub tear_down: unsafe fn(*mut PersistentMapTestIterationOrderTest),
    pub test_body: unsafe fn(*mut PersistentMapTestIterationOrderTest),
    pub setup: unsafe fn(*mut PersistentMapTestIterationOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static PERSISTENT_MAP_TEST_ITERATION_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentMapTestIterationOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentMapTestIterationOrderTestVtable {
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
