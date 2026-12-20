// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::lib::initializer_list::InitializerListSnapshotTableSnapshot;
use crate::lib::iterator::{ne_ptr, reverse_iterator};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::v8_fatal;
use crate::src::base::vector::{
    ConstVector, Vector, VectorSnapshotTableSnapshotConst, vector_of_initializer_list, vector_of_with_size,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyClosure, ChangeTrackingSnapshotTableTestBodyTable,
    SnapshotTableEntryNoKeyData, SnapshotTableKeyDataBool, SnapshotTableKeyKeyDataBool, SnapshotTableKeyNoKeyData,
    SnapshotTableLogEntryKeyDataBool, SnapshotTableLogEntryNoKeyData, SnapshotTableNoKeyData, SnapshotTableSnapshot,
    SnapshotTableTestBodyData,
};
use crate::src::copies::base::logging::cmp_le_impl_usize;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVectorBool};
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestChangeCallbackTestTestBodyClosure, SnapshotTableTestChangeCallbackTestTestBodyClosure_3,
    SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure,
    SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure_2, TestBodyKeyData, TestBodyTable,
};

impl SnapshotTableSnapshot<i32> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.data == other.data }
}

impl SnapshotTableKeyDataBool {
    #[inline]
    pub unsafe fn start_new_snapshot_with_change_callback_test_body_closure(
        this: *mut Self,
        predecessors: VectorSnapshotTableSnapshotConst,
        merge_fun: *const SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure,
        change_callback: *const ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyClosure,
    ) {
        Self::start_new_snapshot::<ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyClosure>(
            this,
            predecessors,
            change_callback,
        );
        Self::merge_predecessors_bool(this, predecessors, merge_fun, change_callback);
    }

    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn set_bool(this: *mut Self, key: SnapshotTableKeyKeyDataBool, new_value: bool) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntryKeyDataBool>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntryKeyDataBool {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }

    pub unsafe fn merge_predecessors_bool(
        this: *mut Self,
        predecessors: VectorSnapshotTableSnapshotConst,
        merge_fun: *const SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure,
        change_callback: *const ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyClosure,
    ) {
        let _cmp = cmp_le_impl_usize(predecessors.size(), u32::MAX);
        rt::check!(_cmp, v8_fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
                let range = reversed::<
                    Vector<SnapshotTableLogEntryKeyDataBool>,
                    reverse_iterator<*mut SnapshotTableLogEntryKeyDataBool>,
                    Vector<SnapshotTableLogEntryKeyDataBool>,
                >(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_ptr::<SnapshotTableLogEntryKeyDataBool>(begin, end) {
                    let entry = begin.deref() as *const SnapshotTableLogEntryKeyDataBool;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTableLogEntryKeyDataBool>::inc_3(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVectorBool::begin(&raw mut (*this).merging_entries),
            ZoneVectorBool::end(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyKeyDataBool::with_entry(entry);
            let value = SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure::call(
                merge_fun,
                key,
                vector_of_with_size::<*const bool, ConstVector<bool>>(
                    ZoneVector::<bool>::index(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            ) != 0;
            let old_value = (*entry).value;
            if Self::set_bool(this, key, value) {
                ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyClosure::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }
}

impl SnapshotTableNoKeyData {
    #[inline]
    pub unsafe fn set_i32(this: *mut Self, key: SnapshotTableKeyNoKeyData, new_value: i32) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntryNoKeyData>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntryNoKeyData {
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
        merge_fun: *const SnapshotTableTestChangeCallbackTestTestBodyClosure_3,
        change_callback: *const SnapshotTableTestChangeCallbackTestTestBodyClosure,
    ) {
        let _cmp = cmp_le_impl_usize(predecessors.size(), u32::MAX);
        rt::check!(_cmp, v8_fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
                let range = reversed::<
                    Vector<SnapshotTableLogEntryNoKeyData>,
                    reverse_iterator<*mut SnapshotTableLogEntryNoKeyData>,
                    Vector<SnapshotTableLogEntryNoKeyData>,
                >(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_ptr::<SnapshotTableLogEntryNoKeyData>(begin, end) {
                    let entry = begin.deref() as *const SnapshotTableLogEntryNoKeyData;
                    Self::record_merge_value_2(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTableLogEntryNoKeyData>::inc_3(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<i32>>::begin(&raw mut (*this).merging_entries),
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<i32>>::end(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyNoKeyData::with_entry(entry);
            let value = SnapshotTableTestChangeCallbackTestTestBodyClosure_3::call(
                merge_fun,
                key,
                vector_of_with_size::<*const i32, ConstVector<i32>>(
                    ZoneVector::<i32>::index(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::set_i32(this, key, value) {
                SnapshotTableTestChangeCallbackTestTestBodyClosure::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }
}

impl rt::Destroy for SnapshotTableTestBodyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTableTestBodyData) { SnapshotTableTestBodyData::destroy::<32, 32>(this) }
}

impl rt::Destroy for SnapshotTableNoKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotTableNoKeyData) { SnapshotTableNoKeyData::destroy::<42, 42>(this) }
}

impl ChangeTrackingSnapshotTableTestBodyTable {
    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun_test_body_closure(
        this: *mut Self,
        predecessors: VectorSnapshotTableSnapshotConst,
        merge_fun: *const SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure,
    ) {
        SnapshotTableKeyDataBool::start_new_snapshot_with_change_callback_test_body_closure(
            this as *mut SnapshotTableKeyDataBool,
            predecessors,
            merge_fun,
            &ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyClosure {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_with_merge_fun(
        this: *mut Self,
        predecessors: InitializerListSnapshotTableSnapshot,
        merge_fun: *const SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure,
    ) {
        Self::start_new_snapshot_with_merge_fun_test_body_closure(
            this,
            vector_of_initializer_list::<SnapshotTableSnapshot<bool, TestBodyKeyData>>(predecessors),
            merge_fun,
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_with_merge_fun_2(
        this: *mut Self,
        predecessors: InitializerListSnapshotTableSnapshot,
        merge_fun: *const SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure_2,
    ) {
        Self::start_new_snapshot_with_merge_fun::<SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure_2>(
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
    ) -> SnapshotTableKeyKeyDataBool {
        let key = SnapshotTableKeyDataBool::new_key_with_initial_value_2::<32>(
            this as *mut SnapshotTableKeyDataBool,
            data,
            initial_value,
        );
        TestBodyTable::on_new_key(
            this as *mut TestBodyTable,
            key,
            *SnapshotTableKeyDataBool::get_2(this as *const SnapshotTableKeyDataBool, key),
        );
        key
    }
}
