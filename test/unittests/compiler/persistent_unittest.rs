// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/persistent-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::hashing::hash_value_usize;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::lib::map::{__map_iterator_8192, map_i32_i32, op_ne___map_iterator_8192_ref};
use crate::src::copies::lib::set::set_i32;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_2a26_712_d2a26, __Cr_make_unique_b8ab_712_0b8ab, __Cr_unique_ptr_a744_4a744, unique_ptr_d466,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_PersistentMap_i32_i32, vector_map_i32_i32};
use crate::test_::unittests::copies::lib::tuple::{get_0_i32_u32_u32, get_1_i32_u32_u32, get_2_i32_u32_u32};
use crate::test_::unittests::copies::src::compiler::persistent_map::{
    PersistentMap_i32_i32, PersistentMap_i32_i32_iterator, PersistentMap_i32_u32_bad_hash,
    PersistentMap_i32_u32_bad_hash_ZipIterable, PersistentMap_i32_u32_bad_hash_double_iterator,
    PersistentMap_i32_u32_bad_hash_iterator,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_PersistentMapTest, SuiteApiResolver_PersistentMapTest,
};
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

// A random distribution that produces both small values and arbitrary numbers.
pub unsafe fn small_big_distr(rand: *mut RandomNumberGenerator) -> i32 {
    rt::div(RandomNumberGenerator::NextInt(rand), (RandomNumberGenerator::NextInt(rand) / 100).max(1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest_vtable {
    pub destroy: unsafe fn(*mut PersistentMapTest),
    pub delete: unsafe fn(*mut PersistentMapTest),
    pub SetUp: unsafe fn(*mut PersistentMapTest),
    pub TearDown: unsafe fn(*mut PersistentMapTest),
    pub TestBody: unsafe fn(*mut PersistentMapTest),
    pub Setup: unsafe fn(*mut PersistentMapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentMapTest_VTABLE: rt::Const<(rt::VTable<PersistentMapTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentMapTest_vtable {
            destroy: PersistentMapTest::dtor,
            delete: |p0| unsafe {
                PersistentMapTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PersistentMapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const PersistentMapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest_RefTest_Test {
    pub base: PersistentMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest_RefTest_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentMapTest_RefTest_Test),
    pub delete: unsafe fn(*mut PersistentMapTest_RefTest_Test),
    pub SetUp: unsafe fn(*mut PersistentMapTest_RefTest_Test),
    pub TearDown: unsafe fn(*mut PersistentMapTest_RefTest_Test),
    pub TestBody: unsafe fn(*mut PersistentMapTest_RefTest_Test),
    pub Setup: unsafe fn(*mut PersistentMapTest_RefTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentMapTest_RefTest_Test_VTABLE: rt::Const<(rt::VTable<PersistentMapTest_RefTest_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentMapTest_RefTest_Test_vtable {
            destroy: PersistentMapTest_RefTest_Test::dtor,
            delete: |p0| unsafe {
                PersistentMapTest_RefTest_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PersistentMapTest_RefTest_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PersistentMapTest_RefTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PersistentMapTest::ctor(this as *mut PersistentMapTest);
        *(this as *mut *const rt::Table) =
            &raw const PersistentMapTest_RefTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut rand = rt::room!(RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(&raw mut rand, 92834738);
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut pers_maps = vector_PersistentMap_i32_i32::new();
        let _pers_maps = rt::guard(&raw mut pers_maps);
        vector_PersistentMap_i32_i32::emplace_back_Zone_ptr(&raw mut pers_maps, &mut &raw mut zone);
        let mut ref_maps = rt::room!(vector_map_i32_i32);
        vector_map_i32_i32::ctor(&raw mut ref_maps, 1);
        let _ref_maps = rt::guard(&raw mut ref_maps);
        for _ in 0..100000i32 {
            if RandomNumberGenerator::NextInt_i32(&raw mut rand, 2) == 0 {
                // Read value;
                let key = small_big_distr(&raw mut rand);
                if map_i32_i32::count(vector_map_i32_i32::op_index(&raw mut ref_maps, 0), &raw const key) > 0 {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"pers_maps[0].Get(key)".as_ptr(),
                            c"ref_maps[0][key]".as_ptr(),
                            PersistentMap_i32_i32::Get(
                                vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, 0),
                                &raw const key,
                            ),
                            map_i32_i32::__Cr_op_index_i32_ref_5e3bc(
                                vector_map_i32_i32::op_index(&raw mut ref_maps, 0),
                                &raw const key,
                            ),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::ctor(t_1.p());
                                let a_2 = t_1.live() as *const Message;
                                AssertHelper::ctor(
                                    t_3.p(),
                                    TestPartResult::kFatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    34,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                            return;
                        }
                    }
                } else {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"pers_maps[0].Get(key)".as_ptr(),
                            c"0".as_ptr(),
                            PersistentMap_i32_i32::Get(
                                vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, 0),
                                &raw const key,
                            ),
                            &0,
                        );
                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_4, Message);
                                rt::temp!(t_6, AssertHelper);
                                Message::ctor(t_4.p());
                                let a_5 = t_4.live() as *const Message;
                                AssertHelper::ctor(
                                    t_6.p(),
                                    TestPartResult::kFatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    36,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_6.live(), a_5);
                            }
                            return;
                        }
                    }
                }
            }
            if RandomNumberGenerator::NextInt_i32(&raw mut rand, 2) == 0 {
                // Add value;
                let key = small_big_distr(&raw mut rand);
                let value = small_big_distr(&raw mut rand);
                PersistentMap_i32_i32::Set(vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, 0), key, value);
                *map_i32_i32::__Cr_op_index_i32_ref_5e3bc(
                    vector_map_i32_i32::op_index(&raw mut ref_maps, 0),
                    &raw const key,
                ) = value;
            }
            if RandomNumberGenerator::NextInt_i32(&raw mut rand, 1000) == 0 {
                // Create empty map.
                vector_PersistentMap_i32_i32::emplace_back_Zone_ptr(&raw mut pers_maps, &mut &raw mut zone);
                vector_map_i32_i32::emplace_back(&raw mut ref_maps);
            }
            if RandomNumberGenerator::NextInt_i32(&raw mut rand, 100) == 0 {
                // Copy and move around maps.
                let num_maps = vector_PersistentMap_i32_i32::size(&raw const pers_maps) as i32;
                let source: i32 =
                    RandomNumberGenerator::NextInt_i32(&raw mut rand, num_maps.wrapping_sub(1)).wrapping_add(1);
                let target: i32 =
                    RandomNumberGenerator::NextInt_i32(&raw mut rand, num_maps.wrapping_sub(1)).wrapping_add(1);
                *vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, target as usize) =
                    *vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, 0);
                map_i32_i32::__Cr_op_assign_map_i32_i32_ref_62297(
                    vector_map_i32_i32::op_index(&raw mut ref_maps, target as usize),
                    vector_map_i32_i32::op_index(&raw mut ref_maps, 0),
                );
                *vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, 0) =
                    *vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, source as usize);
                map_i32_i32::__Cr_op_assign_map_i32_i32_ref_5fbeb(
                    vector_map_i32_i32::op_index(&raw mut ref_maps, 0),
                    vector_map_i32_i32::op_index(&raw mut ref_maps, source as usize),
                );
            }
        }
        let mut i: usize = 0;
        while i < vector_PersistentMap_i32_i32::size(&raw const pers_maps) {
            {
                let mut keys = rt::room!(set_i32);
                set_i32::ctor(&raw mut keys);
                let _keys = rt::guard(&raw mut keys);
                let range_1: *mut PersistentMap_i32_i32 = vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, i);
                let mut begin_1 = PersistentMap_i32_i32::begin(range_1);
                let end_1 = PersistentMap_i32_i32::end(range_1);
                while PersistentMap_i32_i32_iterator::op_ne(&raw const begin_1, &raw const end_1) {
                    let pair = PersistentMap_i32_i32_iterator::op_deref(&raw const begin_1);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"keys.count(pair.first)".as_ptr(),
                            c"0u".as_ptr(),
                            &set_i32::count(&raw const keys, &raw const pair.first),
                            &0,
                        );
                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_7, Message);
                                rt::temp!(t_9, AssertHelper);
                                Message::ctor(t_7.p());
                                let a_8 = t_7.live() as *const Message;
                                AssertHelper::ctor(
                                    t_9.p(),
                                    TestPartResult::kFatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    65,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_9.live(), a_8);
                            }
                            return;
                        }
                    }
                    set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut keys, &raw const pair.first);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"ref_maps[i][pair.first]".as_ptr(),
                            c"pair.second".as_ptr(),
                            map_i32_i32::__Cr_op_index_i32_ref_5e3bc(
                                vector_map_i32_i32::op_index(&raw mut ref_maps, i),
                                &raw const pair.first,
                            ),
                            &raw const pair.second,
                        );
                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_10, Message);
                                rt::temp!(t_12, AssertHelper);
                                Message::ctor(t_10.p());
                                let a_11 = t_10.live() as *const Message;
                                AssertHelper::ctor(
                                    t_12.p(),
                                    TestPartResult::kFatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    67,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_12.live(), a_11);
                            }
                            return;
                        }
                    }
                    PersistentMap_i32_i32_iterator::op_inc(&raw mut begin_1);
                }
                let range_2: *mut map_i32_i32 = vector_map_i32_i32::op_index(&raw mut ref_maps, i);
                let mut begin_2 = map_i32_i32::begin(range_2);
                let end_2 = map_i32_i32::end(range_2);
                while op_ne___map_iterator_8192_ref(begin_2, end_2) {
                    let pair = *__map_iterator_8192::op_deref(&raw const begin_2);
                    let value = *PersistentMap_i32_i32::Get(
                        vector_PersistentMap_i32_i32::op_index(&raw mut pers_maps, i),
                        &raw const pair.first,
                    );
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"pair.second".as_ptr(),
                            c"value".as_ptr(),
                            &raw const pair.second,
                            &raw const value,
                        );
                        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_13, Message);
                                rt::temp!(t_15, AssertHelper);
                                Message::ctor(t_13.p());
                                let a_14 = t_13.live() as *const Message;
                                AssertHelper::ctor(
                                    t_15.p(),
                                    TestPartResult::kFatalFailure,
                                    c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    71,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_15.live(), a_14);
                            }
                            return;
                        }
                    }
                    if value != 0 {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_usize_u32(
                                &raw mut gtest_ar,
                                c"keys.count(pair.first)".as_ptr(),
                                c"1u".as_ptr(),
                                &set_i32::count(&raw const keys, &raw const pair.first),
                                &1,
                            );
                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_16, Message);
                                    rt::temp!(t_18, AssertHelper);
                                    Message::ctor(t_16.p());
                                    let a_17 = t_16.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_18.p(),
                                        TestPartResult::kFatalFailure,
                                        c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                        73,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_18.live(), a_17);
                                }
                                return;
                            }
                        }
                        set_i32::erase(&raw mut keys, &raw const pair.first);
                    }
                    __map_iterator_8192::op_inc(&raw mut begin_2);
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(set_i32::empty(&raw const keys)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_19, Message);
                            rt::temp!(t_22, string);
                            rt::temp!(t_21, AssertHelper);
                            Message::ctor(t_19.p());
                            let a_20 = t_19.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_21.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                                    __size_: 52,
                                },
                                77,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_22.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"keys.empty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_22.live()
                                }),
                            );
                            AssertHelper::op_assign(t_21.live(), a_20);
                        }
                        return;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static PersistentMapTest_RefTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PersistentMapTest_RefTest_Test_test_info_() {
    *PersistentMapTest_RefTest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a744_4a744);
        string::ctor_0(t_1.p(), c"PersistentMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RefTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            GetTypeId_PersistentMapTest(),
            SuiteApiResolver_PersistentMapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver_PersistentMapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                22,
            ),
            __Cr_unique_ptr_a744_4a744::release({
                *t_4.p() = __Cr_make_unique_b8ab_712_0b8ab();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentMapTest_RefTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PersistentMapTest::dtor(this as *mut PersistentMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest_Zip_Test {
    pub base: PersistentMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest_Zip_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentMapTest_Zip_Test),
    pub delete: unsafe fn(*mut PersistentMapTest_Zip_Test),
    pub SetUp: unsafe fn(*mut PersistentMapTest_Zip_Test),
    pub TearDown: unsafe fn(*mut PersistentMapTest_Zip_Test),
    pub TestBody: unsafe fn(*mut PersistentMapTest_Zip_Test),
    pub Setup: unsafe fn(*mut PersistentMapTest_Zip_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentMapTest_Zip_Test_VTABLE: rt::Const<(rt::VTable<PersistentMapTest_Zip_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentMapTest_Zip_Test_vtable {
            destroy: PersistentMapTest_Zip_Test::dtor,
            delete: |p0| unsafe {
                PersistentMapTest_Zip_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PersistentMapTest_Zip_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PersistentMapTest_Zip_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PersistentMapTest::ctor(this as *mut PersistentMapTest);
        *(this as *mut *const rt::Table) = &raw const PersistentMapTest_Zip_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut rand = rt::room!(RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(&raw mut rand, 92834738);
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        // Provoke hash collisions to stress the iterator.
        let mut a = PersistentMap_i32_u32_bad_hash::new(&raw mut zone, 0);
        let mut b = PersistentMap_i32_u32_bad_hash::new(&raw mut zone, 0);
        let mut sum_a: u32 = 0;
        let mut sum_b: u32 = 0;
        for _ in 0..30000i32 {
            let key = small_big_distr(&raw mut rand);
            let value = small_big_distr(&raw mut rand) as u32;
            if RandomNumberGenerator::NextBool(&raw mut rand) {
                sum_a = sum_a.wrapping_add(value);
                PersistentMap_i32_u32_bad_hash::Set(
                    &raw mut a,
                    key,
                    (*PersistentMap_i32_u32_bad_hash::Get(&raw const a, &raw const key)).wrapping_add(value),
                );
            } else {
                sum_b = sum_b.wrapping_add(value);
                PersistentMap_i32_u32_bad_hash::Set(
                    &raw mut b,
                    key,
                    (*PersistentMap_i32_u32_bad_hash::Get(&raw const b, &raw const key)).wrapping_add(value),
                );
            }
        }
        let mut sum: u32 = sum_a.wrapping_add(sum_b);
        let mut begin_1 = PersistentMap_i32_u32_bad_hash::begin(&raw const a);
        let end_1 = PersistentMap_i32_u32_bad_hash::end(&raw const a);
        while PersistentMap_i32_u32_bad_hash_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let pair = PersistentMap_i32_u32_bad_hash_iterator::op_deref(&raw const begin_1);
            sum_a = sum_a.wrapping_sub(pair.second);
            PersistentMap_i32_u32_bad_hash_iterator::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"sum_a".as_ptr(), &0, &raw const sum_a);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut begin_2 = PersistentMap_i32_u32_bad_hash::begin(&raw const b);
        let end_2 = PersistentMap_i32_u32_bad_hash::end(&raw const b);
        while PersistentMap_i32_u32_bad_hash_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let pair = PersistentMap_i32_u32_bad_hash_iterator::op_deref(&raw const begin_2);
            sum_b = sum_b.wrapping_sub(pair.second);
            PersistentMap_i32_u32_bad_hash_iterator::op_inc(&raw mut begin_2);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"sum_b".as_ptr(), &0, &raw const sum_b);
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let mut range_3 = PersistentMap_i32_u32_bad_hash::Zip(&raw const a, &raw const b);
        let mut begin_3 = PersistentMap_i32_u32_bad_hash_ZipIterable::begin(&raw mut range_3);
        let end_3 = PersistentMap_i32_u32_bad_hash_ZipIterable::end(&raw mut range_3);
        while PersistentMap_i32_u32_bad_hash_double_iterator::op_ne(&raw mut begin_3, &raw const end_3) {
            let mut triple = PersistentMap_i32_u32_bad_hash_double_iterator::op_deref(&raw mut begin_3);
            let key = *get_0_i32_u32_u32(&raw mut triple);
            let value_a = *get_1_i32_u32_u32(&raw mut triple);
            let value_b = *get_2_i32_u32_u32(&raw mut triple);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"value_a".as_ptr(),
                    c"a.Get(key)".as_ptr(),
                    &raw const value_a,
                    PersistentMap_i32_u32_bad_hash::Get(&raw const a, &raw const key),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                            126,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"value_b".as_ptr(),
                    c"b.Get(key)".as_ptr(),
                    &raw const value_b,
                    PersistentMap_i32_u32_bad_hash::Get(&raw const b, &raw const key),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                            127,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                    return;
                }
            }
            sum = sum.wrapping_sub(value_a);
            sum = sum.wrapping_sub(value_b);
            PersistentMap_i32_u32_bad_hash_double_iterator::op_inc(&raw mut begin_3);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"sum".as_ptr(), &0, &raw const sum);
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
    }
}

pub static PersistentMapTest_Zip_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PersistentMapTest_Zip_Test_test_info_() {
    *PersistentMapTest_Zip_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d466);
        string::ctor_0(t_1.p(), c"PersistentMapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Zip".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_PersistentMapTest(),
            SuiteApiResolver_PersistentMapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver_PersistentMapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/persistent-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_d466::release({
                *t_4.p() = __Cr_make_unique_2a26_712_d2a26();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentMapTest_Zip_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PersistentMapTest::dtor(this as *mut PersistentMapTest); }
}

// Provoke hash collisions to stress the iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMapTest_Zip_Test_TestBody_bad_hash {
    pub _empty: u8,
}

impl PersistentMapTest_Zip_Test_TestBody_bad_hash {
    #[inline]
    pub unsafe fn call(this: *mut Self, key: u32) -> usize { hash_value_usize(key as usize % 1000) }
}
