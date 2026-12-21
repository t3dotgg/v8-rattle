// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use crate::lib::functional::equal_to;
use crate::lib::map::MapOpIndex;
use crate::lib::tree::{TreeNodeHeadAndTailVoid, TreeNodeOpIndex, __tree_iterator};
use crate::lib::utility::{
    PairStringBasicStringCalendar, PairStringBasicStringDateTimePatternGenerator,
    PairStringBasicStringSimpleDateFormat, make_pair, pair,
};
use crate::opaque::__value_type;
use crate::src::base::logging::check_le;
use crate::src::base::small_map::{
    ConvertToRealMapStorageIsolate, ConvertToRealMapStorageMoveKeyMigrateMovesDummy,
    ConvertToRealMapStorageMoveKeyUsize, ConvertToRealMapStorageTopLevelLiveRange, ConvertToRealMapStorageVoid,
    SmallMapComputeStateFromManyPredecessorsVote, SmallMapConstIteratorOpIndex, SmallMapConstIteratorTopLevelLiveRange,
    SmallMapHeadAndTailIsolate, SmallMapHeadAndTailVoid, SmallMapI32TopLevelLiveRange, SmallMapIteratorCalendar,
    SmallMapIteratorDateTimePatternGenerator, SmallMapIteratorIsolate, SmallMapIteratorMoveKeyMigrateMovesDummy,
    SmallMapIteratorMoveKeyUsize, SmallMapIteratorOpIndex, SmallMapIteratorSimpleDateFormat,
    SmallMapIteratorTopLevelLiveRange, SmallMapIteratorTopLevelLiveRangeI32, SmallMapIteratorVoid, SmallMapMap,
    SmallMapMigrateMovesDummy, SmallMapUsize, select_equal_key_equal_key,
};
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
use crate::src::compiler::backend::register_allocator::{ComputeStateFromManyPredecessorsVote, TopLevelLiveRange};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::execution::futex_emulation::HeadAndTail;
use crate::src::execution::isolate::Isolate;
use rt::{Place as _, Ptr, Text as _};

rt::leads!(SmallMapIteratorCalendar => PairStringBasicStringCalendar, |this| this.arrow());

rt::leads!(SmallMapIteratorDateTimePatternGenerator => PairStringBasicStringDateTimePatternGenerator, |this| this.arrow());

rt::leads!(SmallMapIteratorSimpleDateFormat => PairStringBasicStringSimpleDateFormat, |this| this.arrow());

rt::leads!(SmallMapIteratorIsolate => pair<Ptr<Isolate>, HeadAndTail>, |this| this.arrow());

rt::leads!(SmallMapIteratorVoid => pair<Ptr<rt::c_void>, HeadAndTail>, |this| this.arrow());

rt::leads!(SmallMapIteratorMoveKeyUsize => pair<MoveKey, usize>, |this| this.arrow());

rt::leads!(SmallMapIteratorTopLevelLiveRange => pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>, |this| this.arrow());

rt::leads!(SmallMapIteratorTopLevelLiveRangeI32 => pair<Ptr<TopLevelLiveRange>, i32>, |this| this.arrow());

pub const USING_FULL_MAP_SENTINEL: usize = usize::MAX;

impl SmallMapMigrateMovesDummy {
    #[inline]
    pub unsafe fn find(&self, key: Ptr<MoveKey>) -> SmallMapIteratorMoveKeyMigrateMovesDummy {
        let compare = rt::room!(equal_to<MoveKey>);
        if self.using_full_map() {
            return SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(self.map_mut().find_mut(key));
        }
        for i in 0..self.size {
            if compare.call_move_key(self.array().cast::<pair<MoveKey, MigrateMovesDummy>>().add(i).first.p(), key) {
                return SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                    self.array().cast::<pair<MoveKey, MigrateMovesDummy>>().add(i),
                );
            }
        }
        SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
            self.array().cast::<pair<MoveKey, MigrateMovesDummy>>().add(self.size),
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace(
        &self,
        args: Ptr<MoveKey>,
        args_2: Ptr<MigrateMovesDummy>,
    ) -> pair<SmallMapIteratorMoveKeyMigrateMovesDummy, bool> {
        let compare = rt::room!(equal_to<MoveKey>);
        if self.using_full_map() {
            let ret_ = self.map_value().emplace_ref_move(args, args_2);
            return make_pair::<SmallMapIteratorMoveKeyMigrateMovesDummy, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::with_u1(*args, *args_2);
        for i in 0..self.size {
            if compare
                .call_move_key(self.array().cast::<pair<MoveKey, MigrateMovesDummy>>().add(i).first.p(), x.first.p())
            {
                return make_pair::<SmallMapIteratorMoveKeyMigrateMovesDummy, bool, _, _, _, _>(
                    SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                        self.array().cast::<pair<MoveKey, MigrateMovesDummy>>().add(i),
                    ),
                    false,
                );
            }
        }
        if self.size == 16 {
            self.convert_to_real_map(); // Invalidates all iterators!
            let ret_ = self.map_value().emplace_move_key(x.p());
            return make_pair::<SmallMapIteratorMoveKeyMigrateMovesDummy, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(ret_.first),
                ret_.second,
            );
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array().cast::<pair<MoveKey, MigrateMovesDummy>>().add(self.size), x);
        make_pair::<SmallMapIteratorMoveKeyMigrateMovesDummy, bool, _, _, SmallMapIteratorMoveKeyMigrateMovesDummy, bool>(
            SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                self.array().cast::<pair<MoveKey, MigrateMovesDummy>>().add({
                    let v = self.size;
                    self.m().size = v.wrapping_add(1);
                    v
                }),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { if self.using_full_map() { self.map_value().empty() } else { self.size == 0 } }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = ConvertToRealMapStorageMoveKeyMigrateMovesDummy::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                temp.array.p().cast::<pair<MoveKey, MigrateMovesDummy>>().add(i),
                *self.array().cast::<pair<MoveKey, MigrateMovesDummy>>().add(i),
            );
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..16usize {
            self.map_value().insert_pair_3(temp.array.p().cast::<pair<MoveKey, MigrateMovesDummy>>().add(i));
        }
    }
}

impl SmallMapUsize {
    #[inline]
    pub unsafe fn find(&self, key: Ptr<MoveKey>) -> SmallMapIteratorMoveKeyUsize {
        let compare = rt::room!(equal_to<MoveKey>);
        if self.using_full_map() {
            return SmallMapIteratorMoveKeyUsize::with_init_init(self.map_mut().find_mut(key));
        }
        for i in 0..self.size {
            if compare.call_move_key(self.array.p().cast::<pair<MoveKey, usize>>().add(i).first.p(), key) {
                return SmallMapIteratorMoveKeyUsize::with_init(self.array.p().cast::<pair<MoveKey, usize>>().add(i));
            }
        }
        SmallMapIteratorMoveKeyUsize::with_init(self.array.p().cast::<pair<MoveKey, usize>>().add(self.size))
    }

    #[inline]
    pub unsafe fn emplace(&self, args: Ptr<MoveKey>, args_2: Ptr<i32>) -> pair<SmallMapIteratorMoveKeyUsize, bool> {
        let compare = rt::room!(equal_to<MoveKey>);
        if self.using_full_map() {
            let ret_ = self.map_value().emplace(args, args_2);
            return make_pair::<SmallMapIteratorMoveKeyUsize, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorMoveKeyUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair::<MoveKey, usize>::with_u1_i32(*args, *args_2);
        for i in 0..self.size {
            if compare.call_move_key(self.array.p().cast::<pair<MoveKey, usize>>().add(i).first.p(), x.first.p()) {
                return make_pair::<SmallMapIteratorMoveKeyUsize, bool, _, _, _, _>(
                    SmallMapIteratorMoveKeyUsize::with_init(self.array.p().cast::<pair<MoveKey, usize>>().add(i)),
                    false,
                );
            }
        }
        if self.size == 16 {
            self.convert_to_real_map(); // Invalidates all iterators!
            let ret_ = self.map_value().emplace_move_key(x.p());
            return make_pair::<SmallMapIteratorMoveKeyUsize, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorMoveKeyUsize::with_init_init(ret_.first),
                ret_.second,
            );
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array.p().cast::<pair<MoveKey, usize>>().add(self.size), x);
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorMoveKeyUsize, bool, _, _, _, _>(
            SmallMapIteratorMoveKeyUsize::with_init(self.array.p().cast::<pair<MoveKey, usize>>().add(v)),
            true,
        )
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(&self, position: Ptr<SmallMapIteratorMoveKeyUsize>) -> SmallMapIteratorMoveKeyUsize {
        if self.using_full_map() {
            return SmallMapIteratorMoveKeyUsize::with_init_init(self.map_value().erase(position.map_iter));
        }
        let i = rt::ptr_diff(position.array_iter, self.array.p().cast::<pair<MoveKey, usize>>()) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, self.size, c"i <= size_");
        self.m().size = self.size.wrapping_sub(1);
        if i != self.size {
            rt::new_at(
                self.array.p().cast::<pair<MoveKey, usize>>().add(i),
                *self.array.p().cast::<pair<MoveKey, usize>>().add(self.size),
            );
            return SmallMapIteratorMoveKeyUsize::with_init(self.array.p().cast::<pair<MoveKey, usize>>().add(i));
        }
        self.end()
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { if self.using_full_map() { self.map_value().size() } else { self.size } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { if self.using_full_map() { self.map_value().empty() } else { self.size == 0 } }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = ConvertToRealMapStorageMoveKeyUsize::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                temp.array.p().cast::<pair<MoveKey, usize>>().add(i),
                *self.array.p().cast::<pair<MoveKey, usize>>().add(i),
            );
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..16usize {
            self.map_value().insert_pair_3(temp.array.p().cast::<pair<MoveKey, usize>>().add(i));
        }
    }
}

impl SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex> {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn index(&self, key: Ptr<OpIndex>) -> Ptr<OpIndex> {
        let compare = rt::room!(select_equal_key_equal_key<MapOpIndex>);
        if self.using_full_map() {
            return self.map_value().index_copy_2(key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = self.size;
        while i > 0 {
            let index = i - 1;
            if compare.call(self.array.p().cast::<pair<OpIndex, OpIndex>>().add(index).first, *key) {
                return self.array.p().cast::<pair<OpIndex, OpIndex>>().add(index).second.p();
            }
            i -= 1;
        }
        if self.size == 4 {
            self.convert_to_real_map();
            return self.map_value().index_copy_2(key);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array.p().cast::<pair<OpIndex, OpIndex>>().add(self.size), pair::with_u1(*key, OpIndex::new()));
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        self.array.p().cast::<pair<OpIndex, OpIndex>>().add(v).second.p()
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(&self, x: Ptr<pair<OpIndex, OpIndex>>) -> pair<SmallMapIteratorOpIndex, bool> {
        let compare = rt::room!(select_equal_key_equal_key<MapOpIndex>);
        if self.using_full_map() {
            let ret_ = self.map_value().insert_copy(x);
            return make_pair::<SmallMapIteratorOpIndex, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorOpIndex::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..self.size {
            if compare.call(self.array.p().cast::<pair<OpIndex, OpIndex>>().add(i).first, x.first) {
                return make_pair::<SmallMapIteratorOpIndex, bool, _, _, _, _>(
                    SmallMapIteratorOpIndex::with_init(self.array.p().cast::<pair<OpIndex, OpIndex>>().add(i)),
                    false,
                );
            }
        }
        if self.size == 4 {
            self.convert_to_real_map(); // Invalidates all iterators!
            let ret_ = self.map_value().insert_copy(x);
            return make_pair::<SmallMapIteratorOpIndex, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorOpIndex::with_init_init(ret_.first),
                ret_.second,
            );
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(self.array.p().cast::<pair<OpIndex, OpIndex>>().add(self.size), *x);
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorOpIndex, bool, _, _, _, _>(
            SmallMapIteratorOpIndex::with_init(self.array.p().cast::<pair<OpIndex, OpIndex>>().add(v)),
            true,
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert_small_map_iterator(&self, f: SmallMapIteratorOpIndex, l: SmallMapIteratorOpIndex) {
        while !f.eq::<__tree_iterator<__value_type<OpIndex, OpIndex>, Ptr<TreeNodeOpIndex>>>(l) {
            self.insert(f.deref());
            f.inc();
        }
    }

    #[inline]
    pub unsafe fn begin(&self) -> SmallMapConstIteratorOpIndex {
        if self.using_full_map() {
            SmallMapConstIteratorOpIndex::from_init(self.map_value().begin_3())
        } else {
            SmallMapConstIteratorOpIndex::from_pair(self.array.p().cast())
        }
    }

    #[inline]
    pub unsafe fn end(&self) -> SmallMapConstIteratorOpIndex {
        if self.using_full_map() {
            SmallMapConstIteratorOpIndex::from_init(self.map_value().end_4())
        } else {
            SmallMapConstIteratorOpIndex::from_pair(self.array.p().cast::<pair<OpIndex, OpIndex>>().add(self.size))
        }
    }
}

impl SmallMapComputeStateFromManyPredecessorsVote {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn try_emplace(
        &self,
        key: Ptr<Ptr<TopLevelLiveRange>>,
        args: Ptr<i32>,
    ) -> pair<SmallMapIteratorTopLevelLiveRange, bool> {
        let compare = rt::room!(equal_to<Ptr<TopLevelLiveRange>>);
        if self.using_full_map() {
            let ret_ = self.map_value().try_emplace::<i32>(key, args);
            return make_pair::<SmallMapIteratorTopLevelLiveRange, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorTopLevelLiveRange::with_init_init(ret_.first),
                ret_.second,
            );
        }
        for i in 0..self.size {
            if compare.call_2(
                self.array
                    .p()
                    .cast::<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>()
                    .add(i)
                    .first,
                *key,
            ) {
                return make_pair::<SmallMapIteratorTopLevelLiveRange, bool, _, _, _, _>(
                    SmallMapIteratorTopLevelLiveRange::with_init(
                        self.array
                            .p()
                            .cast::<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>()
                            .add(i),
                    ),
                    false,
                );
            }
        }
        if self.size == 16 {
            self.convert_to_real_map(); // Invalidates all iterators!
            let ret_ = self.map_value().try_emplace::<i32>(key, args);
            return make_pair::<SmallMapIteratorTopLevelLiveRange, Ptr<bool>, _, _, _, _>(
                SmallMapIteratorTopLevelLiveRange::with_init_init(ret_.first),
                ret_.second,
            );
        }
        // DCHECK(size < ARRAY_SIZE);
        self.array
            .p()
            .cast::<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>()
            .add(self.size)
            .construct_with_u1(*key, *args);
        let v = self.size;
        self.m().size = v.wrapping_add(1);
        make_pair::<SmallMapIteratorTopLevelLiveRange, bool, _, _, _, _>(
            SmallMapIteratorTopLevelLiveRange::with_init(
                self.array.p().cast::<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>().add(v),
            ),
            true,
        )
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = ConvertToRealMapStorageTopLevelLiveRange::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                temp.array.p().cast::<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>().add(i),
                *self.array.p().cast::<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>().add(i),
            );
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..16usize {
            self.map_value().insert_pair_2(
                temp.array.p().cast::<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>().add(i),
            );
        }
    }
}

impl SmallMapI32TopLevelLiveRange {
    #[inline]
    pub unsafe fn begin(&self) -> SmallMapConstIteratorTopLevelLiveRange {
        if self.using_full_map() {
            SmallMapConstIteratorTopLevelLiveRange::from_init(self.map_value().begin())
        } else {
            SmallMapConstIteratorTopLevelLiveRange::from_pair(self.array().cast())
        }
    }

    #[inline]
    pub unsafe fn end(&self) -> SmallMapConstIteratorTopLevelLiveRange {
        if self.using_full_map() {
            SmallMapConstIteratorTopLevelLiveRange::from_init(self.map_value().end())
        } else {
            SmallMapConstIteratorTopLevelLiveRange::from_pair(
                self.array().cast::<pair<Ptr<TopLevelLiveRange>, i32>>().add(self.size),
            )
        }
    }
}

impl SmallMapHeadAndTailVoid {
    #[inline]
    pub unsafe fn erase_void(&self, key: Ptr<Ptr<rt::c_void>>) -> usize {
        let iter = self.find(key);
        if iter
            .eq::<__tree_iterator<__value_type<Ptr<rt::c_void>, HeadAndTail>, Ptr<TreeNodeHeadAndTailVoid>>>(self.end())
        {
            return 0;
        }
        self.erase(iter.p());
        1
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = ConvertToRealMapStorageVoid::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                temp.array.p().cast::<pair<Ptr<rt::c_void>, HeadAndTail>>().add(i),
                *self.array.p().cast::<pair<Ptr<rt::c_void>, HeadAndTail>>().add(i),
            );
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..16usize {
            self.map_value().insert(temp.array.p().cast::<pair<Ptr<rt::c_void>, HeadAndTail>>().add(i));
        }
    }
}

impl SmallMapHeadAndTailIsolate {
    #[inline(never)]
    pub unsafe fn convert_to_real_map(&self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageIsolate::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                temp.array.p().cast::<pair<Ptr<Isolate>, HeadAndTail>>().add(i),
                *self.array.p().cast::<pair<Ptr<Isolate>, HeadAndTail>>().add(i),
            );
        }
        // Initialize the map.
        self.m().size = USING_FULL_MAP_SENTINEL;
        self.functor.call(self.map_value());
        // Insert elements into it.
        for i in 0..4usize {
            self.map_value().insert(temp.array.p().cast::<pair<Ptr<Isolate>, HeadAndTail>>().add(i));
        }
    }
}
