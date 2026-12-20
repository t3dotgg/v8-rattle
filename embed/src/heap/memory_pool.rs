// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc, src/heap/memory-pool.h
// What libv8.so has in another form than src/heap/memory_pool.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;
use crate::src::base::growing_circular_queue::Allocate;

impl<PoolEntry: Copy> PoolImpl<PoolEntry> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        *mut PoolEntry: DestroyAt<(), 0>,
        raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>: POf,
    {
        Mutex::destroy(&raw mut (*this).mutex);
        vector::<PoolEntry, allocator<PoolEntry>>::destroy_2(&raw mut (*this).shared_pool);
        flat_hash_map::<
            *mut Isolate,
            vector<PoolEntry, allocator<PoolEntry>>,
            HashEqHash<*mut Isolate>,
            HashEqEq<*mut Isolate>,
            allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
            raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
        >::destroy_2(&raw mut (*this).local_pools);
    }

    pub unsafe fn tear_down(this: *mut Self)
    where
        *mut PoolEntry: DestroyAt<(), 0>,
    {
        // Destroy the entry for the "nullptr-isolate".
        raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_mutrtcvoid(
            &raw mut (*this).local_pools.base.base,
            &ptr::null_mut::<rt::c_void>(),
        );
        vector::<PoolEntry, allocator<PoolEntry>>::clear_2(&raw mut (*this).shared_pool);
    }

    pub unsafe fn put_local(this: *mut Self, isolate: *mut Isolate, entry: *mut PoolEntry)
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        allocator<PoolEntry>: Allocate<PoolEntry>,
        *mut PoolEntry: DestroyAt<(), 0>,
        PoolEntry: Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>,
        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>: Value,
    {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        vector::<PoolEntry, allocator<PoolEntry>>::emplace_back_with_arg_3::<*mut PoolEntry>(
            raw_hash_map::index_flat_hash_map_policy_2::<
                _,
                vector<PoolEntry, allocator<PoolEntry>>,
                raw_hash_set_iterator<
                    FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                    map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                >,
                (),
            >(&raw mut (*this).local_pools.base, &raw const isolate),
            entry,
        );
    }

    pub unsafe fn get(
        ret: *mut optional_2<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>,
        this: *mut Self,
        isolate: *mut Isolate,
    ) where
        PoolEntry: rt::Destroy + Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut PoolEntry: DestroyAt<(), 0>,
    {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Try to get a page from the page pool for the given isolate first.
        let mut it = raw_hash_set_2::find_mut::<
            _,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            *mut Isolate,
            pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            FlatHashMapPolicyBase,
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
        if eq_2(
            &raw const it,
            &raw_hash_set_2::end_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            ),
        ) {
            // Pages in this pool will be flushed soon. Take them first.
            if !vector::empty(&raw const (*this).shared_pool) {
                rt::object!(
                    PoolEntry,
                    shared_entry = <PoolEntry as Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(
                        vector::back_mut(&raw mut (*this).shared_pool)
                    )
                );
                vector::<PoolEntry, allocator<PoolEntry>>::pop_back_2(&raw mut (*this).shared_pool);
                optional_2::<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>::construct_from_value(ret, shared_entry);
                return;
            }
            // Otherwise steal from some other isolate's local pool.
            it = raw_hash_set_2::begin_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            );
        }
        if ne(
            &raw const it,
            &raw_hash_set_2::end_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            ),
        ) {
            let entries = &raw mut (*raw_hash_set_iterator::arrow(&raw const it)).second;
            rt::object!(
                PoolEntry,
                local_entry = <PoolEntry as Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(
                    vector::back_mut(entries)
                )
            );
            vector::<PoolEntry, allocator<PoolEntry>>::pop_back_2(entries);
            if vector::empty(entries) {
                raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_raw_hash_set_iterator_2(&raw mut (*this).local_pools.base.base, it);
            }
            optional_2::<PoolEntry, __optional_move_base<PoolEntry, __optional_destruct_base<PoolEntry>>>::construct_from_value(ret, local_entry);
            return;
        }
        *ret = optional_2::from_nullopt_t(NULLOPT);
    }

    pub unsafe fn move_local_to_shared(this: *mut Self, isolate: *mut Isolate) -> bool
    where
        VectorConstructTransaction<PoolEntry, allocator<PoolEntry>, vector<PoolEntry, allocator<PoolEntry>>>:
            rt::Destroy,
        SplitBufferConstructTransaction<PoolEntry, allocator<PoolEntry>, __split_buffer<PoolEntry>>: rt::Destroy,
        __split_buffer<PoolEntry>: rt::Destroy,
        PoolEntry:
            Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()> + OpAssign<*mut PoolEntry, (), (), ()>,
        allocator<PoolEntry>: Allocate<PoolEntry>,
        *mut PoolEntry: DestroyAt<(), 0>,
    {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let it = raw_hash_set_2::find_mut::<
            _,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            *mut Isolate,
            pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            FlatHashMapPolicyBase,
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
        if ne(
            &raw const it,
            &raw_hash_set_2::end_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            ),
        ) {
            vector::<PoolEntry, allocator<PoolEntry>>::insert_copy_with_last_wrap_iter_4(
                &raw mut (*this).shared_pool,
                __wrap_iter::from_ptr(vector::end_mut(&raw mut (*this).shared_pool)),
                make_move_iterator(vector::begin_mut(&raw mut (*raw_hash_set_iterator::arrow(&raw const it)).second)),
                make_move_iterator(vector::end_mut(&raw mut (*raw_hash_set_iterator::arrow(&raw const it)).second)),
            );
            raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::erase_raw_hash_set_iterator_2(&raw mut (*this).local_pools.base.base, it);
        }
        !vector::empty(&raw const (*this).shared_pool)
    }

    pub unsafe fn release_shared(this: *mut Self)
    where
        *mut PoolEntry: DestroyAt<(), 0>,
    {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        vector::<PoolEntry, allocator<PoolEntry>>::clear_2(&raw mut (*this).shared_pool);
    }

    pub unsafe fn release_local_with_isolate(this: *mut Self, isolate: *mut Isolate)
    where
        *mut PoolEntry: DestroyAt<(), 0>,
    {
        let _page_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        raw_hash_set_2::erase::<
            _,
            map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            *mut Isolate,
            pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            FlatHashMapPolicyBase,
            HashEqHash<*mut Isolate>,
        >(&raw mut (*this).local_pools.base.base, &raw const isolate);
    }

    pub unsafe fn release_up_to(this: *mut Self, release_epoch: usize) -> PoolReleaseStats
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        flat_hash_map<
            *mut Isolate,
            vector<PoolEntry, allocator<PoolEntry>>,
            HashEqHash<*mut Isolate>,
            HashEqEq<*mut Isolate>,
            allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
            raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
        >: rt::Destroy,
        vector<PoolEntry, allocator<PoolEntry>>: rt::Destroy,
        PoolEntry: Epoch
            + Ctor<*mut PoolEntry, 0, (), (), (), (), (), (), (), (), (), ()>
            + OpAssign<*mut PoolEntry, (), (), ()>,
        allocator<PoolEntry>: Allocate<PoolEntry>,
        *mut PoolEntry: DestroyAt<(), 0>,
        __wrap_iter<*mut PoolEntry>: RemoveIf<*mut PoolEntry>,
        FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>: Value,
        raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>: POf,
    {
        rt::scoped!(vector<PoolEntry, allocator<PoolEntry>>, entries_to_free = vector::<PoolEntry, allocator<PoolEntry>>::new());
        let mut pool_emptied = false;
        let collect_entries = {
            let entries_to_free = &raw mut entries_to_free;
            move |entry: *mut PoolEntry| -> bool {
                if <PoolEntry as Epoch>::epoch(entry) <= release_epoch {
                    vector::<PoolEntry, allocator<PoolEntry>>::push_back_move_2(entries_to_free, entry);
                    return true;
                }
                false
            }
        };
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            // Release shared pages of isolates that were recently torn down.
            erase_if(&raw mut (*this).shared_pool, collect_entries);
            // Release pooled pages of local pools.
            rt::scoped!(
                flat_hash_map<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                >,
                non_empty_local_pools = flat_hash_map::<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                >::new()
            );
            let mut begin = raw_hash_set_2::begin_mut::<
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
            >(&raw mut (*this).local_pools.base.base);
            let end = raw_hash_set_2::end_mut::<map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>(
                &raw mut (*this).local_pools.base.base,
            );
            while ne(&raw const begin, &raw const end) {
                let parts = raw_hash_set_iterator::deref::<
                    *mut pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                >(&raw const begin);
                let isolate = &raw const (*parts).first;
                let entries = &raw mut (*parts).second;
                erase_if(entries, collect_entries);
                if !vector::empty(entries) {
                    raw_hash_set_2::<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>::emplace::<
                        *const *mut Isolate,
                        vector<PoolEntry, allocator<PoolEntry>>,
                        *const *mut Isolate,
                        vector<PoolEntry, allocator<PoolEntry>>,
                        (),
                    >(&raw mut non_empty_local_pools.base.base, isolate, entries);
                }
                raw_hash_set_iterator::inc(&raw mut begin);
            }
            swap_mut_4::<
                flat_hash_map<
                    *mut Isolate,
                    vector<PoolEntry, allocator<PoolEntry>>,
                    HashEqHash<*mut Isolate>,
                    HashEqEq<*mut Isolate>,
                    allocator<pair<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                    raw_hash_set_2<FlatHashMapPolicy<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>>,
                >,
                map_slot_type<*mut Isolate, vector<PoolEntry, allocator<PoolEntry>>>,
                false,
                HashEqHash<*mut Isolate>,
                HashEqEq<*mut Isolate>,
            >(&raw mut (*this).local_pools, &raw mut non_empty_local_pools);
            if raw_hash_set_2::empty(&raw const (*this).local_pools.base.base)
                && vector::empty(&raw const (*this).shared_pool)
            {
                pool_emptied = true;
            }
        }
        // Entries will be freed automatically here.
        PoolReleaseStats { removed_entries: vector::size(&raw const entries_to_free), pool_emptied }
    }
}

unsafe extern "C" fn release_pooled_chunks_task_vtable_destroy(p0: *mut Task) {
    ReleasePooledChunksTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task)) as *mut ReleasePooledChunksTask
    )
}

unsafe extern "C" fn release_pooled_chunks_task_vtable_delete(p0: *mut Task) {
    ReleasePooledChunksTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task)) as *mut ReleasePooledChunksTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn release_pooled_chunks_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static RELEASE_POOLED_CHUNKS_TASK_VTABLE: rt::Const<(
    rt::VTable<ReleasePooledChunksTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ReleasePooledChunksTaskVtable {
            destroy: ReleasePooledChunksTask::destroy,
            delete: |p0| unsafe {
                ReleasePooledChunksTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: ReleasePooledChunksTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ReleasePooledChunksTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: release_pooled_chunks_task_vtable_destroy,
            delete: release_pooled_chunks_task_vtable_delete,
            run: release_pooled_chunks_task_vtable_run,
        },
    },
));
