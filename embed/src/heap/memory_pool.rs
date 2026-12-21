// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc, src/heap/memory-pool.h
// What libv8.so has in another form than src/heap/memory_pool.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, PlatformVtable};
use crate::lib::memory::Allocate;

impl<PoolEntry: Copy> PoolImpl<PoolEntry> {
    pub unsafe fn put_local(&self, isolate: Ptr<Isolate>, entry: Ptr<PoolEntry>)
    where
        __split_buffer<PoolEntry>: rt::Destroy,
        FlatHashMapPolicy<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>: Value,
        Ptr<PoolEntry>: ConstructAtChunkSourceChunk<Ptr<PoolEntry>, PoolEntry, 0, 0, false> + DestroyAt<()>,
        allocator<PoolEntry>: Allocate<PoolEntry>,
    {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.local_pools.index_flat_hash_map_policy::<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>, Ptr<Isolate>, raw_hash_set_iterator<FlatHashMapPolicy<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>, map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>>(isolate.p()).emplace_back_with_arg_2::<PoolEntry, PoolEntry>(entry);
    }

    pub unsafe fn move_local_to_shared(&self, isolate: Ptr<Isolate>) -> bool
    where
        VectorConstructTransaction<PoolEntry, allocator<PoolEntry>, vector<PoolEntry, allocator<PoolEntry>>>:
            rt::Destroy,
        SplitBufferConstructTransaction<PoolEntry, allocator<PoolEntry>, __split_buffer<PoolEntry>>: rt::Destroy,
        __split_buffer<PoolEntry>: rt::Destroy,
        Ptr<PoolEntry>: ConstructAtChunkSourceChunk<Ptr<PoolEntry>, PoolEntry, 0, 0, false> + DestroyAt<()>,
        __move_backward_impl: CallWithFirstString<PoolEntry, Ptr<PoolEntry>>,
        __copy_impl: CallWithFirst<move_iterator<__wrap_iter<Ptr<PoolEntry>>>, PoolEntry, Ptr<PoolEntry>>,
        allocator<PoolEntry>: Allocate<PoolEntry>,
    {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.local_pools.find_mut::<Ptr<Isolate>, map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>, HashEqHash<Ptr<Isolate>>>(isolate.p());
        if ne_2(
            it.p(),
            Ptr::to(
                &mut self.local_pools.end_mut::<map_slot_type<Ptr<Isolate>, vector<PoolEntry, allocator<PoolEntry>>>>(),
            ),
        ) {
            self.shared_pool.insert_copy_with_last_move_iterator(
                __wrap_iter::from_ptr(self.shared_pool.end_mut()),
                make_move_iterator(it.second.begin_mut()),
                make_move_iterator(it.second.end_mut()),
            );
            self.local_pools.erase_raw_hash_set_iterator_2(it);
        }
        !self.shared_pool.empty()
    }
}

unsafe extern "C" fn release_pooled_chunks_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(ReleasePooledChunksTask, base.base_task))
        .cast::<ReleasePooledChunksTask>()
        .destroy()
}

unsafe extern "C" fn release_pooled_chunks_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(ReleasePooledChunksTask, base.base_task))
        .cast::<ReleasePooledChunksTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn release_pooled_chunks_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static RELEASE_POOLED_CHUNKS_TASK_VTABLE: rt::Const<(
    rt::VTable<ReleasePooledChunksTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ReleasePooledChunksTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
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

unsafe extern "C" fn prepare_pages_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(PreparePagesTask, base.base_task)).cast::<PreparePagesTask>().destroy()
}

unsafe extern "C" fn prepare_pages_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(PreparePagesTask, base.base_task)).cast::<PreparePagesTask>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(PreparePagesTask, base.base_task)).cast::<rt::c_void>());
}

unsafe extern "C" fn prepare_pages_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static PREPARE_PAGES_TASK_VTABLE: rt::Const<(rt::VTable<PreparePagesTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: PreparePagesTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
                run_internal: |p0| unsafe { (*p0).run_internal() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(PreparePagesTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: prepare_pages_task_vtable_destroy,
                delete: prepare_pages_task_vtable_delete,
                run: prepare_pages_task_vtable_run,
            },
        },
    ));

impl MemoryPool {
    /// Lets a worker thread add fresh pages until the pool has `count` of them, or
    /// as many as are worth the memory. The first access to memory is expensive:
    /// the system has to find pages and to clear them, 2 MB at once if they are
    /// huge. A heap that grows takes most of its pages during the atomic pause,
    /// for objects that get promoted, and there all threads would wait for that.
    /// Pages that nobody needs are released like all others in the pool.
    pub unsafe fn prepare_pages(&self, mut count: usize) {
        count = count.min(MAX_PREPARED_PAGES);
        // Without a timeout nobody would release what isn't needed.
        if self.config.single_threaded
            || self.config.timeout_in_sec == 0
            || AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.task_disabled, MEMORY_ORDER_SEQ_CST)
        {
            return;
        }
        if self.page_pool.size() >= count {
            return;
        }
        // With one or two processors the main thread would have to wait.
        let object = V8::get_current_platform();
        if ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw()) < 2 {
            return;
        }
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &self.is_preparing,
            true,
            MEMORY_ORDER_RELAXED,
        ) {
            return;
        }
        V8::get_current_platform().post_task_on_worker_thread(
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_prepare_pages_task(Ptr::to(
                &mut rt::scoped(make_unique_prepare_pages_task(self.p(), count)).0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_635_VALUE.p() }),
        );
    }
}

impl MemoryPool {
    /// The part of prepare_pages() on the worker thread.
    pub unsafe fn add_prepared_pages(&self, count: usize) {
        let size = NormalPage::PAGE_SIZE as usize;
        let page_allocator = self.isolate_group.page_allocator();
        let commit_page_size: usize =
            ((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(page_allocator.raw());
        // Others may take pages in the meantime, so the number of rounds is limited.
        let mut i: usize = 0;
        while i < count && self.page_pool.size() < count {
            {
                rt::object!(
                    reservation = VirtualMemory::construct_with_page_allocator(
                        page_allocator,
                        size,
                        PageAllocatorAllocationHint::new(),
                        MemoryChunk::get_alignment_for_allocation() as usize,
                        PageAllocatorPermission::ReadWrite
                    )
                );
                if !reservation.is_reserved() {
                    break;
                }
                let start = reservation.address();
                // See MemoryAllocator::allocate_aligned_memory() for the last chunk of the
                // address space and for the call of madvise().
                if start.wrapping_add(size) == 0 {
                    break;
                }
                madvise(Ptr::new(start as *mut rt::c_void).raw(), size, 17);
                let mut offset: usize = 0;
                while offset < size {
                    rt::store_volatile(Ptr::new(start.wrapping_add(offset) as *mut u8), 0u8);
                    offset = offset.wrapping_add(commit_page_size);
                }
                rt::object!(t = VirtualMemory::construct_move(reservation));
                rt::object!(t_2 = PooledPage::construct(Ptr::null(), t, self.current_epoch.load(MEMORY_ORDER_RELAXED)));
                self.page_pool.put_shared(t_2);
            }
            i += 1;
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_preparing, false, MEMORY_ORDER_RELAXED);
        self.post_delayed_release_task_if_needed(Ptr::null());
    }
}
