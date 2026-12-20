// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{ReverseIteratorLogEntry, ne, reverse_iterator};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::check_le_4;
use crate::src::base::vector::{ConstVector, Vector, VectorLogEntry, vector_of_initializer_list, vector_of_with_size};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTable, LogEntry, LogEntryBool, NoKeyData, SnapshotTable, SnapshotTableBool,
    SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableI32, SnapshotTableKey, SnapshotTableKeyBool,
    SnapshotTableSnapshot,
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
        Self::start_new_snapshot(
            this,
            vector_of_initializer_list::<SnapshotTableSnapshot<i32>>(predecessors),
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_closure_i32(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ConstVector<i32>) -> i32
        + Copy,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        Self::start_new_snapshot(this, predecessors, change_callback);
        Self::merge_predecessors_i32(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_closure_i32(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ConstVector<i32>) -> i32
        + Copy,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        Self::start_new_snapshot_closure_i32(
            this,
            vector_of_initializer_list::<SnapshotTableSnapshot<i32>>(predecessors),
            merge_fun,
            change_callback,
        );
    }

    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>,
        new_value: i32,
    ) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVectorLogEntry::push_back(
            &raw mut (*this).log,
            &mut LogEntry::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed::<VectorLogEntry, ReverseIteratorLogEntry, VectorLogEntry>(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne::<LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>(begin, end) {
                    let entry = begin.deref() as *const LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    ReverseIteratorLogEntry::inc(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<i32>>::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<i32>>::end_mut(&raw mut (*this).merging_entries),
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
            if Self::set(this, key, value) {
                change_callback(key, old_value, (*entry).value);
            }
        }
    }
}

impl SnapshotTableBool {
    #[inline]
    pub unsafe fn start_new_snapshot_closure(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> i32 + Copy,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        Self::start_new_snapshot(this, predecessors, change_callback);
        Self::merge_predecessors(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_closure_bool(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> bool + Copy,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        Self::start_new_snapshot(this, predecessors, change_callback);
        Self::merge_predecessors_bool(this, predecessors, merge_fun, change_callback);
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, key: SnapshotTableKeyBool, new_value: bool) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::<LogEntryBool>::push_back(
            &raw mut (*this).log,
            &mut LogEntryBool {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed::<Vector<LogEntryBool>, reverse_iterator<*mut LogEntryBool>, Vector<LogEntryBool>>(
                    log_entries,
                );
                let mut begin = range.begin();
                let end = range.end();
                while ne::<LogEntryBool>(begin, end) {
                    let entry = begin.deref() as *const LogEntryBool;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryBool>::inc(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut SnapshotTableEntry<bool, TestBodyKeyData>>::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::<*mut SnapshotTableEntry<bool, TestBodyKeyData>>::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyBool::with_entry(entry);
            let value = merge_fun(
                key,
                vector_of_with_size::<*const bool, ConstVector<bool>>(
                    ZoneVector::<bool>::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed::<Vector<LogEntryBool>, reverse_iterator<*mut LogEntryBool>, Vector<LogEntryBool>>(
                    log_entries,
                );
                let mut begin = range.begin();
                let end = range.end();
                while ne::<LogEntryBool>(begin, end) {
                    let entry = begin.deref() as *const LogEntryBool;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryBool>::inc(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut SnapshotTableEntry<bool, TestBodyKeyData>>::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::<*mut SnapshotTableEntry<bool, TestBodyKeyData>>::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyBool::with_entry(entry);
            let value: bool = merge_fun(
                key,
                vector_of_with_size::<*const bool, ConstVector<bool>>(
                    ZoneVector::<bool>::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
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
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::destroy::<42, 42>(this)
    }
}

impl ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
    ) {
        SnapshotTableBool::start_new_snapshot(
            this as *mut SnapshotTableBool,
            predecessors,
            move |key: SnapshotTableKeyBool, old_value: bool, new_value: bool| {
                TestBodyTable::on_value_change(this as *mut TestBodyTable, key, old_value, new_value);
            },
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> i32 + Copy,
    ) {
        SnapshotTableBool::start_new_snapshot_closure(
            this as *mut SnapshotTableBool,
            predecessors,
            merge_fun,
            move |key: SnapshotTableKeyBool, old_value: bool, new_value: bool| {
                TestBodyTable::on_value_change(this as *mut TestBodyTable, key, old_value, new_value);
            },
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun_test_body_table(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> bool + Copy,
    ) {
        SnapshotTableBool::start_new_snapshot_closure_bool(
            this as *mut SnapshotTableBool,
            predecessors,
            merge_fun,
            move |key: SnapshotTableKeyBool, old_value: bool, new_value: bool| {
                TestBodyTable::on_value_change(this as *mut TestBodyTable, key, old_value, new_value);
            },
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_with_merge_fun(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> i32 + Copy,
    ) {
        Self::start_new_snapshot_with_merge_fun(
            this,
            vector_of_initializer_list::<SnapshotTableSnapshot<bool, TestBodyKeyData>>(predecessors),
            merge_fun,
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_with_merge_fun_2(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> bool + Copy,
    ) {
        Self::start_new_snapshot_with_merge_fun_test_body_table(
            this,
            vector_of_initializer_list::<SnapshotTableSnapshot<bool, TestBodyKeyData>>(predecessors),
            merge_fun,
        );
    }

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
