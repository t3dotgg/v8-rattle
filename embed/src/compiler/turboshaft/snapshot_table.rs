// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h
// What libv8.so has in another form than src/compiler/turboshaft/snapshot_table.rs, or alone.

use super::*;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTable<Value, KeyData, T> {
    /// The initial value is independent of the snapshot mechanism. Creating a key
    /// with a certain initial value later has the same effect as creating the key
    /// before all modifications to the table.
    /// Keys have identity, and the data embedded in the key is mutable.
    #[inline]
    pub unsafe fn new_key_with_initial_value_2<const N: usize>(
        this: *mut Self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, T>
    where
        SplitBufferConstructTransaction<
            *mut T,
            RecyclingZoneAllocator<*mut T>,
            SplitBufferRecyclingZoneAllocator<*mut T>,
        >: rt::Destroy,
        unique_ptr_2<*mut T, __allocator_destructor<RecyclingZoneAllocator<T>>, T>: rt::Destroy,
        RecyclingZoneAllocator<T>: Allocate<T>,
        T: New<Value, KeyData>,
    {
        SnapshotTableKey::with_entry(DequeRecyclingZoneAllocator::<T>::emplace_back_snapshot_table_entry::<N>(
            &raw mut (*this).table.base,
            &mut <T as New<Value, KeyData>>::new(initial_value, data),
        ))
    }

    #[inline]
    pub unsafe fn new_key_with_initial_value<const N: usize>(
        this: *mut Self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, T>
    where
        SplitBufferConstructTransaction<
            *mut T,
            RecyclingZoneAllocator<*mut T>,
            SplitBufferRecyclingZoneAllocator<*mut T>,
        >: rt::Destroy,
        unique_ptr_2<*mut T, __allocator_destructor<RecyclingZoneAllocator<T>>, T>: rt::Destroy,
        RecyclingZoneAllocator<T>: Allocate<T>,
        T: New<Value, KeyData>,
    {
        SnapshotTableKey::with_entry(DequeRecyclingZoneAllocator::<T>::emplace_back_snapshot_table_entry_2::<N>(
            &raw mut (*this).table.base,
            &mut <T as New<Value, KeyData>>::new(initial_value, data),
        ))
    }
}
