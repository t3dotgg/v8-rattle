// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/paged-spaces-inl.h, src/heap/paged-spaces.cc, src/heap/paged-spaces.h

use std::ptr;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::iterator::distance_2;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalCompactionSpace, OptionalMutexGuard};
use crate::lib::variant::{UnionPageIterator, __traits_2, variant_3};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_isize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::common::code_memory_access::{WritableFreeSpace, WritableJitPage};
use crate::src::common::globals::{AllocationSpace, CompactionSpaceKind, Executability, PtrComprCageBase};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::allocation_stats::AllocationStats;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FreeList, FreeListCategory, FreeMode};
use crate::src::heap::heap::{CompleteSweepingReason, Heap, OldGenerationExpansionNotificationOrigin};
use crate::src::heap::list::List;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{AllocatorPolicy, MainAllocator, PagedSpaceAllocatorPolicy};
use crate::src::heap::memory_allocator::{AllocationMode, MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::spaces::{
    ConstLargePageIterator, ConstPageIterator, ConstPageRange, ObjectIterator, Space, SpaceWithLinearArea,
};
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::utils::allocation::Malloced;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap::HeapState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectRange {
    pub page: Ptr<NormalPage>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectRangeIterator {
    pub cage_base: PtrComprCageBase,
    /// Current iteration point.
    pub cur_addr: usize,
    pub cur_size: u32,
    /// End iteration point.
    pub cur_end: usize,
}

impl HeapObjectRangeIterator {
    #[inline]
    pub unsafe fn eq(&self, other: Self) -> bool { self.cur_addr == other.cur_addr }

    #[inline]
    pub unsafe fn ne(&self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn deref(&self) -> TaggedHeapObject { HeapObject::from_address(self.cur_addr) }
}

impl HeapObjectRange {
    #[inline]
    pub unsafe fn new(page: Ptr<NormalPage>) -> Self { Self { page } }
}

/// Heap object iterator in paged spaces.
///
/// A PagedSpaceObjectIterator iterates objects from the bottom of the given
/// space to its top or from the bottom of the given page to its top.
///
/// If objects are allocated in the page during iteration the iterator may
/// or may not iterate over those objects.  The caller must create a new
/// iterator in order to be sure to visit these new objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceObjectIterator {
    pub base: ObjectIterator,
    pub cur: HeapObjectRangeIterator,
    pub end: HeapObjectRangeIterator,
    pub space: Ptr<PagedSpaceBase>,
    pub page_range: ConstPageRange,
    pub current_page: ConstPageIterator,
}

rt::derives!(PagedSpaceObjectIterator, base: ObjectIterator);

impl PagedSpaceObjectIterator {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectIterator::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceObjectIteratorVtable {
    pub destroy: unsafe fn(*mut PagedSpaceObjectIterator),
    pub delete: unsafe fn(*mut PagedSpaceObjectIterator),
    pub next: unsafe fn(*mut PagedSpaceObjectIterator) -> TaggedHeapObject,
}

impl rt::Destroy for PagedSpaceObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut PagedSpaceObjectIterator) { PagedSpaceObjectIterator::destroy(&*this) }
}

pub static PAGED_SPACE_OBJECT_ITERATOR_VTABLE: rt::Const<(rt::VTable<PagedSpaceObjectIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PagedSpaceObjectIteratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            next: |p0| unsafe { (*p0).next() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceBase {
    pub base: SpaceWithLinearArea,
    pub executable: Executability,
    pub compaction_space_kind: CompactionSpaceKind,
    pub area_size: usize,
    /// Accounting information for this space.
    pub accounting_stats: AllocationStats,
    /// Mutex guarding any concurrent access to the space.
    pub space_mutex: Mutex,
    pub committed_physical_memory: atomic<usize, __atomic_base<usize>>,
    /// Used for tracking bytes allocated since last gc in new space.
    pub size_at_last_gc: usize,
}

rt::derives!(PagedSpaceBase, base: SpaceWithLinearArea);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationMutex {
    pub guard: OptionalMutexGuard,
}

impl ConcurrentAllocationMutex {
    #[inline]
    pub unsafe fn construct(&self, space: Ptr<PagedSpaceBase>) {
        self.m().guard = OptionalMutexGuard::new();
        if space.supports_concurrent_allocation() {
            self.guard.emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(&mut space.space_mutex.p()));
        }
    }
}

impl rt::Destroy for ConcurrentAllocationMutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentAllocationMutex) { ConcurrentAllocationMutex::destroy(&*this) }
}

impl PagedSpaceBase {
    pub const COMPACTION_MEMORY_WANTED: usize = (500 * KB) as usize;

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGED_SPACE_BASE_VTABLE));
        self.tear_down();
        self.space_mutex.destroy();
        SpaceWithLinearArea::destroy(self);
    }

    /// Does the space need executable memory?
    #[inline]
    pub unsafe fn executable(&self) -> Executability { self.executable }

    /// Current capacity without growing (Size() + available()).
    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.accounting_stats.capacity() }

    /// Sets the capacity, the available space and the wasted space to zero.
    /// The stats are rebuilt during sweeping by adding each page to the
    /// capacity and the size when it is encountered.  As free spaces are
    /// discovered during the sweeping they are subtracted from the size and added
    /// to the available and wasted totals. The free list is cleared as well.
    #[inline]
    pub unsafe fn clear_allocator_state(&self) {
        self.accounting_stats.clear_size();
        if FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
            self.free_list.reset_for_non_black_allocated_pages();
        } else {
            self.free_list.arrow().reset();
        }
    }

    /// Allocated bytes in this space.  Garbage bytes that were not found due to
    /// concurrent sweeping are counted as being allocated!  The bytes in the
    /// current linear allocation area (between top and limit) are also counted
    /// here.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.accounting_stats.size() }

    #[inline]
    pub unsafe fn decrease_allocated_bytes(&self, bytes: usize, page: Ptr<NormalPage>) {
        self.accounting_stats.decrease_allocated_bytes(bytes, page.cast());
    }

    #[inline]
    pub unsafe fn increase_allocated_bytes(&self, bytes: usize, page: Ptr<NormalPage>) {
        self.accounting_stats.increase_allocated_bytes(bytes, page.cast());
    }

    #[inline]
    pub unsafe fn decrease_capacity(&self, bytes: usize) { self.accounting_stats.decrease_capacity(bytes); }

    #[inline]
    pub unsafe fn increase_capacity(&self, bytes: usize) { self.accounting_stats.increase_capacity(bytes); }

    #[inline(always)]
    pub unsafe fn dyn_remove_page_from_space(&self, page: Ptr<NormalPage>) {
        ((*self.p().cast::<Ptr<PagedSpaceBaseVtable>>()).remove_page_from_space)(self.p().raw(), page.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_add_page(&self, page: Ptr<NormalPage>) -> usize {
        ((*self.p().cast::<Ptr<PagedSpaceBaseVtable>>()).add_page)(self.p().raw(), page.raw())
    }

    /// Return size of allocatable area on a page in this space.
    #[inline]
    pub unsafe fn area_size(&self) -> i32 { self.area_size as i32 }

    #[inline]
    pub unsafe fn is_compaction_space(&self) -> bool {
        !matches!(self.compaction_space_kind, CompactionSpaceKind::None)
    }

    #[inline(always)]
    pub unsafe fn dyn_refill_free_list(&self) {
        ((*self.p().cast::<Ptr<PagedSpaceBaseVtable>>()).refill_free_list)(self.p().raw())
    }

    #[inline]
    pub unsafe fn mutex(&self) -> Ptr<Mutex> { self.space_mutex.p() }

    #[inline]
    pub unsafe fn first_page_mut(&self) -> Ptr<NormalPage> { self.memory_chunk_list.front_mut().cast() }

    #[inline]
    pub unsafe fn first_page(&self) -> Ptr<NormalPage> { self.memory_chunk_list.front().cast() }

    #[inline]
    pub unsafe fn last_page_mut(&self) -> Ptr<NormalPage> { self.memory_chunk_list.back_mut().cast() }

    #[inline]
    pub unsafe fn last_page(&self) -> Ptr<NormalPage> { self.memory_chunk_list.back().cast() }

    #[inline]
    pub unsafe fn begin_mut(&self) -> ConstPageIterator { ConstPageIterator::new(self.first_page_mut()) }

    #[inline]
    pub unsafe fn end_mut(&self) -> ConstPageIterator { ConstPageIterator::new(Ptr::null()) }

    #[inline]
    pub unsafe fn begin(&self) -> ConstPageIterator { ConstPageIterator::new(self.first_page()) }

    #[inline]
    pub unsafe fn end(&self) -> ConstPageIterator { ConstPageIterator::new(Ptr::null()) }

    #[inline(always)]
    pub unsafe fn dyn_adjust_difference_in_allocated_bytes(&self, diff: usize) {
        ((*self.p().cast::<Ptr<PagedSpaceBaseVtable>>()).adjust_difference_in_allocated_bytes)(self.p().raw(), diff)
    }

    #[inline]
    pub unsafe fn adjust_difference_in_allocated_bytes(&self, diff: usize) {}

    /// PagedSpaces that should be included in snapshots have different, i.e.,
    /// smaller, initial pages.
    #[inline]
    pub unsafe fn snapshotable(&self) -> bool { true }

    #[inline(always)]
    pub unsafe fn dyn_notify_new_page(&self, page: Ptr<NormalPage>) {
        ((*self.p().cast::<Ptr<PagedSpaceBaseVtable>>()).notify_new_page)(self.p().raw(), page.raw())
    }

    /// Spaces can use this method to get notified about pages added to it.
    #[inline]
    pub unsafe fn notify_new_page(&self, page: Ptr<NormalPage>) {}

    #[inline]
    pub unsafe fn committed_physical_memory(&self) -> usize {
        self.committed_physical_memory.load(MEMORY_ORDER_RELAXED)
    }
}

impl ConcurrentAllocationMutex {
    #[inline]
    pub unsafe fn destroy(&self) { self.guard.destroy(); }
}

impl PagedSpaceBase {
    #[inline]
    pub unsafe fn supports_concurrent_allocation(&self) -> bool {
        !self.is_compaction_space() && !matches!(self.identity(), AllocationSpace::NEW_SPACE)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceBaseVtable {
    pub committed_memory: unsafe fn(*const PagedSpaceBase) -> usize,
    pub committed_physical_memory: unsafe fn(*const PagedSpaceBase) -> usize,
    pub size: unsafe fn(*const PagedSpaceBase) -> usize,
    pub destroy: unsafe fn(*mut PagedSpaceBase),
    pub delete: unsafe fn(*mut PagedSpaceBase),
    pub size_of_objects: unsafe fn(*const PagedSpaceBase) -> usize,
    pub available: unsafe fn(*const PagedSpaceBase) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut PagedSpaceBase, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut PagedSpaceBase) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut PagedSpaceBase) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const PagedSpaceBase) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const PagedSpaceBase) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut PagedSpaceBase) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut PagedSpaceBase, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut PagedSpaceBase, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut PagedSpaceBase, usize),
    pub create_allocator_policy: unsafe fn(*mut PagedSpaceBase, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut PagedSpaceBase, *mut NormalPage),
    pub add_page: unsafe fn(*mut PagedSpaceBase, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut PagedSpaceBase, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut PagedSpaceBase),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut PagedSpaceBase, usize),
    pub snapshotable: unsafe fn(*const PagedSpaceBase) -> bool,
    pub notify_new_page: unsafe fn(*mut PagedSpaceBase, *mut NormalPage),
}

pub static PAGED_SPACE_BASE_VTABLE: rt::Const<(rt::VTable<PagedSpaceBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PagedSpaceBaseVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { (*p0).committed_physical_memory_2() },
        size: |p0| unsafe { (*p0).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| unsafe { (*p0).available() },
        get_object_iterator: |p0, p1| unsafe { (*p0).get_object_iterator(Ptr::new(p1)) },
        first_page: |p0| unsafe {
            let p_ = (*p0).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = (*p0).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = (*p0).first_page();
            p_.raw() as *const NormalPage
        },
        last_page_2: |p0| unsafe {
            let p_ = (*p0).last_page();
            p_.raw() as *const NormalPage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = (*p0).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| rt::pure_virtual(),
        remove_page_from_space: |p0, p1| unsafe { (*p0).remove_page_from_space(Ptr::new(p1)) },
        add_page: |p0, p1| unsafe { (*p0).add_page(Ptr::new(p1)) },
        remove_page: |p0, p1| unsafe { (*p0).remove_page(Ptr::new(p1)) },
        refill_free_list: |p0| unsafe { (*p0).refill_free_list() },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe { (*p0).adjust_difference_in_allocated_bytes(p1) },
        snapshotable: |p0| unsafe { (*p0).snapshotable() },
        notify_new_page: |p0, p1| unsafe { (*p0).notify_new_page(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpace {
    pub base: PagedSpaceBase,
}

rt::derives!(PagedSpace, base: PagedSpaceBase);

impl PagedSpace {
    #[inline]
    pub unsafe fn destroy(&self) { PagedSpaceBase::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        id: AllocationSpace,
        executable: Executability,
        mut free_list: unique_ptr<FreeList, default_delete<FreeList>>,
        compaction_space_kind: CompactionSpaceKind,
    ) {
        let _free_list = rt::guard(free_list.p());
        PagedSpaceBase::construct(
            self,
            heap,
            id,
            executable,
            unique_ptr::new_move(free_list.p()),
            compaction_space_kind,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGED_SPACE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceVtable {
    pub committed_memory: unsafe fn(*const PagedSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const PagedSpace) -> usize,
    pub size: unsafe fn(*const PagedSpace) -> usize,
    pub destroy: unsafe fn(*mut PagedSpace),
    pub delete: unsafe fn(*mut PagedSpace),
    pub size_of_objects: unsafe fn(*const PagedSpace) -> usize,
    pub available: unsafe fn(*const PagedSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut PagedSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut PagedSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut PagedSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const PagedSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const PagedSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut PagedSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut PagedSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut PagedSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut PagedSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut PagedSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut PagedSpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut PagedSpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut PagedSpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut PagedSpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut PagedSpace, usize),
    pub snapshotable: unsafe fn(*const PagedSpace) -> bool,
    pub notify_new_page: unsafe fn(*mut PagedSpace, *mut NormalPage),
}

pub static PAGED_SPACE_VTABLE: rt::Const<(rt::VTable<PagedSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PagedSpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).committed_physical_memory_2() },
        size: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).available() },
        get_object_iterator: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).get_object_iterator(Ptr::new(p1)) },
        first_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page();
            p_.raw() as *const NormalPage
        },
        last_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page();
            p_.raw() as *const NormalPage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| unsafe {
            let p_ = (*p0).create_allocator_policy(Ptr::new(p1));
            p_.raw()
        },
        remove_page_from_space: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).remove_page_from_space(Ptr::new(p1))
        },
        add_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).add_page(Ptr::new(p1)) },
        remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).remove_page(Ptr::new(p1)) },
        refill_free_list: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).refill_free_list() },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).adjust_difference_in_allocated_bytes(p1)
        },
        snapshotable: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).snapshotable() },
        notify_new_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).notify_new_page(Ptr::new(p1)) },
    },
},));

// -----------------------------------------------------------------------------
// Compaction space that is used temporarily during compaction.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionSpace {
    pub base: PagedSpace,
    /// Pages that were allocated in this local space and need to be merged
    /// to the main space.
    pub new_pages: vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
    pub destination_heap: DestinationHeap,
}

rt::derives!(CompactionSpace, base: PagedSpace);

impl CompactionSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CompactionSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.new_pages.destroy();
        PagedSpace::destroy(self);
    }
}

/// Specifies to which heap the compaction space should be merged.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DestinationHeap {
    /// Should be merged to the same heap.
    SameHeap,
    /// Should be merged to the main isolate shared space.
    SharedSpaceHeap,
}

impl CompactionSpace {
    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        id: AllocationSpace,
        executable: Executability,
        compaction_space_kind: CompactionSpaceKind,
        destination_heap: DestinationHeap,
    ) {
        PagedSpace::construct(self, heap, id, executable, FreeList::create_free_list(), compaction_space_kind);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPACTION_SPACE_VTABLE));
        self.m().new_pages = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new();
        self.m().destination_heap = destination_heap;
        rt::dcheck!(PagedSpaceBase::is_compaction_space(self));
    }

    #[inline]
    pub unsafe fn get_new_pages(&self) -> Ptr<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>> {
        self.new_pages.p()
    }

    #[inline]
    pub unsafe fn destination_heap(&self) -> DestinationHeap { self.destination_heap }

    /// The space is temporary and not included in any snapshots.
    #[inline]
    pub unsafe fn snapshotable(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionSpaceVtable {
    pub committed_memory: unsafe fn(*const CompactionSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const CompactionSpace) -> usize,
    pub size: unsafe fn(*const CompactionSpace) -> usize,
    pub destroy: unsafe fn(*mut CompactionSpace),
    pub delete: unsafe fn(*mut CompactionSpace),
    pub size_of_objects: unsafe fn(*const CompactionSpace) -> usize,
    pub available: unsafe fn(*const CompactionSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut CompactionSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut CompactionSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut CompactionSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const CompactionSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const CompactionSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut CompactionSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut CompactionSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut CompactionSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut CompactionSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut CompactionSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut CompactionSpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut CompactionSpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut CompactionSpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut CompactionSpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut CompactionSpace, usize),
    pub snapshotable: unsafe fn(*const CompactionSpace) -> bool,
    pub notify_new_page: unsafe fn(*mut CompactionSpace, *mut NormalPage),
}

pub static COMPACTION_SPACE_VTABLE: rt::Const<(rt::VTable<CompactionSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompactionSpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).committed_physical_memory_2() },
        size: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).available() },
        get_object_iterator: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).get_object_iterator(Ptr::new(p1)) },
        first_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page();
            p_.raw() as *const NormalPage
        },
        last_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page();
            p_.raw() as *const NormalPage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpace).create_allocator_policy(Ptr::new(p1));
            p_.raw()
        },
        remove_page_from_space: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).remove_page_from_space(Ptr::new(p1))
        },
        add_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).add_page(Ptr::new(p1)) },
        remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).remove_page(Ptr::new(p1)) },
        refill_free_list: |p0| unsafe { (*p0).refill_free_list() },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).adjust_difference_in_allocated_bytes(p1)
        },
        snapshotable: |p0| unsafe { (*p0).snapshotable() },
        notify_new_page: |p0, p1| unsafe { (*p0).notify_new_page(Ptr::new(p1)) },
    },
},));

/// A collection of |CompactionSpace|s used by a single compaction task.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionSpaceCollection {
    pub _empty: [u8; 8],
    pub old_space: CompactionSpace,
    pub code_space: CompactionSpace,
    pub shared_space: OptionalCompactionSpace,
    pub trusted_space: CompactionSpace,
}

impl CompactionSpaceCollection {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.trusted_space.destroy();
        self.shared_space.destroy();
        self.code_space.destroy();
        self.old_space.destroy();
    }

    #[inline]
    pub unsafe fn get(&self, space: AllocationSpace) -> Ptr<CompactionSpace> {
        match space {
            AllocationSpace::OLD_SPACE => self.old_space.p(),
            AllocationSpace::CODE_SPACE => self.code_space.p(),
            // DCHECK(shared_space);
            AllocationSpace::SHARED_SPACE => self.shared_space.deref_mut_2(),
            AllocationSpace::TRUSTED_SPACE => self.trusted_space.p(),
            _ => unreachable!(),
        }
    }
}

// -----------------------------------------------------------------------------
// Old generation regular object space.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldSpace {
    pub base: PagedSpace,
}

rt::derives!(OldSpace, base: PagedSpace);

impl OldSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OldSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { PagedSpace::destroy(self); }

    /// Creates an old space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        PagedSpace::construct(
            self,
            heap,
            AllocationSpace::OLD_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OLD_SPACE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldSpaceVtable {
    pub committed_memory: unsafe fn(*const OldSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const OldSpace) -> usize,
    pub size: unsafe fn(*const OldSpace) -> usize,
    pub destroy: unsafe fn(*mut OldSpace),
    pub delete: unsafe fn(*mut OldSpace),
    pub size_of_objects: unsafe fn(*const OldSpace) -> usize,
    pub available: unsafe fn(*const OldSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut OldSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut OldSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut OldSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const OldSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const OldSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut OldSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut OldSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut OldSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut OldSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut OldSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut OldSpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut OldSpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut OldSpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut OldSpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut OldSpace, usize),
    pub snapshotable: unsafe fn(*const OldSpace) -> bool,
    pub notify_new_page: unsafe fn(*mut OldSpace, *mut NormalPage),
}

impl rt::Destroy for OldSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut OldSpace) { OldSpace::destroy(&*this) }
}

pub static OLD_SPACE_VTABLE: rt::Const<(rt::VTable<OldSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OldSpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).committed_physical_memory_2() },
        size: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).available() },
        get_object_iterator: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).get_object_iterator(Ptr::new(p1)) },
        first_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page();
            p_.raw() as *const NormalPage
        },
        last_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page();
            p_.raw() as *const NormalPage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpace).create_allocator_policy(Ptr::new(p1));
            p_.raw()
        },
        remove_page_from_space: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).remove_page_from_space(Ptr::new(p1))
        },
        add_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).add_page(Ptr::new(p1)) },
        remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).remove_page(Ptr::new(p1)) },
        refill_free_list: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).refill_free_list() },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).adjust_difference_in_allocated_bytes(p1)
        },
        snapshotable: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).snapshotable() },
        notify_new_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).notify_new_page(Ptr::new(p1)) },
    },
},));

// -----------------------------------------------------------------------------
// StickySpace is a paged space that contain mixed young and old objects. Note
// that its identity type is OLD_SPACE.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StickySpace {
    pub base: OldSpace,
    /// TODO(333906585): Consider tracking the young bytes instead.
    pub allocated_old_size: usize,
}

rt::derives!(StickySpace, base: OldSpace);

impl StickySpace {
    #[inline]
    pub unsafe fn construct(&self, p1: Ptr<Heap>) {
        OldSpace::construct(self, p1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STICKY_SPACE_VTABLE));
        self.m().allocated_old_size = 0;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StickySpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { OldSpace::destroy(self); }

    #[inline]
    // DCHECK(v8_flags.sticky_mark_bits);
    pub unsafe fn from(space: Ptr<OldSpace>) -> Ptr<Self> { space.cast() }

    #[inline]
    // DCHECK_GE(Size(), allocated_old_size);
    pub unsafe fn young_objects_size(&self) -> usize { self.size().wrapping_sub(self.allocated_old_size) }

    #[inline]
    // DCHECK_GE(Size(), allocated_old_size);
    pub unsafe fn old_objects_size(&self) -> usize { self.allocated_old_size }

    #[inline]
    pub unsafe fn set_old_objects_size(&self, allocated_old_size: usize) {
        self.m().allocated_old_size = allocated_old_size;
    }

    #[inline]
    pub unsafe fn notify_black_area_created(&self, size: usize) {
        rt::dcheck!(size <= PagedSpaceBase::capacity(self));
        self.m().allocated_old_size = self.allocated_old_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn notify_black_area_destroyed(&self, size: usize) {
        rt::dcheck!(size <= PagedSpaceBase::capacity(self));
        self.m().allocated_old_size = self.allocated_old_size.wrapping_sub(size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StickySpaceVtable {
    pub committed_memory: unsafe fn(*const StickySpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const StickySpace) -> usize,
    pub size: unsafe fn(*const StickySpace) -> usize,
    pub destroy: unsafe fn(*mut StickySpace),
    pub delete: unsafe fn(*mut StickySpace),
    pub size_of_objects: unsafe fn(*const StickySpace) -> usize,
    pub available: unsafe fn(*const StickySpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut StickySpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut StickySpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut StickySpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const StickySpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const StickySpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut StickySpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut StickySpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut StickySpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut StickySpace, usize),
    pub create_allocator_policy: unsafe fn(*mut StickySpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut StickySpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut StickySpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut StickySpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut StickySpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut StickySpace, usize),
    pub snapshotable: unsafe fn(*const StickySpace) -> bool,
    pub notify_new_page: unsafe fn(*mut StickySpace, *mut NormalPage),
}

pub static STICKY_SPACE_VTABLE: rt::Const<(rt::VTable<StickySpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StickySpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).committed_physical_memory_2() },
        size: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).available() },
        get_object_iterator: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).get_object_iterator(Ptr::new(p1)) },
        first_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page();
            p_.raw() as *const NormalPage
        },
        last_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page();
            p_.raw() as *const NormalPage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { (*p0).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { (*p0).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpace).create_allocator_policy(Ptr::new(p1));
            p_.raw()
        },
        remove_page_from_space: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).remove_page_from_space(Ptr::new(p1))
        },
        add_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).add_page(Ptr::new(p1)) },
        remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).remove_page(Ptr::new(p1)) },
        refill_free_list: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).refill_free_list() },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe { (*p0).adjust_difference_in_allocated_bytes(p1) },
        snapshotable: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).snapshotable() },
        notify_new_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).notify_new_page(Ptr::new(p1)) },
    },
},));

// -----------------------------------------------------------------------------
// Old generation code object space.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSpace {
    pub base: PagedSpace,
}

rt::derives!(CodeSpace, base: PagedSpace);

impl CodeSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CodeSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { PagedSpace::destroy(self); }

    /// Creates a code space object. The constructor does not allocate pages from
    /// OS.
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        PagedSpace::construct(
            self,
            heap,
            AllocationSpace::CODE_SPACE,
            Executability::EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_SPACE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSpaceVtable {
    pub committed_memory: unsafe fn(*const CodeSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const CodeSpace) -> usize,
    pub size: unsafe fn(*const CodeSpace) -> usize,
    pub destroy: unsafe fn(*mut CodeSpace),
    pub delete: unsafe fn(*mut CodeSpace),
    pub size_of_objects: unsafe fn(*const CodeSpace) -> usize,
    pub available: unsafe fn(*const CodeSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut CodeSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut CodeSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut CodeSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const CodeSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const CodeSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut CodeSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut CodeSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut CodeSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut CodeSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut CodeSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut CodeSpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut CodeSpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut CodeSpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut CodeSpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut CodeSpace, usize),
    pub snapshotable: unsafe fn(*const CodeSpace) -> bool,
    pub notify_new_page: unsafe fn(*mut CodeSpace, *mut NormalPage),
}

pub static CODE_SPACE_VTABLE: rt::Const<(rt::VTable<CodeSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeSpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).committed_physical_memory_2() },
        size: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).available() },
        get_object_iterator: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).get_object_iterator(Ptr::new(p1)) },
        first_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page();
            p_.raw() as *const NormalPage
        },
        last_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page();
            p_.raw() as *const NormalPage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpace).create_allocator_policy(Ptr::new(p1));
            p_.raw()
        },
        remove_page_from_space: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).remove_page_from_space(Ptr::new(p1))
        },
        add_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).add_page(Ptr::new(p1)) },
        remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).remove_page(Ptr::new(p1)) },
        refill_free_list: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).refill_free_list() },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).adjust_difference_in_allocated_bytes(p1)
        },
        snapshotable: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).snapshotable() },
        notify_new_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).notify_new_page(Ptr::new(p1)) },
    },
},));

// -----------------------------------------------------------------------------
// Shared space regular object space.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSpace {
    pub base: PagedSpace,
}

rt::derives!(SharedSpace, base: PagedSpace);

impl SharedSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SharedSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { PagedSpace::destroy(self); }

    /// Creates a shared space object. The constructor does not allocate pages from
    /// OS.
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        PagedSpace::construct(
            self,
            heap,
            AllocationSpace::SHARED_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_SPACE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSpaceVtable {
    pub committed_memory: unsafe fn(*const SharedSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const SharedSpace) -> usize,
    pub size: unsafe fn(*const SharedSpace) -> usize,
    pub destroy: unsafe fn(*mut SharedSpace),
    pub delete: unsafe fn(*mut SharedSpace),
    pub size_of_objects: unsafe fn(*const SharedSpace) -> usize,
    pub available: unsafe fn(*const SharedSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut SharedSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut SharedSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut SharedSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const SharedSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const SharedSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut SharedSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut SharedSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut SharedSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut SharedSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut SharedSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut SharedSpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut SharedSpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut SharedSpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut SharedSpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut SharedSpace, usize),
    pub snapshotable: unsafe fn(*const SharedSpace) -> bool,
    pub notify_new_page: unsafe fn(*mut SharedSpace, *mut NormalPage),
}

pub static SHARED_SPACE_VTABLE: rt::Const<(rt::VTable<SharedSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedSpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).committed_physical_memory_2() },
        size: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).available() },
        get_object_iterator: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).get_object_iterator(Ptr::new(p1)) },
        first_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page();
            p_.raw() as *const NormalPage
        },
        last_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page();
            p_.raw() as *const NormalPage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpace).create_allocator_policy(Ptr::new(p1));
            p_.raw()
        },
        remove_page_from_space: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).remove_page_from_space(Ptr::new(p1))
        },
        add_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).add_page(Ptr::new(p1)) },
        remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).remove_page(Ptr::new(p1)) },
        refill_free_list: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).refill_free_list() },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).adjust_difference_in_allocated_bytes(p1)
        },
        snapshotable: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).snapshotable() },
        notify_new_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).notify_new_page(Ptr::new(p1)) },
    },
},));

// -----------------------------------------------------------------------------
// Trusted space.
// Essentially another old space that, when the sandbox is enabled, will be
// located outside of the sandbox. As such an attacker cannot corrupt objects
// located in this space and therefore these objects can be considered trusted.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSpace {
    pub base: PagedSpace,
}

rt::derives!(TrustedSpace, base: PagedSpace);

impl TrustedSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TrustedSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { PagedSpace::destroy(self); }

    /// Creates a trusted space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        PagedSpace::construct(
            self,
            heap,
            AllocationSpace::TRUSTED_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRUSTED_SPACE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSpaceVtable {
    pub committed_memory: unsafe fn(*const TrustedSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const TrustedSpace) -> usize,
    pub size: unsafe fn(*const TrustedSpace) -> usize,
    pub destroy: unsafe fn(*mut TrustedSpace),
    pub delete: unsafe fn(*mut TrustedSpace),
    pub size_of_objects: unsafe fn(*const TrustedSpace) -> usize,
    pub available: unsafe fn(*const TrustedSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut TrustedSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut TrustedSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut TrustedSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const TrustedSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const TrustedSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut TrustedSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut TrustedSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut TrustedSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut TrustedSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut TrustedSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut TrustedSpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut TrustedSpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut TrustedSpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut TrustedSpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut TrustedSpace, usize),
    pub snapshotable: unsafe fn(*const TrustedSpace) -> bool,
    pub notify_new_page: unsafe fn(*mut TrustedSpace, *mut NormalPage),
}

pub static TRUSTED_SPACE_VTABLE: rt::Const<(rt::VTable<TrustedSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrustedSpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).committed_physical_memory_2() },
        size: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).available() },
        get_object_iterator: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).get_object_iterator(Ptr::new(p1)) },
        first_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page();
            p_.raw() as *const NormalPage
        },
        last_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page();
            p_.raw() as *const NormalPage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpaceBase).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut PagedSpace).create_allocator_policy(Ptr::new(p1));
            p_.raw()
        },
        remove_page_from_space: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).remove_page_from_space(Ptr::new(p1))
        },
        add_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).add_page(Ptr::new(p1)) },
        remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).remove_page(Ptr::new(p1)) },
        refill_free_list: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).refill_free_list() },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            Ptr::new(p0 as *mut PagedSpaceBase).adjust_difference_in_allocated_bytes(p1)
        },
        snapshotable: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).snapshotable() },
        notify_new_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).notify_new_page(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpace {
    pub base: PagedSpace,
}

rt::derives!(SharedTrustedSpace, base: PagedSpace);

impl SharedTrustedSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SharedTrustedSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { PagedSpace::destroy(self); }

    /// Creates a trusted space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        PagedSpace::construct(
            self,
            heap,
            AllocationSpace::SHARED_TRUSTED_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_TRUSTED_SPACE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpaceVtable {
    pub committed_memory: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub size: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub destroy: unsafe fn(*mut SharedTrustedSpace),
    pub delete: unsafe fn(*mut SharedTrustedSpace),
    pub size_of_objects: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub available: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut SharedTrustedSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut SharedTrustedSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut SharedTrustedSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const SharedTrustedSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const SharedTrustedSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut SharedTrustedSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut SharedTrustedSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut SharedTrustedSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut SharedTrustedSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut SharedTrustedSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut SharedTrustedSpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut SharedTrustedSpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut SharedTrustedSpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut SharedTrustedSpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut SharedTrustedSpace, usize),
    pub snapshotable: unsafe fn(*const SharedTrustedSpace) -> bool,
    pub notify_new_page: unsafe fn(*mut SharedTrustedSpace, *mut NormalPage),
}

pub static SHARED_TRUSTED_SPACE_VTABLE: rt::Const<(rt::VTable<SharedTrustedSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedTrustedSpaceVtable {
            committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
            committed_physical_memory: |p0| unsafe {
                Ptr::new(p0 as *mut PagedSpaceBase).committed_physical_memory_2()
            },
            size: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
            available: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).available() },
            get_object_iterator: |p0, p1| unsafe {
                Ptr::new(p0 as *mut PagedSpaceBase).get_object_iterator(Ptr::new(p1))
            },
            first_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page_mut();
                p_.raw()
            },
            last_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page_mut();
                p_.raw()
            },
            first_page_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut PagedSpaceBase).first_page();
                p_.raw() as *const NormalPage
            },
            last_page_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut PagedSpaceBase).last_page();
                p_.raw() as *const NormalPage
            },
            memory_chunk_list: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
                p_.raw()
            },
            initialize_page: |p0, p1| unsafe {
                let p_ = Ptr::new(p0 as *mut PagedSpaceBase).initialize_page(Ptr::new(p1));
                p_.raw()
            },
            notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
            create_allocator_policy: |p0, p1| unsafe {
                let p_ = Ptr::new(p0 as *mut PagedSpace).create_allocator_policy(Ptr::new(p1));
                p_.raw()
            },
            remove_page_from_space: |p0, p1| unsafe {
                Ptr::new(p0 as *mut PagedSpaceBase).remove_page_from_space(Ptr::new(p1))
            },
            add_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).add_page(Ptr::new(p1)) },
            remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).remove_page(Ptr::new(p1)) },
            refill_free_list: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).refill_free_list() },
            adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
                Ptr::new(p0 as *mut PagedSpaceBase).adjust_difference_in_allocated_bytes(p1)
            },
            snapshotable: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).snapshotable() },
            notify_new_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).notify_new_page(Ptr::new(p1)) },
        },
    },));

/// Iterates over the chunks (pages and large object pages) that can contain
/// pointers to new space or to evacuation candidates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldGenerationMemoryChunkIterator {
    pub heap: Ptr<Heap>,
    pub state: OldGenerationMemoryChunkIteratorState,
    /// The current type of {iterator} depends on {state}.
    pub iterator: variant_3<__traits_2<ConstPageIterator, ConstLargePageIterator>, UnionPageIterator>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OldGenerationMemoryChunkIteratorState {
    OldSpace,
    CodeSpace,
    LargeObjectSpace,
    CodeLargeObjectSpace,
    TrustedSpace,
    TrustedLargeObjectSpace,
    Finished,
}

impl OldGenerationMemoryChunkIterator {
    /// Applies `callback` to all `MutablePage` returned by the iterator.
    #[inline]
    pub unsafe fn for_all(heap: Ptr<Heap>, callback: impl Fn(Ptr<MutablePage>) + Copy) {
        let it = Self::new(heap);
        loop {
            let chunk = it.next();
            if chunk.is_null() {
                break;
            }
            callback(chunk);
        }
    }
}

impl HeapObjectRangeIterator {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            cage_base: PtrComprCageBase::new(NULL_ADDRESS),
            cur_addr: NULL_ADDRESS,
            cur_size: 0,
            cur_end: NULL_ADDRESS,
        }
    }

    #[inline]
    pub unsafe fn with_page(page: Ptr<NormalPage>) -> Self {
        let this = Self {
            cage_base: PtrComprCageBase::from_isolate(Isolate::from_heap(page.heap())),
            cur_addr: page.area_start(),
            cur_size: 0,
            cur_end: page.area_end(),
        };
        this.advance_to_next_object();
        this
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::dcheck!(self.cur_size > 0);
        self.m().cur_addr = self.cur_addr.wrapping_add(self.cur_size as usize);
        self.advance_to_next_object();
        self.p()
    }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let retval = *self;
        self.inc();
        retval
    }

    #[inline]
    pub unsafe fn advance_to_next_object(&self) {
        rt::dcheck!(self.cur_addr != NULL_ADDRESS);
        while self.cur_addr != self.cur_end {
            rt::dcheck!(self.cur_addr < self.cur_end);
            let obj = HeapObject::from_address(self.cur_addr);
            self.m().cur_size = *Ptr::to(&mut obj.safe_size()).value_move();
            rt::dcheck!(self.cur_addr.wrapping_add(self.cur_size as usize) <= self.cur_end);
            if is_free_space_or_filler(obj) {
                self.m().cur_addr = self.cur_addr.wrapping_add(self.cur_size as usize);
            } else {
                return;
            }
        }
        self.m().cur_addr = NULL_ADDRESS;
    }
}

impl HeapObjectRange {
    #[inline]
    pub unsafe fn begin(&self) -> HeapObjectRangeIterator { HeapObjectRangeIterator::with_page(self.page) }

    #[inline]
    pub unsafe fn end(&self) -> HeapObjectRangeIterator { HeapObjectRangeIterator::new() }
}

impl PagedSpaceObjectIterator {
    /// Advance to the next object, skipping free spaces and other fillers and
    /// skipping the special garbage section of which there is one per space.
    /// Returns nullptr when the iteration has ended.
    #[inline]
    pub unsafe fn next(&self) -> TaggedHeapObject {
        loop {
            if self.cur.ne(self.end) {
                return (*Ptr::to(&mut self.cur.post_inc(0))).deref();
            }
            if !self.advance_to_next_page() {
                break;
            }
        }
        TaggedHeapObject::new()
    }
}

impl PagedSpaceBase {
    #[inline]
    pub unsafe fn contains(&self, o: TaggedObject) -> bool {
        if !is_heap_object(o) {
            return false;
        }
        BasePage::from_address_isolate(Isolate::from_heap(self.heap()), o.ptr()).owner() == self.p().cast()
    }

    #[inline(always)]
    pub unsafe fn free_internal_no_during_sweep(&self, start: usize, size_in_bytes: usize) -> usize {
        if size_in_bytes == 0 {
            return 0;
        }
        let wasted: usize = if !matches!(self.executable, Executability::NOT_EXECUTABLE) {
            rt::object!(jit_page = WritableJitPage::construct(start, size_in_bytes));
            rt::local!(WritableFreeSpace, mut free_space = jit_page.free_range(start, size_in_bytes));
            self.heap().create_filler_object_at_background(free_space.p());
            self.free_list.free(Isolate::from_heap(self.heap()), free_space.p(), FreeMode::LinkCategory)
        } else {
            rt::local!(mut free_space = WritableFreeSpace::for_non_executable_memory(start, size_in_bytes));
            self.heap().create_filler_object_at_background(free_space.p());
            self.free_list.free(Isolate::from_heap(self.heap()), free_space.p(), FreeMode::LinkCategory)
        };
        let page = NormalPage::from_address(start);
        self.accounting_stats.decrease_allocated_bytes(size_in_bytes, page.cast());
        self.free_list().increase_wasted_bytes(wasted);
        // DCHECK_GE(size_in_bytes, wasted);
        size_in_bytes.wrapping_sub(wasted)
    }

    #[inline(always)]
    pub unsafe fn free_internal_during_sweep(&self, start: usize, size_in_bytes: usize) -> usize {
        if size_in_bytes == 0 {
            return 0;
        }
        let wasted: usize = if !matches!(self.executable, Executability::NOT_EXECUTABLE) {
            rt::object!(jit_page = WritableJitPage::construct(start, size_in_bytes));
            rt::local!(WritableFreeSpace, mut free_space = jit_page.free_range(start, size_in_bytes));
            self.heap().create_filler_object_at_background(free_space.p());
            self.free_list.free(Isolate::from_heap(self.heap()), free_space.p(), FreeMode::DoNotLinkCategory)
        } else {
            rt::local!(mut free_space = WritableFreeSpace::for_non_executable_memory(start, size_in_bytes));
            self.heap().create_filler_object_at_background(free_space.p());
            self.free_list.free(Isolate::from_heap(self.heap()), free_space.p(), FreeMode::DoNotLinkCategory)
        };
        // DCHECK_GE(size_in_bytes, wasted);
        size_in_bytes.wrapping_sub(wasted)
    }

    /// Free a block of memory. During sweeping, we don't update the accounting
    /// stats and don't link the free list category.
    #[inline(always)]
    pub unsafe fn free(&self, start: usize, size_in_bytes: usize) -> usize {
        // during_sweep=
        self.free_internal_no_during_sweep(start, size_in_bytes)
    }

    #[inline(always)]
    pub unsafe fn free_during_sweep(&self, start: usize, size_in_bytes: usize) -> usize {
        // during_sweep=
        self.free_internal_during_sweep(start, size_in_bytes)
    }
}

impl PagedSpaceObjectIterator {
    // ----------------------------------------------------------------------------
    // PagedSpaceObjectIterator

    /// Creates a new object iterator in a given space.
    pub unsafe fn construct(&self, heap: Ptr<Heap>, space: Ptr<PagedSpaceBase>) {
        *self.p().cast::<ObjectIterator>().m() = ObjectIterator::new();
        self.m().vptr = Ptr::new(rt::table!(PAGED_SPACE_OBJECT_ITERATOR_VTABLE));
        self.m().cur = HeapObjectRangeIterator::new();
        self.m().end = HeapObjectRangeIterator::new();
        self.m().space = space;
        self.m().page_range = ConstPageRange::new(space.first_page(), Ptr::null());
        self.m().current_page = self.page_range.begin();
        heap.make_heap_iterable(CompleteSweepingReason::HeapObjectIterator);
    }

    /// Slow path of next(), goes into the next page.  Returns false if the
    /// iteration has ended.
    /// We have hit the end of the page and should advance to the next block of
    /// objects.  This happens at the end of the page.
    pub unsafe fn advance_to_next_page(&self) -> bool {
        if self.current_page.eq(self.page_range.end()) {
            return false;
        }
        let cur_page = (*Ptr::to(&mut self.current_page.post_inc(0))).deref();
        let heap_objects = HeapObjectRange::new(cur_page);
        self.m().cur = heap_objects.begin();
        self.m().end = heap_objects.end();
        true
    }
}

impl PagedSpaceBase {
    // ----------------------------------------------------------------------------
    // PagedSpaceBase implementation

    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        space: AllocationSpace,
        executable: Executability,
        mut free_list: unique_ptr<FreeList, default_delete<FreeList>>,
        compaction_space_kind: CompactionSpaceKind,
    ) {
        let _free_list = rt::guard(free_list.p());
        SpaceWithLinearArea::construct(self, heap, space, unique_ptr::new_move(free_list.p()));
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGED_SPACE_BASE_VTABLE));
        self.m().executable = executable;
        self.m().compaction_space_kind = compaction_space_kind;
        self.accounting_stats.construct();
        self.space_mutex.construct();
        self.m().committed_physical_memory = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().size_at_last_gc = 0;
        self.m().area_size = MemoryChunkLayout::allocatable_memory_in_memory_chunk(space);
        self.accounting_stats.clear();
    }

    pub unsafe fn initialize_page(&self, mutable_page_metadata: Ptr<MutablePage>) -> Ptr<NormalPage> {
        let chunk = mutable_page_metadata.chunk_mut();
        let page = sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(mutable_page_metadata);
        rt::dcheck!(
            MemoryChunkLayout::allocatable_memory_in_memory_chunk(BasePage::owner_identity(&*page))
                == BasePage::area_size(&*page)
        );
        // Make sure that categories are initialized before freeing the area.
        page.reset_allocation_statistics();
        page.allocate_free_list_categories();
        page.initialize_free_list_categories();
        page.list_node().initialize();
        chunk.initialization_memory_fence();
        page
    }

    /// Cleans up the space, frees all pages in this space except those belonging
    /// to the initial chunk, uncommits addresses in the initial chunk.
    pub unsafe fn tear_down(&self) {
        let is_marking = self.heap.isolate().isolate_data_mut().is_marking();
        while !self.memory_chunk_list.empty() {
            let chunk = self.memory_chunk_list.front_mut();
            self.memory_chunk_list.remove(chunk);
            let mode: MemoryAllocatorFreeMode =
                if matches!(self.id, AllocationSpace::NEW_SPACE | AllocationSpace::OLD_SPACE) {
                    MemoryAllocatorFreeMode::Pool
                } else {
                    MemoryAllocatorFreeMode::Immediately
                };
            if matches!(mode, MemoryAllocatorFreeMode::Pool) && is_marking {
                chunk.clear_liveness();
            }
            self.heap().memory_allocator_mut().free(mode, chunk);
        }
        self.accounting_stats.clear();
    }

    /// Merges {other} into the current space. Note that this modifies {other},
    /// e.g., removes its bump pointer area and resets statistics.
    pub unsafe fn merge_compaction_space(&self, other: Ptr<CompactionSpace>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex()));
        rt::dcheck!(!matches!(BaseSpace::identity(self), AllocationSpace::NEW_SPACE));
        rt::dcheck!(!matches!(BaseSpace::identity(&*other), AllocationSpace::NEW_SPACE));
        // Move over pages.
        let it = other.begin_mut();
        while it.ne(other.end_mut()) {
            let p = (*Ptr::to(&mut it.post_inc_normal_page(0))).deref();
            // Relinking requires the category to be unlinked.
            other.remove_page(p);
            self.dyn_add_page(p);
            // DCHECK_IMPLIES(!p->never_allocate_on_chunk(), p->available_in_free_list() ==
            //     p->AvailableInFreeListFromAllocatedBytes());
            // TODO(leszeks): Here we should allocation step, but:
            //   1. Allocation groups are currently not handled properly by the sampling
            //      allocation profiler, and
            //   2. Observers might try to take the space lock, which isn't reentrant.
            // We'll have to come up with a better solution for allocation stepping
            // before shipping, which will likely be using LocalHeap.
        }
        let is_from_client_heap = matches!(other.destination_heap(), DestinationHeap::SharedSpaceHeap);
        rt::dcheck!(!is_from_client_heap || matches!(BaseSpace::identity(self), AllocationSpace::SHARED_SPACE));
        let range = other.get_new_pages();
        for p in rt::values(range.begin().__i, range.end().__i) {
            self.heap().notify_old_generation_expansion(
                self.heap().main_thread_local_heap(),
                self.identity(),
                p.cast(),
                if is_from_client_heap {
                    OldGenerationExpansionNotificationOrigin::FromClientHeap
                } else {
                    OldGenerationExpansionNotificationOrigin::FromSameHeap
                },
            );
        }
        rt::dcheck!(0 == Self::size(&*other));
        rt::dcheck!(0 == Self::capacity(&*other));
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn committed_physical_memory_2(&self) -> usize {
        if !OS::has_lazy_commits() {
            rt::dcheck!(0 == self.committed_physical_memory());
            return self.committed_memory();
        }
        self.committed_physical_memory()
    }

    pub unsafe fn increment_committed_physical_memory(&self, increment_value: usize) {
        if !OS::has_lazy_commits() || increment_value == 0 {
            return;
        }
        self.committed_physical_memory.fetch_add(increment_value, MEMORY_ORDER_RELAXED);
        // DCHECK_LT(old_value, old_value + increment_value);
    }

    pub unsafe fn decrement_committed_physical_memory(&self, decrement_value: usize) {
        if !OS::has_lazy_commits() || decrement_value == 0 {
            return;
        }
        self.committed_physical_memory.fetch_sub(decrement_value, MEMORY_ORDER_RELAXED);
        // DCHECK_GT(old_value, old_value - decrement_value);
    }

    pub unsafe fn contains_slow(&self, addr: usize) -> bool {
        let chunk = MemoryChunk::from_address(addr);
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end) {
            let page = begin.deref();
            if page.chunk() == chunk {
                return true;
            }
            begin.inc_normal_page_const();
        }
        false
    }

    pub unsafe fn refine_allocated_bytes_after_sweeping(&self, page: Ptr<NormalPage>) {
        check!(page.sweeping_done(), c"page->SweepingDone()");
        // The live_byte on the page was accounted in the space allocated
        // bytes counter. After sweeping allocated_bytes() contains the
        // accurate live byte count on the page.
        let old_counter = page.live_bytes();
        let new_counter = page.allocated_bytes();
        rt::dcheck!(old_counter >= new_counter);
        if old_counter > new_counter {
            let counter_diff = old_counter.wrapping_sub(new_counter);
            if matches!(self.identity(), AllocationSpace::NEW_SPACE) {
                self.m().size_at_last_gc = self.size_at_last_gc.wrapping_sub(counter_diff);
            }
            self.decrease_allocated_bytes(counter_diff, page);
            // DCHECK_EQ(new_counter, accounting_stats.AllocatedOnPage(page));
            self.dyn_adjust_difference_in_allocated_bytes(counter_diff);
        }
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            // With sticky mark-bits the counter is reset on unmarking.
            page.set_live_bytes(0);
        }
    }

    /// Remove a page if it has at least |size_in_bytes| bytes available that can
    /// be used for allocation. It belongs to |new_owner| from then on, which has to
    /// add it. Who holds the mutex and finds that a page belongs to this space
    /// knows that no other thread takes it.
    pub unsafe fn remove_page_safe(&self, size_in_bytes: i32, new_owner: Ptr<Self>) -> Ptr<NormalPage> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex()));
        let page = self.free_list().get_page_for_size(size_in_bytes as usize);
        if page.is_null() {
            return Ptr::null();
        }
        self.dyn_remove_page(page);
        page.set_owner(new_owner.cast());
        page
    }

    pub unsafe fn add_page_impl(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(!page.is_null());
        check!(page.sweeping_done(), c"page->SweepingDone()");
        page.set_owner(self.p().cast());
        self.memory_chunk_list.push_back(page.cast());
        self.account_committed(page.size());
        self.increase_capacity(page.area_size());
        self.increase_allocated_bytes(page.allocated_bytes(), page);
        self.increment_committed_physical_memory(page.committed_physical_memory());
    }

    /// Adds the page to this space and returns the number of bytes added to the
    /// free list of the space.
    pub unsafe fn add_page(&self, page: Ptr<NormalPage>) -> usize {
        self.add_page_impl(page);
        self.relink_free_list_categories(page)
    }

    #[inline(always)]
    pub unsafe fn dyn_remove_page(&self, page: Ptr<NormalPage>) {
        ((*self.p().cast::<Ptr<PagedSpaceBaseVtable>>()).remove_page)(self.p().raw(), page.raw())
    }

    pub unsafe fn remove_page(&self, page: Ptr<NormalPage>) {
        check!(page.sweeping_done(), c"page->SweepingDone()");
        self.memory_chunk_list.remove(page.cast());
        self.unlink_free_list_categories(page);
        // Pages are only removed from new space when they are promoted to old space
        // during a GC. This happens after sweeping as started and the allocation
        // counters have been reset.
        rt::dcheck!(
            !matches!(BaseSpace::identity(self), AllocationSpace::NEW_SPACE)
                || !matches!(BaseSpace::heap(self).gc_state(), HeapState::NOT_IN_GC)
        );
        if matches!(self.identity(), AllocationSpace::NEW_SPACE) {
            page.release_free_list_categories();
        } else {
            self.decrease_allocated_bytes(page.allocated_bytes(), page);
            self.free_list().decrease_wasted_bytes(page.wasted_memory());
        }
        self.decrease_capacity(page.area_size());
        self.account_uncommitted(page.size());
        self.decrement_committed_physical_memory(page.committed_physical_memory());
    }

    pub unsafe fn reset_free_list(&self) {
        let begin = self.begin_mut();
        let end = self.end_mut();
        while begin.ne(end) {
            let page = begin.deref();
            self.free_list.evict_free_list_items(page);
            begin.inc_normal_page();
        }
        // DCHECK(free_list->is_empty());
        // DCHECK_EQ(0, free_list->available());
    }

    /// Expands the space by a single page and returns true on success.
    pub unsafe fn try_expand(&self, local_heap: Ptr<LocalHeap>, origin: AllocationOrigin) -> bool {
        rt::dcheck!(local_heap.is_null() == matches!(origin, AllocationOrigin::GC));
        let accounted_size = MemoryChunkLayout::allocatable_memory_in_memory_chunk(self.identity());
        if !matches!(origin, AllocationOrigin::GC) && !matches!(self.identity(), AllocationSpace::NEW_SPACE) {
            rt::scoped!(MutexGuard, expansion_guard = MutexGuard::new(self.heap.heap_expansion_mutex()));
            if !self.heap().is_old_generation_expansion_allowed(accounted_size, expansion_guard.p()) {
                return false;
            }
        }
        let allocation_mode: AllocationMode = if matches!(self.identity(), AllocationSpace::NEW_SPACE)
            || matches!(self.identity(), AllocationSpace::OLD_SPACE)
        {
            AllocationMode::TryDelayedAndPooled
        } else {
            AllocationMode::Regular
        };
        let page =
            self.heap().memory_allocator_mut().allocate_page(allocation_mode, self.p().cast(), self.executable());
        if page.is_null() {
            return false;
        }
        rt::dcheck!(BasePage::area_size(&*page) == accounted_size);
        rt::object!(guard = ConcurrentAllocationMutex::construct(self.p()));
        self.dyn_add_page(page);
        if !matches!(origin, AllocationOrigin::GC) && !matches!(self.identity(), AllocationSpace::NEW_SPACE) {
            self.heap().notify_old_generation_expansion(
                local_heap,
                self.identity(),
                page.cast(),
                OldGenerationExpansionNotificationOrigin::FromSameHeap,
            );
        }
        self.free(page.area_start(), page.area_size());
        self.dyn_notify_new_page(page);
        true
    }

    /// Returns the number of total pages in this space.
    pub unsafe fn count_total_pages(&self) -> i32 { checked_cast_i32_isize(distance_2(self.begin(), self.end())) }

    /// Available bytes without growing.  These are the bytes on the free list.
    /// The bytes in the linear allocation area are not included in this total
    /// because updating the stats would slow down allocation.  New pages are
    /// immediately added to the free list so they show up here.
    pub unsafe fn available(&self) -> usize {
        rt::object!(guard = ConcurrentAllocationMutex::construct(self.p()));
        self.free_list.available()
    }

    /// Wasted bytes in this space.  These are just the bytes that were thrown away
    /// due to being too small to use for allocation.
    pub unsafe fn waste(&self) -> usize { self.free_list.wasted_bytes() }

    pub unsafe fn remove_page_from_space(&self, page: Ptr<NormalPage>) { self.remove_page_from_space_impl(page); }

    pub unsafe fn remove_page_from_space_impl(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(MutablePage::sweeping_done(&*page));
        rt::dcheck!(0 == MutablePage::live_bytes(&*page));
        rt::dcheck!(MutablePage::owner(&*page) == self.p().cast());
        rt::dcheck!(
            !matches!(BaseSpace::identity(self), AllocationSpace::NEW_SPACE)
                || BasePage::chunk_mut(&*page).is_to_page()
        );
        self.memory_chunk_list.remove(page.cast());
        self.free_list.evict_free_list_items(page);
        if matches!(self.identity(), AllocationSpace::CODE_SPACE) {
            self.heap().isolate().remove_code_memory_chunk(page.cast());
        }
        self.account_uncommitted(page.size());
        self.decrement_committed_physical_memory(page.committed_physical_memory());
        self.accounting_stats.decrease_capacity(page.area_size());
    }

    pub unsafe fn get_object_iterator(
        &self,
        heap: Ptr<Heap>,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        let p = Malloced::operator_new(size_of::<PagedSpaceObjectIterator>()).cast::<PagedSpaceObjectIterator>();
        p.construct(heap, self.p());
        unique_ptr::with_ptr(p.cast())
    }

    pub unsafe fn add_range_to_active_system_pages(&self, page: Ptr<NormalPage>, start: usize, end: usize) {
        let chunk = page.chunk_mut();
        rt::dcheck!(chunk.address() <= start);
        rt::dcheck!(start < end);
        rt::dcheck!(end <= chunk.address().wrapping_add(NormalPage::PAGE_SIZE as usize));
        let added_pages = (*page.active_system_pages()).add(
            (*chunk).offset(start),
            (*chunk).offset(end),
            MemoryAllocator::get_commit_page_size_bits() as usize,
        );
        self.increment_committed_physical_memory(
            added_pages.wrapping_mul(MemoryAllocator::get_commit_page_size() as usize),
        );
    }

    pub unsafe fn reduce_active_system_pages(&self, page: Ptr<NormalPage>, active_system_pages: ActiveSystemPages) {
        let reduced_pages = page.active_system_pages().reduce(active_system_pages);
        self.decrement_committed_physical_memory(
            reduced_pages.wrapping_mul(MemoryAllocator::get_commit_page_size() as usize),
        );
    }

    pub unsafe fn unlink_free_list_categories(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(self.p().cast() == MutablePage::owner(&*page));
        page.for_all_free_list_categories(move |category: Ptr<FreeListCategory>| {
            self.free_list().remove_category(category);
        });
    }

    pub unsafe fn relink_free_list_categories(&self, page: Ptr<NormalPage>) -> usize {
        rt::dcheck!(self.p().cast() == MutablePage::owner(&*page));
        let mut added: usize = 0;
        page.for_all_free_list_categories({
            let added = added.p();
            move |category: Ptr<FreeListCategory>| {
                *added.m() = (*added).wrapping_add(category.available() as usize);
                category.relink(self.free_list());
            }
        });
        self.free_list().increase_wasted_bytes(page.wasted_memory());
        // DCHECK_IMPLIES(!page->never_allocate_on_chunk(), page->available_in_free_list() ==
        //     page->AvailableInFreeListFromAllocatedBytes());
        added
    }

    /// Refills the free list from the corresponding free list filled by the
    /// sweeper.
    pub unsafe fn refill_free_list(&self) {
        // Any PagedSpace might invoke refill_free_list.
        rt::dcheck!(
            matches!(BaseSpace::identity(self), AllocationSpace::OLD_SPACE)
                || matches!(BaseSpace::identity(self), AllocationSpace::CODE_SPACE)
                || matches!(BaseSpace::identity(self), AllocationSpace::SHARED_SPACE)
                || matches!(BaseSpace::identity(self), AllocationSpace::NEW_SPACE)
                || matches!(BaseSpace::identity(self), AllocationSpace::TRUSTED_SPACE)
                || matches!(BaseSpace::identity(self), AllocationSpace::SHARED_TRUSTED_SPACE)
        );
        rt::dcheck!(!matches!(BaseSpace::identity(self), AllocationSpace::NEW_SPACE) || self.heap.is_main_thread());
        rt::dcheck!(!self.is_compaction_space());
        rt::object!(
            vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
            range = self.heap().sweeper().get_all_swept_pages_safe(self.p())
        );
        for p in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            // We regularly sweep NEVER_ALLOCATE_ON_PAGE pages. We drop the freelist
            // entries here to make them unavailable for allocations.
            if p.never_allocate_on_chunk() {
                self.free_list.evict_free_list_items(p);
            }
            rt::object!(guard = ConcurrentAllocationMutex::construct(self.p()));
            rt::dcheck!(self.p().cast() == MutablePage::owner(&*p));
            self.refine_allocated_bytes_after_sweeping(p);
            self.relink_free_list_categories(p);
        }
    }
}

impl PagedSpace {
    pub unsafe fn create_allocator_policy(&self, allocator: Ptr<MainAllocator>) -> Ptr<AllocatorPolicy> {
        let p = rt::operator_new(size_of::<PagedSpaceAllocatorPolicy>()).cast::<PagedSpaceAllocatorPolicy>();
        p.construct(self.p().cast(), allocator);
        p.cast()
    }
}

impl CompactionSpace {
    // -----------------------------------------------------------------------------
    // CompactionSpace implementation

    pub unsafe fn notify_new_page(&self, page: Ptr<NormalPage>) {
        // Incremental marking can be running on the main thread isolate, so when
        // allocating a new page for the client's compaction space we can get a black
        // allocated page. This is fine, since the page is not observed the main
        // isolate until it's merged.
        rt::dcheck!(
            !(!matches!(BaseSpace::identity(self), AllocationSpace::SHARED_SPACE)
                || !matches!(self.destination_heap(), DestinationHeap::SharedSpaceHeap))
                || !BasePage::is_black_allocated(&*page)
        );
        self.new_pages.push_back_copy(page);
    }

    pub unsafe fn refill_free_list(&self) {
        rt::dcheck!(!matches!(BaseSpace::identity(self), AllocationSpace::NEW_SPACE));
        let sweeper = self.heap().sweeper();
        let mut added: usize = 0;
        let mut p: Ptr<NormalPage> = Ptr::null();
        while added <= PagedSpaceBase::COMPACTION_MEMORY_WANTED
            && !({
                p = sweeper.get_swept_page_safe(self.p().cast());
                p
            })
            .is_null()
        {
            // We regularly sweep NEVER_ALLOCATE_ON_PAGE pages. We drop the freelist
            // entries here to make them unavailable for allocations.
            if p.never_allocate_on_chunk() {
                self.free_list().evict_free_list_items(p);
            }
            // Only during compaction pages can actually change ownership. This is
            // safe because there exists no other competing action on the page links
            // during compaction.
            rt::dcheck!(self.p().cast() != MutablePage::owner(&*p));
            let owner = p.owner().cast::<PagedSpace>();
            let _guard = rt::scoped(MutexGuard::new(owner.mutex()));
            owner.refine_allocated_bytes_after_sweeping(p);
            owner.remove_page(p);
            added = added.wrapping_add(self.add_page(p));
            added = added.wrapping_add(p.wasted_memory());
        }
    }
}

impl CompactionSpaceCollection {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, mut compaction_space_kind: CompactionSpaceKind) {
        self.old_space.construct(
            heap,
            AllocationSpace::OLD_SPACE,
            Executability::NOT_EXECUTABLE,
            compaction_space_kind,
            DestinationHeap::SameHeap,
        );
        self.code_space.construct(
            heap,
            AllocationSpace::CODE_SPACE,
            Executability::EXECUTABLE,
            compaction_space_kind,
            DestinationHeap::SameHeap,
        );
        self.shared_space.construct();
        self.trusted_space.construct(
            heap,
            AllocationSpace::TRUSTED_SPACE,
            Executability::NOT_EXECUTABLE,
            compaction_space_kind,
            DestinationHeap::SameHeap,
        );
        if heap.isolate().has_shared_space() {
            let dest_heap: DestinationHeap = if heap.isolate().is_shared_space_isolate() {
                DestinationHeap::SameHeap
            } else {
                DestinationHeap::SharedSpaceHeap
            };
            self.shared_space.emplace(
                Ptr::to(&mut heap.isolate().shared_space_isolate().heap_mut()),
                Ptr::to(&mut AllocationSpace::SHARED_SPACE),
                Ptr::to(&mut Executability::NOT_EXECUTABLE),
                compaction_space_kind.p(),
                dest_heap.p(),
            );
        }
    }
}

impl OldSpace {
    // -----------------------------------------------------------------------------
    // OldSpace implementation

    pub unsafe fn add_promoted_page(&self, page: Ptr<NormalPage>, free_mode: FreeMode) {
        rt::dcheck!(BasePage::area_size(&*page) == BasePage::allocated_bytes(&*page));
        if V8_FLAGS.minor_ms.to_value() {
            // Reset the page's allocated bytes. The page will be swept and the
            // allocated bytes will be updated to match the live bytes.
            page.decrease_allocated_bytes(page.area_size());
        }
        self.add_page_impl(page);
        if matches!(free_mode, FreeMode::LinkCategory) {
            self.relink_free_list_categories(page);
        }
    }

    pub unsafe fn relink_quarantined_page_free_list(&self, page: Ptr<NormalPage>, filler_size_on_page: usize) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex()));
        rt::dcheck!(self.p().cast() == MutablePage::owner(&*page));
        rt::dcheck!(MutablePage::sweeping_done(&*page));
        rt::dcheck!(MutablePage::live_bytes(&*page) == 0);
        // DCHECK_EQ(accounting_stats.AllocatedOnPage(page),
        //     MemoryChunkLayout::allocatable_memory_in_memory_chunk(OLD_SPACE));
        self.decrease_allocated_bytes(filler_size_on_page, page);
        self.relink_free_list_categories(page);
    }
}

impl StickySpace {
    // -----------------------------------------------------------------------------
    // StickySpace implementation

    pub unsafe fn adjust_difference_in_allocated_bytes(&self, diff: usize) {
        rt::dcheck!(self.allocated_old_size >= diff);
        self.m().allocated_old_size = self.allocated_old_size.wrapping_sub(diff);
    }
}
