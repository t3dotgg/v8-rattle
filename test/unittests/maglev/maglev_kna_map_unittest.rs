// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-kna-map-unittest.cc

use crate::lib::__algorithm::shuffle::shuffle;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_447c, unique_ptr_6e23, unique_ptr_7bd9, unique_ptr_809e, unique_ptr_ba28,
    unique_ptr_dc95,
};
use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::__random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_iterator_730f, __tree_node___value_type_i32_i32_void_ptr};
use crate::lib::__utility::pair::{
    __Cr_get_T_598_adfe9, __Cr_get_T_598_ee0ff, __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_get_T_610_04e97,
    __Cr_get_T_610_8d36b, pair,
};
use crate::lib::__vector::vector::vector_i32;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, erase_if, map_i32_i32};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, KnaMap_TreeNodeBase, KnaMap_i32_KnaMap_i32_i32_4_4, KnaMap_i32_KnaMap_i32_i32_4_4_Pool,
    KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator, KnaMap_i32_MockNodeInfo_4_Pool, KnaMap_i32_i32, KnaMap_i32_i32_4,
    KnaMap_i32_i32_4_Pool, KnaMap_i32_i32_4_TreeNodeBase, KnaMap_i32_i32_4_const_iterator, KnaMap_i32_i32_4_iterator,
    KnaMap_i32_i32_Pool, KnaMap_i32_i32_const_iterator, KnaMap_iterator, KnaMap_u32_MockAvailableExpression_4_Pool,
    NeverKeepLhsOnly, maglev_KnaMap_InternalNode_a30cf, maglev_KnaMap_InternalNode_aa5d7, maglev_KnaMap_a6f8b,
};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_usize, CmpHelperGT_usize_u32, CmpHelperNE_iterator_const_iterator,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_KnaMapTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperNE_const_iterator_ref, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockNodeInfo {
    pub type_: i32,
    pub no_info: bool,
    pub unstable_map: bool,
    pub stale_map: bool,
}

impl MockNodeInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: 0, no_info: false, unstable_map: false, stale_map: false } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).no_info = (*p1).no_info;
        (*this).unstable_map = (*p1).unstable_map;
        (*this).stale_map = (*p1).stale_map;
        this
    }

    #[inline]
    pub unsafe fn no_info_available(self) -> bool { self.no_info }

    #[inline]
    pub unsafe fn any_map_is_unstable(self) -> bool { self.unstable_map }

    #[inline]
    pub unsafe fn maps_are_stale(self) -> bool { self.stale_map }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.type_ == other.type_
            && self.no_info == other.no_info
            && self.unstable_map == other.unstable_map
            && self.stale_map == other.stale_map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockAvailableExpression {
    pub node_id: i32,
    pub effect_epoch: u32,
}

impl MockAvailableExpression {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_id: 0, effect_epoch: 0 } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.node_id == other.node_id && self.effect_epoch == other.effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_vtable {
    pub destroy: unsafe fn(*mut KnaMapTest),
    pub delete: unsafe fn(*mut KnaMapTest),
    pub SetUp: unsafe fn(*mut KnaMapTest),
    pub TearDown: unsafe fn(*mut KnaMapTest),
    pub TestBody: unsafe fn(*mut KnaMapTest),
    pub Setup: unsafe fn(*mut KnaMapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static KnaMapTest_VTABLE: rt::Const<(rt::VTable<KnaMapTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTest_vtable {
        destroy: KnaMapTest::dtor,
        delete: |p0| unsafe {
            KnaMapTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl KnaMapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const KnaMapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn ToStdMap_KnaMap_i32_i32_4(ret: *mut map_i32_i32, map: *const KnaMap_i32_i32_4) {
        map_i32_i32::ctor(ret);
        let _res = rt::guard(ret);
        let mut begin_1 = KnaMap_i32_i32_4::begin(map);
        let end_1 = KnaMap_i32_i32_4::end(map);
        while KnaMap_i32_i32_4_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_i32_i32_4_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<i32, i32>(parts);
            let v = __Cr_get_T_604_94f2d::<i32, i32>(parts);
            map_i32_i32::emplace_i32_ref_i32_ref(ret, k, v);
            KnaMap_i32_i32_4_const_iterator::maglev_op_inc_12c3b(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"res.size()".as_ptr(),
                c"map.size()".as_ptr(),
                &map_i32_i32::size(ret),
                &KnaMap_i32_i32_4::size(map),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"res.empty()".as_ptr(),
                c"map.empty()".as_ptr(),
                &map_i32_i32::empty(ret),
                &KnaMap_i32_i32_4::empty(map),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn ToStdMap_KnaMap_i32_i32(ret: *mut map_i32_i32, map: *const KnaMap_i32_i32) {
        map_i32_i32::ctor(ret);
        let _res = rt::guard(ret);
        let mut begin_1 = KnaMap_i32_i32::begin(map);
        let end_1 = KnaMap_i32_i32::end(map);
        while KnaMap_i32_i32_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_i32_i32_const_iterator::op_deref(&raw const begin_1);
            let k = __Cr_get_T_604_b0417::<i32, i32>(parts);
            let v = __Cr_get_T_604_94f2d::<i32, i32>(parts);
            map_i32_i32::emplace_i32_ref_i32_ref(ret, k, v);
            KnaMap_i32_i32_const_iterator::maglev_op_inc_d4afb(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"res.size()".as_ptr(),
                c"map.size()".as_ptr(),
                &map_i32_i32::size(ret),
                &KnaMap_i32_i32::size(map),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"res.empty()".as_ptr(),
                c"map.empty()".as_ptr(),
                &map_i32_i32::empty(ret),
                &KnaMap_i32_i32::empty(map),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn SameRoot<Key: Copy, Value: Copy, const N: usize>(
        a: *const maglev_KnaMap_a6f8b<Key, Value, N>,
        b: *const maglev_KnaMap_a6f8b<Key, Value, N>,
    ) -> bool {
        maglev_KnaMap_a6f8b::<Key, Value, N>::IsSharedWith(a, b)
    }

    #[inline]
    pub unsafe fn TreeDepth_i32_i32_4(map: *const KnaMap_i32_i32_4) -> usize {
        let mut depth: usize = 0;
        let mut curr = (*map).root_ as *const KnaMap_i32_i32_4_TreeNodeBase;
        while !curr.is_null() {
            depth = depth.wrapping_add(1);
            if (*curr).is_leaf {
                break;
            }
            curr = (*(curr as *const maglev_KnaMap_InternalNode_a30cf<i32, i32>)).children[0];
        }
        depth
    }

    #[inline]
    pub unsafe fn TreeDepth_i32_i32_8(map: *const KnaMap_i32_i32) -> usize {
        let mut depth: usize = 0;
        let mut curr = (*map).root_ as *const KnaMap_TreeNodeBase<i32, i32>;
        while !curr.is_null() {
            depth = depth.wrapping_add(1);
            if (*curr).is_leaf {
                break;
            }
            curr = (*(curr as *const maglev_KnaMap_InternalNode_aa5d7<i32, i32>)).children[0];
        }
        depth
    }

    #[inline]
    pub unsafe fn FreeLeafCount_Pool(pool: *const KnaMap_i32_i32_4_Pool) -> usize {
        let mut count: usize = 0;
        let mut p = (*pool).free_leaves;
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = *(*p).next_free();
        }
        count
    }

    #[inline]
    pub unsafe fn FreeInternalCount_Pool(pool: *const KnaMap_i32_i32_4_Pool) -> usize {
        let mut count: usize = 0;
        let mut p = (*pool).free_internals;
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = *(*p).next_free();
        }
        count
    }

    #[inline]
    pub unsafe fn RunMultiLevelGrowthAndEraseToEmpty_KnaMap_i32_i32_4(this: *mut Self, expected_min_depth: usize) {
        let mut pool = KnaMap_i32_i32_4_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut map = KnaMap_i32_i32_4::new_Pool_ptr(&raw mut pool);
        let _map = rt::guard(&raw mut map);
        rt::local!(ref_, map_i32_i32);
        map_i32_i32::ctor(ref_);
        let _ref = rt::guard(ref_);
        rt::local!(keys, vector_i32);
        vector_i32::__Cr_ctor_usize_b679f(keys, 300);
        let _keys = rt::guard(keys);
        for i in 0..300i32 {
            *vector_i32::op_index(keys, i as usize) = i.wrapping_mul(3);
        }
        rt::local!(rng, mt19937);
        mt19937::__Cr_ctor_usize_da44b(rng, 42);
        shuffle::<i32>(vector_i32::begin(keys), vector_i32::end(keys), rng);
        for mut k in rt::values(vector_i32::begin(keys).__i_, vector_i32::end(keys).__i_) {
            let mut parts = KnaMap_i32_i32_4::try_emplace_i32(&raw mut map, &raw const k, &mut k.wrapping_add(100));
            let it = __Cr_get_T_610_8d36b::<KnaMap_i32_i32_4_iterator, bool>(&raw mut parts);
            let inserted = __Cr_get_T_610_04e97::<KnaMap_i32_i32_4_iterator, bool>(&raw mut parts);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(*inserted),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            118,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"inserted".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"it->first".as_ptr(),
                    c"k".as_ptr(),
                    &raw const (*(*it).op_arrow()).first,
                    &raw const k,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*(*it).op_arrow()).second,
                    &k.wrapping_add(100),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            120,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            map_i32_i32::emplace_i32_ref_i32(ref_, &raw mut k, &mut k.wrapping_add(100));
            // Duplicate try_emplace does not overwrite.
            let mut parts_2 = KnaMap_i32_i32_4::try_emplace_i32(&raw mut map, &raw const k, &mut -1);
            let dup_it = __Cr_get_T_610_8d36b::<KnaMap_i32_i32_4_iterator, bool>(&raw mut parts_2);
            let dup_inserted = __Cr_get_T_610_04e97::<KnaMap_i32_i32_4_iterator, bool>(&raw mut parts_2);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(*dup_inserted),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            125,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dup_inserted".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"dup_it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*(*dup_it).op_arrow()).second,
                    &k.wrapping_add(100),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            126,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_18, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToStdMap(map)".as_ptr(),
                    c"ref".as_ptr(),
                    {
                        Self::ToStdMap_KnaMap_i32_i32_4(t_18.p(), &raw const map);
                        t_18.live()
                    },
                    ref_,
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"TreeDepth(map)".as_ptr(),
                c"expected_min_depth".as_ptr(),
                &Self::TreeDepth_i32_i32_4(&raw const map),
                &raw const expected_min_depth,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        for i in 0..300i32 {
            let mut k = i.wrapping_mul(3);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32_4::contains(
                        &raw const map,
                        &raw const k,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, basic_string<i8>);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            138,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"map.contains(k)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32_4::contains(
                        &raw const map,
                        &k.wrapping_add(1),
                    )),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_32, basic_string<i8>);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            139,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_32.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"map.contains(k + 1)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_32.live()
                            }),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
            let it = KnaMap_i32_i32_4::find_const(&raw const map, &raw const k);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_const_iterator_ref::<i32, 4, 32, maglev_KnaMap_InternalNode_a30cf<i32, i32>>(
                    &raw mut gtest_ar,
                    c"it".as_ptr(),
                    c"map.end()".as_ptr(),
                    &raw const it,
                    &KnaMap_i32_i32_4::end(&raw const map),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_33, Message);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor(
                            t_35.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            141,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow(&raw const it)).second,
                    &k.wrapping_add(100),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_36, Message);
                        rt::temp!(t_38, AssertHelper);
                        Message::ctor(t_36.p());
                        let a_37 = t_36.live() as *const Message;
                        AssertHelper::ctor(
                            t_38.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            142,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_38.live(), a_37);
                    }
                }
            }
        }
        // Erase all keys in another random order, exercising both in-place leaf
        // erase and full-tree rebuild/coalesce erase paths.
        shuffle::<i32>(vector_i32::begin(keys), vector_i32::end(keys), rng);
        let mut i: usize = 0;
        while i < vector_i32::size(keys) {
            let mut k = *vector_i32::op_index(keys, i);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"map.erase(k + 1)".as_ptr(),
                    c"0u".as_ptr(),
                    &KnaMap_i32_i32_4::erase(&raw mut map, &k.wrapping_add(1)),
                    &0,
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_39, Message);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"map.erase(k)".as_ptr(),
                    c"1u".as_ptr(),
                    &KnaMap_i32_i32_4::erase(&raw mut map, &raw const k),
                    &1,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_42, Message);
                        rt::temp!(t_44, AssertHelper);
                        Message::ctor(t_42.p());
                        let a_43 = t_42.live() as *const Message;
                        AssertHelper::ctor(
                            t_44.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            151,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_44.live(), a_43);
                    }
                }
            }
            map_i32_i32::__Cr_erase_i32_ref_163d3(ref_, &raw const k);
            if i % 15 == 0 || map_i32_i32::empty(ref_) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t_45, map_i32_i32);
                        EqHelper::Compare_map_i32_i32_map_i32_i32(
                            &raw mut gtest_ar,
                            c"ToStdMap(map)".as_ptr(),
                            c"ref".as_ptr(),
                            {
                                Self::ToStdMap_KnaMap_i32_i32_4(t_45.p(), &raw const map);
                                t_45.live()
                            },
                            ref_,
                        );
                    }
                    let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_46, Message);
                            rt::temp!(t_48, AssertHelper);
                            Message::ctor(t_46.p());
                            let a_47 = t_46.live() as *const Message;
                            AssertHelper::ctor(
                                t_48.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                154,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_48.live(), a_47);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32_4::empty(&raw const map)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"map.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_iterator_ref::<4, 32, maglev_KnaMap_InternalNode_a30cf<i32, i32>>(
                &raw mut gtest_ar,
                c"map.begin()".as_ptr(),
                c"map.end()".as_ptr(),
                &KnaMap_i32_i32_4::begin(&raw const map),
                &KnaMap_i32_i32_4::end(&raw const map),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunMultiLevelGrowthAndEraseToEmpty_KnaMap_i32_i32(this: *mut Self, expected_min_depth: usize) {
        let mut pool = KnaMap_i32_i32_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut map = KnaMap_i32_i32::new(&raw mut pool);
        let _map = rt::guard(&raw mut map);
        rt::local!(ref_, map_i32_i32);
        map_i32_i32::ctor(ref_);
        let _ref = rt::guard(ref_);
        rt::local!(keys, vector_i32);
        vector_i32::__Cr_ctor_usize_b679f(keys, 300);
        let _keys = rt::guard(keys);
        for i in 0..300i32 {
            *vector_i32::op_index(keys, i as usize) = i.wrapping_mul(3);
        }
        rt::local!(rng, mt19937);
        mt19937::__Cr_ctor_usize_da44b(rng, 42);
        shuffle::<i32>(vector_i32::begin(keys), vector_i32::end(keys), rng);
        for mut k in rt::values(vector_i32::begin(keys).__i_, vector_i32::end(keys).__i_) {
            let mut parts = KnaMap_i32_i32::try_emplace_i32(&raw mut map, &raw const k, &mut k.wrapping_add(100));
            let it = __Cr_get_T_610_8d36b::<KnaMap_iterator<i32, i32>, bool>(&raw mut parts);
            let inserted = __Cr_get_T_610_04e97::<KnaMap_iterator<i32, i32>, bool>(&raw mut parts);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(*inserted),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            118,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"inserted".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"it->first".as_ptr(),
                    c"k".as_ptr(),
                    &raw const (*(*it).op_arrow()).first,
                    &raw const k,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*(*it).op_arrow()).second,
                    &k.wrapping_add(100),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            120,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            map_i32_i32::emplace_i32_ref_i32(ref_, &raw mut k, &mut k.wrapping_add(100));
            // Duplicate try_emplace does not overwrite.
            let mut parts_2 = KnaMap_i32_i32::try_emplace_i32(&raw mut map, &raw const k, &mut -1);
            let dup_it = __Cr_get_T_610_8d36b::<KnaMap_iterator<i32, i32>, bool>(&raw mut parts_2);
            let dup_inserted = __Cr_get_T_610_04e97::<KnaMap_iterator<i32, i32>, bool>(&raw mut parts_2);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(*dup_inserted),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            125,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dup_inserted".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"dup_it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*(*dup_it).op_arrow()).second,
                    &k.wrapping_add(100),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            126,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_18, map_i32_i32);
                EqHelper::Compare_map_i32_i32_map_i32_i32(
                    &raw mut gtest_ar,
                    c"ToStdMap(map)".as_ptr(),
                    c"ref".as_ptr(),
                    {
                        Self::ToStdMap_KnaMap_i32_i32(t_18.p(), &raw const map);
                        t_18.live()
                    },
                    ref_,
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"TreeDepth(map)".as_ptr(),
                c"expected_min_depth".as_ptr(),
                &Self::TreeDepth_i32_i32_8(&raw const map),
                &raw const expected_min_depth,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        for i in 0..300i32 {
            let mut k = i.wrapping_mul(3);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32::contains(
                        &raw const map,
                        &raw const k,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, basic_string<i8>);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            138,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"map.contains(k)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32::contains(
                        &raw const map,
                        &k.wrapping_add(1),
                    )),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_32, basic_string<i8>);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            139,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_32.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"map.contains(k + 1)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_32.live()
                            }),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
            let it = KnaMap_i32_i32::find(&raw const map, &raw const k);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_const_iterator_ref::<i32, 8, 64, maglev_KnaMap_InternalNode_aa5d7<i32, i32>>(
                    &raw mut gtest_ar,
                    c"it".as_ptr(),
                    c"map.end()".as_ptr(),
                    &raw const it,
                    &KnaMap_i32_i32::end(&raw const map),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_33, Message);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor(
                            t_35.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            141,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*KnaMap_i32_i32_const_iterator::op_arrow(&raw const it)).second,
                    &k.wrapping_add(100),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_36, Message);
                        rt::temp!(t_38, AssertHelper);
                        Message::ctor(t_36.p());
                        let a_37 = t_36.live() as *const Message;
                        AssertHelper::ctor(
                            t_38.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            142,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_38.live(), a_37);
                    }
                }
            }
        }
        // Erase all keys in another random order, exercising both in-place leaf
        // erase and full-tree rebuild/coalesce erase paths.
        shuffle::<i32>(vector_i32::begin(keys), vector_i32::end(keys), rng);
        let mut i: usize = 0;
        while i < vector_i32::size(keys) {
            let mut k = *vector_i32::op_index(keys, i);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"map.erase(k + 1)".as_ptr(),
                    c"0u".as_ptr(),
                    &KnaMap_i32_i32::erase(&raw mut map, &k.wrapping_add(1)),
                    &0,
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_39, Message);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"map.erase(k)".as_ptr(),
                    c"1u".as_ptr(),
                    &KnaMap_i32_i32::erase(&raw mut map, &raw const k),
                    &1,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_42, Message);
                        rt::temp!(t_44, AssertHelper);
                        Message::ctor(t_42.p());
                        let a_43 = t_42.live() as *const Message;
                        AssertHelper::ctor(
                            t_44.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            151,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_44.live(), a_43);
                    }
                }
            }
            map_i32_i32::__Cr_erase_i32_ref_163d3(ref_, &raw const k);
            if i % 15 == 0 || map_i32_i32::empty(ref_) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t_45, map_i32_i32);
                        EqHelper::Compare_map_i32_i32_map_i32_i32(
                            &raw mut gtest_ar,
                            c"ToStdMap(map)".as_ptr(),
                            c"ref".as_ptr(),
                            {
                                Self::ToStdMap_KnaMap_i32_i32(t_45.p(), &raw const map);
                                t_45.live()
                            },
                            ref_,
                        );
                    }
                    let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_46, Message);
                            rt::temp!(t_48, AssertHelper);
                            Message::ctor(t_46.p());
                            let a_47 = t_46.live() as *const Message;
                            AssertHelper::ctor(
                                t_48.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                154,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_48.live(), a_47);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32::empty(&raw const map)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"map.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_iterator_ref::<8, 64, maglev_KnaMap_InternalNode_aa5d7<i32, i32>>(
                &raw mut gtest_ar,
                c"map.begin()".as_ptr(),
                c"map.end()".as_ptr(),
                &KnaMap_i32_i32::begin(&raw const map),
                &KnaMap_i32_i32::end(&raw const map),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4(this: *mut Self) {
        let mut pool = KnaMap_i32_i32_4_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut map = KnaMap_i32_i32_4::new_Pool_ptr(&raw mut pool);
        let _map = rt::guard(&raw mut map);
        rt::local!(ref_, map_i32_i32);
        map_i32_i32::ctor(ref_);
        let _ref = rt::guard(ref_);
        let mut snapshot = KnaMap_i32_i32_4::new_Pool_ptr(&raw mut pool);
        let _snapshot = rt::guard(&raw mut snapshot);
        rt::local!(snapshot_ref, map_i32_i32);
        map_i32_i32::ctor(snapshot_ref);
        let _snapshot_ref = rt::guard(snapshot_ref);
        rt::local!(rng, mt19937);
        mt19937::__Cr_ctor_usize_da44b(rng, 1337);
        let mut key_dist = uniform_int_distribution::<i32>::new_T(0, 120);
        let mut val_dist = uniform_int_distribution::<i32>::new_T(-500, 500);
        let mut op_dist = uniform_int_distribution::<i32>::new_T(0, 9);
        let mut step: i32 = 0;
        while step < 1200 {
            let op = uniform_int_distribution::<i32>::call_mt19937(&raw mut op_dist, rng);
            match op {
                0 | 1 => {
                    let k = uniform_int_distribution::<i32>::call_mt19937(&raw mut key_dist, rng);
                    let mut v = uniform_int_distribution::<i32>::call_mt19937(&raw mut val_dist, rng);
                    let mut parts = KnaMap_i32_i32_4::maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_ec2e0(
                        &raw mut map,
                        &raw const k,
                        &raw mut v,
                    );
                    let it1 = __Cr_get_T_610_8d36b::<KnaMap_i32_i32_4_iterator, bool>(&raw mut parts);
                    let ins1 = __Cr_get_T_610_04e97::<KnaMap_i32_i32_4_iterator, bool>(&raw mut parts);
                    let mut parts_2 = map_i32_i32::try_emplace_i32_ref(ref_, &raw const k, &raw mut v);
                    let it2 = __Cr_get_T_610_8d36b::<__map_iterator<__tree_iterator_730f>, bool>(&raw mut parts_2);
                    let ins2 = __Cr_get_T_610_04e97::<__map_iterator<__tree_iterator_730f>, bool>(&raw mut parts_2);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_bool_bool(&raw mut gtest_ar, c"ins1".as_ptr(), c"ins2".as_ptr(), ins1, ins2);
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::ctor(t_1.p());
                                let a_2 = t_1.live() as *const Message;
                                AssertHelper::ctor(
                                    t_3.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    184,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"it1->second".as_ptr(),
                            c"it2->second".as_ptr(),
                            &raw const (*(*it1).op_arrow()).second,
                            &raw const (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(it2)).second,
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
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    185,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_6.live(), a_5);
                            }
                        }
                    }
                }
                2 => {
                    let k = uniform_int_distribution::<i32>::call_mt19937(&raw mut key_dist, rng);
                    let mut v = uniform_int_distribution::<i32>::call_mt19937(&raw mut val_dist, rng);
                    *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(&raw mut map, &raw const k) = v;
                    *map_i32_i32::__Cr_op_index_i32_ref_5e3bc(ref_, &raw const k) = v;
                }
                3 => {
                    let k = uniform_int_distribution::<i32>::call_mt19937(&raw mut key_dist, rng);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"map.erase(k)".as_ptr(),
                            c"ref.erase(k)".as_ptr(),
                            &KnaMap_i32_i32_4::erase(&raw mut map, &raw const k),
                            &map_i32_i32::__Cr_erase_i32_ref_163d3(ref_, &raw const k),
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
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    197,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_9.live(), a_8);
                            }
                        }
                    }
                }
                4 => {
                    KnaMap_i32_i32_4::maglev_op_assign_KnaMap_i32_i32_4_ref_94d18(&raw mut snapshot, &raw const map);
                    map_i32_i32::__Cr_op_assign_T_704eb(snapshot_ref, ref_);
                }
                5 => {
                    let mod_ = (step % 5).wrapping_add(2);
                    let erased_map = KnaMap_i32_i32_4::maglev_EraseIf_Lambda_Lambda_ref_382_c7b3a(
                        &raw mut map,
                        &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32_4> {
                            mod_,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let erased_ref = erase_if::<KnaMap_i32_i32_4>(
                        ref_,
                        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212::<KnaMap_i32_i32_4> {
                            mod_,
                            _of: std::marker::PhantomData,
                        },
                    );
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"erased_map".as_ptr(),
                            c"erased_ref".as_ptr(),
                            &raw const erased_map,
                            &raw const erased_ref,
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
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    217,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_12.live(), a_11);
                            }
                        }
                    }
                }
                6 => {
                    KnaMap_i32_i32_4::maglev_MutateValues_Lambda_Lambda_ref_340_32c83(
                        &raw mut map,
                        &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221::<KnaMap_i32_i32_4> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut begin_1 = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    let end_1 = map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(begin_1, end_1) {
                        let parts_3 =
                            __map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const begin_1);
                        let k = __Cr_get_T_598_adfe9::<i32, i32>(parts_3);
                        let mut v = __Cr_get_T_598_ee0ff::<i32, i32>(parts_3);
                        if *k % 2 == 0 {
                            *v ^= 3;
                        }
                        __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut begin_1);
                    }
                }
                7 => {
                    let mut remap = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230::<KnaMap_i32_i32_4> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    let mut combine = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231::<KnaMap_i32_i32_4> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    KnaMap_i32_i32_4::RemapKeys_Lambda_ref_Lambda_ref(&raw mut map, &raw mut remap, &raw mut combine);
                    rt::local!(new_ref, map_i32_i32);
                    map_i32_i32::ctor(new_ref);
                    let _new_ref = rt::guard(new_ref);
                    let mut begin_2 = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    let end_2 = map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(begin_2, end_2) {
                        let parts_4 =
                            __map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const begin_2)
                                as *const pair<i32, i32>;
                        let k = __Cr_get_T_604_b0417::<i32, i32>(parts_4);
                        let mut v = __Cr_get_T_604_94f2d::<i32, i32>(parts_4);
                        let mut parts_5 = map_i32_i32::try_emplace_i32_ref_1251(
                            new_ref,
                            &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230::<KnaMap_i32_i32_4>::call(
                                &raw const remap,
                                *k,
                            ),
                            v,
                        );
                        let mut it =
                            __Cr_get_T_610_8d36b::<__map_iterator<__tree_iterator_730f>, bool>(&raw mut parts_5);
                        let inserted =
                            __Cr_get_T_610_04e97::<__map_iterator<__tree_iterator_730f>, bool>(&raw mut parts_5);
                        if !*inserted {
                            KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231::<KnaMap_i32_i32_4>::call(
                                &raw const combine,
                                &raw mut (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(it))
                                    .second,
                                *v,
                            );
                        }
                        __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut begin_2);
                    }
                    map_i32_i32::__Cr_op_assign_T_7276d(ref_, new_ref);
                }
                8 => {
                    if step % 2 == 0 {
                        KnaMap_i32_i32_4::DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
                            &raw mut map,
                            &raw const snapshot,
                            &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245::<KnaMap_i32_i32_4> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            &mut NeverKeepLhsOnly { _empty: 0 },
                        );
                        let mut it = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                        while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                            it,
                            map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_),
                        ) {
                            let sit = map_i32_i32::__Cr_find_i32_ref_a7113(
                                snapshot_ref,
                                &raw const (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                    &raw const it,
                                ))
                                .first,
                            );
                            if __Cr_op_eq_T_T_414b9::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                                sit,
                                map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(snapshot_ref),
                            ) || ((*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                &raw const it,
                            ))
                            .second
                                & 1)
                                != ((*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                    &raw const sit,
                                ))
                                .second
                                    & 1)
                            {
                                it = map_i32_i32::__Cr_erase_T_e90f1::<__tree_node___value_type_i32_i32_void_ptr>(
                                    ref_, it,
                                );
                            } else {
                                (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const it))
                                    .second =
                                    (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const it))
                                        .second
                                        .min(
                                            (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                                &raw const sit,
                                            ))
                                            .second,
                                        );
                                __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut it);
                            }
                        }
                    } else {
                        KnaMap_i32_i32_4::DestructivelyMergeWith_Lambda_Lambda(
                            &raw mut map,
                            &raw const snapshot,
                            &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264::<KnaMap_i32_i32_4> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32_4> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                        );
                        let mut it = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                        while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                            it,
                            map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_),
                        ) {
                            let sit = map_i32_i32::__Cr_find_i32_ref_a7113(
                                snapshot_ref,
                                &raw const (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                    &raw const it,
                                ))
                                .first,
                            );
                            if __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                                sit,
                                map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(snapshot_ref),
                            ) {
                                let p_13 =
                                    &raw mut (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                        &raw const it,
                                    ))
                                    .second;
                                *p_13 = (*p_13).wrapping_add(
                                    (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                        &raw const sit,
                                    ))
                                    .second,
                                );
                                __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut it);
                            } else if ((*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                &raw const it,
                            ))
                            .first
                                & 1)
                                == 0
                            {
                                let p_14 =
                                    &raw mut (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                        &raw const it,
                                    ))
                                    .second;
                                *p_14 = (*p_14).wrapping_sub(1);
                                __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut it);
                            } else {
                                it = map_i32_i32::__Cr_erase_T_e90f1::<__tree_node___value_type_i32_i32_void_ptr>(
                                    ref_, it,
                                );
                            }
                        }
                    }
                }
                9 => {
                    let cmp = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288::<KnaMap_i32_i32_4> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    let is_empty = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289::<KnaMap_i32_i32_4> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    let mut expected = true;
                    let mut begin_3 = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    let end_3 = map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    'outer: while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                        begin_3, end_3,
                    ) {
                        'next: {
                            let parts_6 =
                                __map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const begin_3)
                                    as *const pair<i32, i32>;
                            let k = __Cr_get_T_604_b0417::<i32, i32>(parts_6);
                            let mut v = __Cr_get_T_604_94f2d::<i32, i32>(parts_6);
                            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289::<KnaMap_i32_i32_4>::call(
                                &raw const is_empty,
                                *v,
                            ) {
                                break 'next;
                            }
                            let sit = map_i32_i32::__Cr_find_i32_ref_a7113(snapshot_ref, k);
                            if __Cr_op_eq_T_T_414b9::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(sit, map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(snapshot_ref)) || !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288::<KnaMap_i32_i32_4>::call(&raw const cmp, *v, (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const sit)).second) {
                                expected = false;
                                break 'outer;
                            }
                        }
                        __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut begin_3);
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_bool_bool(
                            &raw mut gtest_ar,
                            c"map.Includes(snapshot, cmp, is_empty)".as_ptr(),
                            c"expected".as_ptr(),
                            &KnaMap_i32_i32_4::Includes_Lambda_Lambda(
                                &raw const map,
                                &raw const snapshot,
                                &raw const cmp,
                                is_empty,
                            ),
                            &raw const expected,
                        );
                        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_15, Message);
                                rt::temp!(t_17, AssertHelper);
                                Message::ctor(t_15.p());
                                let a_16 = t_15.live() as *const Message;
                                AssertHelper::ctor(
                                    t_17.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    299,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_17.live(), a_16);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                KnaMap_i32_i32_4::Includes_equal_to_i32_mutrtcvoid(
                                    &raw const map,
                                    &raw const map,
                                    &__Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData },
                                    std::ptr::null_mut::<rt::c_void>(),
                                ),
                            ),
                            expected_result: true,
                        };
                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_18, Message);
                                rt::temp!(t_21, basic_string<i8>);
                                rt::temp!(t_20, AssertHelper);
                                Message::ctor(t_18.p());
                                let a_19 = t_18.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_20.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                        __size_: 54,
                                        _of: std::marker::PhantomData,
                                    },
                                    300,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_21.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"map.Includes(map, std::equal_to<int>{})".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_21.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_20.live(), a_19);
                            }
                        }
                    }
                }
                _ => {}
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_22, map_i32_i32);
                    EqHelper::Compare_map_i32_i32_map_i32_i32(
                        &raw mut gtest_ar,
                        c"ToStdMap(map)".as_ptr(),
                        c"ref".as_ptr(),
                        {
                            Self::ToStdMap_KnaMap_i32_i32_4(t_22.p(), &raw const map);
                            t_22.live()
                        },
                        ref_,
                    );
                }
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_23, Message);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = Message::op_shl_i32(
                            Message::op_shl_i8_array_ref::<18>(
                                t_23.live(),
                                c"Mismatch at step ".as_ptr() as *const [i8; 18],
                            ),
                            step,
                        ) as *const Message;
                        AssertHelper::ctor(
                            t_25.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            305,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_25.live(), a_24);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_26, map_i32_i32);
                    EqHelper::Compare_map_i32_i32_map_i32_i32(
                        &raw mut gtest_ar,
                        c"ToStdMap(snapshot)".as_ptr(),
                        c"snapshot_ref".as_ptr(),
                        {
                            Self::ToStdMap_KnaMap_i32_i32_4(t_26.p(), &raw const snapshot);
                            t_26.live()
                        },
                        snapshot_ref,
                    );
                }
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = Message::op_shl_i32(
                            Message::op_shl_i8_array_ref::<26>(
                                t_27.live(),
                                c"Snapshot mutated at step ".as_ptr() as *const [i8; 26],
                            ),
                            step,
                        ) as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            306,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                    return;
                }
            }
            step = step.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32(this: *mut Self) {
        let mut pool = KnaMap_i32_i32_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut map = KnaMap_i32_i32::new(&raw mut pool);
        let _map = rt::guard(&raw mut map);
        rt::local!(ref_, map_i32_i32);
        map_i32_i32::ctor(ref_);
        let _ref = rt::guard(ref_);
        let mut snapshot = KnaMap_i32_i32::new(&raw mut pool);
        let _snapshot = rt::guard(&raw mut snapshot);
        rt::local!(snapshot_ref, map_i32_i32);
        map_i32_i32::ctor(snapshot_ref);
        let _snapshot_ref = rt::guard(snapshot_ref);
        rt::local!(rng, mt19937);
        mt19937::__Cr_ctor_usize_da44b(rng, 1337);
        let mut key_dist = uniform_int_distribution::<i32>::new_T(0, 120);
        let mut val_dist = uniform_int_distribution::<i32>::new_T(-500, 500);
        let mut op_dist = uniform_int_distribution::<i32>::new_T(0, 9);
        let mut step: i32 = 0;
        while step < 1200 {
            let op = uniform_int_distribution::<i32>::call_mt19937(&raw mut op_dist, rng);
            match op {
                0 | 1 => {
                    let k = uniform_int_distribution::<i32>::call_mt19937(&raw mut key_dist, rng);
                    let mut v = uniform_int_distribution::<i32>::call_mt19937(&raw mut val_dist, rng);
                    let mut parts = KnaMap_i32_i32::maglev_try_emplace_i32_ref_i32_ref_i32_ref_279_9fafe(
                        &raw mut map,
                        &raw const k,
                        &raw mut v,
                    );
                    let it1 = __Cr_get_T_610_8d36b::<KnaMap_iterator<i32, i32>, bool>(&raw mut parts);
                    let ins1 = __Cr_get_T_610_04e97::<KnaMap_iterator<i32, i32>, bool>(&raw mut parts);
                    let mut parts_2 = map_i32_i32::try_emplace_i32_ref(ref_, &raw const k, &raw mut v);
                    let it2 = __Cr_get_T_610_8d36b::<__map_iterator<__tree_iterator_730f>, bool>(&raw mut parts_2);
                    let ins2 = __Cr_get_T_610_04e97::<__map_iterator<__tree_iterator_730f>, bool>(&raw mut parts_2);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_bool_bool(&raw mut gtest_ar, c"ins1".as_ptr(), c"ins2".as_ptr(), ins1, ins2);
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::ctor(t_1.p());
                                let a_2 = t_1.live() as *const Message;
                                AssertHelper::ctor(
                                    t_3.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    184,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"it1->second".as_ptr(),
                            c"it2->second".as_ptr(),
                            &raw const (*(*it1).op_arrow()).second,
                            &raw const (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(it2)).second,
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
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    185,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_6.live(), a_5);
                            }
                        }
                    }
                }
                2 => {
                    let k = uniform_int_distribution::<i32>::call_mt19937(&raw mut key_dist, rng);
                    let mut v = uniform_int_distribution::<i32>::call_mt19937(&raw mut val_dist, rng);
                    *KnaMap_i32_i32::op_index(&raw mut map, &raw const k) = v;
                    *map_i32_i32::__Cr_op_index_i32_ref_5e3bc(ref_, &raw const k) = v;
                }
                3 => {
                    let k = uniform_int_distribution::<i32>::call_mt19937(&raw mut key_dist, rng);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"map.erase(k)".as_ptr(),
                            c"ref.erase(k)".as_ptr(),
                            &KnaMap_i32_i32::erase(&raw mut map, &raw const k),
                            &map_i32_i32::__Cr_erase_i32_ref_163d3(ref_, &raw const k),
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
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    197,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_9.live(), a_8);
                            }
                        }
                    }
                }
                4 => {
                    KnaMap_i32_i32::maglev_op_assign_KnaMap_i32_i32_ref_8c076(&raw mut snapshot, &raw const map);
                    map_i32_i32::__Cr_op_assign_T_704eb(snapshot_ref, ref_);
                }
                5 => {
                    let mod_ = (step % 5).wrapping_add(2);
                    let erased_map = KnaMap_i32_i32::maglev_EraseIf_Lambda_Lambda_ref_382_a123a(
                        &raw mut map,
                        &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207::<KnaMap_i32_i32> {
                            mod_,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let erased_ref = erase_if::<KnaMap_i32_i32>(
                        ref_,
                        KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212::<KnaMap_i32_i32> {
                            mod_,
                            _of: std::marker::PhantomData,
                        },
                    );
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"erased_map".as_ptr(),
                            c"erased_ref".as_ptr(),
                            &raw const erased_map,
                            &raw const erased_ref,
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
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    217,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_12.live(), a_11);
                            }
                        }
                    }
                }
                6 => {
                    KnaMap_i32_i32::MutateValues_Lambda(
                        &raw mut map,
                        &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221::<KnaMap_i32_i32> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut begin_1 = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    let end_1 = map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(begin_1, end_1) {
                        let parts_3 =
                            __map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const begin_1);
                        let k = __Cr_get_T_598_adfe9::<i32, i32>(parts_3);
                        let mut v = __Cr_get_T_598_ee0ff::<i32, i32>(parts_3);
                        if *k % 2 == 0 {
                            *v ^= 3;
                        }
                        __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut begin_1);
                    }
                }
                7 => {
                    let mut remap = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230::<KnaMap_i32_i32> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    let mut combine = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231::<KnaMap_i32_i32> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    KnaMap_i32_i32::RemapKeys_Lambda_ref_Lambda_ref(&raw mut map, &raw mut remap, &raw mut combine);
                    rt::local!(new_ref, map_i32_i32);
                    map_i32_i32::ctor(new_ref);
                    let _new_ref = rt::guard(new_ref);
                    let mut begin_2 = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    let end_2 = map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(begin_2, end_2) {
                        let parts_4 =
                            __map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const begin_2)
                                as *const pair<i32, i32>;
                        let k = __Cr_get_T_604_b0417::<i32, i32>(parts_4);
                        let mut v = __Cr_get_T_604_94f2d::<i32, i32>(parts_4);
                        let mut parts_5 = map_i32_i32::try_emplace_i32_ref_1251(
                            new_ref,
                            &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230::<KnaMap_i32_i32>::call(
                                &raw const remap,
                                *k,
                            ),
                            v,
                        );
                        let mut it =
                            __Cr_get_T_610_8d36b::<__map_iterator<__tree_iterator_730f>, bool>(&raw mut parts_5);
                        let inserted =
                            __Cr_get_T_610_04e97::<__map_iterator<__tree_iterator_730f>, bool>(&raw mut parts_5);
                        if !*inserted {
                            KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231::<KnaMap_i32_i32>::call(
                                &raw const combine,
                                &raw mut (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(it))
                                    .second,
                                *v,
                            );
                        }
                        __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut begin_2);
                    }
                    map_i32_i32::__Cr_op_assign_T_7276d(ref_, new_ref);
                }
                8 => {
                    if step % 2 == 0 {
                        KnaMap_i32_i32::DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
                            &raw mut map,
                            &raw const snapshot,
                            &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245::<KnaMap_i32_i32> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            &mut NeverKeepLhsOnly { _empty: 0 },
                        );
                        let mut it = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                        while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                            it,
                            map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_),
                        ) {
                            let sit = map_i32_i32::__Cr_find_i32_ref_a7113(
                                snapshot_ref,
                                &raw const (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                    &raw const it,
                                ))
                                .first,
                            );
                            if __Cr_op_eq_T_T_414b9::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                                sit,
                                map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(snapshot_ref),
                            ) || ((*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                &raw const it,
                            ))
                            .second
                                & 1)
                                != ((*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                    &raw const sit,
                                ))
                                .second
                                    & 1)
                            {
                                it = map_i32_i32::__Cr_erase_T_e90f1::<__tree_node___value_type_i32_i32_void_ptr>(
                                    ref_, it,
                                );
                            } else {
                                (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const it))
                                    .second =
                                    (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const it))
                                        .second
                                        .min(
                                            (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                                &raw const sit,
                                            ))
                                            .second,
                                        );
                                __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut it);
                            }
                        }
                    } else {
                        KnaMap_i32_i32::DestructivelyMergeWith_Lambda_Lambda(
                            &raw mut map,
                            &raw const snapshot,
                            &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264::<KnaMap_i32_i32> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            &mut KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268::<KnaMap_i32_i32> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                        );
                        let mut it = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                        while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                            it,
                            map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_),
                        ) {
                            let sit = map_i32_i32::__Cr_find_i32_ref_a7113(
                                snapshot_ref,
                                &raw const (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                    &raw const it,
                                ))
                                .first,
                            );
                            if __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                                sit,
                                map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(snapshot_ref),
                            ) {
                                let p_13 =
                                    &raw mut (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                        &raw const it,
                                    ))
                                    .second;
                                *p_13 = (*p_13).wrapping_add(
                                    (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                        &raw const sit,
                                    ))
                                    .second,
                                );
                                __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut it);
                            } else if ((*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                &raw const it,
                            ))
                            .first
                                & 1)
                                == 0
                            {
                                let p_14 =
                                    &raw mut (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                        &raw const it,
                                    ))
                                    .second;
                                *p_14 = (*p_14).wrapping_sub(1);
                                __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut it);
                            } else {
                                it = map_i32_i32::__Cr_erase_T_e90f1::<__tree_node___value_type_i32_i32_void_ptr>(
                                    ref_, it,
                                );
                            }
                        }
                    }
                }
                9 => {
                    let cmp = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288::<KnaMap_i32_i32> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    let is_empty = KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289::<KnaMap_i32_i32> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    let mut expected = true;
                    let mut begin_3 = map_i32_i32::begin::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    let end_3 = map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(ref_);
                    'outer: while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                        begin_3, end_3,
                    ) {
                        'next: {
                            let parts_6 =
                                __map_iterator::<__tree_iterator_730f>::__Cr_op_deref_const_a5d6b(&raw const begin_3)
                                    as *const pair<i32, i32>;
                            let k = __Cr_get_T_604_b0417::<i32, i32>(parts_6);
                            let mut v = __Cr_get_T_604_94f2d::<i32, i32>(parts_6);
                            if KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289::<KnaMap_i32_i32>::call(
                                &raw const is_empty,
                                *v,
                            ) {
                                break 'next;
                            }
                            let sit = map_i32_i32::__Cr_find_i32_ref_a7113(snapshot_ref, k);
                            if __Cr_op_eq_T_T_414b9::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
                                sit,
                                map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(snapshot_ref),
                            )
                                || !KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288::<KnaMap_i32_i32>::call(
                                    &raw const cmp,
                                    *v,
                                    (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
                                        &raw const sit,
                                    ))
                                    .second,
                                )
                            {
                                expected = false;
                                break 'outer;
                            }
                        }
                        __map_iterator::<__tree_iterator_730f>::op_inc(&raw mut begin_3);
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_bool_bool(
                            &raw mut gtest_ar,
                            c"map.Includes(snapshot, cmp, is_empty)".as_ptr(),
                            c"expected".as_ptr(),
                            &KnaMap_i32_i32::Includes_Lambda_Lambda(
                                &raw const map,
                                &raw const snapshot,
                                &raw const cmp,
                                is_empty,
                            ),
                            &raw const expected,
                        );
                        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_15, Message);
                                rt::temp!(t_17, AssertHelper);
                                Message::ctor(t_15.p());
                                let a_16 = t_15.live() as *const Message;
                                AssertHelper::ctor(
                                    t_17.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    299,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_17.live(), a_16);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                KnaMap_i32_i32::Includes_equal_to_i32_mutrtcvoid(
                                    &raw const map,
                                    &raw const map,
                                    &__Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData },
                                    std::ptr::null_mut::<rt::c_void>(),
                                ),
                            ),
                            expected_result: true,
                        };
                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_18, Message);
                                rt::temp!(t_21, basic_string<i8>);
                                rt::temp!(t_20, AssertHelper);
                                Message::ctor(t_18.p());
                                let a_19 = t_18.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_20.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                        __size_: 54,
                                        _of: std::marker::PhantomData,
                                    },
                                    300,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_21.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"map.Includes(map, std::equal_to<int>{})".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_21.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_20.live(), a_19);
                            }
                        }
                    }
                }
                _ => {}
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_22, map_i32_i32);
                    EqHelper::Compare_map_i32_i32_map_i32_i32(
                        &raw mut gtest_ar,
                        c"ToStdMap(map)".as_ptr(),
                        c"ref".as_ptr(),
                        {
                            Self::ToStdMap_KnaMap_i32_i32(t_22.p(), &raw const map);
                            t_22.live()
                        },
                        ref_,
                    );
                }
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_23, Message);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = Message::op_shl_i32(
                            Message::op_shl_i8_array_ref::<18>(
                                t_23.live(),
                                c"Mismatch at step ".as_ptr() as *const [i8; 18],
                            ),
                            step,
                        ) as *const Message;
                        AssertHelper::ctor(
                            t_25.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            305,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_25.live(), a_24);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_26, map_i32_i32);
                    EqHelper::Compare_map_i32_i32_map_i32_i32(
                        &raw mut gtest_ar,
                        c"ToStdMap(snapshot)".as_ptr(),
                        c"snapshot_ref".as_ptr(),
                        {
                            Self::ToStdMap_KnaMap_i32_i32(t_26.p(), &raw const snapshot);
                            t_26.live()
                        },
                        snapshot_ref,
                    );
                }
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = Message::op_shl_i32(
                            Message::op_shl_i8_array_ref::<26>(
                                t_27.live(),
                                c"Snapshot mutated at step ".as_ptr() as *const [i8; 26],
                            ),
                            step,
                        ) as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            306,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                    return;
                }
            }
            step = step.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<Map> {
    pub mod_: i32,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_207<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, k: i32, v: *mut i32) -> bool {
        if rt::rem(k, (*this).mod_) == 0 {
            return true;
        }
        *v = (*v).wrapping_add(1);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212<Map> {
    pub mod_: i32,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut pair<i32, i32>) -> bool {
        if rt::rem((*entry).first, (*this).mod_) == 0 {
            return true;
        }
        (*entry).second = (*entry).second.wrapping_add(1);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_221<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, k: i32, v: *mut i32) {
        if k % 2 == 0 {
            *v ^= 3;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_230<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, k: i32) -> i32 { k / 2 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_231<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut i32, src: i32) { *dst = (*dst).wrapping_add(src); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_245<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut i32, rhs: *const i32) -> bool {
        if (*lhs & 1) != (*rhs & 1) {
            return false;
        }
        *lhs = (*lhs).min(*rhs);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_264<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut i32, rhs: i32) -> bool {
        *lhs = (*lhs).wrapping_add(rhs);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_268<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, lhs: *mut i32) -> bool {
        *lhs = (*lhs).wrapping_sub(1);
        (*k & 1) == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_288<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> bool { a <= b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<Map: Copy> KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_289<Map> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32) -> bool { (a & 7) == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test {
    pub base: KnaMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test),
    pub delete: unsafe fn(*mut KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test),
    pub SetUp: unsafe fn(*mut KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test),
    pub TearDown: unsafe fn(*mut KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test),
    pub TestBody: unsafe fn(*mut KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test),
    pub Setup:
        unsafe fn(*mut KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test_vtable {
        destroy: KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test::dtor,
        delete: |p0| unsafe {
            KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        KnaMapTest::ctor(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        KnaMapTest::RunMultiLevelGrowthAndEraseToEmpty_KnaMap_i32_i32_4(this as *mut KnaMapTest, 4);
        KnaMapTest::RunMultiLevelGrowthAndEraseToEmpty_KnaMap_i32_i32(this as *mut KnaMapTest, 3);
    }
}

pub static KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test_test_info_() {
    *KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e23);
        <basic_string<i8>>::ctor_0(t_1.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultiLevelGrowthAndEraseToEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    312,
                );
                t_2.live()
            },
            GetTypeId_KnaMapTest(),
            SuiteApiResolver::<KnaMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                312,
            ),
            SuiteApiResolver::<KnaMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                312,
            ),
            unique_ptr_6e23::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test>>(
                    TestFactoryImpl::<KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test>::internal_new_def2f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl KnaMapTest_MultiLevelGrowthAndEraseToEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KnaMapTest::dtor(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test {
    pub base: KnaMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_vtable {
    pub destroy: unsafe fn(*mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test),
    pub delete: unsafe fn(*mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test),
    pub SetUp: unsafe fn(*mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test),
    pub TearDown: unsafe fn(*mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test),
    pub TestBody: unsafe fn(*mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test),
    pub Setup:
        unsafe fn(*mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_VTABLE: rt::Const<(
    rt::VTable<KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_vtable {
        destroy: KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test::dtor,
        delete: |p0| unsafe {
            KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        KnaMapTest::ctor(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pool = KnaMap_i32_i32_4_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        {
            let mut m1 = KnaMap_i32_i32_4::new_Pool_ptr(&raw mut pool);
            let _m1 = rt::guard(&raw mut m1);
            let mut i: i32 = 0;
            while i < 100 {
                *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(&raw mut m1, &raw const i) = i.wrapping_mul(10);
                i = i.wrapping_add(1);
            }
            let mut m2 = KnaMap_i32_i32_4::new(&raw const m1);
            let _m2 = rt::guard(&raw mut m2);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, i32, 32>(
                        &raw const m1,
                        &raw const m2,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            332,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m2)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            // Mutating m2 unshares only the modified path and leaves m1 intact.
            *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(&raw mut m2, &50) = 9999;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, i32, 32>(
                        &raw const m1,
                        &raw const m2,
                    )),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            336,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m2)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"std::as_const(m1).find(50)->second".as_ptr(),
                    c"500".as_ptr(),
                    &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow(&KnaMap_i32_i32_4::find_const(
                        &raw const m1,
                        &50,
                    )))
                    .second,
                    &500,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            337,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"std::as_const(m2).find(50)->second".as_ptr(),
                    c"9999".as_ptr(),
                    &raw const (*KnaMap_i32_i32_4_const_iterator::op_arrow(&KnaMap_i32_i32_4::find_const(
                        &raw const m2,
                        &50,
                    )))
                    .second,
                    &9999,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            338,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            // No-op MutateValues preserves root sharing.
            let mut m3 = KnaMap_i32_i32_4::new(&raw const m1);
            let _m3 = rt::guard(&raw mut m3);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, i32, 32>(
                        &raw const m1,
                        &raw const m3,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_18, basic_string<i8>);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            342,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_18.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m3)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_18.live()
                            }),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            KnaMap_i32_i32_4::maglev_MutateValues_Lambda_Lambda_ref_340_3ad3c(
                &raw mut m3,
                &mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_343 { _empty: 0 },
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, i32, 32>(
                        &raw const m1,
                        &raw const m3,
                    )),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            344,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_22.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m3)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_22.live()
                            }),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            // No-op EraseIf preserves root sharing.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m3.EraseIf([](const int&, const int&) { return false; })".as_ptr(),
                    c"0u".as_ptr(),
                    &KnaMap_i32_i32_4::maglev_EraseIf_Lambda_Lambda_ref_382_5051a(
                        &raw mut m3,
                        &mut KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347 { _empty: 0 },
                    ),
                    &0,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_23, Message);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = t_23.live() as *const Message;
                        AssertHelper::ctor(
                            t_25.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            347,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_25.live(), a_24);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, i32, 32>(
                        &raw const m1,
                        &raw const m3,
                    )),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_26, Message);
                        rt::temp!(t_29, basic_string<i8>);
                        rt::temp!(t_28, AssertHelper);
                        Message::ctor(t_26.p());
                        let a_27 = t_26.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_28.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            348,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_29.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m3)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_29.live()
                            }),
                        );
                        AssertHelper::op_assign(t_28.live(), a_27);
                    }
                }
            }
        }
        // After all maps in the scope are destroyed, every allocated leaf and
        // internal node must be on the pool's freelists, so rebuilding the same
        // 100-key tree allocates 0 new bytes from the Zone.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_u32(
                &raw mut gtest_ar,
                c"FreeLeafCount(pool)".as_ptr(),
                c"0u".as_ptr(),
                &KnaMapTest::FreeLeafCount_Pool(&raw const pool),
                &0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        354,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_u32(
                &raw mut gtest_ar,
                c"FreeInternalCount(pool)".as_ptr(),
                c"0u".as_ptr(),
                &KnaMapTest::FreeInternalCount_Pool(&raw const pool),
                &0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        let zone_bytes_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        {
            let mut m_reused = KnaMap_i32_i32_4::new_Pool_ptr(&raw mut pool);
            let _m_reused = rt::guard(&raw mut m_reused);
            let mut i: i32 = 0;
            while i < 100 {
                *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(&raw mut m_reused, &raw const i) = i.wrapping_mul(10);
                i = i.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m_reused.size()".as_ptr(),
                    c"100u".as_ptr(),
                    &KnaMap_i32_i32_4::size(&raw const m_reused),
                    &100,
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_36, Message);
                        rt::temp!(t_38, AssertHelper);
                        Message::ctor(t_36.p());
                        let a_37 = t_36.live() as *const Message;
                        AssertHelper::ctor(
                            t_38.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            362,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_38.live(), a_37);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"zone_bytes_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const zone_bytes_before,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
    }
}

pub static KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_test_info_() {
    *KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_447c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyOnWriteAndPoolFreelistReuse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    322,
                );
                t_2.live()
            },
            GetTypeId_KnaMapTest(),
            SuiteApiResolver::<KnaMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver::<KnaMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                322,
            ),
            unique_ptr_447c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test>>(
                    TestFactoryImpl::<KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test>::internal_new_fe277(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KnaMapTest::dtor(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_343 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347 {
    pub _empty: u8,
}

impl KnaMapTest_CopyOnWriteAndPoolFreelistReuse_Test_TestBody_Lambda_347 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, p2: *const i32) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test {
    pub base: KnaMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_vtable {
    pub destroy: unsafe fn(*mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test),
    pub delete: unsafe fn(*mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test),
    pub SetUp: unsafe fn(*mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test),
    pub TearDown: unsafe fn(*mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test),
    pub TestBody: unsafe fn(*mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test),
    pub Setup: unsafe fn(
        *mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_VTABLE: rt::Const<(
    rt::VTable<KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_vtable {
        destroy: KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test::dtor,
        delete: |p0| unsafe {
            KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        KnaMapTest::ctor(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut inner_pool = KnaMap_i32_i32_4_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut outer_pool =
            KnaMap_i32_KnaMap_i32_i32_4_4_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ));
        let mut outer1 = KnaMap_i32_KnaMap_i32_i32_4_4::new_Pool_ptr(&raw mut outer_pool);
        let _outer1 = rt::guard(&raw mut outer1);
        let inner5 = &raw mut (*KnaMap_i32_KnaMap_i32_i32_4_4::try_emplace_Pool_ptr(
            &raw mut outer1,
            &5,
            &mut &raw mut inner_pool,
        )
        .first
        .op_arrow())
        .second;
        *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(inner5, &1) = 10;
        *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(inner5, &2) = 20;
        *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(inner5, &3) = 30;
        let inner10 = &raw mut (*KnaMap_i32_KnaMap_i32_i32_4_4::try_emplace_Pool_ptr(
            &raw mut outer1,
            &10,
            &mut &raw mut inner_pool,
        )
        .first
        .op_arrow())
        .second;
        *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(inner10, &3) = 30;
        let mut outer2 = KnaMap_i32_KnaMap_i32_i32_4_4::new(&raw const outer1);
        let _outer2 = rt::guard(&raw mut outer2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, KnaMap_i32_i32_4, 128>(
                    &raw const outer1,
                    &raw const outer2,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        384,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(outer1, outer2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Const find() and missed mutable find() do not unshare outer1 and outer2.
        let const_it10 = KnaMap_i32_KnaMap_i32_i32_4_4::find_const(&raw const outer1, &10);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_iterator_ref::<
                KnaMap_i32_i32_4,
                4,
                128,
                maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>,
            >(
                &raw mut gtest_ar,
                c"const_it10".as_ptr(),
                c"outer1.end()".as_ptr(),
                &raw const const_it10,
                &KnaMap_i32_KnaMap_i32_i32_4_4::end(&raw const outer1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"const_it10->second.size()".as_ptr(),
                c"1u".as_ptr(),
                &KnaMap_i32_i32_4::size(
                    &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow(&raw const const_it10)).second,
                ),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_iterator_const_iterator(
                &raw mut gtest_ar,
                c"outer1.find(999)".as_ptr(),
                c"outer1.end()".as_ptr(),
                &KnaMap_i32_KnaMap_i32_i32_4_4::find(&raw mut outer1, &999),
                &KnaMap_i32_KnaMap_i32_i32_4_4::end(&raw const outer1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, KnaMap_i32_i32_4, 128>(
                    &raw const outer1,
                    &raw const outer2,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(outer1, outer2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // Mutable find() unshares the outer leaf while keeping unmodified inner maps
        // shared.
        let it10 = KnaMap_i32_KnaMap_i32_i32_4_4::find(&raw mut outer1, &10);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_iterator_const_iterator(
                &raw mut gtest_ar,
                c"it10".as_ptr(),
                c"outer1.end()".as_ptr(),
                &raw const it10,
                &KnaMap_i32_KnaMap_i32_i32_4_4::end(&raw const outer1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, KnaMap_i32_i32_4, 128>(
                    &raw const outer1,
                    &raw const outer2,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        397,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(outer1, outer2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, i32, 32>(
                    &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow(
                        &KnaMap_i32_KnaMap_i32_i32_4_4::find_const(&raw const outer1, &5),
                    ))
                    .second,
                    &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow(
                        &KnaMap_i32_KnaMap_i32_i32_4_4::find_const(&raw const outer2, &5),
                    ))
                    .second,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        399,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_28.p(), &raw const gtest_are_.assertion_result, c"SameRoot(std::as_const(outer1).find(5)->second, std::as_const(outer2).find(5)->second)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        KnaMap_i32_i32_4::maglev_clear_a8609(&raw mut (*it10.op_arrow()).second);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32_4::empty(
                    &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow(
                        &KnaMap_i32_KnaMap_i32_i32_4_4::find_const(&raw const outer1, &10),
                    ))
                    .second,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        401,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::as_const(outer1).find(10)->second.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32_4::empty(
                    &raw const (*KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator::op_arrow(
                        &KnaMap_i32_KnaMap_i32_i32_4_4::find_const(&raw const outer2, &10),
                    ))
                    .second,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        402,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::as_const(outer2).find(10)->second.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        // When outer3 is cloned from outer1 while key 10 has an in-place cleared
        // (empty) inner map, DestructivelyMergeWith must prune the empty outer entry
        // rather than blindly skipping the shared root.
        let mut outer3 = KnaMap_i32_KnaMap_i32_i32_4_4::new(&raw const outer1);
        let _outer3 = rt::guard(&raw mut outer3);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, KnaMap_i32_i32_4, 128>(
                    &raw const outer1,
                    &raw const outer3,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(outer1, outer3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        KnaMap_i32_KnaMap_i32_i32_4_4::DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_i32_KnaMap_i32_i32_4_4_ref(
            &raw mut outer1,
            &raw const outer3,
            &mut KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMap_i32_KnaMap_i32_i32_4_4::contains(
                    &raw const outer1,
                    &10,
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        416,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"outer1.contains(10)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMap_i32_KnaMap_i32_i32_4_4::contains(
                    &raw const outer1,
                    &5,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"outer1.contains(5)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
}

pub static KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_test_info_() {
    *KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_809e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindConstVsMutableAndSharedInnerMapDestructiveMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    367,
                );
                t_2.live()
            },
            GetTypeId_KnaMapTest(),
            SuiteApiResolver::<KnaMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                367,
            ),
            SuiteApiResolver::<KnaMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                367,
            ),
            unique_ptr_809e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test>,
                >(TestFactoryImpl::<
                    KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test,
                >::internal_new_7ebc6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KnaMapTest::dtor(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl KnaMapTest_FindConstVsMutableAndSharedInnerMapDestructiveMerge_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: *const i32,
        lhs: *mut KnaMap_i32_i32_4,
        rhs: *const KnaMap_i32_i32_4,
    ) -> bool {
        KnaMap_i32_i32_4::DestructivelyMergeWith_DefaultMergeFunc_0d9b(
            lhs,
            rhs,
            &mut DefaultMergeFunc { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        !KnaMap_i32_i32_4::empty(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test {
    pub base: KnaMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_vtable {
    pub destroy: unsafe fn(*mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test),
    pub delete: unsafe fn(*mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test),
    pub SetUp: unsafe fn(*mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test),
    pub TearDown: unsafe fn(*mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test),
    pub TestBody: unsafe fn(*mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test),
    pub Setup: unsafe fn(
        *mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_VTABLE: rt::Const<(
    rt::VTable<KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_vtable {
        destroy: KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test::dtor,
        delete: |p0| unsafe {
            KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        KnaMapTest::ctor(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test MockNodeInfo flavor (has no_info_available / any_map_is_unstable /
        // maps_are_stale).
        let mut info_pool = KnaMap_i32_MockNodeInfo_4_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut infos1 = <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::new_Pool_ptr(&raw mut info_pool);
        let _infos1 = rt::guard(&raw mut infos1);
        let mut i: i32 = 0;
        while i < 20 {
            MockNodeInfo::op_assign(
                <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::maglev_op_index_i32_ref_570dd(&raw mut infos1, &raw const i),
                &mut MockNodeInfo { type_: i, no_info: false, unstable_map: i == 15, stale_map: false },
            );
            i = i.wrapping_add(1);
        }
        let mut infos2 = <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::new(&raw const infos1);
        let _infos2 = rt::guard(&raw mut infos2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, MockNodeInfo, 48>(
                    &raw const infos1,
                    &raw const infos2,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        434,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(infos1, infos2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut saw_unstable = false;
        <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_i32_MockNodeInfo_4_ref_Lambda_ref_NeverK_ea028(&raw mut infos1, &raw const infos2, &mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439 { saw_unstable: &raw mut saw_unstable }, &mut NeverKeepLhsOnly { _empty: 0 });
        // Shared-root fast path must still invoke the callback on the unstable entry
        // to preserve `side_effects_require_invalidation_` while keeping root shared.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(saw_unstable),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        448,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"saw_unstable".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, MockNodeInfo, 48>(
                    &raw const infos1,
                    &raw const infos2,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        449,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(infos1, infos2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        // If an entry has `no_info_available() == true`, shared merge must prune it.
        (*<maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::maglev_op_index_i32_ref_570dd(&raw mut infos1, &7)).no_info = true;
        let mut infos3 = <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::new(&raw const infos1);
        let _infos3 = rt::guard(&raw mut infos3);
        <maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_i32_MockNodeInfo_4_ref_Lambda_ref_NeverK_f194f(&raw mut infos1, &raw const infos3, &mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456 { _empty: 0 }, &mut NeverKeepLhsOnly { _empty: 0 });
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::contains(
                    &raw const infos1,
                    &7,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        460,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"infos1.contains(7)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"infos1.size()".as_ptr(),
                c"19u".as_ptr(),
                &<maglev_KnaMap_a6f8b<i32, MockNodeInfo>>::size(&raw const infos1),
                &19,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        // Test MockAvailableExpression flavor (has `effect_epoch`).
        let mut expr_pool =
            KnaMap_u32_MockAvailableExpression_4_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ));
        let mut exprs1 = <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::new_Pool_ptr(&raw mut expr_pool);
        let _exprs1 = rt::guard(&raw mut exprs1);
        let mut i: u32 = 0;
        while i < 20 {
            // effect_epoch=
            *<maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::op_index_u32_ref(&raw mut exprs1, &raw const i) =
                MockAvailableExpression { node_id: i as i32, effect_epoch: 10 };
            i = i.wrapping_add(1);
        }
        let mut exprs2 = <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::new(&raw const exprs1);
        let _exprs2 = rt::guard(&raw mut exprs2);
        let mut current_epoch: u32 = 5;
        <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_u32_MockAvailableExpression_4_ref_Lambda_65022(&raw mut exprs1, &raw const exprs2, &mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475 { current_epoch: &raw mut current_epoch }, &mut NeverKeepLhsOnly { _empty: 0 });
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    KnaMapTest::SameRoot::<u32, MockAvailableExpression, 48>(&raw const exprs1, &raw const exprs2),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        480,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(exprs1, exprs2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"exprs1.size()".as_ptr(),
                c"20u".as_ptr(),
                &<maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::size(&raw const exprs1),
                &20,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        // Advancing `current_epoch` past some entries' `effect_epoch` prunes them
        // even when merging two maps that share the same root.
        (*<maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::op_index_u32_ref(&raw mut exprs1, &3)).effect_epoch = 2;
        let mut exprs3 = <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::new(&raw const exprs1);
        let _exprs3 = rt::guard(&raw mut exprs3);
        <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_u32_MockAvailableExpression_4_ref_Lambda_a3f3f(&raw mut exprs1, &raw const exprs3, &mut KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489 { current_epoch: &raw mut current_epoch }, &mut NeverKeepLhsOnly { _empty: 0 });
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::contains_u32_ref(&raw const exprs1, &3),
                ),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"exprs1.contains(3u)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"exprs1.size()".as_ptr(),
                c"19u".as_ptr(),
                &<maglev_KnaMap_a6f8b<u32, MockAvailableExpression>>::size(&raw const exprs1),
                &19,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }
}

pub static KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_test_info_() {
    *KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba28);
        <basic_string<i8>>::ctor_0(t_1.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    421,
                );
                t_2.live()
            },
            GetTypeId_KnaMapTest(),
            SuiteApiResolver::<KnaMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                421,
            ),
            SuiteApiResolver::<KnaMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                421,
            ),
            unique_ptr_ba28::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test>,
                >(TestFactoryImpl::<
                    KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test,
                >::internal_new_84c36());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KnaMapTest::dtor(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439 {
    pub saw_unstable: *mut bool,
}

impl KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_439 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut MockNodeInfo, rhs: *const MockNodeInfo) -> bool {
        if (*lhs).any_map_is_unstable() && !(*lhs).maps_are_stale() {
            *(*this).saw_unstable = true;
        }
        !(*lhs).no_info_available() && !(*rhs).no_info_available()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456 {
    pub _empty: u8,
}

impl KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_456 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, lhs: MockNodeInfo, rhs: *const MockNodeInfo) -> bool {
        !lhs.no_info_available() && !(*rhs).no_info_available()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475 {
    pub current_epoch: *mut u32,
}

impl KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_475 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: *const u32,
        lhs: MockAvailableExpression,
        rhs: MockAvailableExpression,
    ) -> bool {
        lhs.op_eq(rhs) && *(*this).current_epoch <= lhs.effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489 {
    pub current_epoch: *mut u32,
}

impl KnaMapTest_DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors_Test_TestBody_Lambda_489 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: *const u32,
        lhs: MockAvailableExpression,
        rhs: MockAvailableExpression,
    ) -> bool {
        lhs.op_eq(rhs) && *(*this).current_epoch <= lhs.effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test {
    pub base: KnaMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_vtable {
    pub destroy: unsafe fn(*mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test),
    pub delete: unsafe fn(*mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test),
    pub SetUp: unsafe fn(*mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test),
    pub TearDown: unsafe fn(*mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test),
    pub TestBody: unsafe fn(*mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test),
    pub Setup: unsafe fn(
        *mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_VTABLE: rt::Const<(
    rt::VTable<KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_vtable {
        destroy: KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test::dtor,
        delete: |p0| unsafe {
            KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        KnaMapTest::ctor(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pool = KnaMap_i32_i32_4_Pool::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut m1 = KnaMap_i32_i32_4::new_Pool_ptr(&raw mut pool);
        let _m1 = rt::guard(&raw mut m1);
        let mut i: i32 = 0;
        while i < 4 {
            *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(&raw mut m1, &raw const i) = i.wrapping_mul(10);
            i = i.wrapping_add(1);
        }
        let mut m2 = KnaMap_i32_i32_4::new(&raw const m1);
        let _m2 = rt::guard(&raw mut m2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMapTest::SameRoot::<i32, i32, 32>(
                    &raw const m1,
                    &raw const m2,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(m1, m2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut zone_bytes_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let erased = KnaMap_i32_i32_4::maglev_EraseIf_Lambda_Lambda_ref_382_17b1c(
            &raw mut m1,
            &mut KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(&raw mut gtest_ar, c"erased".as_ptr(), c"4u".as_ptr(), &raw const erased, &4);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32_4::empty(&raw const m1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        509,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m1.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m2.size()".as_ptr(),
                c"4u".as_ptr(),
                &KnaMap_i32_i32_4::size(&raw const m2),
                &4,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        510,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"zone_bytes_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const zone_bytes_before,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"FreeLeafCount(pool)".as_ptr(),
                c"0u".as_ptr(),
                &KnaMapTest::FreeLeafCount_Pool(&raw const pool),
                &0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        512,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        // Same for DestructivelyMergeWith when all entries in a shared leaf are
        // dropped.
        let mut m3 = KnaMap_i32_i32_4::new(&raw const m2);
        let _m3 = rt::guard(&raw mut m3);
        let mut m_disjoint = KnaMap_i32_i32_4::new_Pool_ptr(&raw mut pool);
        let _m_disjoint = rt::guard(&raw mut m_disjoint);
        *KnaMap_i32_i32_4::maglev_op_index_i32_ref_5cc83(&raw mut m_disjoint, &100) = 1000;
        zone_bytes_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        KnaMap_i32_i32_4::DestructivelyMergeWith_DefaultMergeFunc_0d9b(
            &raw mut m3,
            &raw const m_disjoint,
            &mut DefaultMergeFunc { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(KnaMap_i32_i32_4::empty(&raw const m3)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        521,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m3.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m2.size()".as_ptr(),
                c"4u".as_ptr(),
                &KnaMap_i32_i32_4::size(&raw const m2),
                &4,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        522,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"zone_bytes_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                )),
                &raw const zone_bytes_before,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        523,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"FreeLeafCount(pool)".as_ptr(),
                c"0u".as_ptr(),
                &KnaMapTest::FreeLeafCount_Pool(&raw const pool),
                &0,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }
}

pub static KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_test_info_() {
    *KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bd9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EraseAllInSharedLeafDoesNotAllocateNewLeaf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    498,
                );
                t_2.live()
            },
            GetTypeId_KnaMapTest(),
            SuiteApiResolver::<KnaMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                498,
            ),
            SuiteApiResolver::<KnaMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                498,
            ),
            unique_ptr_7bd9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test>,
                >(TestFactoryImpl::<
                    KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test,
                >::internal_new_7895b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KnaMapTest::dtor(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl KnaMapTest_EraseAllInSharedLeafDoesNotAllocateNewLeaf_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, p2: *mut i32) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RandomizedDifferentialAgainstStdMap_Test {
    pub base: KnaMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest_RandomizedDifferentialAgainstStdMap_Test_vtable {
    pub destroy: unsafe fn(*mut KnaMapTest_RandomizedDifferentialAgainstStdMap_Test),
    pub delete: unsafe fn(*mut KnaMapTest_RandomizedDifferentialAgainstStdMap_Test),
    pub SetUp: unsafe fn(*mut KnaMapTest_RandomizedDifferentialAgainstStdMap_Test),
    pub TearDown: unsafe fn(*mut KnaMapTest_RandomizedDifferentialAgainstStdMap_Test),
    pub TestBody: unsafe fn(*mut KnaMapTest_RandomizedDifferentialAgainstStdMap_Test),
    pub Setup:
        unsafe fn(*mut KnaMapTest_RandomizedDifferentialAgainstStdMap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static KnaMapTest_RandomizedDifferentialAgainstStdMap_Test_VTABLE: rt::Const<(
    rt::VTable<KnaMapTest_RandomizedDifferentialAgainstStdMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTest_RandomizedDifferentialAgainstStdMap_Test_vtable {
        destroy: KnaMapTest_RandomizedDifferentialAgainstStdMap_Test::dtor,
        delete: |p0| unsafe {
            KnaMapTest_RandomizedDifferentialAgainstStdMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: KnaMapTest_RandomizedDifferentialAgainstStdMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl KnaMapTest_RandomizedDifferentialAgainstStdMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        KnaMapTest::ctor(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KnaMapTest_RandomizedDifferentialAgainstStdMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        KnaMapTest::RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4(this as *mut KnaMapTest);
        KnaMapTest::RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32(this as *mut KnaMapTest);
    }
}

pub static KnaMapTest_RandomizedDifferentialAgainstStdMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_KnaMapTest_RandomizedDifferentialAgainstStdMap_Test_test_info_() {
    *KnaMapTest_RandomizedDifferentialAgainstStdMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc95);
        <basic_string<i8>>::ctor_0(t_1.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomizedDifferentialAgainstStdMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            GetTypeId_KnaMapTest(),
            SuiteApiResolver::<KnaMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<KnaMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                528,
            ),
            unique_ptr_dc95::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<KnaMapTest_RandomizedDifferentialAgainstStdMap_Test>>(
                    TestFactoryImpl::<KnaMapTest_RandomizedDifferentialAgainstStdMap_Test>::internal_new_65bb9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl KnaMapTest_RandomizedDifferentialAgainstStdMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KnaMapTest::dtor(this as *mut KnaMapTest); }
}
