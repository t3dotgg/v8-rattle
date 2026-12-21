// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-kna-map-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::algorithm::shuffle;
use crate::lib::functional::equal_to;
use crate::lib::map::{MapI32I32Allocator, eq, erase_if, ne};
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
use crate::lib::tree::TreeNodeI32I32ValueType;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::small_vector::SmallVector;
use crate::src::copies::maglev::maglev_kna_map;
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, InternalNode, KnaMapConstIterator, KnaMapConstIteratorI32KnaMap, KnaMapI32, KnaMapIteratorI32,
    KnaMapPool, KnaMapPoolI32KnaMap, KnaMapPoolI32_4, KnaMapPoolMockAvailableExpression, KnaMapPoolMockNodeInfo,
    KnaMap_2, LeafNodeI32, LeafNode_2, NeverKeepLhsOnly, TreeNodeBase,
};
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::{MAX_CHILDREN, MIN_KEYS};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_kna_map_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_const_iterator, expect_eq,
    expect_eq_2, expect_false, expect_ge_3, expect_gt, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.m().no_info = other.no_info;
        self.m().unstable_map = other.unstable_map;
        self.m().stale_map = other.stale_map;
        self.p()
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

rt::derives!(KnaMapTest, base: TestWithZone);

impl KnaMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(KNA_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn to_std_map<const N: usize, const M: usize>(
        ret: Ptr<MapI32I32Allocator>,
        map: Ptr<KnaMap_2<i32, i32, N, M>>,
    ) {
        ret.construct();
        let _res = rt::guard(ret);
        let begin = map.begin();
        let end = map.end();
        while begin.ne(end.p()) {
            let parts = begin.deref();
            let k = parts.first.p();
            let v = parts.second.p();
            ret.emplace::<Ptr<i32>, Ptr<i32>, _, TreeNodeI32I32ValueType, ()>(k, v);
            begin.inc();
        }
        expect_eq!(
            Ptr::to(&mut ret.size()),
            Ptr::to(&mut map.size()),
            usize,
            usize,
            c"res.size()",
            c"map.size()",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            59
        );
        expect_eq!(
            Ptr::to(&mut ret.empty()),
            Ptr::to(&mut map.empty()),
            bool,
            bool,
            c"res.empty()",
            c"map.empty()",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            60
        );
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn same_root<Key: Copy, Value: Copy>(
        a: Ptr<KnaMap_2<Key, Value, 4, 5>>,
        b: Ptr<KnaMap_2<Key, Value, 4, 5>>,
    ) -> bool {
        a.is_shared_with(b)
    }

    #[inline]
    pub unsafe fn tree_depth<const MAX_KEYS: usize, const N: usize>(
        map: Ptr<KnaMap_2<i32, i32, MAX_KEYS, N>>,
    ) -> usize {
        let mut depth: usize = 0;
        let mut curr = map.root;
        while !curr.is_null() {
            depth = depth.wrapping_add(1);
            if curr.is_leaf {
                break;
            }
            curr = curr.cast::<InternalNode<i32, i32, MAX_KEYS, N>>().children[0];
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
    >(
        &self,
        expected_min_depth: usize,
    ) where
        SmallVector<Ptr<TreeNodeBase<i32, i32, N>>, 64>: rt::Destroy,
        SmallVector<Ptr<LeafNode_2<i32, i32, N>>, 64>: rt::Destroy,
    {
        let mut pool = KnaMapPool::<i32, i32, N, LeafNode_2<i32, i32, N>, M>::new(self.zone());
        rt::scoped!(KnaMap_2<i32, i32, N, M>, map = KnaMap_2::new(pool.p()));
        rt::object!(ref_ = MapI32I32Allocator::construct());
        rt::scoped!(vector<i32, allocator<i32>>, keys = vector::<i32, allocator<i32>>::with_n(300));
        for i in 0..300i32 {
            *keys.index_mut(i as usize).m() = i * 3;
        }
        rt::local!(rng = Mt19937::construct(42));
        shuffle::<_, _, usize>(keys.begin_mut(), keys.end_mut(), rng);
        for mut k in rt::values(keys.begin_mut().__i, keys.end_mut().__i) {
            let pair { first: it, second: inserted } =
                map.try_emplace::<i32, K, L, N2, N2_2>(k.p(), Ptr::to(&mut k.wrapping_add(100)));
            expect_true!(inserted, c"../../test/unittests/maglev/maglev-kna-map-unittest.cc", c"inserted", 118);
            expect_eq!(
                it.first.p(),
                k.p(),
                i32,
                i32,
                c"it->first",
                c"k",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                119
            );
            expect_eq!(
                it.second.p(),
                Ptr::to(&mut k.wrapping_add(100)),
                i32,
                i32,
                c"it->second",
                c"k + 100",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                120
            );
            ref_.emplace::<Ptr<i32>, i32, _, TreeNodeI32I32ValueType, ()>(k.p(), Ptr::to(&mut k.wrapping_add(100)));
            // Duplicate try_emplace does not overwrite.
            let pair { first: dup_it, second: dup_inserted } =
                map.try_emplace::<i32, K, L, N2, N2_2>(k.p(), Ptr::to(&mut -1));
            expect_false!(
                dup_inserted,
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                c"dup_inserted",
                125
            );
            expect_eq_2!(
                dup_it.second.p(),
                Ptr::to(&mut k.wrapping_add(100)),
                i32,
                i32,
                c"dup_it->second",
                c"k + 100",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                126
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32Allocator);
                Self::to_std_map(t.p(), map.p());
                EqHelper::compare::<MapI32I32Allocator, _, ()>(
                    gtest_ar.p(),
                    c"ToStdMap(map)".p(),
                    c"ref".p(),
                    t.live(),
                    ref_,
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                        129,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ge_3!(
            Ptr::to(&mut Self::tree_depth(map.p())),
            expected_min_depth.p(),
            c"TreeDepth(map)",
            c"expected_min_depth",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            131
        );
        for i in 0..300i32 {
            let mut k = i * 3;
            expect_true!(
                map.contains(k.p()),
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                c"map.contains(k)",
                138
            );
            expect_false!(
                map.contains(Ptr::to(&mut k.wrapping_add(1))),
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                c"map.contains(k + 1)",
                139
            );
            let it = map.find(k.p());
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_const_iterator::<i32, N, LeafNode_2<i32, i32, N>, M>(c"it".p(), c"map.end()".p(), it.p(), Ptr::to(&mut map.end())));
                if !gtest_ar.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                                141,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                    return;
                }
            }
            expect_eq_2!(
                it.arrow().second.p(),
                Ptr::to(&mut k.wrapping_add(100)),
                i32,
                i32,
                c"it->second",
                c"k + 100",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                142
            );
        }
        // Erase all keys in another random order, exercising both in-place leaf
        // erase and full-tree rebuild/coalesce erase paths.
        shuffle::<_, _, usize>(keys.begin_mut(), keys.end_mut(), rng);
        let mut i: usize = 0;
        while i < keys.size() {
            let mut k = *keys.index_mut(i);
            expect_eq!(
                Ptr::to(&mut map.erase::<L, N2_3>(Ptr::to(&mut k.wrapping_add(1)))),
                Ptr::to(&mut 0),
                usize,
                u32,
                c"map.erase(k + 1)",
                c"0u",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                150
            );
            expect_eq!(
                Ptr::to(&mut map.erase::<L, N2_3>(k.p())),
                Ptr::to(&mut 1),
                usize,
                u32,
                c"map.erase(k)",
                c"1u",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                151
            );
            ref_.erase_value::<TreeNodeI32I32ValueType, allocator<TreeNodeI32I32ValueType>>(k.p());
            if i % 15 == 0 || ref_.empty() {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, MapI32I32Allocator);
                    Self::to_std_map(t.p(), map.p());
                    EqHelper::compare::<MapI32I32Allocator, _, ()>(
                        gtest_ar.p(),
                        c"ToStdMap(map)".p(),
                        c"ref".p(),
                        t.live(),
                        ref_,
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                            154,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i += 1;
        }
        expect_true!(map.empty(), c"../../test/unittests/maglev/maglev-kna-map-unittest.cc", c"map.empty()", 157);
        expect_eq_2!(Ptr::to(&mut map.begin()), Ptr::to(&mut map.end()), KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>, KnaMapConstIterator<i32, i32, N, LeafNode_2<i32, i32, N>, M>, c"map.begin()", c"map.end()", c"../../test/unittests/maglev/maglev-kna-map-unittest.cc", 158);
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
    >(
        &self,
    ) where
        SmallVector<Ptr<TreeNodeBase<i32, i32, N>>, 64>: rt::Destroy,
        SmallVector<Ptr<LeafNode_2<i32, i32, N>>, 64>: rt::Destroy,
    {
        let mut pool = KnaMapPool::<i32, i32, N, LeafNode_2<i32, i32, N>, M>::new(self.zone());
        rt::scoped!(KnaMap_2<i32, i32, N, M>, map = KnaMap_2::new(pool.p()));
        rt::object!(ref_ = MapI32I32Allocator::construct());
        rt::scoped!(KnaMap_2<i32, i32, N, M>, snapshot = KnaMap_2::new(pool.p()));
        rt::object!(snapshot_ref = MapI32I32Allocator::construct());
        rt::local!(rng = Mt19937::construct(1337));
        let key_dist = uniform_int_distribution::<i32>::with_value(0, 120);
        let val_dist = uniform_int_distribution::<i32>::with_value(-500, 500);
        let op_dist = uniform_int_distribution::<i32>::with_value(0, 9);
        let mut step: i32 = 0;
        while step < 1200 {
            {
                let op = op_dist.call(rng);
                match op {
                    0 | 1 => {
                        let k = key_dist.call(rng);
                        let mut v = val_dist.call(rng);
                        let pair { first: it1, second: ins1 } =
                            map.try_emplace::<Ptr<i32>, K, L, N2, N2_2>(k.p(), v.p());
                        let pair { first: it2, second: ins2 } = ref_.try_emplace_copy_i32(k.p(), v.p());
                        expect_eq!(
                            ins1.p(),
                            ins2.p(),
                            bool,
                            bool,
                            c"ins1",
                            c"ins2",
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                            184
                        );
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"it1->second".p(), c"it2->second".p(), it1.second.p(), it2.second.p()));
                        if !gtest_ar.to_bool() {
                            rt::object!(t_3 = Message::construct());
                            rt::object!(
                                t_4 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                                    185,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_4.assign(t_3);
                        }
                    }
                    2 => {
                        let k = key_dist.call(rng);
                        let mut v = val_dist.call(rng);
                        *map.index::<K, L, N2, N2_2>(k.p()).m() = v;
                        *ref_.index_copy_2(k.p()).m() = v;
                    }
                    3 => {
                        let k = key_dist.call(rng);
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"map.erase(k)".p(), c"ref.erase(k)".p(), Ptr::to(&mut map.erase::<L, N2_3>(k.p())), Ptr::to(&mut ref_.erase_value::<TreeNodeI32I32ValueType, allocator<TreeNodeI32I32ValueType>>(k.p()))));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                                    197,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    4 => {
                        snapshot.assign(map.p());
                        snapshot_ref.assign::<()>(ref_);
                    }
                    5 => {
                        let mod_ = step % 5 + 2;
                        let erased_map = map.erase_if::<_, L, N2_3>(Ptr::to(
                            &mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4::<KnaMap_2<i32, i32, N, M>> {
                                mod_,
                                _of: PhantomData,
                            },
                        ));
                        let erased_ref = erase_if(
                            ref_,
                            KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5::<KnaMap_2<i32, i32, N, M>> {
                                mod_,
                                _of: PhantomData,
                            },
                        );
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"erased_map".p(), c"erased_ref".p(), erased_map.p(), erased_ref.p()));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                                    217,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    6 => {
                        map.mutate_values::<i32>(|k: i32, v: Ptr<i32>| {
                            if k % 2 == 0 {
                                *v.m() ^= 3;
                            }
                        });
                        let begin = ref_.begin_mut_2();
                        let end = ref_.end_mut_3();
                        while ne(begin, end) {
                            let parts = begin.deref();
                            let k = parts.first.p();
                            let mut v = parts.second.p();
                            if *k % 2 == 0 {
                                *v.m() ^= 3;
                            }
                            begin.inc();
                        }
                    }
                    7 => {
                        let remap = |k: i32| k / 2;
                        let combine = |dst: Ptr<i32>, src: i32| {
                            *dst.m() = (*dst).wrapping_add(src);
                        };
                        map.remap_keys::<K, L, N2, N2_2>(remap, combine);
                        rt::object!(new_ref = MapI32I32Allocator::construct());
                        let begin = ref_.begin_mut_2();
                        let end = ref_.end_mut_3();
                        while ne(begin, end) {
                            let parts = begin.deref();
                            let k = parts.first.p();
                            let mut v = parts.second.p();
                            let pair { first: mut it, second: inserted } =
                                new_ref.try_emplace(Ptr::to(&mut remap(*k)), v);
                            if !inserted {
                                combine(it.second.p(), *v);
                            }
                            begin.inc();
                        }
                        ref_.assign_move::<()>(new_ref);
                    }
                    8 => {
                        if step % 2 == 0 {
                            map.destructively_merge_with::<_, L, N2_3>(
                                snapshot.p(),
                                Ptr::to(&mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3::<
                                    KnaMap_2<i32, i32, N, M>,
                                > {
                                    _empty: 0,
                                    _of: PhantomData,
                                }),
                                Ptr::to(&mut NeverKeepLhsOnly { _empty: 0 }),
                            );
                            let mut it = ref_.begin_mut_2();
                            while ne(it, ref_.end_mut_3()) {
                                let sit = snapshot_ref.find_mut_i32(it.first.p());
                                if eq(sit, snapshot_ref.end_mut_3()) || (it.second & 1) != (sit.second & 1) {
                                    it = ref_.erase_tree_iterator_2(it);
                                } else {
                                    it.m().second = it.second.min(sit.second);
                                    it.inc();
                                }
                            }
                        } else {
                            map.destructively_merge_with_run_randomized_differential_against_std_map_closure::<L, N2_3>(snapshot.p(), Ptr::to(&mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure::<KnaMap_2<i32, i32, N, M>> { _empty: 0, _of: PhantomData }), Ptr::to(&mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2::<KnaMap_2<i32, i32, N, M>> { _empty: 0, _of: PhantomData }));
                            let mut it = ref_.begin_mut_2();
                            while ne(it, ref_.end_mut_3()) {
                                let sit = snapshot_ref.find_mut_i32(it.first.p());
                                if ne(sit, snapshot_ref.end_mut_3()) {
                                    let p = it.second.p();
                                    *p.m() = (*p).wrapping_add(sit.second);
                                    it.inc();
                                } else if (it.first & 1) == 0 {
                                    let p = it.second.p();
                                    *p.m() = (*p).wrapping_sub(1);
                                    it.inc();
                                } else {
                                    it = ref_.erase_tree_iterator_2(it);
                                }
                            }
                        }
                    }
                    9 => {
                        let cmp = |a: i32, b: i32| a <= b;
                        let is_empty = |a: i32| (a & 7) == 0;
                        let mut expected = true;
                        let begin = ref_.begin_mut_2();
                        let end = ref_.end_mut_3();
                        'outer: while ne(begin, end) {
                            'next: {
                                let parts = begin.deref();
                                let k = parts.first.p();
                                let mut v = parts.second.p();
                                if is_empty(*v) {
                                    break 'next;
                                }
                                let sit = snapshot_ref.find_mut_i32(k);
                                if eq(sit, snapshot_ref.end_mut_3()) || !cmp(*v, sit.second) {
                                    expected = false;
                                    break 'outer;
                                }
                            }
                            begin.inc();
                        }
                        expect_eq!(
                            Ptr::to(&mut map.includes(snapshot.p(), cmp, is_empty)),
                            expected.p(),
                            bool,
                            bool,
                            c"map.Includes(snapshot, cmp, is_empty)",
                            c"expected",
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                            299
                        );
                        expect_true_2!(
                            map.includes_i32(map.p(), Ptr::to(&mut equal_to::<i32> { _empty: 0, _of: PhantomData })),
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                            c"map.Includes(map, std::equal_to<int>{})",
                            300
                        );
                    }
                    _ => {}
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, MapI32I32Allocator);
                        Self::to_std_map(t.p(), map.p());
                        EqHelper::compare::<MapI32I32Allocator, _, ()>(
                            gtest_ar.p(),
                            c"ToStdMap(map)".p(),
                            c"ref".p(),
                            t.live(),
                            ref_,
                        );
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            let a_2 = t.shl_i8_array::<18>(Ptr::new(rt::literal(b"Mismatch at step \0"))).shl(step);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                                    305,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a_2);
                        }
                        return;
                    }
                }
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, MapI32I32Allocator);
                    Self::to_std_map(t.p(), snapshot.p());
                    EqHelper::compare::<MapI32I32Allocator, _, ()>(
                        gtest_ar.p(),
                        c"ToStdMap(snapshot)".p(),
                        c"snapshot_ref".p(),
                        t.live(),
                        snapshot_ref,
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        let a_2 = t.shl_i8_array::<26>(Ptr::new(rt::literal(b"Snapshot mutated at step \0"))).shl(step);
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                                306,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(a_2);
                    }
                    return;
                }
            }
            step = step.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn same_root_i32(a: Ptr<KnaMapI32>, b: Ptr<KnaMapI32>) -> bool { a.is_shared_with(b) }

    #[inline]
    pub unsafe fn free_leaf_count(pool: Ptr<KnaMapPoolI32_4>) -> usize {
        let mut count: usize = 0;
        let mut p = pool.free_leaves;
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = *p.next_free();
        }
        count
    }

    #[inline]
    pub unsafe fn free_internal_count(pool: Ptr<KnaMapPoolI32_4>) -> usize {
        let mut count: usize = 0;
        let mut p = pool.free_internals;
        while !p.is_null() {
            count = count.wrapping_add(1);
            p = *p.next_free();
        }
        count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<Map> {
    pub mod_: i32,
    pub _of: PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_4<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(&self, k: i32, v: Ptr<i32>) -> bool {
        if rt::rem(k, self.mod_) == 0 {
            return true;
        }
        *v.m() = (*v).wrapping_add(1);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<Map> {
    pub mod_: i32,
    pub _of: PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(&self, entry: Ptr<pair<i32, i32>>) -> bool {
        if rt::rem(entry.first, self.mod_) == 0 {
            return true;
        }
        entry.m().second = entry.second.wrapping_add(1);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<Map> {
    pub _empty: u8,
    pub _of: PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_3<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<i32>, lhs: Ptr<i32>, rhs: Ptr<i32>) -> bool {
        if (*lhs & 1) != (*rhs & 1) {
            return false;
        }
        *lhs.m() = (*lhs).min(*rhs);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<Map> {
    pub _empty: u8,
    pub _of: PhantomData<Map>,
}

impl<const N: usize, const M: usize> KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, N, M>> {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<i32>, lhs: Ptr<i32>, rhs: i32) -> bool {
        *lhs.m() = (*lhs).wrapping_add(rhs);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<Map> {
    pub _empty: u8,
    pub _of: PhantomData<Map>,
}

impl<const N: usize, const M: usize>
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, N, M>>
{
    #[inline]
    pub unsafe fn call(&self, k: Ptr<i32>, lhs: Ptr<i32>) -> bool {
        *lhs.m() = (*lhs).wrapping_sub(1);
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
    type_info: ptr::null(),
    slots: KnaMapTestVtable {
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

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, 4, 5>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure<KnaMap_2<i32, i32, 8, 9>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, 8, 9>>;

pub type KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5 =
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_2<KnaMap_2<i32, i32, 4, 5>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestMultiLevelGrowthAndEraseToEmptyTest {
    pub base: KnaMapTest,
}

rt::derives!(KnaMapTestMultiLevelGrowthAndEraseToEmptyTest, base: KnaMapTest);

impl KnaMapTestMultiLevelGrowthAndEraseToEmptyTest {
    pub unsafe fn test_body(&self) {
        self.run_multi_level_growth_and_erase_to_empty::<4, 5, 4, { MIN_KEYS }, 20, 6, { MAX_CHILDREN }>(4);
        self.run_multi_level_growth_and_erase_to_empty::<8, 9, 8, { maglev_kna_map::MIN_KEYS }, 36, 10, { maglev_kna_map::MAX_CHILDREN }>(3);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"KnaMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultiLevelGrowthAndEraseToEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 312)).0), get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 312), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 312), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrKnaMapTestMultiLevelGrowthAndEraseToEmptyTest>(TestFactoryImpl::<KnaMapTestMultiLevelGrowthAndEraseToEmptyTest>::new_kna_map_test_multi_level_growth_and_erase_to_empty_test())).0).release().cast())
    };
}

impl KnaMapTestMultiLevelGrowthAndEraseToEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        KnaMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(KNA_MAP_TEST_MULTI_LEVEL_GROWTH_AND_ERASE_TO_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { KnaMapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: KnaMapTestMultiLevelGrowthAndEraseToEmptyTestVtable {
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
pub struct KnaMapTestCopyOnWriteAndPoolFreelistReuseTest {
    pub base: KnaMapTest,
}

rt::derives!(KnaMapTestCopyOnWriteAndPoolFreelistReuseTest, base: KnaMapTest);

impl KnaMapTestCopyOnWriteAndPoolFreelistReuseTest {
    pub unsafe fn test_body(&self) {
        let mut pool = KnaMapPoolI32_4::new(self.zone());
        {
            rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m1 = KnaMap_2::new(pool.p()));
            let mut i: i32 = 0;
            while i < 100 {
                *m1.index::<4, { MIN_KEYS }, 20, 6>(i.p()).m() = i.wrapping_mul(10);
                i = i.wrapping_add(1);
            }
            rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m2 = KnaMap_2::new_copy(m1.p()));
            expect_true!(
                KnaMapTest::same_root(m1.p(), m2.p()),
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                c"SameRoot(m1, m2)",
                332
            );
            // Mutating m2 unshares only the modified path and leaves m1 intact.
            *m2.index::<4, { MIN_KEYS }, 20, 6>(Ptr::to(&mut 50)).m() = 9999;
            expect_false!(
                KnaMapTest::same_root(m1.p(), m2.p()),
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                c"SameRoot(m1, m2)",
                336
            );
            expect_eq!(
                m1.find(Ptr::to(&mut 50)).arrow().second.p(),
                Ptr::to(&mut 500),
                i32,
                i32,
                c"std::as_const(m1).find(50)->second",
                c"500",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                337
            );
            expect_eq!(
                m2.find(Ptr::to(&mut 50)).arrow().second.p(),
                Ptr::to(&mut 9999),
                i32,
                i32,
                c"std::as_const(m2).find(50)->second",
                c"9999",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                338
            );
            // No-op mutate_values preserves root sharing.
            rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m3 = KnaMap_2::new_copy(m1.p()));
            expect_true!(
                KnaMapTest::same_root(m1.p(), m3.p()),
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                c"SameRoot(m1, m3)",
                342
            );
            m3.mutate_values::<Ptr<i32>>(|_: Ptr<i32>, _: Ptr<i32>| {});
            expect_true!(
                KnaMapTest::same_root(m1.p(), m3.p()),
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                c"SameRoot(m1, m3)",
                344
            );
            // No-op erase_if preserves root sharing.
            expect_eq!(
                Ptr::to(&mut m3.erase_if::<_, { MIN_KEYS }, { MAX_CHILDREN }>(Ptr::to(
                    &mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure { _empty: 0 }
                ))),
                Ptr::to(&mut 0),
                usize,
                u32,
                c"m3.EraseIf([](const int&, const int&) { return false; })",
                c"0u",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                347
            );
            expect_true_2!(
                KnaMapTest::same_root(m1.p(), m3.p()),
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                c"SameRoot(m1, m3)",
                348
            );
        }
        // After all maps in the scope are destroyed, every allocated leaf and
        // internal node must be on the pool's freelists, so rebuilding the same
        // 100-key tree allocates 0 new bytes from the Zone.
        expect_gt!(
            Ptr::to(&mut KnaMapTest::free_leaf_count(pool.p())),
            Ptr::to(&mut 0),
            c"FreeLeafCount(pool)",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            354
        );
        expect_gt!(
            Ptr::to(&mut KnaMapTest::free_internal_count(pool.p())),
            Ptr::to(&mut 0),
            c"FreeInternalCount(pool)",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            355
        );
        let zone_bytes_before = self.zone().allocation_size();
        {
            rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m_reused = KnaMap_2::new(pool.p()));
            let mut i: i32 = 0;
            while i < 100 {
                *m_reused.index::<4, { MIN_KEYS }, 20, 6>(i.p()).m() = i.wrapping_mul(10);
                i = i.wrapping_add(1);
            }
            expect_eq_2!(
                Ptr::to(&mut m_reused.size()),
                Ptr::to(&mut 100),
                usize,
                u32,
                c"m_reused.size()",
                c"100u",
                c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
                362
            );
        }
        expect_eq_2!(
            Ptr::to(&mut self.zone().allocation_size()),
            zone_bytes_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"zone_bytes_before",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            364
        );
    }
}

pub static KNA_MAP_TEST_COPY_ON_WRITE_AND_POOL_FREELIST_REUSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_kna_map_test_copy_on_write_and_pool_freelist_reuse_test_test_info() {
    *KNA_MAP_TEST_COPY_ON_WRITE_AND_POOL_FREELIST_REUSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"KnaMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"CopyOnWriteAndPoolFreelistReuse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 322)).0), get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 322), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 322), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrKnaMapTestCopyOnWriteAndPoolFreelistReuseTest>(TestFactoryImpl::<KnaMapTestCopyOnWriteAndPoolFreelistReuseTest>::new_kna_map_test_copy_on_write_and_pool_freelist_reuse_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure {
    pub _empty: u8,
}

impl KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<i32>, p2: Ptr<i32>) -> bool { false }
}

impl KnaMapTestCopyOnWriteAndPoolFreelistReuseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        KnaMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(KNA_MAP_TEST_COPY_ON_WRITE_AND_POOL_FREELIST_REUSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { KnaMapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: KnaMapTestCopyOnWriteAndPoolFreelistReuseTestVtable {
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
pub struct KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest {
    pub base: KnaMapTest,
}

rt::derives!(KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest, base: KnaMapTest);

impl KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest {
    pub unsafe fn test_body(&self) {
        let mut inner_pool = KnaMapPoolI32_4::new(self.zone());
        let mut outer_pool = KnaMapPoolI32KnaMap::new(self.zone());
        rt::scoped!(KnaMapI32, outer1 = KnaMapI32::new(outer_pool.p()));
        let inner5 = outer1
            .try_emplace::<_, KnaMapPoolI32_4>(Ptr::to(&mut 5), Ptr::to(&mut inner_pool.p()))
            .first
            .arrow()
            .second
            .p();
        *inner5.index::<4, { MIN_KEYS }, 20, 6>(Ptr::to(&mut 1)).m() = 10;
        *inner5.index::<4, { MIN_KEYS }, 20, 6>(Ptr::to(&mut 2)).m() = 20;
        *inner5.index::<4, { MIN_KEYS }, 20, 6>(Ptr::to(&mut 3)).m() = 30;
        let inner10 = outer1
            .try_emplace::<_, KnaMapPoolI32_4>(Ptr::to(&mut 10), Ptr::to(&mut inner_pool.p()))
            .first
            .arrow()
            .second
            .p();
        *inner10.index::<4, { MIN_KEYS }, 20, 6>(Ptr::to(&mut 3)).m() = 30;
        rt::scoped!(KnaMapI32, outer2 = KnaMapI32::new_copy(outer1.p()));
        expect_true!(
            KnaMapTest::same_root_i32(outer1.p(), outer2.p()),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(outer1, outer2)",
            384
        );
        // Const find() and missed mutable find() do not unshare outer1 and outer2.
        let const_it10 = outer1.find(Ptr::to(&mut 10));
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_const_iterator::<KnaMap_2<i32, i32, 4, 5>, 4, LeafNodeI32, 5>(c"const_it10".p(), c"outer1.end()".p(), const_it10.p(), Ptr::to(&mut outer1.end())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                            388,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        expect_eq!(
            Ptr::to(&mut const_it10.arrow().second.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"const_it10->second.size()",
            c"1u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            389
        );
        expect_eq!(
            Ptr::to(&mut outer1.find_mut(Ptr::to(&mut 999))),
            Ptr::to(&mut outer1.end()),
            KnaMapIteratorI32,
            KnaMapConstIteratorI32KnaMap,
            c"outer1.find(999)",
            c"outer1.end()",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            390
        );
        expect_true!(
            KnaMapTest::same_root_i32(outer1.p(), outer2.p()),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(outer1, outer2)",
            391
        );
        // Mutable find() unshares the outer leaf while keeping unmodified inner maps
        // shared.
        let it10 = outer1.find_mut(Ptr::to(&mut 10));
        {
            rt::object!(AssertionResult, mut gtest_ar = gtest::cmp_helper_ne_const_iterator(c"it10".p(), c"outer1.end()".p(), it10.p(), Ptr::to(&mut outer1.end())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(),
                            396,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        expect_false!(
            KnaMapTest::same_root_i32(outer1.p(), outer2.p()),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(outer1, outer2)",
            397
        );
        expect_true!(
            KnaMapTest::same_root(
                outer1.find(Ptr::to(&mut 5)).arrow().second.p(),
                outer2.find(Ptr::to(&mut 5)).arrow().second.p()
            ),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(std::as_const(outer1).find(5)->second, std::as_const(outer2).find(5)->second)",
            399
        );
        it10.arrow().second.clear();
        expect_true!(
            outer1.find(Ptr::to(&mut 10)).arrow().second.empty(),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"std::as_const(outer1).find(10)->second.empty()",
            401
        );
        expect_false!(
            outer2.find(Ptr::to(&mut 10)).arrow().second.empty(),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"std::as_const(outer2).find(10)->second.empty()",
            402
        );
        // When outer3 is cloned from outer1 while key 10 has an in-place cleared
        // (empty) inner map, DestructivelyMergeWith must prune the empty outer entry
        // rather than blindly skipping the shared root.
        rt::scoped!(KnaMapI32, outer3 = KnaMapI32::new_copy(outer1.p()));
        expect_true!(
            KnaMapTest::same_root_i32(outer1.p(), outer3.p()),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(outer1, outer3)",
            408
        );
        outer1.destructively_merge_with(
            outer3.p(),
            Ptr::to(&mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure {
                _empty: 0,
            }),
            Ptr::to(&mut NeverKeepLhsOnly { _empty: 0 }),
        );
        expect_false!(
            outer1.contains(Ptr::to(&mut 10)),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"outer1.contains(10)",
            416
        );
        expect_true_2!(
            outer1.contains(Ptr::to(&mut 5)),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"outer1.contains(5)",
            417
        );
    }
}

pub static KNA_MAP_TEST_FIND_CONST_VS_MUTABLE_AND_SHARED_INNER_MAP_DESTRUCTIVE_MERGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_kna_map_test_find_const_vs_mutable_and_shared_inner_map_destructive_merge_test_test_info() {
    *KNA_MAP_TEST_FIND_CONST_VS_MUTABLE_AND_SHARED_INNER_MAP_DESTRUCTIVE_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"KnaMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindConstVsMutableAndSharedInnerMapDestructiveMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 367)).0), get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 367), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 367), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrKnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest>(TestFactoryImpl::<KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest>::new_kna_map_test_find_const_vs_mutable_and_shared_inner_map_destructive_merge_test())).0).release().cast())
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
        &self,
        p1: Ptr<i32>,
        lhs: Ptr<KnaMap_2<i32, i32, 4, 5>>,
        rhs: Ptr<KnaMap_2<i32, i32, 4, 5>>,
    ) -> bool {
        lhs.destructively_merge_with_default_merge_func(
            rhs,
            Ptr::to(&mut DefaultMergeFunc { _empty: 0 }),
            Ptr::to(&mut NeverKeepLhsOnly { _empty: 0 }),
        );
        !lhs.empty()
    }
}

impl KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        KnaMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(KNA_MAP_TEST_FIND_CONST_VS_MUTABLE_AND_SHARED_INNER_MAP_DESTRUCTIVE_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { KnaMapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestVtable {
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
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest {
    pub base: KnaMapTest,
}

rt::derives!(KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest, base: KnaMapTest);

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest {
    pub unsafe fn test_body(&self) {
        // Test MockNodeInfo flavor (has no_info_available / any_map_is_unstable /
        // maps_are_stale).
        let mut info_pool = KnaMapPoolMockNodeInfo::new(self.zone());
        rt::scoped!(KnaMap_2<i32, MockNodeInfo, 4, 5>, infos1 = KnaMap_2::new(info_pool.p()));
        let mut i: i32 = 0;
        while i < 20 {
            infos1.index::<4, { MIN_KEYS }, 20, 6>(i.p()).assign_move(Ptr::to(&mut MockNodeInfo {
                type_: i,
                no_info: false,
                unstable_map: i == 15,
                stale_map: false,
            }));
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMap_2<i32, MockNodeInfo, 4, 5>, infos2 = KnaMap_2::new_copy(infos1.p()));
        expect_true!(
            KnaMapTest::same_root(infos1.p(), infos2.p()),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(infos1, infos2)",
            434
        );
        let mut saw_unstable = false;
        infos1.destructively_merge_with::<_, { MIN_KEYS }, { MAX_CHILDREN }>(
            infos2.p(),
            Ptr::to(&mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure {
                saw_unstable: saw_unstable.p(),
            }),
            Ptr::to(&mut NeverKeepLhsOnly { _empty: 0 }),
        );
        // Shared-root fast path must still invoke the callback on the unstable entry
        // to preserve `side_effects_require_invalidation` while keeping root shared.
        expect_true!(saw_unstable, c"../../test/unittests/maglev/maglev-kna-map-unittest.cc", c"saw_unstable", 448);
        expect_true!(
            KnaMapTest::same_root(infos1.p(), infos2.p()),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(infos1, infos2)",
            449
        );
        // If an entry has `no_info_available() == true`, shared merge must prune it.
        infos1.index::<4, { MIN_KEYS }, 20, 6>(Ptr::to(&mut 7)).m().no_info = true;
        rt::scoped!(KnaMap_2<i32, MockNodeInfo, 4, 5>, infos3 = KnaMap_2::new_copy(infos1.p()));
        infos1.destructively_merge_with::<_, { MIN_KEYS }, { MAX_CHILDREN }>(
            infos3.p(),
            Ptr::to(&mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2 {
                _empty: 0,
            }),
            Ptr::to(&mut NeverKeepLhsOnly { _empty: 0 }),
        );
        expect_false!(
            infos1.contains(Ptr::to(&mut 7)),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"infos1.contains(7)",
            460
        );
        expect_eq!(
            Ptr::to(&mut infos1.size()),
            Ptr::to(&mut 19),
            usize,
            u32,
            c"infos1.size()",
            c"19u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            461
        );
        // Test MockAvailableExpression flavor (has `effect_epoch`).
        let mut expr_pool = KnaMapPoolMockAvailableExpression::new(self.zone());
        rt::scoped!(KnaMap_2<u32, MockAvailableExpression, 4, 5>, exprs1 = KnaMap_2::new(expr_pool.p()));
        let mut i: u32 = 0;
        while i < 20 {
            // effect_epoch=
            *exprs1.index::<0, 0, 0, 0>(i.p()).m() = MockAvailableExpression { node_id: i as i32, effect_epoch: 10 };
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMap_2<u32, MockAvailableExpression, 4, 5>, exprs2 = KnaMap_2::new_copy(exprs1.p()));
        let mut current_epoch: u32 = 5;
        exprs1.destructively_merge_with(
            exprs2.p(),
            Ptr::to(&mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3 {
                current_epoch: current_epoch.p(),
            }),
            Ptr::to(&mut NeverKeepLhsOnly { _empty: 0 }),
        );
        expect_true!(
            KnaMapTest::same_root(exprs1.p(), exprs2.p()),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(exprs1, exprs2)",
            480
        );
        expect_eq!(
            Ptr::to(&mut exprs1.size()),
            Ptr::to(&mut 20),
            usize,
            u32,
            c"exprs1.size()",
            c"20u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            481
        );
        // Advancing `current_epoch` past some entries' `effect_epoch` prunes them
        // even when merging two maps that share the same root.
        exprs1.index::<0, 0, 0, 0>(Ptr::to(&mut 3)).m().effect_epoch = 2;
        rt::scoped!(KnaMap_2<u32, MockAvailableExpression, 4, 5>, exprs3 = KnaMap_2::new_copy(exprs1.p()));
        exprs1.destructively_merge_with(
            exprs3.p(),
            Ptr::to(&mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4 {
                current_epoch: current_epoch.p(),
            }),
            Ptr::to(&mut NeverKeepLhsOnly { _empty: 0 }),
        );
        expect_false!(
            exprs1.contains(Ptr::to(&mut 3)),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"exprs1.contains(3u)",
            494
        );
        expect_eq_2!(
            Ptr::to(&mut exprs1.size()),
            Ptr::to(&mut 19),
            usize,
            u32,
            c"exprs1.size()",
            c"19u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            495
        );
    }
}

pub static KNA_MAP_TEST_DESTRUCTIVELY_MERGE_WITH_NODE_INFO_AND_AVAILABLE_EXPRESSION_FLAVORS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_kna_map_test_destructively_merge_with_node_info_and_available_expression_flavors_test_test_info() {
    *KNA_MAP_TEST_DESTRUCTIVELY_MERGE_WITH_NODE_INFO_AND_AVAILABLE_EXPRESSION_FLAVORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"KnaMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"DestructivelyMergeWithNodeInfoAndAvailableExpressionFlavors".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 421)).0), get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 421), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 421), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrKnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest>(TestFactoryImpl::<KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest>::new_kna_map_test_destructively_merge_with_node_info_and_available_expression_flavors_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure {
    pub saw_unstable: Ptr<bool>,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<i32>, lhs: Ptr<MockNodeInfo>, rhs: Ptr<MockNodeInfo>) -> bool {
        if lhs.any_map_is_unstable() && !lhs.maps_are_stale() {
            *self.saw_unstable.m() = true;
        }
        !lhs.no_info_available() && !rhs.no_info_available()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<i32>, lhs: MockNodeInfo, rhs: Ptr<MockNodeInfo>) -> bool {
        !lhs.no_info_available() && !rhs.no_info_available()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3 {
    pub current_epoch: Ptr<u32>,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<u32>, lhs: MockAvailableExpression, rhs: MockAvailableExpression) -> bool {
        lhs.eq(rhs) && *self.current_epoch <= lhs.effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4 {
    pub current_epoch: Ptr<u32>,
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<u32>, lhs: MockAvailableExpression, rhs: MockAvailableExpression) -> bool {
        lhs.eq(rhs) && *self.current_epoch <= lhs.effect_epoch
    }
}

impl KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        KnaMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            KNA_MAP_TEST_DESTRUCTIVELY_MERGE_WITH_NODE_INFO_AND_AVAILABLE_EXPRESSION_FLAVORS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { KnaMapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestVtable {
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
pub struct KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest {
    pub base: KnaMapTest,
}

rt::derives!(KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest, base: KnaMapTest);

impl KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest {
    pub unsafe fn test_body(&self) {
        let mut pool = KnaMapPoolI32_4::new(self.zone());
        rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m1 = KnaMap_2::new(pool.p()));
        let mut i: i32 = 0;
        while i < 4 {
            *m1.index::<4, { MIN_KEYS }, 20, 6>(i.p()).m() = i.wrapping_mul(10);
            i = i.wrapping_add(1);
        }
        rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m2 = KnaMap_2::new_copy(m1.p()));
        expect_true!(
            KnaMapTest::same_root(m1.p(), m2.p()),
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            c"SameRoot(m1, m2)",
            504
        );
        let mut zone_bytes_before = self.zone().allocation_size();
        let erased = m1.erase_if::<_, { MIN_KEYS }, { MAX_CHILDREN }>(Ptr::to(
            &mut KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure { _empty: 0 },
        ));
        expect_eq!(
            erased.p(),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"erased",
            c"4u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            508
        );
        expect_true!(m1.empty(), c"../../test/unittests/maglev/maglev-kna-map-unittest.cc", c"m1.empty()", 509);
        expect_eq!(
            Ptr::to(&mut m2.size()),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"m2.size()",
            c"4u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            510
        );
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            zone_bytes_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"zone_bytes_before",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            511
        );
        expect_eq!(
            Ptr::to(&mut KnaMapTest::free_leaf_count(pool.p())),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"FreeLeafCount(pool)",
            c"0u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            512
        );
        // Same for DestructivelyMergeWith when all entries in a shared leaf are
        // dropped.
        rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m3 = KnaMap_2::new_copy(m2.p()));
        rt::scoped!(KnaMap_2<i32, i32, 4, 5>, m_disjoint = KnaMap_2::new(pool.p()));
        *m_disjoint.index::<4, { MIN_KEYS }, 20, 6>(Ptr::to(&mut 100)).m() = 1000;
        zone_bytes_before = self.zone().allocation_size();
        m3.destructively_merge_with_default_merge_func(
            m_disjoint.p(),
            Ptr::to(&mut DefaultMergeFunc { _empty: 0 }),
            Ptr::to(&mut NeverKeepLhsOnly { _empty: 0 }),
        );
        expect_true!(m3.empty(), c"../../test/unittests/maglev/maglev-kna-map-unittest.cc", c"m3.empty()", 521);
        expect_eq!(
            Ptr::to(&mut m2.size()),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"m2.size()",
            c"4u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            522
        );
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            zone_bytes_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"zone_bytes_before",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            523
        );
        expect_eq_2!(
            Ptr::to(&mut KnaMapTest::free_leaf_count(pool.p())),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"FreeLeafCount(pool)",
            c"0u",
            c"../../test/unittests/maglev/maglev-kna-map-unittest.cc",
            524
        );
    }
}

pub static KNA_MAP_TEST_ERASE_ALL_IN_SHARED_LEAF_DOES_NOT_ALLOCATE_NEW_LEAF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_kna_map_test_erase_all_in_shared_leaf_does_not_allocate_new_leaf_test_test_info() {
    *KNA_MAP_TEST_ERASE_ALL_IN_SHARED_LEAF_DOES_NOT_ALLOCATE_NEW_LEAF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"KnaMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"EraseAllInSharedLeafDoesNotAllocateNewLeaf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 498)).0), get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 498), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 498), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrKnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest>(TestFactoryImpl::<KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest>::new_kna_map_test_erase_all_in_shared_leaf_does_not_allocate_new_leaf_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure {
    pub _empty: u8,
}

impl KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<i32>, p2: Ptr<i32>) -> bool { true }
}

impl KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTest {
    #[inline]
    pub unsafe fn construct(&self) {
        KnaMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(KNA_MAP_TEST_ERASE_ALL_IN_SHARED_LEAF_DOES_NOT_ALLOCATE_NEW_LEAF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { KnaMapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: KnaMapTestEraseAllInSharedLeafDoesNotAllocateNewLeafTestVtable {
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
pub struct KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    pub base: KnaMapTest,
}

rt::derives!(KnaMapTestRandomizedDifferentialAgainstStdMapTest, base: KnaMapTest);

impl KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    pub unsafe fn test_body(&self) {
        self.run_randomized_differential_against_std_map::<4, 5, 4, { MIN_KEYS }, 20, 6, { MAX_CHILDREN }>();
        self.run_randomized_differential_against_std_map::<8, 9, 8, { maglev_kna_map::MIN_KEYS }, 36, 10, { maglev_kna_map::MAX_CHILDREN }>();
    }
}

pub static KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_kna_map_test_randomized_differential_against_std_map_test_test_info() {
    *KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"KnaMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomizedDifferentialAgainstStdMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 528)).0), get_type_id_kna_map_test(), SuiteApiResolver::<KnaMapTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 528), SuiteApiResolver::<KnaMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-kna-map-unittest.cc".p(), 528), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrKnaMapTestRandomizedDifferentialAgainstStdMapTest>(TestFactoryImpl::<KnaMapTestRandomizedDifferentialAgainstStdMapTest>::new_kna_map_test_randomized_differential_against_std_map_test())).0).release().cast())
    };
}

impl KnaMapTestRandomizedDifferentialAgainstStdMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        KnaMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(KNA_MAP_TEST_RANDOMIZED_DIFFERENTIAL_AGAINST_STD_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { KnaMapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: KnaMapTestRandomizedDifferentialAgainstStdMapTestVtable {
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
