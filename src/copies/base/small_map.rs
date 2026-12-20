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
use crate::lib::map::{
    LazySynthThreeWayComparatorCalendar, LazySynthThreeWayComparatorDateTimePatternGenerator,
    LazySynthThreeWayComparatorSimpleDateFormat, MapCalendar, MapDateTimePatternGenerator, MapHeadAndTailIsolate,
    MapHeadAndTailVoid, MapI32TopLevelLiveRange, MapMigrateMovesDummy, MapOpIndex, MapPairZoneAllocator,
    MapSimpleDateFormat, MapUsizeMoveKey,
};
use crate::lib::memory::{
    UniquePtrStringValueTypeCalendar, UniquePtrStringValueTypeDateTimePatternGenerator,
    UniquePtrStringValueTypeSimpleDateFormat, allocator, unique_ptr_2,
};
use crate::lib::tree::{
    TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid, TreeNodeOpIndex,
    __tree_iterator, __tree_node, __tree_node_destructor,
};
use crate::lib::utility::{
    PairStringBasicStringCalendar, PairStringBasicStringDateTimePatternGenerator,
    PairStringBasicStringSimpleDateFormat, make_pair, pair,
};
use crate::opaque::{ValueTypeCalendar, ValueTypeDateTimePatternGenerator, ValueTypeSimpleDateFormat, __value_type};
use crate::src::base::logging::check_le;
use crate::src::base::small_map::{
    ConvertToRealMapStorageCalendar, ConvertToRealMapStorageDateTimePatternGenerator, ConvertToRealMapStorageIsolate,
    ConvertToRealMapStorageMoveKeyMigrateMovesDummy, ConvertToRealMapStorageSimpleDateFormat,
    ConvertToRealMapStorageVoid, SmallMapCalendar, SmallMapComputeStateFromManyPredecessorsVote,
    SmallMapConstIteratorOpIndex, SmallMapConstIteratorTopLevelLiveRange, SmallMapDateTimePatternGenerator,
    SmallMapHeadAndTailIsolate, SmallMapHeadAndTailVoid, SmallMapI32TopLevelLiveRange,
    SmallMapIteratorMoveKeyMigrateMovesDummy, SmallMapIteratorMoveKeyUsize, SmallMapIteratorOpIndex,
    SmallMapIteratorTopLevelLiveRange, SmallMapIteratorTopLevelLiveRangeI32, SmallMapIteratorVoid, SmallMapMap,
    SmallMapMigrateMovesDummy, SmallMapSimpleDateFormat, SmallMapUsize, select_equal_key_equal_key,
};
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
use crate::src::compiler::backend::register_allocator::{
    ComputeStateFromManyPredecessorsVote, TopLevelLiveRange, TopLevelLiveRangeComparator,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::execution::futex_emulation::HeadAndTail;
use crate::src::execution::isolate::Isolate;

pub const USING_FULL_MAP_SENTINEL: usize = usize::MAX;

impl SmallMapMigrateMovesDummy {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const MoveKey) -> SmallMapIteratorMoveKeyMigrateMovesDummy {
        let compare = rt::room!(equal_to<MoveKey>);
        if Self::using_full_map(this) {
            return SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(MapMigrateMovesDummy::find_mut(
                Self::map_mut(this) as *mut MapMigrateMovesDummy,
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare
                .call_3(&raw const (*((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i)).first, key)
            {
                return SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                    ((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
                );
            }
        }
        SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
            ((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add((*this).size),
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        args: *mut MoveKey,
        args_2: *mut MigrateMovesDummy,
    ) -> pair<SmallMapIteratorMoveKeyMigrateMovesDummy, bool> {
        let compare = rt::room!(equal_to<MoveKey>);
        if Self::using_full_map(this) {
            let ret_ = MapMigrateMovesDummy::emplace::<
                *mut MoveKey,
                MigrateMovesDummy,
                *mut MoveKey,
                *mut MigrateMovesDummy,
                (),
                (),
            >((*this).map_value() as *mut MapMigrateMovesDummy, args, args_2);
            return make_pair(SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(ret_.first), ret_.second);
        }
        let mut x = pair::with_u1(*args, *args_2);
        for i in 0..(*this).size {
            if compare.call_3(
                &raw const (*((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i)).first,
                &raw const x.first,
            ) {
                return make_pair(
                    SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                        ((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ =
                MapMigrateMovesDummy::emplace_move_key((*this).map_value() as *mut MapMigrateMovesDummy, &raw mut x);
            return make_pair(SmallMapIteratorMoveKeyMigrateMovesDummy::with_init_init(ret_.first), ret_.second);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add((*this).size), x);
        make_pair(
            SmallMapIteratorMoveKeyMigrateMovesDummy::with_init(
                ((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add({
                    let v = (*this).size;
                    (*this).size = v.wrapping_add(1);
                    v
                }),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) {
            MapMigrateMovesDummy::empty((*this).map_value() as *const MapMigrateMovesDummy)
        } else {
            (*this).size == 0
        }
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = ConvertToRealMapStorageMoveKeyMigrateMovesDummy::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
                *((*this).array() as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..16usize {
            MapMigrateMovesDummy::insert_pair_2::<(), ()>(
                (*this).map_value() as *mut MapMigrateMovesDummy,
                (&raw mut (*temp).array as *mut pair<MoveKey, MigrateMovesDummy>).add(i),
            );
        }
    }
}

impl SmallMapUsize {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const MoveKey) -> SmallMapIteratorMoveKeyUsize {
        let compare = rt::room!(equal_to<MoveKey>);
        if Self::using_full_map(this) {
            return SmallMapIteratorMoveKeyUsize::with_init_init(MapUsizeMoveKey::find_mut(
                Self::map_mut(this) as *mut MapUsizeMoveKey,
                key,
            ));
        }
        for i in 0..(*this).size {
            if compare.call_3(&raw const (*(&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i)).first, key) {
                return SmallMapIteratorMoveKeyUsize::with_init(
                    (&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i),
                );
            }
        }
        SmallMapIteratorMoveKeyUsize::with_init((&raw mut (*this).array as *mut pair<MoveKey, usize>).add((*this).size))
    }

    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        args: *mut MoveKey,
        args_2: *mut i32,
    ) -> pair<SmallMapIteratorMoveKeyUsize, bool> {
        let compare = rt::room!(equal_to<MoveKey>);
        if Self::using_full_map(this) {
            let ret_ = MapUsizeMoveKey::emplace::<*mut MoveKey, i32, *mut MoveKey, *mut i32, (), ()>(
                (*this).map_value() as *mut MapUsizeMoveKey,
                args,
                args_2,
            );
            return make_pair(SmallMapIteratorMoveKeyUsize::with_init_init(ret_.first), ret_.second);
        }
        let mut x = pair::with_u1_i32(*args, *args_2);
        for i in 0..(*this).size {
            if compare.call_3(
                &raw const (*(&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i)).first,
                &raw const x.first,
            ) {
                return make_pair(
                    SmallMapIteratorMoveKeyUsize::with_init(
                        (&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapUsizeMoveKey::emplace_move_key((*this).map_value() as *mut MapUsizeMoveKey, &raw mut x);
            return make_pair(SmallMapIteratorMoveKeyUsize::with_init_init(ret_.first), ret_.second);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at((&raw mut (*this).array as *mut pair<MoveKey, usize>).add((*this).size), x);
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair(
            SmallMapIteratorMoveKeyUsize::with_init((&raw mut (*this).array as *mut pair<MoveKey, usize>).add(v)),
            true,
        )
    }

    /// Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        position: *const SmallMapIteratorMoveKeyUsize,
    ) -> SmallMapIteratorMoveKeyUsize {
        if Self::using_full_map(this) {
            return SmallMapIteratorMoveKeyUsize::with_init_init(MapUsizeMoveKey::erase(
                (*this).map_value() as *mut MapUsizeMoveKey,
                (*position).map_iter,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter, &raw mut (*this).array as *const pair<MoveKey, usize>) as usize;
        // TODO(crbug.com/817982): When we have a checked iterator, this CHECK might
        // not be necessary.
        check_le!(i, (*this).size, c"i <= size_");
        (*this).size = (*this).size.wrapping_sub(1);
        if i != (*this).size {
            rt::new_at(
                (&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i),
                *(&raw mut (*this).array as *mut pair<MoveKey, usize>).add((*this).size),
            );
            return SmallMapIteratorMoveKeyUsize::with_init(
                (&raw mut (*this).array as *mut pair<MoveKey, usize>).add(i),
            );
        }
        Self::end(this)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::using_full_map(this) {
            MapUsizeMoveKey::size((*this).map_value() as *const MapUsizeMoveKey)
        } else {
            (*this).size
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::using_full_map(this) {
            MapUsizeMoveKey::empty((*this).map_value() as *const MapUsizeMoveKey)
        } else {
            (*this).size == 0
        }
    }
}

impl SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex> {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const OpIndex) -> *mut OpIndex {
        let mut compare = rt::room!(select_equal_key_equal_key<MapOpIndex>);
        if Self::using_full_map(this) {
            return MapOpIndex::index_copy_2((*this).map_value(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size;
        while i > 0 {
            let index = i - 1;
            if select_equal_key_equal_key::<MapOpIndex>::call::<OpIndex>(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(index)).first,
                *key,
            ) {
                return &raw mut (*(&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(index)).second;
            }
            i -= 1;
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this);
            return MapOpIndex::index_copy_2((*this).map_value(), key);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(
            (&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add((*this).size),
            pair::with_u1(*key, OpIndex::new()),
        );
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(v)).second
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert(this: *mut Self, x: *const pair<OpIndex, OpIndex>) -> pair<SmallMapIteratorOpIndex, bool> {
        let mut compare = rt::room!(select_equal_key_equal_key<MapOpIndex>);
        if Self::using_full_map(this) {
            let ret_ = MapOpIndex::insert_copy((*this).map_value(), x);
            return make_pair(SmallMapIteratorOpIndex::with_init_init(ret_.first), ret_.second);
        }
        for i in 0..(*this).size {
            if select_equal_key_equal_key::<MapOpIndex>::call::<OpIndex>(
                &raw mut compare,
                (*(&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(i)).first,
                (*x).first,
            ) {
                return make_pair(
                    SmallMapIteratorOpIndex::with_init((&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(i)),
                    false,
                );
            }
        }
        if (*this).size == 4 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapOpIndex::insert_copy((*this).map_value(), x);
            return make_pair(SmallMapIteratorOpIndex::with_init_init(ret_.first), ret_.second);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at((&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add((*this).size), *x);
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair(
            SmallMapIteratorOpIndex::with_init((&raw mut (*this).array as *mut pair<OpIndex, OpIndex>).add(v)),
            true,
        )
    }

    /// Invalidates iterators.
    #[inline]
    pub unsafe fn insert_small_map_iterator(
        this: *mut Self,
        mut f: SmallMapIteratorOpIndex,
        l: SmallMapIteratorOpIndex,
    ) {
        while !SmallMapIteratorOpIndex::eq::<__tree_iterator<__value_type<OpIndex, OpIndex>, *mut TreeNodeOpIndex>>(
            &raw const f,
            l,
        ) {
            Self::insert(this, SmallMapIteratorOpIndex::deref(&raw const f));
            SmallMapIteratorOpIndex::inc(&raw mut f);
        }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> SmallMapConstIteratorOpIndex {
        if Self::using_full_map(this) {
            SmallMapConstIteratorOpIndex::from_init(MapOpIndex::begin_2((*this).map_value()))
        } else {
            SmallMapConstIteratorOpIndex::from_pair(&raw const (*this).array as *const pair<OpIndex, OpIndex>)
        }
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> SmallMapConstIteratorOpIndex {
        if Self::using_full_map(this) {
            SmallMapConstIteratorOpIndex::from_init(MapOpIndex::end_3((*this).map_value()))
        } else {
            SmallMapConstIteratorOpIndex::from_pair(
                (&raw const (*this).array as *const pair<OpIndex, OpIndex>).add((*this).size),
            )
        }
    }
}

impl SmallMapI32TopLevelLiveRange {
    #[inline]
    pub unsafe fn emplace_top_level_live_range(
        this: *mut Self,
        args: *const *mut TopLevelLiveRange,
        args_2: *mut i32,
    ) -> pair<SmallMapIteratorTopLevelLiveRangeI32, bool> {
        let compare = rt::room!(equal_to<*mut TopLevelLiveRange>);
        if Self::using_full_map(this) {
            let ret_ = MapI32TopLevelLiveRange::emplace::<
                *const *mut TopLevelLiveRange,
                *mut i32,
                *const *mut TopLevelLiveRange,
                *mut i32,
                (),
                (),
            >((*this).map_value() as *mut MapI32TopLevelLiveRange, args, args_2);
            return make_pair(SmallMapIteratorTopLevelLiveRangeI32::with_init_init(ret_.first), ret_.second);
        }
        let mut x = pair::with_u1(*args, *args_2);
        for i in 0..(*this).size {
            if compare.call_ptr((*((*this).array() as *mut pair<*mut TopLevelLiveRange, i32>).add(i)).first, x.first) {
                return make_pair(
                    SmallMapIteratorTopLevelLiveRangeI32::with_init(
                        ((*this).array() as *mut pair<*mut TopLevelLiveRange, i32>).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapI32TopLevelLiveRange::emplace_top_level_live_range(
                (*this).map_value() as *mut MapI32TopLevelLiveRange,
                &raw mut x,
            );
            return make_pair(SmallMapIteratorTopLevelLiveRangeI32::with_init_init(ret_.first), ret_.second);
        }
        // DCHECK(size < ARRAY_SIZE);
        rt::new_at(((*this).array() as *mut pair<*mut TopLevelLiveRange, i32>).add((*this).size), x);
        make_pair(
            SmallMapIteratorTopLevelLiveRangeI32::with_init(
                ((*this).array() as *mut pair<*mut TopLevelLiveRange, i32>).add({
                    let v = (*this).size;
                    (*this).size = v.wrapping_add(1);
                    v
                }),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> SmallMapConstIteratorTopLevelLiveRange {
        if Self::using_full_map(this) {
            SmallMapConstIteratorTopLevelLiveRange::from_init(MapI32TopLevelLiveRange::begin(
                (*this).map_value() as *const MapI32TopLevelLiveRange
            ))
        } else {
            SmallMapConstIteratorTopLevelLiveRange::from_pair(
                (*this).array() as *const pair<*mut TopLevelLiveRange, i32>
            )
        }
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> SmallMapConstIteratorTopLevelLiveRange {
        if Self::using_full_map(this) {
            SmallMapConstIteratorTopLevelLiveRange::from_init(MapI32TopLevelLiveRange::end(
                (*this).map_value() as *const MapI32TopLevelLiveRange
            ))
        } else {
            SmallMapConstIteratorTopLevelLiveRange::from_pair(
                ((*this).array() as *const pair<*mut TopLevelLiveRange, i32>).add((*this).size),
            )
        }
    }
}

impl SmallMapComputeStateFromManyPredecessorsVote {
    /// Invalidates iterators.
    #[inline]
    pub unsafe fn try_emplace(
        this: *mut Self,
        key: *const *mut TopLevelLiveRange,
        args: *mut i32,
    ) -> pair<SmallMapIteratorTopLevelLiveRange, bool> {
        let compare = rt::room!(equal_to<*mut TopLevelLiveRange>);
        if Self::using_full_map(this) {
            let ret_ = MapPairZoneAllocator::<
                *mut TopLevelLiveRange,
                ComputeStateFromManyPredecessorsVote,
                TopLevelLiveRangeComparator,
                TreeNodeComputeStateFromManyPredecessorsVote,
            >::try_emplace::<i32, (), ()>(
                (*this).map_value()
                    as *mut MapPairZoneAllocator<
                        *mut TopLevelLiveRange,
                        ComputeStateFromManyPredecessorsVote,
                        TopLevelLiveRangeComparator,
                        TreeNodeComputeStateFromManyPredecessorsVote,
                    >,
                key,
                args,
            );
            return make_pair(SmallMapIteratorTopLevelLiveRange::with_init_init(ret_.first), ret_.second);
        }
        for i in 0..(*this).size {
            if compare.call_ptr(
                (*(&raw mut (*this).array as *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>)
                    .add(i))
                .first,
                *key,
            ) {
                return make_pair(
                    SmallMapIteratorTopLevelLiveRange::with_init(
                        (&raw mut (*this).array
                            as *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>)
                            .add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size == 16 {
            Self::convert_to_real_map(this); // Invalidates all iterators!
            let ret_ = MapPairZoneAllocator::<
                *mut TopLevelLiveRange,
                ComputeStateFromManyPredecessorsVote,
                TopLevelLiveRangeComparator,
                TreeNodeComputeStateFromManyPredecessorsVote,
            >::try_emplace::<i32, (), ()>(
                (*this).map_value()
                    as *mut MapPairZoneAllocator<
                        *mut TopLevelLiveRange,
                        ComputeStateFromManyPredecessorsVote,
                        TopLevelLiveRangeComparator,
                        TreeNodeComputeStateFromManyPredecessorsVote,
                    >,
                key,
                args,
            );
            return make_pair(SmallMapIteratorTopLevelLiveRange::with_init_init(ret_.first), ret_.second);
        }
        // DCHECK(size < ARRAY_SIZE);
        pair::construct_with_u1::<_, 0>(
            (&raw mut (*this).array as *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>)
                .add((*this).size),
            *key,
            *args,
        );
        let v = (*this).size;
        (*this).size = v.wrapping_add(1);
        make_pair(
            SmallMapIteratorTopLevelLiveRange::with_init(
                (&raw mut (*this).array as *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>)
                    .add(v),
            ),
            true,
        )
    }
}

impl SmallMapCalendar {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::using_full_map(this) {
            MapCalendar::destroy_calendar((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                PairStringBasicStringCalendar::destroy_calendar(
                    (&raw mut (*this).array as *mut PairStringBasicStringCalendar).add(i),
                );
                i += 1;
            }
        }
        (*this).size = 0;
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::object!(temp = ConvertToRealMapStorageCalendar::construct());
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut PairStringBasicStringCalendar).add(i),
                PairStringBasicStringCalendar::new_move_string_pair(
                    (&raw mut (*this).array as *mut PairStringBasicStringCalendar).add(i),
                ),
            );
            PairStringBasicStringCalendar::destroy_calendar(
                (&raw mut (*this).array as *mut PairStringBasicStringCalendar).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..9usize {
            MapCalendar::insert::<
                __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>,
                UniquePtrStringValueTypeCalendar,
                LazySynthThreeWayComparatorCalendar,
            >((*this).map_value(), (&raw mut (*temp).array as *mut PairStringBasicStringCalendar).add(i));
            PairStringBasicStringCalendar::destroy_calendar(
                (&raw mut (*temp).array as *mut PairStringBasicStringCalendar).add(i),
            );
        }
    }
}

impl SmallMapDateTimePatternGenerator {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::using_full_map(this) {
            MapDateTimePatternGenerator::destroy_date_time_pattern_generator((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                PairStringBasicStringDateTimePatternGenerator::destroy_date_time_pattern_generator(
                    (&raw mut (*this).array as *mut PairStringBasicStringDateTimePatternGenerator).add(i),
                );
                i += 1;
            }
        }
        (*this).size = 0;
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::object!(temp = ConvertToRealMapStorageDateTimePatternGenerator::construct());
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut PairStringBasicStringDateTimePatternGenerator).add(i),
                PairStringBasicStringDateTimePatternGenerator::new_move_string_pair(
                    (&raw mut (*this).array as *mut PairStringBasicStringDateTimePatternGenerator).add(i),
                ),
            );
            PairStringBasicStringDateTimePatternGenerator::destroy_date_time_pattern_generator(
                (&raw mut (*this).array as *mut PairStringBasicStringDateTimePatternGenerator).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..9usize {
            MapDateTimePatternGenerator::insert::<
                __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
                UniquePtrStringValueTypeDateTimePatternGenerator,
                LazySynthThreeWayComparatorDateTimePatternGenerator,
            >(
                (*this).map_value(),
                (&raw mut (*temp).array as *mut PairStringBasicStringDateTimePatternGenerator).add(i),
            );
            PairStringBasicStringDateTimePatternGenerator::destroy_date_time_pattern_generator(
                (&raw mut (*temp).array as *mut PairStringBasicStringDateTimePatternGenerator).add(i),
            );
        }
    }
}

impl SmallMapSimpleDateFormat {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::using_full_map(this) {
            MapSimpleDateFormat::destroy_simple_date_format((*this).map_value());
        } else {
            let mut i: usize = 0;
            while i < (*this).size {
                PairStringBasicStringSimpleDateFormat::destroy_simple_date_format(
                    (&raw mut (*this).array as *mut PairStringBasicStringSimpleDateFormat).add(i),
                );
                i += 1;
            }
        }
        (*this).size = 0;
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::object!(temp = ConvertToRealMapStorageSimpleDateFormat::construct());
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut PairStringBasicStringSimpleDateFormat).add(i),
                PairStringBasicStringSimpleDateFormat::new_move_string_pair(
                    (&raw mut (*this).array as *mut PairStringBasicStringSimpleDateFormat).add(i),
                ),
            );
            PairStringBasicStringSimpleDateFormat::destroy_simple_date_format(
                (&raw mut (*this).array as *mut PairStringBasicStringSimpleDateFormat).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..9usize {
            MapSimpleDateFormat::insert::<
                __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
                UniquePtrStringValueTypeSimpleDateFormat,
                LazySynthThreeWayComparatorSimpleDateFormat,
            >(
                (*this).map_value(), (&raw mut (*temp).array as *mut PairStringBasicStringSimpleDateFormat).add(i)
            );
            PairStringBasicStringSimpleDateFormat::destroy_simple_date_format(
                (&raw mut (*temp).array as *mut PairStringBasicStringSimpleDateFormat).add(i),
            );
        }
    }
}

impl SmallMapHeadAndTailVoid {
    #[inline]
    pub unsafe fn erase_void(this: *mut Self, key: *const *mut rt::c_void) -> usize {
        let iter = Self::find(this, key);
        if SmallMapIteratorVoid::eq::<
            __tree_iterator<__value_type<*mut rt::c_void, HeadAndTail>, *mut TreeNodeHeadAndTailVoid>,
        >(&raw const iter, Self::end(this))
        {
            return 0;
        }
        Self::erase(this, &raw const iter);
        1
    }

    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        rt::local!(temp = ConvertToRealMapStorageVoid::construct());
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair<*mut rt::c_void, HeadAndTail>).add(i),
                *(&raw mut (*this).array as *mut pair<*mut rt::c_void, HeadAndTail>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..16usize {
            MapHeadAndTailVoid::insert::<
                TreeNodeHeadAndTailVoid,
                unique_ptr_2<TreeNodeHeadAndTailVoid, __tree_node_destructor<allocator<TreeNodeHeadAndTailVoid>>>,
                (),
            >(
                (*this).map_value(), (&raw mut (*temp).array as *mut pair<*mut rt::c_void, HeadAndTail>).add(i)
            );
        }
    }
}

impl SmallMapHeadAndTailIsolate {
    #[inline(never)]
    pub unsafe fn convert_to_real_map(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |ARRAY_SIZE|
        // elements, only to move construct over them in the initial loop.
        let mut temp = ConvertToRealMapStorageIsolate::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair<*mut Isolate, HeadAndTail>).add(i),
                *(&raw mut (*this).array as *mut pair<*mut Isolate, HeadAndTail>).add(i),
            );
        }
        // Initialize the map.
        (*this).size = USING_FULL_MAP_SENTINEL;
        (*this).functor.call((*this).map_value());
        // Insert elements into it.
        for i in 0..4usize {
            MapHeadAndTailIsolate::insert::<
                TreeNodeHeadAndTailIsolate,
                unique_ptr_2<TreeNodeHeadAndTailIsolate, __tree_node_destructor<allocator<TreeNodeHeadAndTailIsolate>>>,
                (),
            >((*this).map_value(), (&raw mut temp.array as *mut pair<*mut Isolate, HeadAndTail>).add(i));
        }
    }
}
