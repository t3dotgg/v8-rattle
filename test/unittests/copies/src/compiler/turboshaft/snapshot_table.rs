// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use std::marker::PhantomData;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{ReverseIteratorLogEntry, ne_2, reverse_iterator};
use crate::src::base::iterator::reversed_ref;
use crate::src::base::logging::check_le_4;
use crate::src::base::vector::{ConstVector, vector_of_initializer_list, vector_of_with_size};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, LogEntry, LogEntryBool, NoKeyData, SnapshotTable, SnapshotTableBool,
    SnapshotTableEntryNoKeyData, SnapshotTableI32, SnapshotTableKey, SnapshotTableKeyBool, SnapshotTableSnapshot,
};
use crate::src::zone::zone_containers::{IntVector, ZoneVector, ZoneVectorLogEntry};
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{TestBodyKeyData, TestBodyTable};

impl SnapshotTableSnapshot<i32> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.data == other.data }
}

impl SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_i32(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<i32>>,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        Self::start_new_snapshot(this, vector_of_initializer_list(predecessors), change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_closure_i32(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ConstVector<i32>) -> i32
        + Copy,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        Self::start_new_snapshot_closure(this, vector_of_initializer_list(predecessors), merge_fun, change_callback);
    }

    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn set_i32(
        this: *mut Self,
        key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
        new_value: i32,
    ) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVectorLogEntry::push_back(
            &raw mut (*this).log,
            &mut LogEntry::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }

    pub unsafe fn merge_predecessors_i32(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ConstVector<i32>) -> i32
        + Copy,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    ReverseIteratorLogEntry::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKey::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::with_entry(entry);
            let value: i32 = merge_fun(
                key,
                vector_of_with_size::<*const i32, ConstVector<i32>>(
                    IntVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::set_i32(this, key, value) {
                change_callback(key, old_value, (*entry).value);
            }
        }
    }
}

impl SnapshotTableBool {
    #[inline]
    pub unsafe fn set(this: *mut Self, key: SnapshotTableKeyBool, new_value: bool) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntryBool { table_entry: key.entry, old_value: (*key.entry).value, new_value, _of: PhantomData },
        );
        (*key.entry).value = new_value;
        true
    }

    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> i32 + Copy,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntryBool;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryBool>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyBool::with_entry(entry);
            let value = merge_fun(
                key,
                vector_of_with_size::<*const bool, ConstVector<bool>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            ) != 0;
            let old_value = (*entry).value;
            if Self::set(this, key, value) {
                change_callback(key, old_value, (*entry).value);
            }
        }
    }

    pub unsafe fn merge_predecessors_bool(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> bool + Copy,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntryBool;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryBool>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyBool::with_entry(entry);
            let value: bool = merge_fun(
                key,
                vector_of_with_size::<*const bool, ConstVector<bool>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::set(this, key, value) {
                change_callback(key, old_value, (*entry).value);
            }
        }
    }
}

impl rt::Destroy for SnapshotTableI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTableI32) { SnapshotTableI32::destroy::<32, 32>(this) }
}

impl rt::Destroy for SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>) {
        SnapshotTable::destroy::<42, 42>(this)
    }
}

impl ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData> {
    #[inline]
    pub unsafe fn new_key_test_body_table(
        this: *mut Self,
        data: TestBodyKeyData,
        initial_value: bool,
    ) -> SnapshotTableKeyBool {
        let key =
            SnapshotTableBool::new_key_with_initial_value_2::<32>(this as *mut SnapshotTableBool, data, initial_value);
        TestBodyTable::on_new_key(
            this as *mut TestBodyTable,
            key,
            *SnapshotTableBool::get(this as *const SnapshotTableBool, key),
        );
        key
    }
}
