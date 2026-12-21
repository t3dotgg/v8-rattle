// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use std::marker::PhantomData;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::ne;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::check_le_2;
use crate::src::base::vector::{Vector, vector_of_initializer_list, vector_of_with_size};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, LogEntry, LogEntryBool, NoKeyData, SnapshotTable, SnapshotTableBool,
    SnapshotTableEntryNoKeyData, SnapshotTableI32, SnapshotTableKey, SnapshotTableKeyBool, SnapshotTableSnapshot,
};
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{TestBodyKeyData, TestBodyTable};
use rt::{Place as _, Ptr, Text as _};

impl SnapshotTableSnapshot<i32> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.data == other.data }
}

impl SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_i32(
        &self,
        predecessors: initializer_list<SnapshotTableSnapshot<i32>>,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        self.start_new_snapshot(vector_of_initializer_list(predecessors), change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_closure_i32(
        &self,
        predecessors: initializer_list<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, Vector<i32>) -> i32 + Copy,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        self.start_new_snapshot_closure(vector_of_initializer_list(predecessors), merge_fun, change_callback);
    }

    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn set(
        &self,
        key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
        new_value: i32,
    ) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value == new_value {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntry::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }

    pub unsafe fn merge_predecessors_i32(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, Vector<i32>) -> i32 + Copy,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = SnapshotTableKey::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::with_entry(entry);
            let value: i32 = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = entry.value;
            if self.set(key, value) {
                change_callback(key, old_value, entry.value);
            }
        }
    }
}

impl SnapshotTableBool {
    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKeyBool, new_value: bool) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value == new_value {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntryBool {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }

    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, Vector<bool>) -> i32 + Copy,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = SnapshotTableKeyBool::with_entry(entry);
            let value = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            ) != 0;
            let old_value = entry.value;
            if self.set(key, value) {
                change_callback(key, old_value, entry.value);
            }
        }
    }

    pub unsafe fn merge_predecessors_bool(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, Vector<bool>) -> bool + Copy,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = SnapshotTableKeyBool::with_entry(entry);
            let value: bool = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = entry.value;
            if self.set(key, value) {
                change_callback(key, old_value, entry.value);
            }
        }
    }
}

impl rt::Destroy for SnapshotTableI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTableI32) { SnapshotTableI32::destroy::<32, 32>(&*this) }
}

impl rt::Destroy for SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>) {
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::destroy::<42, 42>(&*this)
    }
}

impl ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot(&self, predecessors: Vector<SnapshotTableSnapshot<bool, TestBodyKeyData>>) {
        SnapshotTableBool::start_new_snapshot(
            self,
            predecessors,
            move |key: SnapshotTableKeyBool, old_value: bool, new_value: bool| {
                self.p().cast::<TestBodyTable>().on_value_change(key, old_value, new_value);
            },
        );
    }

    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKeyBool, new_value: bool) {
        let old_value = *self.get(key);
        if SnapshotTableBool::set(self, key, new_value) {
            self.p().cast::<TestBodyTable>().on_value_change(key, old_value, *self.get(key));
        }
    }

    #[inline]
    pub unsafe fn new_key_test_body_table(&self, data: TestBodyKeyData, initial_value: bool) -> SnapshotTableKeyBool {
        let key = SnapshotTableBool::new_key_with_initial_value_2::<32>(self, data, initial_value);
        self.p().cast::<TestBodyTable>().on_new_key(key, *self.get(key));
        key
    }
}
