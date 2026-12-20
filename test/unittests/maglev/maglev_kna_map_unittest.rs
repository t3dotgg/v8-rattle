// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-kna-map-unittest.cc

use crate::include::v8_maybe::New;
use crate::lib::algorithm::shuffle;
use crate::lib::functional::equal_to;
use crate::lib::map::{MapI32I32Allocator, MapIteratorI32I32, eq, erase_if, ne};
use crate::lib::memory::{
    UniquePtrKnaMapTestCopyOnWriteAndPoolFreelistReuseTest,
    UniquePtrKnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest,
    UniquePtrKnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest,
    UniquePtrKnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest,
    UniquePtrKnaMapTestMultiLevelGrowthAndEraseToEmptyTest, UniquePtrKnaMapTestRandomizedDifferentialAgainstStdMapTest,
    allocator, make_unique,
};
use crate::lib::random::{Mt19937, uniform_int_distribution};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeI32I32ValueType;
use crate::lib::tuple::tuple_1_2;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::maglev::maglev_kna_map;
use crate::src::maglev::maglev_kna_map::{
    CallI32, CallWithK, CallWithKAndLhs, DefaultMergeFunc, EraseClosure, InternalNode, IsSharedWith,
    KnaMapConstIterator, KnaMapConstIteratorI32KnaMap, KnaMapConstIteratorI32_4, KnaMapI32, KnaMapIteratorI32,
    KnaMapPool, KnaMapPoolI32KnaMap, KnaMapPoolI32_4, KnaMapPoolMockAvailableExpression, KnaMapPoolMockNodeInfo,
    KnaMap_2, LeafNodeI32, LeafNode_2, NeverKeepLhsOnly, TreeNodeBase,
};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::MIN_KEYS;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_usize, cmp_helper_gt_usize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_kna_map_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_const_iterator,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).type_ = (*other).type_;
        (*this).no_info = (*other).no_info;
        (*this).unstable_map = (*other).unstable_map;
        (*this).stale_map = (*other).stale_map;
        this
    }
}

rt::forward!(MockNodeInfo as New: new() -> Self = Self::new);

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

rt::forward!(MockAvailableExpression as New: new() -> Self = Self::new);

impl MockAvailableExpression {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.node_id == other.node_id && self.effect_epoch == other.effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTest {
    pub base: TestWithZone,
}

impl KnaMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(KNA_MAP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }

    #[inline]
    pub unsafe fn to_std_map<const N: usize, const M: usize>(
        ret: *mut MapI32I32Allocator,
        map: *const KnaMap_2<i32, i32, N, M>,
    ) {
        MapI32I32Allocator::construct(ret);
        let _res = rt::guard(ret);
        let mut begin = KnaMap_2::<i32, i32, N, M>::begin(map);
        let end = KnaMap_2::<i32, i32, N, M>::end(map);
        while KnaMapConstIterator::<i32, i32, N, LeafNode_2<i32, i32, N>, M>::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIterator::<i32, i32, N, LeafNode_2<i32, i32, N>, M>::deref(&raw const begin);
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            MapI32I32Allocator::emplace::<*const i32, *const i32, TreeNodeI32I32ValueType, *const i32, *const i32, ()>(
                ret, k, v,
            );
            KnaMapConstIterator::<i32, i32, N, LeafNode_2<i32, i32, N>, M>::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"res.size()".as_ptr(),
                c"map.size()".as_ptr(),
                &MapI32I32Allocator::size(ret),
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
                &MapI32I32Allocator::empty(ret),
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
        let mut curr = (*map).root as *const TreeNodeBase<i32, i32, MAX_KEYS>;
        while !curr.is_null() {
            depth = depth.wrapping_add(1);
            if (*curr).is_leaf {
                break;
            }
            curr = (*(curr as *const InternalNode<i32, i32, MAX_KEYS, N>)).children[0];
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
    >(
        this: *mut Self,
        expected_min_depth: usize,
    ) where
        KnaMap_2<i32, i32, N, M>: maglev_kna_map::EraseIf<N, EraseClosure<i32, i32, N>>,
    {
        let mut pool =
            KnaMapPool::<i32, i32, N, LeafNode_2<i32, i32, N>, M>::new(TestWithZone::zone(this as *mut TestWithZone));
        rt::scoped!(KnaMap_2<i32, i32, N, M>, map = KnaMap_2::<i32, i32, N, M>::new(&raw mut pool));
        rt::object!(ref_ = MapI32I32Allocator::construct());
        rt::scoped!(vector<i32, allocator<i32>>, keys = vector::<i32, allocator<i32>>::with_n(300));
        for i in 0..300i32 {
            *vector::<i32, allocator<i32>>::index_mut(&raw mut keys, i as usize) = i * 3;
        }
        rt::local!(rng = Mt19937::construct(42));
        shuffle::<i32, Mt19937, usize>(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut keys),
            vector::<i32, allocator<i32>>::end_mut(&raw mut keys),
            rng,
        );
        for mut k in rt::values(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut keys).__i,
            vector::<i32, allocator<i32>>::end_mut(&raw mut keys).__i,
        ) {
            let pair { first: it, second: inserted } =
                KnaMap_2::<i32, i32, N, M>::try_emplace::<*mut i32, tuple_1_2<*mut i32>, i32, K, L, N2, N2_2>(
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
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_4.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            118,
                            string::to_string_view({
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
            MapI32I32Allocator::emplace::<*mut i32, *mut i32, TreeNodeI32I32ValueType, *mut i32, i32, ()>(
                ref_,
                &raw mut k,
                &mut k.wrapping_add(100),
            );
            // Duplicate try_emplace does not overwrite.
            let pair { first: dup_it, second: dup_inserted } =
                KnaMap_2::<i32, i32, N, M>::try_emplace::<*mut i32, tuple_1_2<*mut i32>, i32, K, L, N2, N2_2>(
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
                        rt::temp!(t_4, string);
                        rt::temp!(t_5, AssertHelper);
                        Message::construct(t_3.p());
                        let a = t_3.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_5.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            125,
                            string::to_string_view({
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
                rt::temp!(t, MapI32I32Allocator);
                EqHelper::compare::<MapI32I32Allocator, MapI32I32Allocator>(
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            138,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            139,
                            string::to_string_view({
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
                cmp_helper_ne_const_iterator::<i32, N, LeafNode_2<i32, i32, N>, M>(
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
                    &raw const (*KnaMapConstIterator::<i32, i32, N, LeafNode_2<i32, i32, N>, M>::arrow(&raw const it))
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
        shuffle::<i32, Mt19937, usize>(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut keys),
            vector::<i32, allocator<i32>>::end_mut(&raw mut keys),
            rng,
        );
        let mut i: usize = 0;
        while i < vector::<i32, allocator<i32>>::size(&raw const keys) {
            let mut k = *vector::<i32, allocator<i32>>::index_mut(&raw mut keys, i);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"map.erase(k + 1)".as_ptr(),
                    c"0u".as_ptr(),
                    &KnaMap_2::<i32, i32, N, M>::erase::<L>(&raw mut map, &k.wrapping_add(1)),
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
                    &KnaMap_2::<i32, i32, N, M>::erase::<L>(&raw mut map, &raw const k),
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
            MapI32I32Allocator::erase_k_i32_i32(ref_, &raw const k);
            if i % 15 == 0 || MapI32I32Allocator::empty(ref_) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, MapI32I32Allocator);
                        EqHelper::compare::<MapI32I32Allocator, MapI32I32Allocator>(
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        157,
                        string::to_string_view({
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
            EqHelper::compare_4::<KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>>(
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
    >(
        this: *mut Self,
    ) where
        KnaMap_2<i32, i32, N, M>: maglev_kna_map::EraseIf<N, EraseClosure<i32, i32, N>>
            + EraseIf<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, N, M>>>
            + DestructivelyMergeWith<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, N, M>>>
            + DestructivelyMergeWithRunRandomizedDifferentialAgainstStdMapClosure<
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, N, M>>,
                KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, N, M>>,
            >,
    {
        let mut pool =
            KnaMapPool::<i32, i32, N, LeafNode_2<i32, i32, N>, M>::new(TestWithZone::zone(this as *mut TestWithZone));
        rt::scoped!(KnaMap_2<i32, i32, N, M>, map = KnaMap_2::<i32, i32, N, M>::new(&raw mut pool));
        rt::object!(ref_ = MapI32I32Allocator::construct());
        rt::scoped!(KnaMap_2<i32, i32, N, M>, snapshot = KnaMap_2::<i32, i32, N, M>::new(&raw mut pool));
        rt::object!(snapshot_ref = MapI32I32Allocator::construct());
        rt::local!(rng = Mt19937::construct(1337));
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
                        KnaMap_2::<i32, i32, N, M>::try_emplace::<
                            *mut i32,
                            tuple_1_2<*mut i32>,
                            *mut i32,
                            K,
                            L,
                            N2,
                            N2_2,
                        >(&raw mut map, &raw const k, &raw mut v);
                    let pair { first: it2, second: ins2 } =
                        MapI32I32Allocator::try_emplace_copy_i32(ref_, &raw const k, &raw mut v);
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
                                let a_2 = t_3.live() as *const Message;
                                AssertHelper::construct(
                                    t_4.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    184,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_4.live(), a_2);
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
                            &raw const (*MapIteratorI32I32::arrow(&raw const it2)).second,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_3, Message);
                                rt::temp!(t_4, AssertHelper);
                                Message::construct(t_3.p());
                                let a_2 = t_3.live() as *const Message;
                                AssertHelper::construct(
                                    t_4.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    185,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_4.live(), a_2);
                            }
                        }
                    }
                }
                2 => {
                    let k = uniform_int_distribution::<i32>::call(&raw mut key_dist, rng);
                    let mut v = uniform_int_distribution::<i32>::call(&raw mut val_dist, rng);
                    *KnaMap_2::<i32, i32, N, M>::index::<K, L, N2, N2_2>(&raw mut map, &raw const k) = v;
                    *MapI32I32Allocator::index_copy(ref_, &raw const k) = v;
                }
                3 => {
                    let k = uniform_int_distribution::<i32>::call(&raw mut key_dist, rng);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, usize>(
                            &raw mut gtest_ar,
                            c"map.erase(k)".as_ptr(),
                            c"ref.erase(k)".as_ptr(),
                            &KnaMap_2::<i32, i32, N, M>::erase::<L>(&raw mut map, &raw const k),
                            &MapI32I32Allocator::erase_k_i32_i32(ref_, &raw const k),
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
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    197,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a_2);
                            }
                        }
                    }
                }
                4 => {
                    KnaMap_2::<i32, i32, N, M>::assign(&raw mut snapshot, &raw const map);
                    MapI32I32Allocator::assign(snapshot_ref, ref_);
                }
                5 => {
                    let mod_ = step % 5 + 2;
                    let erased_map = <KnaMap_2<i32, i32, N, M> as EraseIf<
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, N, M>>,
                    >>::erase_if(
                        &raw mut map,
                        &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4::<KnaMap_2<i32, i32, N, M>> {
                            mod_,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let erased_ref = erase_if::<N, M>(
                        ref_,
                        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5::<KnaMap_2<i32, i32, N, M>> {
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
                                let a_2 = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    217,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a_2);
                            }
                        }
                    }
                }
                6 => {
                    KnaMap_2::<i32, i32, N, M>::mutate_values(&raw mut map, |k: i32, v: *mut i32| {
                        if k % 2 == 0 {
                            *v ^= 3;
                        }
                    });
                    let mut begin = MapI32I32Allocator::begin_mut_2(ref_);
                    let end = MapI32I32Allocator::end_mut_3(ref_);
                    while ne::<i32, i32, TreeNodeI32I32ValueType>(begin, end) {
                        let parts = MapIteratorI32I32::deref(&raw const begin);
                        let k = &raw const (*parts).first;
                        let mut v = &raw mut (*parts).second;
                        if *k % 2 == 0 {
                            *v ^= 3;
                        }
                        MapIteratorI32I32::inc(&raw mut begin);
                    }
                }
                7 => {
                    let remap = |k: i32| k / 2;
                    let combine = |dst: *mut i32, src: i32| {
                        *dst = (*dst).wrapping_add(src);
                    };
                    KnaMap_2::<i32, i32, N, M>::remap_keys::<K, L, N2, N2_2>(&raw mut map, remap, combine);
                    rt::object!(new_ref = MapI32I32Allocator::construct());
                    let mut begin = MapI32I32Allocator::begin_mut_2(ref_);
                    let end = MapI32I32Allocator::end_mut_3(ref_);
                    while ne::<i32, i32, TreeNodeI32I32ValueType>(begin, end) {
                        let parts = MapIteratorI32I32::deref(&raw const begin) as *const pair<i32, i32>;
                        let k = &raw const (*parts).first;
                        let mut v = &raw const (*parts).second;
                        let pair { first: mut it, second: inserted } =
                            MapI32I32Allocator::try_emplace(new_ref, &mut remap(*k), v);
                        if !inserted {
                            combine(&raw mut (*MapIteratorI32I32::arrow(&raw const it)).second, *v);
                        }
                        MapIteratorI32I32::inc(&raw mut begin);
                    }
                    MapI32I32Allocator::assign_move(ref_, new_ref);
                }
                8 => {
                    if step % 2 == 0 {
                        <KnaMap_2<i32, i32, N, M> as DestructivelyMergeWith<
                            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, N, M>>,
                        >>::destructively_merge_with(
                            &raw mut map,
                            &raw const snapshot,
                            &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3::<KnaMap_2<i32, i32, N, M>> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            &mut NeverKeepLhsOnly { _empty: 0 },
                        );
                        let mut it = MapI32I32Allocator::begin_mut_2(ref_);
                        while ne::<i32, i32, TreeNodeI32I32ValueType>(it, MapI32I32Allocator::end_mut_3(ref_)) {
                            let sit = MapI32I32Allocator::find_mut_6(
                                snapshot_ref,
                                &raw const (*MapIteratorI32I32::arrow(&raw const it)).first,
                            );
                            if eq::<i32, i32, TreeNodeI32I32ValueType>(sit, MapI32I32Allocator::end_mut_3(snapshot_ref))
                                || ((*MapIteratorI32I32::arrow(&raw const it)).second & 1)
                                    != ((*MapIteratorI32I32::arrow(&raw const sit)).second & 1)
                            {
                                it = MapI32I32Allocator::erase_tree_iterator::<TreeNodeI32I32ValueType>(ref_, it);
                            } else {
                                (*MapIteratorI32I32::arrow(&raw const it)).second =
                                    (*MapIteratorI32I32::arrow(&raw const it))
                                        .second
                                        .min((*MapIteratorI32I32::arrow(&raw const sit)).second);
                                MapIteratorI32I32::inc(&raw mut it);
                            }
                        }
                    } else {
                        <KnaMap_2<i32, i32, N, M> as DestructivelyMergeWithRunRandomizedDifferentialAgainstStdMapClosure<KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, N, M>>, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, N, M>>>>::destructively_merge_with(&raw mut map, &raw const snapshot, &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure::<KnaMap_2<i32, i32, N, M>> { _empty: 0, _of: std::marker::PhantomData }, &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2::<KnaMap_2<i32, i32, N, M>> { _empty: 0, _of: std::marker::PhantomData });
                        let mut it = MapI32I32Allocator::begin_mut_2(ref_);
                        while ne::<i32, i32, TreeNodeI32I32ValueType>(it, MapI32I32Allocator::end_mut_3(ref_)) {
                            let sit = MapI32I32Allocator::find_mut_6(
                                snapshot_ref,
                                &raw const (*MapIteratorI32I32::arrow(&raw const it)).first,
                            );
                            if ne::<i32, i32, TreeNodeI32I32ValueType>(sit, MapI32I32Allocator::end_mut_3(snapshot_ref))
                            {
                                let p = &raw mut (*MapIteratorI32I32::arrow(&raw const it)).second;
                                *p = (*p).wrapping_add((*MapIteratorI32I32::arrow(&raw const sit)).second);
                                MapIteratorI32I32::inc(&raw mut it);
                            } else if ((*MapIteratorI32I32::arrow(&raw const it)).first & 1) == 0 {
                                let p = &raw mut (*MapIteratorI32I32::arrow(&raw const it)).second;
                                *p = (*p).wrapping_sub(1);
                                MapIteratorI32I32::inc(&raw mut it);
                            } else {
                                it = MapI32I32Allocator::erase_tree_iterator::<TreeNodeI32I32ValueType>(ref_, it);
                            }
                        }
                    }
                }
                9 => {
                    let cmp = |a: i32, b: i32| a <= b;
                    let is_empty = |a: i32| (a & 7) == 0;
                    let mut expected = true;
                    let mut begin = MapI32I32Allocator::begin_mut_2(ref_);
                    let end = MapI32I32Allocator::end_mut_3(ref_);
                    'outer: while ne::<i32, i32, TreeNodeI32I32ValueType>(begin, end) {
                        'next: {
                            let parts = MapIteratorI32I32::deref(&raw const begin) as *const pair<i32, i32>;
                            let k = &raw const (*parts).first;
                            let mut v = &raw const (*parts).second;
                            if is_empty(*v) {
                                break 'next;
                            }
                            let sit = MapI32I32Allocator::find_mut_6(snapshot_ref, k);
                            if eq::<i32, i32, TreeNodeI32I32ValueType>(sit, MapI32I32Allocator::end_mut_3(snapshot_ref))
                                || !cmp(*v, (*MapIteratorI32I32::arrow(&raw const sit)).second)
                            {
                                expected = false;
                                break 'outer;
                            }
                        }
                        MapIteratorI32I32::inc(&raw mut begin);
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<bool, bool>(
                            &raw mut gtest_ar,
                            c"map.Includes(snapshot, cmp, is_empty)".as_ptr(),
                            c"expected".as_ptr(),
                            &KnaMap_2::<i32, i32, N, M>::includes(&raw const map, &raw const snapshot, cmp, is_empty),
                            &raw const expected,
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
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(),
                                    299,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a_2);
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
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a_2 = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                                    300,
                                    string::to_string_view({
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
                                AssertHelper::assign(t_3.live(), a_2);
                            }
                        }
                    }
                }
                _ => {}
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, MapI32I32Allocator);
                    EqHelper::compare::<MapI32I32Allocator, MapI32I32Allocator>(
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
                        let a_2 = Message::shl::<i32>(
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
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, MapI32I32Allocator);
                    EqHelper::compare::<MapI32I32Allocator, MapI32I32Allocator>(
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
                        let a_2 = Message::shl::<i32>(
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
                        AssertHelper::assign(t_2.live(), a_2);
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
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<Map> {
    pub mod_: i32,
    pub _of: std::marker::PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, N, M>>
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

pub trait EraseIf<Pred>: Sized {
    unsafe fn erase_if(this: *mut Self, pred: *mut Pred) -> usize;
}

pub trait DestructivelyMergeWith<MergeFunc>: Sized {
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut NeverKeepLhsOnly,
    );
}

pub trait DestructivelyMergeWithRunRandomizedDifferentialAgainstStdMapClosure<MergeFunc, KeepLhsOnlyFunc>:
    Sized
{
    unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut MergeFunc,
        keep_lhs_only: *mut KeepLhsOnlyFunc,
    );
}

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, 4, 5>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, 8, 9>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_2 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, 4, 5>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_2 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, 8, 9>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, 8, 9>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, 4, 5>>;

impl<const N: usize, const M: usize> CallI32<*const i32, *mut i32, *const i32>
    for KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, N, M>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut i32, rhs: *const i32) -> bool {
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3::<KnaMap_2<i32, i32, N, M>>::call(this, p1, lhs, rhs)
    }
}

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, 4, 5>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, 8, 9>>;

impl<const N: usize, const M: usize> CallI32<*const i32, *mut i32, i32>
    for KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, N, M>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *const i32, lhs: *mut i32, rhs: i32) -> bool {
        KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure::<KnaMap_2<i32, i32, N, M>>::call(this, p1, lhs, rhs)
    }
}

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, 8, 9>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, 4, 5>>;

impl<const N: usize, const M: usize> CallWithKAndLhs<*const i32, i32>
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
        KnaMapTest::run_multi_level_growth_and_erase_to_empty::<4, 5, 4, { MIN_KEYS }, 20, 6>(
            this as *mut KnaMapTest,
            4,
        );
        KnaMapTest::run_multi_level_growth_and_erase_to_empty::<
            8,
            9,
            8,
            { crate::src::copies::maglev::maglev_kna_map::MIN_KEYS },
            36,
            10,
        >(this as *mut KnaMapTest, 3);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MultiLevelGrowthAndEraseToEmpty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 312)).0, get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 312), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 312), UniquePtrKnaMapTestMultiLevelGrowthAndEraseToEmptyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<KnaMapTestMultiLevelGrowthAndEraseToEmptyTest>, UniquePtrKnaMapTestMultiLevelGrowthAndEraseToEmptyTest>(TestFactoryImpl::<KnaMapTestMultiLevelGrowthAndEraseToEmptyTest>::new_kna_map_test_multi_level_growth_and_erase_to_empty_test())).0) as *mut TestFactoryBase)
    };
}

impl KnaMapTestMultiLevelGrowthAndEraseToEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) = rt::table!(KNA_MAP_TEST_MULTI_LEVEL_GROWTH_AND_ERASE_TO_EMPTY_TEST_VTABLE);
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
        let mut pool = KnaMapPoolI32_4::new(TestWithZone::zone(this as *mut TestWithZone));
        {
            rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m1 = KnaMap_2::<i32, i32, 4, 5>::new(&raw mut pool));
            let mut i: i32 = 0;
            while i < 100 {
                *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(&raw mut m1, &raw const i) =
                    i.wrapping_mul(10);
                i = i.wrapping_add(1);
            }
            rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m2 = KnaMap_2::<i32, i32, 4, 5>::new_copy(&raw const m1));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            KnaMapTest::same_root::<KnaMap_2<i32, i32, 4, 5>>(&raw const m1, &raw const m2)
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            332,
                            string::to_string_view({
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
            *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(&raw mut m2, &50) = 9999;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            KnaMapTest::same_root::<KnaMap_2<i32, i32, 4, 5>>(&raw const m1, &raw const m2)
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            336,
                            string::to_string_view({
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
                    &raw const (*KnaMapConstIteratorI32_4::arrow(&KnaMap_2::<i32, i32, 4, 5>::find(
                        &raw const m1,
                        &50,
                    )))
                    .second,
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
                    &raw const (*KnaMapConstIteratorI32_4::arrow(&KnaMap_2::<i32, i32, 4, 5>::find(
                        &raw const m2,
                        &50,
                    )))
                    .second,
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
            rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m3 = KnaMap_2::<i32, i32, 4, 5>::new_copy(&raw const m1));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            KnaMapTest::same_root::<KnaMap_2<i32, i32, 4, 5>>(&raw const m1, &raw const m3)
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            342,
                            string::to_string_view({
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
            KnaMap_2::<i32, i32, 4, 5>::mutate_values_i32(&raw mut m3, |_: *const i32, _: *mut i32| {});
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            KnaMapTest::same_root::<KnaMap_2<i32, i32, 4, 5>>(&raw const m1, &raw const m3)
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            344,
                            string::to_string_view({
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
            // No-op EraseIf preserves root sharing.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m3.EraseIf([](const int&, const int&) { return false; })".as_ptr(),
                    c"0u".as_ptr(),
                    &KnaMap_2::<i32, i32, 4, 5>::erase_if_test_body_closure(
                        &raw mut m3,
                        &mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure { _empty: 0 },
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
                        assertion_result: AssertionResult::from_bool(
                            KnaMapTest::same_root::<KnaMap_2<i32, i32, 4, 5>>(&raw const m1, &raw const m3)
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                            348,
                            string::to_string_view({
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
        let zone_bytes_before = Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone));
        {
            rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m_reused = KnaMap_2::<i32, i32, 4, 5>::new(&raw mut pool));
            let mut i: i32 = 0;
            while i < 100 {
                *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(&raw mut m_reused, &raw const i) =
                    i.wrapping_mul(10);
                i = i.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m_reused.size()".as_ptr(),
                    c"100u".as_ptr(),
                    &KnaMap_2::<i32, i32, 4, 5>::size(&raw const m_reused),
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
                &Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone)),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CopyOnWriteAndPoolFreelistReuse".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 322)).0, get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 322), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 322), UniquePtrKnaMapTestCopyOnWriteAndPoolFreelistReuseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<KnaMapTestCopyOnWriteAndPoolFreelistReuseTest>, UniquePtrKnaMapTestCopyOnWriteAndPoolFreelistReuseTest>(TestFactoryImpl::<KnaMapTestCopyOnWriteAndPoolFreelistReuseTest>::new_kna_map_test_copy_on_write_and_pool_freelist_reuse_test())).0) as *mut TestFactoryBase)
    };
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
        *(this as *mut *const rt::Table) = rt::table!(KNA_MAP_TEST_COPY_ON_WRITE_AND_POOL_FREELIST_REUSE_TEST_VTABLE);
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
        let mut inner_pool = KnaMapPoolI32_4::new(TestWithZone::zone(this as *mut TestWithZone));
        let mut outer_pool = KnaMapPoolI32KnaMap::new(TestWithZone::zone(this as *mut TestWithZone));
        rt::scoped!(KnaMapI32, outer1 = KnaMapI32::new(&raw mut outer_pool));
        let inner5 = &raw mut (*KnaMapI32::try_emplace::<*mut *mut KnaMapPoolI32_4, *mut KnaMapPoolI32_4, ()>(
            &raw mut outer1,
            &5,
            &mut &raw mut inner_pool,
        )
        .first
        .arrow())
        .second;
        *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(inner5, &1) = 10;
        *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(inner5, &2) = 20;
        *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(inner5, &3) = 30;
        let inner10 = &raw mut (*KnaMapI32::try_emplace::<*mut *mut KnaMapPoolI32_4, *mut KnaMapPoolI32_4, ()>(
            &raw mut outer1,
            &10,
            &mut &raw mut inner_pool,
        )
        .first
        .arrow())
        .second;
        *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(inner10, &3) = 30;
        rt::scoped!(KnaMapI32, outer2 = KnaMapI32::new_copy(&raw const outer1));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32>(
                        &raw const outer1,
                        &raw const outer2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        384,
                        string::to_string_view({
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
        let const_it10 = KnaMapI32::find(&raw const outer1, &10);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_const_iterator::<KnaMap_2<i32, i32, 4, 5>, 4, LeafNodeI32, 5>(
                &raw mut gtest_ar,
                c"const_it10".as_ptr(),
                c"outer1.end()".as_ptr(),
                &raw const const_it10,
                &KnaMapI32::end(&raw const outer1),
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
                &KnaMap_2::<i32, i32, 4, 5>::size(
                    &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&raw const const_it10)).second,
                ),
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
            EqHelper::compare::<KnaMapIteratorI32, KnaMapConstIteratorI32KnaMap>(
                &raw mut gtest_ar,
                c"outer1.find(999)".as_ptr(),
                c"outer1.end()".as_ptr(),
                &KnaMapI32::find_mut(&raw mut outer1, &999),
                &KnaMapI32::end(&raw const outer1),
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
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32>(
                        &raw const outer1,
                        &raw const outer2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        391,
                        string::to_string_view({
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
        let it10 = KnaMapI32::find_mut(&raw mut outer1, &10);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            gtest::cmp_helper_ne_const_iterator(
                &raw mut gtest_ar,
                c"it10".as_ptr(),
                c"outer1.end()".as_ptr(),
                &raw const it10,
                &KnaMapI32::end(&raw const outer1),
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
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32>(
                        &raw const outer1,
                        &raw const outer2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        397,
                        string::to_string_view({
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
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMap_2<i32, i32, 4, 5>>(
                        &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&KnaMapI32::find(&raw const outer1, &5)))
                            .second,
                        &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&KnaMapI32::find(&raw const outer2, &5)))
                            .second
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        399,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"SameRoot(std::as_const(outer1).find(5)->second, std::as_const(outer2).find(5)->second)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        KnaMap_2::<i32, i32, 4, 5>::clear(&raw mut (*it10.arrow()).second);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, i32, 4, 5>::empty(
                        &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&KnaMapI32::find(&raw const outer1, &10)))
                            .second
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        401,
                        string::to_string_view({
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
                    assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, i32, 4, 5>::empty(
                        &raw const (*KnaMapConstIteratorI32KnaMap::arrow(&KnaMapI32::find(&raw const outer2, &10)))
                            .second
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        402,
                        string::to_string_view({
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
        rt::scoped!(KnaMapI32, outer3 = KnaMapI32::new_copy(&raw const outer1));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMapI32>(
                        &raw const outer1,
                        &raw const outer3
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        408,
                        string::to_string_view({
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
        KnaMapI32::destructively_merge_with(
            &raw mut outer1,
            &raw const outer3,
            &mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapI32::contains(&raw const outer1, &10)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        416,
                        string::to_string_view({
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
                    assertion_result: AssertionResult::from_bool(KnaMapI32::contains(&raw const outer1, &5)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        417,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FindConstVsMutableAndSharedInnerMapDestructiveMerge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 367)).0, get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 367), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 367), UniquePtrKnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest>, UniquePtrKnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest>(TestFactoryImpl::<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest>::new_kna_map_test_find_const_vs_mutable_and_shared_inner_map_destructive_merge_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure {
    pub _empty: u8,
}

impl KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: *const i32,
        lhs: *mut KnaMap_2<i32, i32, 4, 5>,
        rhs: *const KnaMap_2<i32, i32, 4, 5>,
    ) -> bool {
        KnaMap_2::<i32, i32, 4, 5>::destructively_merge_with_default_merge_func(
            lhs,
            rhs,
            &mut DefaultMergeFunc { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        !KnaMap_2::<i32, i32, 4, 5>::empty(lhs)
    }
}

impl KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) =
            rt::table!(KNA_MAP_TEST_FIND_CONST_VS_MUTABLE_AND_SHARED_INNER_MAP_DESTRUCTIVE_MERGE_TEST_VTABLE);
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

rt::forward!(KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure as CallI32<*const i32, *mut KnaMap_2<i32, i32, 4, 5>, *const KnaMap_2<i32, i32, 4, 5>>: call(this: *const Self, p1: *const i32, lhs: *mut KnaMap_2<i32, i32, 4, 5>, rhs: *const KnaMap_2<i32, i32, 4, 5>) -> bool = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest {
    pub base: KnaMapTest,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test MockNodeInfo flavor (has no_info_available / any_map_is_unstable /
        // maps_are_stale).
        let mut info_pool = KnaMapPoolMockNodeInfo::new(TestWithZone::zone(this as *mut TestWithZone));
        rt::scoped!(KnaMap_2<i32, MockNodeInfo, 4, 5>, infos1 = KnaMap_2::<i32, MockNodeInfo, 4, 5>::new(&raw mut info_pool));
        let mut i: i32 = 0;
        while i < 20 {
            MockNodeInfo::assign_move(
                KnaMap_2::<i32, MockNodeInfo, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(&raw mut infos1, &raw const i),
                &mut MockNodeInfo { type_: i, no_info: false, unstable_map: i == 15, stale_map: false },
            );
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMap_2<i32, MockNodeInfo, 4, 5>, infos2 = KnaMap_2::<i32, MockNodeInfo, 4, 5>::new_copy(&raw const infos1));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<
                        KnaMap_2<i32, MockNodeInfo, 4, 5>,
                    >(
                        &raw const infos1, &raw const infos2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        434,
                        string::to_string_view({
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
        KnaMap_2::<i32, MockNodeInfo, 4, 5>::destructively_merge_with(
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        448,
                        string::to_string_view({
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
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<
                        KnaMap_2<i32, MockNodeInfo, 4, 5>,
                    >(
                        &raw const infos1, &raw const infos2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        449,
                        string::to_string_view({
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
        (*KnaMap_2::<i32, MockNodeInfo, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(&raw mut infos1, &7)).no_info = true;
        rt::scoped!(KnaMap_2<i32, MockNodeInfo, 4, 5>, infos3 = KnaMap_2::<i32, MockNodeInfo, 4, 5>::new_copy(&raw const infos1));
        KnaMap_2::<i32, MockNodeInfo, 4, 5>::destructively_merge_with_test_body_closure(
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
                    assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, MockNodeInfo, 4, 5>::contains(
                        &raw const infos1,
                        &7
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        460,
                        string::to_string_view({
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
                &KnaMap_2::<i32, MockNodeInfo, 4, 5>::size(&raw const infos1),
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
        let mut expr_pool = KnaMapPoolMockAvailableExpression::new(TestWithZone::zone(this as *mut TestWithZone));
        rt::scoped!(KnaMap_2<u32, MockAvailableExpression, 4, 5>, exprs1 = KnaMap_2::<u32, MockAvailableExpression, 4, 5>::new(&raw mut expr_pool));
        let mut i: u32 = 0;
        while i < 20 {
            // effect_epoch=
            *KnaMap_2::<u32, MockAvailableExpression, 4, 5>::index::<0, 0, 0, 0>(&raw mut exprs1, &raw const i) =
                MockAvailableExpression { node_id: i as i32, effect_epoch: 10 };
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMap_2<u32, MockAvailableExpression, 4, 5>, exprs2 = KnaMap_2::<u32, MockAvailableExpression, 4, 5>::new_copy(&raw const exprs1));
        let mut current_epoch: u32 = 5;
        KnaMap_2::<u32, MockAvailableExpression, 4, 5>::destructively_merge_with::<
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
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<
                        KnaMap_2<u32, MockAvailableExpression, 4, 5>,
                    >(
                        &raw const exprs1, &raw const exprs2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        480,
                        string::to_string_view({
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
                &KnaMap_2::<u32, MockAvailableExpression, 4, 5>::size(&raw const exprs1),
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
        (*KnaMap_2::<u32, MockAvailableExpression, 4, 5>::index::<0, 0, 0, 0>(&raw mut exprs1, &3)).effect_epoch = 2;
        rt::scoped!(KnaMap_2<u32, MockAvailableExpression, 4, 5>, exprs3 = KnaMap_2::<u32, MockAvailableExpression, 4, 5>::new_copy(&raw const exprs1));
        KnaMap_2::<u32, MockAvailableExpression, 4, 5>::destructively_merge_with::<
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
                    assertion_result: AssertionResult::from_bool(
                        KnaMap_2::<u32, MockAvailableExpression, 4, 5>::contains(&raw const exprs1, &3)
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        494,
                        string::to_string_view({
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
                &KnaMap_2::<u32, MockAvailableExpression, 4, 5>::size(&raw const exprs1),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 421)).0, get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 421), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 421), UniquePtrKnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest>, UniquePtrKnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest>(TestFactoryImpl::<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest>::new_kna_map_test_destructively_merge_with_node_info_and_available_expression_flavors_test())).0) as *mut TestFactoryBase)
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
            rt::table!(KNA_MAP_TEST_DESTRUCTIVELY_MERGE_WITH_NODE_INFO_AND_AVAILABLE_EXPRESSION_FLAVORS_TEST_VTABLE);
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

rt::forward!(KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure as CallI32<*const i32, *mut MockNodeInfo, *const MockNodeInfo>: call(this: *const Self, p1: *const i32, lhs: *mut MockNodeInfo, rhs: *const MockNodeInfo) -> bool = Self::call);
rt::forward!(KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2 as CallI32<*const i32, MockNodeInfo, *const MockNodeInfo>: call(this: *const Self, p1: *const i32, lhs: MockNodeInfo, rhs: *const MockNodeInfo) -> bool = Self::call);
rt::forward!(KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3 as CallI32<*const u32, MockAvailableExpression, MockAvailableExpression>: call(this: *const Self, p1: *const u32, lhs: MockAvailableExpression, rhs: MockAvailableExpression) -> bool = Self::call);
rt::forward!(KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4 as CallI32<*const u32, MockAvailableExpression, MockAvailableExpression>: call(this: *const Self, p1: *const u32, lhs: MockAvailableExpression, rhs: MockAvailableExpression) -> bool = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest {
    pub base: KnaMapTest,
}

impl KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pool = KnaMapPoolI32_4::new(TestWithZone::zone(this as *mut TestWithZone));
        rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m1 = KnaMap_2::<i32, i32, 4, 5>::new(&raw mut pool));
        let mut i: i32 = 0;
        while i < 4 {
            *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(&raw mut m1, &raw const i) =
                i.wrapping_mul(10);
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m2 = KnaMap_2::<i32, i32, 4, 5>::new_copy(&raw const m1));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMapTest::same_root::<KnaMap_2<i32, i32, 4, 5>>(
                        &raw const m1,
                        &raw const m2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        504,
                        string::to_string_view({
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
        let mut zone_bytes_before = Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone));
        let erased = KnaMap_2::<i32, i32, 4, 5>::erase_if::<
            KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure,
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
                    assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, i32, 4, 5>::empty(&raw const m1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        509,
                        string::to_string_view({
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
                &KnaMap_2::<i32, i32, 4, 5>::size(&raw const m2),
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
                &Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone)),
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
        rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m3 = KnaMap_2::<i32, i32, 4, 5>::new_copy(&raw const m2));
        rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m_disjoint = KnaMap_2::<i32, i32, 4, 5>::new(&raw mut pool));
        *KnaMap_2::<i32, i32, 4, 5>::index::<4, { MIN_KEYS }, 20, 6>(&raw mut m_disjoint, &100) = 1000;
        zone_bytes_before = Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone));
        KnaMap_2::<i32, i32, 4, 5>::destructively_merge_with_default_merge_func(
            &raw mut m3,
            &raw const m_disjoint,
            &mut DefaultMergeFunc { _empty: 0 },
            &mut NeverKeepLhsOnly { _empty: 0 },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(KnaMap_2::<i32, i32, 4, 5>::empty(&raw const m3)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc"),
                        521,
                        string::to_string_view({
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
                &KnaMap_2::<i32, i32, 4, 5>::size(&raw const m2),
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
                &Zone::allocation_size(TestWithZone::zone(this as *mut TestWithZone)),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EraseAllInSharedLeafDoesNotAllocateNewLeaf".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 498)).0, get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 498), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 498), UniquePtrKnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest>, UniquePtrKnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest>(TestFactoryImpl::<KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest>::new_kna_map_test_erase_all_in_shared_leaf_does_not_allocate_new_leaf_test())).0) as *mut TestFactoryBase)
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
            rt::table!(KNA_MAP_TEST_ERASE_ALL_IN_SHARED_LEAF_DOES_NOT_ALLOCATE_NEW_LEAF_TEST_VTABLE);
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

rt::forward!(KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure as CallWithK<*const i32, i32>: call(this: *const Self, p1: *const i32, p2: *mut i32) -> bool = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    pub base: KnaMapTest,
}

impl KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        KnaMapTest::run_randomized_differential_against_std_map::<4, 5, 4, { MIN_KEYS }, 20, 6>(
            this as *mut KnaMapTest,
        );
        KnaMapTest::run_randomized_differential_against_std_map::<
            8,
            9,
            8,
            { crate::src::copies::maglev::maglev_kna_map::MIN_KEYS },
            36,
            10,
        >(this as *mut KnaMapTest);
    }
}

pub static KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_kna_map_test_randomized_differential_against_std_map_test_test_info() {
    *KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"KnaMapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RandomizedDifferentialAgainstStdMap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 528)).0, get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 528), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".as_ptr(), 528), UniquePtrKnaMapTestRandomizedDifferentialAgainstStdMapTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<KnaMapTestRandomizedDifferentialAgainstStdMapTest>, UniquePtrKnaMapTestRandomizedDifferentialAgainstStdMapTest>(TestFactoryImpl::<KnaMapTestRandomizedDifferentialAgainstStdMapTest>::new_kna_map_test_randomized_differential_against_std_map_test())).0) as *mut TestFactoryBase)
    };
}

impl KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        KnaMapTest::construct(this as *mut KnaMapTest);
        *(this as *mut *const rt::Table) = rt::table!(KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_VTABLE);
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
