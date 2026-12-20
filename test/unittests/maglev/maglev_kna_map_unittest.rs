// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-kna-map-unittest.cc

use crate::experimental::redline::fast::scope::New;
use crate::lib::algorithm::shuffle;
use crate::lib::functional::equal_to;
use crate::lib::map::{MapI32I32PairAllocator, __map_iterator, eq, erase_if, ne};
use crate::lib::memory::{
    UniquePtrKnaMapTestCopyOnWriteAndPoolFreelistReuseTest,
    UniquePtrKnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest,
    UniquePtrKnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest,
    UniquePtrKnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest,
    UniquePtrKnaMapTestMultiLevelGrowthAndEraseToEmptyTest, UniquePtrKnaMapTestRandomizedDifferentialAgainstStdMapTest,
    allocator, make_unique,
};
use crate::lib::random::{MersenneTwisterEngine32, uniform_int_distribution};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeIteratorI32I32ValueType, TreeNodeI32I32};
use crate::lib::utility::{PairI32ValueTypeTreeIteratorMapIteratorI32, pair};
use crate::lib::vector::VectorI32Allocator;
use crate::src::base::small_vector::SmallVector;
use crate::src::maglev::maglev_kna_map;
use crate::src::maglev::maglev_kna_map::{
    Call_5, DefaultMergeFunc, IsSharedWith, KnaMapConstIterator, KnaMapConstIteratorI32KnaMap,
    KnaMapConstIteratorI32_4, KnaMapI32KnaMap, KnaMapI32_4, KnaMapInternalNode, KnaMapIterator,
    KnaMapIteratorI32I32KnaMap, KnaMapLeafNodeI32KnaMap, KnaMapLeafNode_2, KnaMapMockAvailableExpression,
    KnaMapMockNodeInfo, KnaMapPool, KnaMapPoolI32KnaMap, KnaMapPoolI32_4, KnaMapPoolMockAvailableExpression,
    KnaMapPoolMockNodeInfo, KnaMapTreeNodeBase, KnaMap_2, NeverKeepLhsOnly,
};
use crate::src::maglev::maglev_known_node_aspects::{Call, Call_6};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::{MAX_CHILDREN, MIN_KEYS};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_usize, cmp_helper_gt_usize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_kna_map_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_const_iterator,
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
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).no_info = (*p1).no_info;
        (*this).unstable_map = (*p1).unstable_map;
        (*this).stale_map = (*p1).stale_map;
        this
    }
}

impl New for MockNodeInfo {
    #[inline(always)]
    unsafe fn new() -> Self { MockNodeInfo::new() }
}

impl MockNodeInfo {
    #[inline]
    pub unsafe fn no_info_available(self) -> bool { self.no_info }

    #[inline]
    pub unsafe fn any_map_is_unstable(self) -> bool { self.unstable_map }

    #[inline]
    pub unsafe fn maps_are_stale(self) -> bool { self.stale_map }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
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
}

impl New for MockAvailableExpression {
    #[inline(always)]
    unsafe fn new() -> Self { MockAvailableExpression::new() }
}

impl MockAvailableExpression {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.node_id == other.node_id && self.effect_epoch == other.effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl KnaMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const KNA_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn to_std_map<const N: usize, const M: usize>(
        ret: *mut MapI32I32PairAllocator,
        map: *const KnaMap_2<i32, i32, N, M>,
    ) {
        MapI32I32PairAllocator::construct(ret);
        let _res = rt::guard(ret);
        let mut begin = KnaMap_2::<i32, i32, N, M>::begin(map);
        let end = KnaMap_2::<i32, i32, N, M>::end(map);
        while KnaMapConstIterator::<i32, i32, N, KnaMapLeafNode_2<i32, i32, N>, M>::ne(&raw const begin, &raw const end)
        {
            let parts = KnaMapConstIterator::<i32, i32, N, KnaMapLeafNode_2<i32, i32, N>, M>::deref(&raw const begin);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            MapI32I32PairAllocator::emplace::<*const i32, *const i32, TreeNodeI32I32, *const i32, *const i32, (), (), ()>(
                ret, k, v,
            );
            KnaMapConstIterator::<i32, i32, N, KnaMapLeafNode_2<i32, i32, N>, M>::inc_2(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"res.size()".as_ptr(),
                c"map.size()".as_ptr(),
                &MapI32I32PairAllocator::size(ret),
                &KnaMap_2::<i32, i32, N, M>::size(map),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"res.empty()".as_ptr(),
                c"map.empty()".as_ptr(),
                &MapI32I32PairAllocator::empty(ret),
                &KnaMap_2::<i32, i32, N, M>::empty(map),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn same_root<T: Copy>(a: *const T, b: *const T) -> bool
    where
        T: IsSharedWith,
    {
        <T as IsSharedWith>::is_shared_with(a, b)
    }

    #[inline]
    pub unsafe fn tree_depth<const MAX_KEYS: usize, const N: usize>(
        map: *const KnaMap_2<i32, i32, MAX_KEYS, N>,
    ) -> usize {
        let mut depth: usize = 0;
        let mut curr = (*map).root as *const KnaMapTreeNodeBase<i32, i32, MAX_KEYS>;
        while !curr.is_null() {
            depth = depth.wrapping_add(1);
            if (*curr).is_leaf {
                break;
            }
            curr = (*(curr as *const KnaMapInternalNode<i32, i32, MAX_KEYS, N>)).children[0];
        }
        depth
    }

    #[inline]
    pub unsafe fn run_multi_level_growth_and_erase_to_empty<
        const N: usize,
        const M: usize,
        const K: u16,
        const L: usize,
        const N2: usize,
        const N2_2: usize,
        const N2_3: usize,
        const N2_4: usize,
    >(
        this: *mut Self,
        expected_min_depth: usize,
    ) where
        SmallVector<*mut KnaMapTreeNodeBase<i32, i32, N>, 64>: rt::Destroy,
        SmallVector<*mut KnaMapLeafNode_2<i32, i32, N>, 64>: rt::Destroy,
    {
        let mut pool = KnaMapPool::<i32, i32, N, KnaMapLeafNode_2<i32, i32, N>, M>::new(WithZoneMixin::<
            WithDefaultPlatformMixinVtable<Test>,
        >::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        rt::scoped!(KnaMap_2<i32, i32, N, M>, map = KnaMap_2::<i32, i32, N, M>::new(&raw mut pool));
        rt::object!(ref_ = MapI32I32PairAllocator::construct());
        rt::object!(keys = VectorI32Allocator::construct(300));
        for i in 0..300i32 {
            *VectorI32Allocator::index(keys, i as usize) = i * 3;
        }
        rt::local!(rng = MersenneTwisterEngine32::construct(42));
        shuffle::<i32, MersenneTwisterEngine32, usize>(
            VectorI32Allocator::begin(keys),
            VectorI32Allocator::end(keys),
            rng,
        );
        for mut k in rt::values(VectorI32Allocator::begin(keys).__i, VectorI32Allocator::end(keys).__i) {
            let pair { first: it, second: inserted } =
                KnaMap_2::<i32, i32, N, M>::try_emplace::<*mut i32, i32, K, L, N2, N2_2, N2_3>(
                    &raw mut map,
                    &raw const k,
                    &mut k.wrapping_add(100),
                );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(inserted),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_4.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            118,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_3.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"inserted".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_3.live()
                            }),
                        );
                        AssertHelper::assign(t_4.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"it->first".as_ptr(),
                    c"k".as_ptr(),
                    &raw const (*it.arrow()).first,
                    &raw const k,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*it.arrow()).second,
                    &k.wrapping_add(100),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            120,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            MapI32I32PairAllocator::emplace_ref::<TreeNodeI32I32, i32>(ref_, &raw mut k, &mut k.wrapping_add(100));
            // Duplicate try_emplace does not overwrite.
            let pair { first: dup_it, second: dup_inserted } =
                KnaMap_2::<i32, i32, N, M>::try_emplace::<*mut i32, i32, K, L, N2, N2_2, N2_3>(
                    &raw mut map,
                    &raw const k,
                    &mut -1,
                );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(dup_inserted),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_5, AssertHelper);
                        Message::construct(t_3.p());
                        let a = t_3.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_5.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            125,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dup_inserted".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::assign(t_5.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"dup_it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*dup_it.arrow()).second,
                    &k.wrapping_add(100),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::construct(t_3.p());
                        let a = t_3.live() as *const Message;
                        AssertHelper::construct(
                            t_4.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            126,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_4.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToStdMap(map)".as_ptr(),
                    c"ref".as_ptr(),
                    {
                        Self::to_std_map::<N, M>(t.p(), &raw const map);
                        t.live()
                    },
                    ref_,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"TreeDepth(map)".as_ptr(),
                c"expected_min_depth".as_ptr(),
                &Self::tree_depth::<N, M>(&raw const map),
                &raw const expected_min_depth,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..300i32 {
            let mut k = i * 3;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, i32, N, M>::contains(
                            &raw const map,
                            &raw const k
                        )),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            138,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"map.contains(k)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, i32, N, M>::contains(
                            &raw const map,
                            &k.wrapping_add(1)
                        )),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            139,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"map.contains(k + 1)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let it = KnaMap_2::<i32, i32, N, M>::find(&raw const map, &raw const k);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_const_iterator::<i32, N, KnaMapLeafNode_2<i32, i32, N>, M>(
                    &raw mut gtest_ar,
                    c"it".as_ptr(),
                    c"map.end()".as_ptr(),
                    &raw const it,
                    &KnaMap_2::<i32, i32, N, M>::end(&raw const map),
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
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            141,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"it->second".as_ptr(),
                    c"k + 100".as_ptr(),
                    &raw const (*KnaMapConstIterator::<i32, i32, N, KnaMapLeafNode_2<i32, i32, N>, M>::arrow(
                        &raw const it,
                    ))
                    .second,
                    &k.wrapping_add(100),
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
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            142,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Erase all keys in another random order, exercising both in-place leaf
        // erase and full-tree rebuild/coalesce erase paths.
        shuffle::<i32, MersenneTwisterEngine32, usize>(
            VectorI32Allocator::begin(keys),
            VectorI32Allocator::end(keys),
            rng,
        );
        let mut i: usize = 0;
        while i < VectorI32Allocator::size(keys) {
            let mut k = *VectorI32Allocator::index(keys, i);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"map.erase(k + 1)".as_ptr(),
                    c"0u".as_ptr(),
                    &KnaMap_2::<i32, i32, N, M>::erase::<L, N2_4>(&raw mut map, &k.wrapping_add(1)),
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
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"map.erase(k)".as_ptr(),
                    c"1u".as_ptr(),
                    &KnaMap_2::<i32, i32, N, M>::erase::<L, N2_4>(&raw mut map, &raw const k),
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
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            151,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            MapI32I32PairAllocator::erase_k_3(ref_, &raw const k);
            if i % 15 == 0 || MapI32I32PairAllocator::empty(ref_) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, MapI32I32PairAllocator);
                        EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                            &raw mut gtest_ar,
                            c"ToStdMap(map)".as_ptr(),
                            c"ref".as_ptr(),
                            {
                                Self::to_std_map::<N, M>(t.p(), &raw const map);
                                t.live()
                            },
                            ref_,
                        );
                    }
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                154,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 1;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, i32, N, M>::empty(&raw const map)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"map.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_2::<KnaMapConstIterator<i32, i32, N, KnaMapLeafNode_2<i32, i32, N>, M>>(
                &raw mut gtest_ar,
                c"map.begin()".as_ptr(),
                c"map.end()".as_ptr(),
                &KnaMap_2::<i32, i32, N, M>::begin(&raw const map),
                &KnaMap_2::<i32, i32, N, M>::end(&raw const map),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_randomized_differential_against_std_map<
        const N: usize,
        const M: usize,
        const K: u16,
        const L: usize,
        const N2: usize,
        const N2_2: usize,
        const N2_3: usize,
        const N2_4: usize,
    >(
        this: *mut Self,
    ) where
        SmallVector<*mut KnaMapTreeNodeBase<i32, i32, N>, 64>: rt::Destroy,
        SmallVector<*mut KnaMapLeafNode_2<i32, i32, N>, 64>: rt::Destroy,
    {
        let mut pool = KnaMapPool::<i32, i32, N, KnaMapLeafNode_2<i32, i32, N>, M>::new(WithZoneMixin::<
            WithDefaultPlatformMixinVtable<Test>,
        >::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        rt::scoped!(KnaMap_2<i32, i32, N, M>, map = KnaMap_2::<i32, i32, N, M>::new(&raw mut pool));
        rt::object!(ref_ = MapI32I32PairAllocator::construct());
        rt::scoped!(KnaMap_2<i32, i32, N, M>, snapshot = KnaMap_2::<i32, i32, N, M>::new(&raw mut pool));
        rt::object!(snapshot_ref = MapI32I32PairAllocator::construct());
        rt::local!(rng = MersenneTwisterEngine32::construct(1337));
        let mut key_dist = uniform_int_distribution::<i32>::with_a(0, 120);
        let mut val_dist = uniform_int_distribution::<i32>::with_a(-500, 500);
        let mut op_dist = uniform_int_distribution::<i32>::with_a(0, 9);
        let mut step: i32 = 0;
        while step < 1200 {
            let op = uniform_int_distribution::<i32>::call(&raw mut op_dist, rng);
            match op {
                0 | 1 => {
                    let k = uniform_int_distribution::<i32>::call(&raw mut key_dist, rng);
                    let mut v = uniform_int_distribution::<i32>::call(&raw mut val_dist, rng);
                    let pair { first: it1, second: ins1 } =
                        KnaMap_2::<i32, i32, N, M>::try_emplace::<*mut i32, *mut i32, K, L, N2, N2_2, N2_3>(
                            &raw mut map,
                            &raw const k,
                            &raw mut v,
                        );
                    let PairI32ValueTypeTreeIteratorMapIteratorI32 { first: it2, second: ins2 } =
                        MapI32I32PairAllocator::try_emplace_i32(ref_, &raw const k, &raw mut v);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<bool, bool>(
                            &raw mut gtest_ar,
                            c"ins1".as_ptr(),
                            c"ins2".as_ptr(),
                            &raw const ins1,
                            &raw const ins2,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_3, Message);
                                rt::temp!(t_4, AssertHelper);
                                Message::construct(t_3.p());
                                let a = t_3.live() as *const Message;
                                AssertHelper::construct(
                                    t_4.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    184,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_4.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"it1->second".as_ptr(),
                            c"it2->second".as_ptr(),
                            &raw const (*it1.arrow()).second,
                            &raw const (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it2)).second,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_3, Message);
                                rt::temp!(t_4, AssertHelper);
                                Message::construct(t_3.p());
                                let a = t_3.live() as *const Message;
                                AssertHelper::construct(
                                    t_4.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    185,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_4.live(), a);
                            }
                        }
                    }
                }
                2 => {
                    let k = uniform_int_distribution::<i32>::call(&raw mut key_dist, rng);
                    let mut v = uniform_int_distribution::<i32>::call(&raw mut val_dist, rng);
                    *KnaMap_2::<i32, i32, N, M>::index::<K, L, N2, N2_2, N2_3>(&raw mut map, &raw const k) = v;
                    *MapI32I32PairAllocator::index_5(ref_, &raw const k) = v;
                }
                3 => {
                    let k = uniform_int_distribution::<i32>::call(&raw mut key_dist, rng);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, usize>(
                            &raw mut gtest_ar,
                            c"map.erase(k)".as_ptr(),
                            c"ref.erase(k)".as_ptr(),
                            &KnaMap_2::<i32, i32, N, M>::erase::<L, N2_4>(&raw mut map, &raw const k),
                            &MapI32I32PairAllocator::erase_k_3(ref_, &raw const k),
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
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    197,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
                4 => {
                    KnaMap_2::<i32, i32, N, M>::assign(&raw mut snapshot, &raw const map);
                    MapI32I32PairAllocator::assign::<()>(snapshot_ref, ref_);
                }
                5 => {
                    let mod_ = step % 5 + 2;
                    let erased_map = KnaMap_2::<i32, i32, N, M>::erase_if::<
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, N, M>>,
                        L,
                        N2_4,
                    >(
                        &raw mut map,
                        &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4::<KnaMap_2<i32, i32, N, M>> {
                            mod_,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let erased_ref = erase_if::<N, M>(
                        ref_,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_7::<KnaMap_2<i32, i32, N, M>> {
                            mod_,
                            _of: std::marker::PhantomData,
                        },
                    );
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, usize>(
                            &raw mut gtest_ar,
                            c"erased_map".as_ptr(),
                            c"erased_ref".as_ptr(),
                            &raw const erased_map,
                            &raw const erased_ref,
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
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    217,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
                6 => {
                    KnaMap_2::<i32, i32, N, M>::mutate_values::<
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, N, M>>,
                    >(
                        &raw mut map,
                        &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5::<KnaMap_2<i32, i32, N, M>> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut begin = MapI32I32PairAllocator::begin_2(ref_);
                    let end = MapI32I32PairAllocator::end_2(ref_);
                    while ne::<i32, i32, TreeNodeI32I32>(begin, end) {
                        let parts = __map_iterator::<TreeIteratorI32I32ValueType>::deref(&raw const begin);
                        let k = &raw const (*parts).first;
                        let mut v = &raw mut (*parts).second;
                        if *k % 2 == 0 {
                            *v ^= 3;
                        }
                        __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut begin);
                    }
                }
                7 => {
                    let mut remap =
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_6::<KnaMap_2<i32, i32, N, M>> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                    let mut combine =
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_8::<KnaMap_2<i32, i32, N, M>> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                    KnaMap_2::<i32, i32, N, M>::remap_keys::<K, L, N2, N2_2, N2_3>(
                        &raw mut map,
                        &raw mut remap,
                        &raw mut combine,
                    );
                    rt::object!(new_ref = MapI32I32PairAllocator::construct());
                    let mut begin = MapI32I32PairAllocator::begin_2(ref_);
                    let end = MapI32I32PairAllocator::end_2(ref_);
                    while ne::<i32, i32, TreeNodeI32I32>(begin, end) {
                        let parts = __map_iterator::<TreeIteratorI32I32ValueType>::deref(&raw const begin)
                            as *const pair<i32, i32>;
                        let k = &raw const (*parts).first;
                        let mut v = &raw const (*parts).second;
                        let PairI32ValueTypeTreeIteratorMapIteratorI32 { first: mut it, second: inserted } =
                            MapI32I32PairAllocator::try_emplace_move(
                                new_ref,
                                &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_6::<
                                    KnaMap_2<i32, i32, N, M>,
                                >::call(&raw const remap, *k),
                                v,
                            );
                        if !inserted {
                            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_8::<KnaMap_2<i32, i32, N, M>>::call(
                                &raw const combine,
                                &raw mut (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it)).second,
                                *v,
                            );
                        }
                        __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut begin);
                    }
                    MapI32I32PairAllocator::assign_move(ref_, new_ref);
                }
                8 => {
                    if step % 2 == 0 {
                        KnaMap_2::<i32, i32, N, M>::destructively_merge_with::<
                            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, N, M>>,
                            L,
                            N2_4,
                        >(
                            &raw mut map,
                            &raw const snapshot,
                            &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3::<KnaMap_2<i32, i32, N, M>> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            &mut NeverKeepLhsOnly { _empty: 0 },
                        );
                        let mut it = MapI32I32PairAllocator::begin_2(ref_);
                        while ne::<i32, i32, TreeNodeI32I32>(it, MapI32I32PairAllocator::end_2(ref_)) {
                            let sit = MapI32I32PairAllocator::find_i32(
                                snapshot_ref,
                                &raw const (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it)).first,
                            );
                            if eq::<i32, i32, TreeNodeI32I32>(sit, MapI32I32PairAllocator::end_2(snapshot_ref))
                                || ((*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it)).second & 1)
                                    != ((*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const sit)).second
                                        & 1)
                            {
                                it = MapI32I32PairAllocator::erase_tree_iterator::<TreeNodeI32I32>(ref_, it);
                            } else {
                                (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it)).second =
                                    (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it)).second.min(
                                        (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const sit)).second,
                                    );
                                __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut it);
                            }
                        }
                    } else {
                        KnaMap_2::<i32, i32, N, M>::destructively_merge_with_run_randomized_differential_against_std_map_closure::<L, N2_4>(&raw mut map, &raw const snapshot, &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure::<KnaMap_2<i32, i32, N, M>> { _empty: 0, _of: std::marker::PhantomData }, &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2::<KnaMap_2<i32, i32, N, M>> { _empty: 0, _of: std::marker::PhantomData });
                        let mut it = MapI32I32PairAllocator::begin_2(ref_);
                        while ne::<i32, i32, TreeNodeI32I32>(it, MapI32I32PairAllocator::end_2(ref_)) {
                            let sit = MapI32I32PairAllocator::find_i32(
                                snapshot_ref,
                                &raw const (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it)).first,
                            );
                            if ne::<i32, i32, TreeNodeI32I32>(sit, MapI32I32PairAllocator::end_2(snapshot_ref)) {
                                let p = &raw mut (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it))
                                    .second;
                                *p = (*p).wrapping_add(
                                    (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const sit)).second,
                                );
                                __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut it);
                            } else if ((*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it)).first & 1)
                                == 0
                            {
                                let p = &raw mut (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const it))
                                    .second;
                                *p = (*p).wrapping_sub(1);
                                __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut it);
                            } else {
                                it = MapI32I32PairAllocator::erase_tree_iterator::<TreeNodeI32I32>(ref_, it);
                            }
                        }
                    }
                }
                9 => {
                    let cmp = KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_9::<KnaMap_2<i32, i32, N, M>> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    };
                    let is_empty =
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_10::<KnaMap_2<i32, i32, N, M>> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                    let mut expected = true;
                    let mut begin = MapI32I32PairAllocator::begin_2(ref_);
                    let end = MapI32I32PairAllocator::end_2(ref_);
                    'outer: while ne::<i32, i32, TreeNodeI32I32>(begin, end) {
                        'next: {
                            let parts = __map_iterator::<TreeIteratorI32I32ValueType>::deref(&raw const begin)
                                as *const pair<i32, i32>;
                            let k = &raw const (*parts).first;
                            let mut v = &raw const (*parts).second;
                            if KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_10::<KnaMap_2<i32, i32, N, M>>::call(&raw const is_empty, *v) {
                                break 'next;
                            }
                            let sit = MapI32I32PairAllocator::find_i32(snapshot_ref, k);
                            if eq::<i32, i32, TreeNodeI32I32>(sit, MapI32I32PairAllocator::end_2(snapshot_ref)) || !KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_9::<KnaMap_2<i32, i32, N, M>>::call(&raw const cmp, *v, (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(&raw const sit)).second) {
                                expected = false;
                                break 'outer;
                            }
                        }
                        __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut begin);
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<bool, bool>(
                            &raw mut gtest_ar,
                            c"map.Includes(snapshot, cmp, is_empty)".as_ptr(),
                            c"expected".as_ptr(),
                            &KnaMap_2::<i32, i32, N, M>::includes(
                                &raw const map,
                                &raw const snapshot,
                                &raw const cmp,
                                is_empty,
                            ),
                            &raw const expected,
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
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    299,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, i32, N, M>::includes_i32(
                                    &raw const map,
                                    &raw const map,
                                    &equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }
                                )),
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
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                        __size: 54,
                                        _of: std::marker::PhantomData,
                                    },
                                    300,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"map.Includes(map, std::equal_to<int>{})".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
                _ => {}
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, MapI32I32PairAllocator);
                    EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                        &raw mut gtest_ar,
                        c"ToStdMap(map)".as_ptr(),
                        c"ref".as_ptr(),
                        {
                            Self::to_std_map::<N, M>(t.p(), &raw const map);
                            t.live()
                        },
                        ref_,
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl::<i32>(
                            Message::shl_i8_array::<18>(t.live(), rt::literal(b"Mismatch at step \0")),
                            step,
                        ) as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            305,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, MapI32I32PairAllocator);
                    EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                        &raw mut gtest_ar,
                        c"ToStdMap(snapshot)".as_ptr(),
                        c"snapshot_ref".as_ptr(),
                        {
                            Self::to_std_map::<N, M>(t.p(), &raw const snapshot);
                            t.live()
                        },
                        snapshot_ref,
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl::<i32>(
                            Message::shl_i8_array::<26>(t.live(), rt::literal(b"Snapshot mutated at step \0")),
                            step,
                        ) as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            306,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            step = step.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn free_leaf_count(pool: *const KnaMapPoolI32_4) -> usize {
        let mut count: usize = 0;
        let mut p = (*pool).free_leaves;
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = *(*p).next_free();
        }
        count
    }

    #[inline]
    pub unsafe fn free_internal_count(pool: *const KnaMapPoolI32_4) -> usize {
        let mut count: usize = 0;
        let mut p = (*pool).free_internals;
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = *(*p).next_free();
        }
        count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<Map> {
    pub mod_: i32,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, N, M>>
{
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
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_7<Map> {
    pub mod_: i32,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_7<KnaMap_2<i32, i32, N, M>>
{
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
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, k: i32, v: *mut i32) {
        if k % 2 == 0 {
            *v ^= 3;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_6<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_6<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, k: i32) -> i32 { k / 2 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_8<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_8<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut i32, src: i32) { *dst = (*dst).wrapping_add(src); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, N, M>>
{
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
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize> KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, N, M>> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut i32, rhs: i32) -> bool {
        *lhs = (*lhs).wrapping_add(rhs);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, k: *const i32, lhs: *mut i32) -> bool {
        *lhs = (*lhs).wrapping_sub(1);
        (*k & 1) == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_9<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_9<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> bool { a <= b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_10<Map> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_10<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32) -> bool { (a & 7) == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestVtable {
    pub destroy: unsafe fn(*mut KnaMapTest),
    pub delete: unsafe fn(*mut KnaMapTest),
    pub set_up: unsafe fn(*mut KnaMapTest),
    pub tear_down: unsafe fn(*mut KnaMapTest),
    pub test_body: unsafe fn(*mut KnaMapTest),
    pub setup: unsafe fn(*mut KnaMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static KNA_MAP_TEST_VTABLE: rt::Const<(rt::VTable<KnaMapTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTestVtable {
        destroy: KnaMapTest::destroy,
        delete: |p0| unsafe {
            KnaMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl<const N: usize, const M: usize> Call<*const i32, *mut i32, *const i32>
    for KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, N, M>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut i32, rhs: *const i32) -> bool {
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3::<KnaMap_2<i32, i32, N, M>>::call(this, p1, lhs, rhs)
    }
}

impl<const N: usize, const M: usize> Call<*const i32, *mut i32, i32>
    for KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, N, M>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut i32, rhs: i32) -> bool {
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure::<KnaMap_2<i32, i32, N, M>>::call(this, p1, lhs, rhs)
    }
}

impl<const N: usize, const M: usize> Call_6<*const i32, i32>
    for KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, N, M>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, k: *const i32, lhs: *mut i32) -> bool {
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2::<KnaMap_2<i32, i32, N, M>>::call(this, k, lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestMultiLevelGrowthAndEraseToEmptyTest {
    pub base: KnaMapTest,
}

impl KnaMapTestMultiLevelGrowthAndEraseToEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        KnaMapTest::run_multi_level_growth_and_erase_to_empty::<4, 5, 4, { MIN_KEYS }, 20, 6, 2, { MAX_CHILDREN }>(
            this as *mut KnaMapTest,
            4,
        );
        KnaMapTest::run_multi_level_growth_and_erase_to_empty::<
            8,
            9,
            8,
            { maglev_kna_map::MIN_KEYS },
            36,
            10,
            4,
            { maglev_kna_map::MAX_CHILDREN },
        >(this as *mut KnaMapTest, 3);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrKnaMapTestMultiLevelGrowthAndEraseToEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultiLevelGrowthAndEraseToEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_kna_map_test(),
            SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                312,
            ),
            SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                312,
            ),
            UniquePtrKnaMapTestMultiLevelGrowthAndEraseToEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<KnaMapTestMultiLevelGrowthAndEraseToEmptyTest>>(TestFactoryImplVtable::<KnaMapTestMultiLevelGrowthAndEraseToEmptyTest>::new_kna_map_test_multi_level_growth_and_erase_to_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl KnaMapTestMultiLevelGrowthAndEraseToEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KNA_MAP_TEST_MULTI_LEVEL_GROWTH_AND_ERASE_TO_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KnaMapTest::destroy(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestMultiLevelGrowthAndEraseToEmptyTestVtable {
    pub destroy: unsafe fn(*mut KnaMapTestMultiLevelGrowthAndEraseToEmptyTest),
    pub delete: unsafe fn(*mut KnaMapTestMultiLevelGrowthAndEraseToEmptyTest),
    pub set_up: unsafe fn(*mut KnaMapTestMultiLevelGrowthAndEraseToEmptyTest),
    pub tear_down: unsafe fn(*mut KnaMapTestMultiLevelGrowthAndEraseToEmptyTest),
    pub test_body: unsafe fn(*mut KnaMapTestMultiLevelGrowthAndEraseToEmptyTest),
    pub setup: unsafe fn(*mut KnaMapTestMultiLevelGrowthAndEraseToEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static KNA_MAP_TEST_MULTI_LEVEL_GROWTH_AND_ERASE_TO_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<KnaMapTestMultiLevelGrowthAndEraseToEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTestMultiLevelGrowthAndEraseToEmptyTestVtable {
        destroy: KnaMapTestMultiLevelGrowthAndEraseToEmptyTest::destroy,
        delete: |p0| unsafe {
            KnaMapTestMultiLevelGrowthAndEraseToEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: KnaMapTestMultiLevelGrowthAndEraseToEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestCopyOnWriteAndPoolFreelistReuseTest {
    pub base: KnaMapTest,
}

impl KnaMapTestCopyOnWriteAndPoolFreelistReuseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pool = KnaMapPoolI32_4::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        {
            rt::scoped!(KnaMapI32_4, m1 = KnaMapI32_4::new(&raw mut pool));
            let mut i: i32 = 0;
            while i < 100 {
                *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(&raw mut m1, &raw const i) = i.wrapping_mul(10);
                i = i.wrapping_add(1);
            }
            rt::scoped!(KnaMapI32_4, m2 = KnaMapI32_4::new_copy(&raw const m1));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32_4>(
                            &raw const m1,
                            &raw const m2
                        )),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            332,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m2)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // Mutating m2 unshares only the modified path and leaves m1 intact.
            *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(&raw mut m2, &50) = 9999;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32_4>(
                            &raw const m1,
                            &raw const m2
                        )),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            336,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m2)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"std::as_const(m1).find(50)->second".as_ptr(),
                    c"500".as_ptr(),
                    &raw const (*KnaMapConstIteratorI32_4::arrow(&KnaMapI32_4::find(&raw const m1, &50))).second,
                    &500,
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
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            337,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"std::as_const(m2).find(50)->second".as_ptr(),
                    c"9999".as_ptr(),
                    &raw const (*KnaMapConstIteratorI32_4::arrow(&KnaMapI32_4::find(&raw const m2, &50))).second,
                    &9999,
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
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            338,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // No-op mutate_values preserves root sharing.
            rt::scoped!(KnaMapI32_4, m3 = KnaMapI32_4::new_copy(&raw const m1));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32_4>(
                            &raw const m1,
                            &raw const m3
                        )),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            342,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m3)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            KnaMapI32_4::mutate_values::<KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure_2>(
                &raw mut m3,
                &mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure_2 { _empty: 0 },
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32_4>(
                            &raw const m1,
                            &raw const m3
                        )),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            344,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m3)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // No-op erase_if preserves root sharing.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m3.EraseIf([](const int&, const int&) { return false; })".as_ptr(),
                    c"0u".as_ptr(),
                    &KnaMapI32_4::erase_if::<
                        KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
                        { MIN_KEYS },
                        { MAX_CHILDREN },
                    >(
                        &raw mut m3, &mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure { _empty: 0 }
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
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            347,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32_4>(
                            &raw const m1,
                            &raw const m3
                        )),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            348,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"SameRoot(m1, m3)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // After all maps in the scope are destroyed, every allocated leaf and
        // internal node must be on the pool's freelists, so rebuilding the same
        // 100-key tree allocates 0 new bytes from the Zone.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_u32(
                &raw mut gtest_ar,
                c"FreeLeafCount(pool)".as_ptr(),
                c"0u".as_ptr(),
                &KnaMapTest::free_leaf_count(&raw const pool),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        354,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_u32(
                &raw mut gtest_ar,
                c"FreeInternalCount(pool)".as_ptr(),
                c"0u".as_ptr(),
                &KnaMapTest::free_internal_count(&raw const pool),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let zone_bytes_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        {
            rt::scoped!(KnaMapI32_4, m_reused = KnaMapI32_4::new(&raw mut pool));
            let mut i: i32 = 0;
            while i < 100 {
                *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(&raw mut m_reused, &raw const i) = i.wrapping_mul(10);
                i = i.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m_reused.size()".as_ptr(),
                    c"100u".as_ptr(),
                    &KnaMapI32_4::size(&raw const m_reused),
                    &100,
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
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            362,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"zone_bytes_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const zone_bytes_before,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static KNA_MAP_TEST_COPY_ON_WRITE_AND_POOL_FREELIST_REUSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_kna_map_test_copy_on_write_and_pool_freelist_reuse_test_test_info() {
    *KNA_MAP_TEST_COPY_ON_WRITE_AND_POOL_FREELIST_REUSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrKnaMapTestCopyOnWriteAndPoolFreelistReuseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CopyOnWriteAndPoolFreelistReuse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_kna_map_test(),
            SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                322,
            ),
            UniquePtrKnaMapTestCopyOnWriteAndPoolFreelistReuseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<KnaMapTestCopyOnWriteAndPoolFreelistReuseTest>>(TestFactoryImplVtable::<KnaMapTestCopyOnWriteAndPoolFreelistReuseTest>::new_kna_map_test_copy_on_write_and_pool_freelist_reuse_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure {
    pub _empty: u8,
}

impl KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, p2: *const i32) -> bool { false }
}

impl KnaMapTestCopyOnWriteAndPoolFreelistReuseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KNA_MAP_TEST_COPY_ON_WRITE_AND_POOL_FREELIST_REUSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KnaMapTest::destroy(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestCopyOnWriteAndPoolFreelistReuseTestVtable {
    pub destroy: unsafe fn(*mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTest),
    pub delete: unsafe fn(*mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTest),
    pub set_up: unsafe fn(*mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTest),
    pub tear_down: unsafe fn(*mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTest),
    pub test_body: unsafe fn(*mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTest),
    pub setup: unsafe fn(*mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static KNA_MAP_TEST_COPY_ON_WRITE_AND_POOL_FREELIST_REUSE_TEST_VTABLE: rt::Const<(
    rt::VTable<KnaMapTestCopyOnWriteAndPoolFreelistReuseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTestCopyOnWriteAndPoolFreelistReuseTestVtable {
        destroy: KnaMapTestCopyOnWriteAndPoolFreelistReuseTest::destroy,
        delete: |p0| unsafe {
            KnaMapTestCopyOnWriteAndPoolFreelistReuseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: KnaMapTestCopyOnWriteAndPoolFreelistReuseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest {
    pub base: KnaMapTest,
}

impl KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut inner_pool = KnaMapPoolI32_4::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let mut outer_pool = KnaMapPoolI32KnaMap::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        rt::scoped!(KnaMapI32KnaMap, outer1 = KnaMapI32KnaMap::new(&raw mut outer_pool));
        let inner5 = &raw mut (*KnaMapI32KnaMap::try_emplace::<*mut *mut KnaMapPoolI32_4, *mut KnaMapPoolI32_4>(
            &raw mut outer1,
            &5,
            &mut &raw mut inner_pool,
        )
        .first
        .arrow())
        .second;
        *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(inner5, &1) = 10;
        *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(inner5, &2) = 20;
        *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(inner5, &3) = 30;
        let inner10 = &raw mut (*KnaMapI32KnaMap::try_emplace::<*mut *mut KnaMapPoolI32_4, *mut KnaMapPoolI32_4>(
            &raw mut outer1,
            &10,
            &mut &raw mut inner_pool,
        )
        .first
        .arrow())
        .second;
        *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(inner10, &3) = 30;
        rt::scoped!(KnaMapI32KnaMap, outer2 = KnaMapI32KnaMap::new_copy(&raw const outer1));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32KnaMap>(
                        &raw const outer1,
                        &raw const outer2
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        384,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(outer1, outer2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Const find() and missed mutable find() do not unshare outer1 and outer2.
        let const_it10 = KnaMapI32KnaMap::find(&raw const outer1, &10);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_const_iterator::<KnaMapI32_4, 4, KnaMapLeafNodeI32KnaMap, 5>(
                &raw mut gtest_ar,
                c"const_it10".as_ptr(),
                c"outer1.end()".as_ptr(),
                &raw const const_it10,
                &KnaMapI32KnaMap::end(&raw const outer1),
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
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"const_it10->second.size()".as_ptr(),
                c"1u".as_ptr(),
                &KnaMapI32_4::size(&raw const (*KnaMapConstIteratorI32KnaMap::arrow(&raw const const_it10)).second),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<KnaMapIteratorI32I32KnaMap, KnaMapConstIteratorI32KnaMap>(
                &raw mut gtest_ar,
                c"outer1.find(999)".as_ptr(),
                c"outer1.end()".as_ptr(),
                &KnaMapI32KnaMap::find_mut(&raw mut outer1, &999),
                &KnaMapI32KnaMap::end(&raw const outer1),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32KnaMap>(
                        &raw const outer1,
                        &raw const outer2
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(outer1, outer2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Mutable find() unshares the outer leaf while keeping unmodified inner maps
        // shared.
        let it10 = KnaMapI32KnaMap::find_mut(&raw mut outer1, &10);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            gtest::cmp_helper_ne_const_iterator(
                &raw mut gtest_ar,
                c"it10".as_ptr(),
                c"outer1.end()".as_ptr(),
                &raw const it10,
                &KnaMapI32KnaMap::end(&raw const outer1),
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
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32KnaMap>(
                        &raw const outer1,
                        &raw const outer2
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        397,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(outer1, outer2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32_4>(
                        &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&KnaMapI32KnaMap::find(
                            &raw const outer1,
                            &5
                        )))
                        .second,
                        &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&KnaMapI32KnaMap::find(
                            &raw const outer2,
                            &5
                        )))
                        .second
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        399,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"SameRoot(std::as_const(outer1).find(5)->second, std::as_const(outer2).find(5)->second)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        KnaMapI32_4::clear(&raw mut (*it10.arrow()).second);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapI32_4::empty(
                        &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&KnaMapI32KnaMap::find(
                            &raw const outer1,
                            &10
                        )))
                        .second
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        401,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::as_const(outer1).find(10)->second.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapI32_4::empty(
                        &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&KnaMapI32KnaMap::find(
                            &raw const outer2,
                            &10
                        )))
                        .second
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        402,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::as_const(outer2).find(10)->second.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // When outer3 is cloned from outer1 while key 10 has an in-place cleared
        // (empty) inner map, DestructivelyMergeWith must prune the empty outer entry
        // rather than blindly skipping the shared root.
        rt::scoped!(KnaMapI32KnaMap, outer3 = KnaMapI32KnaMap::new_copy(&raw const outer1));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32KnaMap>(
                        &raw const outer1,
                        &raw const outer3
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(outer1, outer3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        KnaMapI32KnaMap::destructively_merge_with_i32(
            &raw mut outer1,
            &raw const outer3,
            &mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapI32KnaMap::contains(&raw const outer1, &10)),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        416,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"outer1.contains(10)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapI32KnaMap::contains(&raw const outer1, &5)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"outer1.contains(5)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static KNA_MAP_TEST_FIND_CONST_VS_MUTABLE_AND_SHARED_INNER_MAP_DESTRUCTIVE_MERGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_kna_map_test_find_const_vs_mutable_and_shared_inner_map_destructive_merge_test_test_info() {
    *KNA_MAP_TEST_FIND_CONST_VS_MUTABLE_AND_SHARED_INNER_MAP_DESTRUCTIVE_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrKnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindConstVsMutableAndSharedInnerMapDestructiveMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_kna_map_test(),
            SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                367,
            ),
            SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                367,
            ),
            UniquePtrKnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest>>(TestFactoryImplVtable::<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest>::new_kna_map_test_find_const_vs_mutable_and_shared_inner_map_destructive_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure {
    pub _empty: u8,
}

impl KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut KnaMapI32_4, rhs: *const KnaMapI32_4) -> bool {
        KnaMapI32_4::destructively_merge_with_default_merge_func(
            lhs,
            rhs,
            &mut DefaultMergeFunc { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        !KnaMapI32_4::empty(lhs)
    }
}

impl KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KNA_MAP_TEST_FIND_CONST_VS_MUTABLE_AND_SHARED_INNER_MAP_DESTRUCTIVE_MERGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KnaMapTest::destroy(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestVtable {
    pub destroy: unsafe fn(*mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest),
    pub delete: unsafe fn(*mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest),
    pub set_up: unsafe fn(*mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest),
    pub tear_down: unsafe fn(*mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest),
    pub test_body: unsafe fn(*mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest),
    pub setup: unsafe fn(
        *mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static KNA_MAP_TEST_FIND_CONST_VS_MUTABLE_AND_SHARED_INNER_MAP_DESTRUCTIVE_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestVtable {
        destroy: KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest::destroy,
        delete: |p0| unsafe {
            KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call<*const i32, *mut KnaMapI32_4, *const KnaMapI32_4>
    for KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut KnaMapI32_4, rhs: *const KnaMapI32_4) -> bool {
        KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure::call(this, p1, lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest {
    pub base: KnaMapTest,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test MockNodeInfo flavor (has no_info_available / any_map_is_unstable /
        // maps_are_stale).
        let mut info_pool = KnaMapPoolMockNodeInfo::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        rt::scoped!(KnaMapMockNodeInfo, infos1 = KnaMapMockNodeInfo::new(&raw mut info_pool));
        let mut i: i32 = 0;
        while i < 20 {
            MockNodeInfo::assign_move(
                KnaMapMockNodeInfo::index::<4, { MIN_KEYS }, 20, 6, 2>(&raw mut infos1, &raw const i),
                &mut MockNodeInfo { type_: i, no_info: false, unstable_map: i == 15, stale_map: false },
            );
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMapMockNodeInfo, infos2 = KnaMapMockNodeInfo::new_copy(&raw const infos1));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapMockNodeInfo>(
                        &raw const infos1,
                        &raw const infos2
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        434,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(infos1, infos2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut saw_unstable = false;
        KnaMapMockNodeInfo::destructively_merge_with::<
            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
            { MIN_KEYS },
            { MAX_CHILDREN },
        >(
            &raw mut infos1,
            &raw const infos2,
            &mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure {
                saw_unstable: &raw mut saw_unstable,
            },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        // Shared-root fast path must still invoke the callback on the unstable entry
        // to preserve `side_effects_require_invalidation` while keeping root shared.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(saw_unstable),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        448,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"saw_unstable".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapMockNodeInfo>(
                        &raw const infos1,
                        &raw const infos2
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        449,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(infos1, infos2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // If an entry has `no_info_available() == true`, shared merge must prune it.
        (*KnaMapMockNodeInfo::index::<4, { MIN_KEYS }, 20, 6, 2>(&raw mut infos1, &7)).no_info = true;
        rt::scoped!(KnaMapMockNodeInfo, infos3 = KnaMapMockNodeInfo::new_copy(&raw const infos1));
        KnaMapMockNodeInfo::destructively_merge_with::<
            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
            { MIN_KEYS },
            { MAX_CHILDREN },
        >(
            &raw mut infos1,
            &raw const infos3,
            &mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2 {
                _empty: 0,
            },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapMockNodeInfo::contains(&raw const infos1, &7)),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        460,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"infos1.contains(7)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"infos1.size()".as_ptr(),
                c"19u".as_ptr(),
                &KnaMapMockNodeInfo::size(&raw const infos1),
                &19,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test MockAvailableExpression flavor (has `effect_epoch`).
        let mut expr_pool =
            KnaMapPoolMockAvailableExpression::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ));
        rt::scoped!(KnaMapMockAvailableExpression, exprs1 = KnaMapMockAvailableExpression::new(&raw mut expr_pool));
        let mut i: u32 = 0;
        while i < 20 {
            // effect_epoch=
            *KnaMapMockAvailableExpression::index::<0, 0, 0, 0, 0>(&raw mut exprs1, &raw const i) =
                MockAvailableExpression { node_id: i as i32, effect_epoch: 10 };
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMapMockAvailableExpression, exprs2 = KnaMapMockAvailableExpression::new_copy(&raw const exprs1));
        let mut current_epoch: u32 = 5;
        KnaMapMockAvailableExpression::destructively_merge_with_test_body_closure::<
            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3,
        >(
            &raw mut exprs1,
            &raw const exprs2,
            &mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3 {
                current_epoch: &raw mut current_epoch,
            },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        KnaMapTest::same_root::<KnaMapMockAvailableExpression>(&raw const exprs1, &raw const exprs2)
                    ),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        480,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(exprs1, exprs2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"exprs1.size()".as_ptr(),
                c"20u".as_ptr(),
                &KnaMapMockAvailableExpression::size(&raw const exprs1),
                &20,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Advancing `current_epoch` past some entries' `effect_epoch` prunes them
        // even when merging two maps that share the same root.
        (*KnaMapMockAvailableExpression::index::<0, 0, 0, 0, 0>(&raw mut exprs1, &3)).effect_epoch = 2;
        rt::scoped!(KnaMapMockAvailableExpression, exprs3 = KnaMapMockAvailableExpression::new_copy(&raw const exprs1));
        KnaMapMockAvailableExpression::destructively_merge_with_test_body_closure::<
            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4,
        >(
            &raw mut exprs1,
            &raw const exprs3,
            &mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4 {
                current_epoch: &raw mut current_epoch,
            },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapMockAvailableExpression::contains(
                        &raw const exprs1,
                        &3
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"exprs1.contains(3u)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"exprs1.size()".as_ptr(),
                c"19u".as_ptr(),
                &KnaMapMockAvailableExpression::size(&raw const exprs1),
                &19,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static KNA_MAP_TEST_DESTRUCTIVELY_MERGE_WITH_NODE_INFO_AND_AVAILABLE_EXPRESSION_FLAVORS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_kna_map_test_destructively_merge_with_node_info_and_available_expression_flavors_test_test_info() {
    *KNA_MAP_TEST_DESTRUCTIVELY_MERGE_WITH_NODE_INFO_AND_AVAILABLE_EXPRESSION_FLAVORS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrKnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_kna_map_test(),
            SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                421,
            ),
            SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                421,
            ),
            UniquePtrKnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest,
                        >::new_kna_map_test_destructively_merge_with_node_info_and_available_expression_flavors_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure {
    pub saw_unstable: *mut bool,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure {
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
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, lhs: MockNodeInfo, rhs: *const MockNodeInfo) -> bool {
        !lhs.no_info_available() && !(*rhs).no_info_available()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3 {
    pub current_epoch: *mut u32,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: *const u32,
        lhs: MockAvailableExpression,
        rhs: MockAvailableExpression,
    ) -> bool {
        lhs.eq(rhs) && *(*this).current_epoch <= lhs.effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4 {
    pub current_epoch: *mut u32,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: *const u32,
        lhs: MockAvailableExpression,
        rhs: MockAvailableExpression,
    ) -> bool {
        lhs.eq(rhs) && *(*this).current_epoch <= lhs.effect_epoch
    }
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KNA_MAP_TEST_DESTRUCTIVELY_MERGE_WITH_NODE_INFO_AND_AVAILABLE_EXPRESSION_FLAVORS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KnaMapTest::destroy(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestVtable {
    pub destroy: unsafe fn(*mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest),
    pub delete: unsafe fn(*mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest),
    pub set_up: unsafe fn(*mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest),
    pub tear_down: unsafe fn(*mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest),
    pub test_body: unsafe fn(*mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest),
    pub setup: unsafe fn(
        *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static KNA_MAP_TEST_DESTRUCTIVELY_MERGE_WITH_NODE_INFO_AND_AVAILABLE_EXPRESSION_FLAVORS_TEST_VTABLE: rt::Const<(
    rt::VTable<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestVtable {
        destroy: KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest::destroy,
        delete: |p0| unsafe {
            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call<*const i32, *mut MockNodeInfo, *const MockNodeInfo>
    for KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut MockNodeInfo, rhs: *const MockNodeInfo) -> bool {
        KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure::call(
            this, p1, lhs, rhs,
        )
    }
}

impl Call<*const i32, MockNodeInfo, *const MockNodeInfo>
    for KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const i32, lhs: MockNodeInfo, rhs: *const MockNodeInfo) -> bool {
        KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2::call(
            this, p1, lhs, rhs,
        )
    }
}

impl Call<*const u32, MockAvailableExpression, MockAvailableExpression>
    for KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        p1: *const u32,
        lhs: MockAvailableExpression,
        rhs: MockAvailableExpression,
    ) -> bool {
        KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3::call(
            this, p1, lhs, rhs,
        )
    }
}

impl Call<*const u32, MockAvailableExpression, MockAvailableExpression>
    for KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        p1: *const u32,
        lhs: MockAvailableExpression,
        rhs: MockAvailableExpression,
    ) -> bool {
        KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4::call(
            this, p1, lhs, rhs,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest {
    pub base: KnaMapTest,
}

impl KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pool = KnaMapPoolI32_4::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        rt::scoped!(KnaMapI32_4, m1 = KnaMapI32_4::new(&raw mut pool));
        let mut i: i32 = 0;
        while i < 4 {
            *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(&raw mut m1, &raw const i) = i.wrapping_mul(10);
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMapI32_4, m2 = KnaMapI32_4::new_copy(&raw const m1));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32_4>(
                        &raw const m1,
                        &raw const m2
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(m1, m2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut zone_bytes_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let erased = KnaMapI32_4::erase_if::<
            KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure,
            { MIN_KEYS },
            { MAX_CHILDREN },
        >(
            &raw mut m1,
            &mut KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure { _empty: 0 },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"erased".as_ptr(),
                c"4u".as_ptr(),
                &raw const erased,
                &4,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapI32_4::empty(&raw const m1)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        509,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m1.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m2.size()".as_ptr(),
                c"4u".as_ptr(),
                &KnaMapI32_4::size(&raw const m2),
                &4,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        510,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"zone_bytes_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const zone_bytes_before,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"FreeLeafCount(pool)".as_ptr(),
                c"0u".as_ptr(),
                &KnaMapTest::free_leaf_count(&raw const pool),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        512,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Same for DestructivelyMergeWith when all entries in a shared leaf are
        // dropped.
        rt::scoped!(KnaMapI32_4, m3 = KnaMapI32_4::new_copy(&raw const m2));
        rt::scoped!(KnaMapI32_4, m_disjoint = KnaMapI32_4::new(&raw mut pool));
        *KnaMapI32_4::index::<4, { MIN_KEYS }, 20, 6, 2>(&raw mut m_disjoint, &100) = 1000;
        zone_bytes_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        KnaMapI32_4::destructively_merge_with_default_merge_func(
            &raw mut m3,
            &raw const m_disjoint,
            &mut DefaultMergeFunc { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapI32_4::empty(&raw const m3)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        521,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m3.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m2.size()".as_ptr(),
                c"4u".as_ptr(),
                &KnaMapI32_4::size(&raw const m2),
                &4,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        522,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"zone_bytes_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const zone_bytes_before,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        523,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"FreeLeafCount(pool)".as_ptr(),
                c"0u".as_ptr(),
                &KnaMapTest::free_leaf_count(&raw const pool),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static KNA_MAP_TEST_ERASE_ALL_IN_SHARED_LEAF_DOES_NOT_ALLOCATE_NEW_LEAF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_kna_map_test_erase_all_in_shared_leaf_does_not_allocate_new_leaf_test_test_info() {
    *KNA_MAP_TEST_ERASE_ALL_IN_SHARED_LEAF_DOES_NOT_ALLOCATE_NEW_LEAF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrKnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EraseAllInSharedLeafDoesNotAllocateNewLeaf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_kna_map_test(),
            SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                498,
            ),
            SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                498,
            ),
            UniquePtrKnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest>>(TestFactoryImplVtable::<KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest>::new_kna_map_test_erase_all_in_shared_leaf_does_not_allocate_new_leaf_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure {
    pub _empty: u8,
}

impl KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const i32, p2: *mut i32) -> bool { true }
}

impl KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KNA_MAP_TEST_ERASE_ALL_IN_SHARED_LEAF_DOES_NOT_ALLOCATE_NEW_LEAF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KnaMapTest::destroy(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestVtable {
    pub destroy: unsafe fn(*mut KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest),
    pub delete: unsafe fn(*mut KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest),
    pub set_up: unsafe fn(*mut KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest),
    pub tear_down: unsafe fn(*mut KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest),
    pub test_body: unsafe fn(*mut KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest),
    pub setup:
        unsafe fn(*mut KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static KNA_MAP_TEST_ERASE_ALL_IN_SHARED_LEAF_DOES_NOT_ALLOCATE_NEW_LEAF_TEST_VTABLE: rt::Const<(
    rt::VTable<KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestVtable {
        destroy: KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest::destroy,
        delete: |p0| unsafe {
            KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call_5<*const i32, i32> for KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const i32, p2: *mut i32) -> bool {
        KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure::call(this, p1, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    pub base: KnaMapTest,
}

impl KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        KnaMapTest::run_randomized_differential_against_std_map::<4, 5, 4, { MIN_KEYS }, 20, 6, 2, { MAX_CHILDREN }>(
            this as *mut KnaMapTest,
        );
        KnaMapTest::run_randomized_differential_against_std_map::<
            8,
            9,
            8,
            { maglev_kna_map::MIN_KEYS },
            36,
            10,
            4,
            { maglev_kna_map::MAX_CHILDREN },
        >(this as *mut KnaMapTest);
    }
}

pub static KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_kna_map_test_randomized_differential_against_std_map_test_test_info() {
    *KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrKnaMapTestRandomizedDifferentialAgainstStdMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RandomizedDifferentialAgainstStdMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_kna_map_test(),
            SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                528,
            ),
            UniquePtrKnaMapTestRandomizedDifferentialAgainstStdMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<KnaMapTestRandomizedDifferentialAgainstStdMapTest>>(TestFactoryImplVtable::<KnaMapTestRandomizedDifferentialAgainstStdMapTest>::new_kna_map_test_randomized_differential_against_std_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            &raw const KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KnaMapTest::destroy(this as *mut KnaMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRandomizedDifferentialAgainstStdMapTestVtable {
    pub destroy: unsafe fn(*mut KnaMapTestRandomizedDifferentialAgainstStdMapTest),
    pub delete: unsafe fn(*mut KnaMapTestRandomizedDifferentialAgainstStdMapTest),
    pub set_up: unsafe fn(*mut KnaMapTestRandomizedDifferentialAgainstStdMapTest),
    pub tear_down: unsafe fn(*mut KnaMapTestRandomizedDifferentialAgainstStdMapTest),
    pub test_body: unsafe fn(*mut KnaMapTestRandomizedDifferentialAgainstStdMapTest),
    pub setup: unsafe fn(*mut KnaMapTestRandomizedDifferentialAgainstStdMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<KnaMapTestRandomizedDifferentialAgainstStdMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KnaMapTestRandomizedDifferentialAgainstStdMapTestVtable {
        destroy: KnaMapTestRandomizedDifferentialAgainstStdMapTest::destroy,
        delete: |p0| unsafe {
            KnaMapTestRandomizedDifferentialAgainstStdMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: KnaMapTestRandomizedDifferentialAgainstStdMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
