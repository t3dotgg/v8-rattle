// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/paged-spaces-inl.h, src/heap/paged-spaces.cc, src/heap/paged-spaces.h

use std::ptr;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::include::v8_maybe::Dtor;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{ConstructWithHeap, Delete, allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalCompactionSpace, OptionalMutexGuard};
use crate::lib::variant::{UnionPageIterator, __traits, variant_2};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_isize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::code_memory_access::{WritableFreeSpace, WritableJitPage};
use crate::src::common::globals::{AllocationSpace, CompactionSpaceKind, Executability, PtrComprCageBase};
use crate::src::copies::lib::iterator::distance_const_page_iterator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::allocation_stats::AllocationStats;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FreeList, FreeListCategory, FreeMode};
use crate::src::heap::heap::{Begin, CompleteSweepingReason, End, Heap, OldGenerationExpansionNotificationOrigin};
use crate::src::heap::list::{List, ListNode};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{AllocatorPolicy, MainAllocator, PagedSpaceAllocatorPolicy};
use crate::src::heap::memory_allocator::{AllocationMode, MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::spaces::{
    ConstPageIterator, ConstPageRange, LargePageIterator, ObjectIterator, PageIterator, Space, SpaceWithLinearArea,
};
use crate::src::heap::sweeper::Sweeper;
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::utils::allocation::Malloced;
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap::HeapState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectRange {
    pub page: *const NormalPage,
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
    pub unsafe fn eq(this: *const Self, other: Self) -> bool { (*this).cur_addr == other.cur_addr }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: Self) -> bool { !Self::eq(this, other) }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> TaggedHeapObject { HeapObject::from_address((*this).cur_addr) }
}

impl HeapObjectRange {
    #[inline]
    pub unsafe fn new(page: *const NormalPage) -> Self { Self { page } }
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
    pub space: *const PagedSpaceBase,
    pub page_range: ConstPageRange,
    pub current_page: ConstPageIterator,
}

impl PagedSpaceObjectIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectIterator::destroy(this as *mut ObjectIterator); }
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
    unsafe fn destroy(this: *mut PagedSpaceObjectIterator) { PagedSpaceObjectIterator::destroy(this) }
}

pub static PAGED_SPACE_OBJECT_ITERATOR_VTABLE: rt::Const<(rt::VTable<PagedSpaceObjectIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PagedSpaceObjectIteratorVtable {
            destroy: PagedSpaceObjectIterator::destroy,
            delete: |p0| unsafe {
                PagedSpaceObjectIterator::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            next: PagedSpaceObjectIterator::next,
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
    pub committed_physical_memory: atomic<usize, AtomicBaseTrue<usize>>,
    /// Used for tracking bytes allocated since last gc in new space.
    pub size_at_last_gc: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationMutex {
    pub guard: OptionalMutexGuard,
}

impl ConcurrentAllocationMutex {
    #[inline]
    pub unsafe fn construct(this: *mut Self, space: *const PagedSpaceBase) {
        (*this).guard = OptionalMutexGuard::new();
        if PagedSpaceBase::supports_concurrent_allocation(space) {
            OptionalMutexGuard::emplace_with_arg(
                &raw mut (*this).guard,
                &mut &raw mut (*(space as *mut PagedSpaceBase)).space_mutex,
            );
        }
    }
}

impl rt::Destroy for ConcurrentAllocationMutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentAllocationMutex) { ConcurrentAllocationMutex::destroy(this) }
}

impl PagedSpaceBase {
    pub const COMPACTION_MEMORY_WANTED: usize = (500 * KB) as usize;

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(PAGED_SPACE_BASE_VTABLE);
        Self::tear_down(this);
        Mutex::destroy(&raw mut (*this).space_mutex);
        SpaceWithLinearArea::destroy(this as *mut SpaceWithLinearArea);
    }

    /// Does the space need executable memory?
    #[inline]
    pub unsafe fn executable(this: *const Self) -> Executability { (*this).executable }

    /// Current capacity without growing (Size() + available()).
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        AllocationStats::capacity(&raw const (*this).accounting_stats)
    }

    /// Sets the capacity, the available space and the wasted space to zero.
    /// The stats are rebuilt during sweeping by adding each page to the
    /// capacity and the size when it is encountered.  As free spaces are
    /// discovered during the sweeping they are subtracted from the size and added
    /// to the available and wasted totals. The free list is cleared as well.
    #[inline]
    pub unsafe fn clear_allocator_state(this: *mut Self) {
        AllocationStats::clear_size(&raw mut (*this).accounting_stats);
        if FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
            FreeList::reset_for_non_black_allocated_pages((*this).base.base.free_list.arrow());
        } else {
            FreeList::reset((*this).base.base.free_list.arrow());
        }
    }

    /// Allocated bytes in this space.  Garbage bytes that were not found due to
    /// concurrent sweeping are counted as being allocated!  The bytes in the
    /// current linear allocation area (between top and limit) are also counted
    /// here.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { AllocationStats::size(&raw const (*this).accounting_stats) }

    #[inline]
    pub unsafe fn decrease_allocated_bytes(this: *mut Self, bytes: usize, page: *mut NormalPage) {
        AllocationStats::decrease_allocated_bytes(&raw mut (*this).accounting_stats, bytes, page as *const BasePage);
    }

    #[inline]
    pub unsafe fn increase_allocated_bytes(this: *mut Self, bytes: usize, page: *mut NormalPage) {
        AllocationStats::increase_allocated_bytes(&raw mut (*this).accounting_stats, bytes, page as *const BasePage);
    }

    #[inline]
    pub unsafe fn decrease_capacity(this: *mut Self, bytes: usize) {
        AllocationStats::decrease_capacity(&raw mut (*this).accounting_stats, bytes);
    }

    #[inline]
    pub unsafe fn increase_capacity(this: *mut Self, bytes: usize) {
        AllocationStats::increase_capacity(&raw mut (*this).accounting_stats, bytes);
    }

    #[inline(always)]
    pub unsafe fn dyn_remove_page_from_space(this: *mut Self, page: *mut NormalPage) {
        ((**(this as *const *const PagedSpaceBaseVtable)).remove_page_from_space)(this, page)
    }

    #[inline(always)]
    pub unsafe fn dyn_add_page(this: *mut Self, page: *mut NormalPage) -> usize {
        ((**(this as *const *const PagedSpaceBaseVtable)).add_page)(this, page)
    }

    /// Return size of allocatable area on a page in this space.
    #[inline]
    pub unsafe fn area_size(this: *const Self) -> i32 { (*this).area_size as i32 }

    #[inline]
    pub unsafe fn is_compaction_space(this: *const Self) -> bool {
        !matches!((*this).compaction_space_kind, CompactionSpaceKind::None)
    }

    #[inline(always)]
    pub unsafe fn dyn_refill_free_list(this: *mut Self) {
        ((**(this as *const *const PagedSpaceBaseVtable)).refill_free_list)(this)
    }

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).space_mutex }

    #[inline]
    pub unsafe fn first_page_mut(this: *mut Self) -> *mut NormalPage {
        List::front_mut(&raw mut (*this).base.base.memory_chunk_list) as *mut NormalPage
    }

    #[inline]
    pub unsafe fn first_page(this: *const Self) -> *const NormalPage {
        List::<MutablePage>::front(&raw const (*this).base.base.memory_chunk_list) as *const NormalPage
    }

    #[inline]
    pub unsafe fn last_page_mut(this: *mut Self) -> *mut NormalPage {
        List::back_mut(&raw mut (*this).base.base.memory_chunk_list) as *mut NormalPage
    }

    #[inline]
    pub unsafe fn last_page(this: *const Self) -> *const NormalPage {
        List::<MutablePage>::back(&raw const (*this).base.base.memory_chunk_list) as *const NormalPage
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> PageIterator { PageIterator::new(Self::first_page_mut(this)) }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> PageIterator { PageIterator::new(ptr::null_mut()) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> ConstPageIterator { ConstPageIterator::new(Self::first_page(this)) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ConstPageIterator { ConstPageIterator::new(ptr::null()) }

    #[inline(always)]
    pub unsafe fn dyn_adjust_difference_in_allocated_bytes(this: *mut Self, diff: usize) {
        ((**(this as *const *const PagedSpaceBaseVtable)).adjust_difference_in_allocated_bytes)(this, diff)
    }

    #[inline]
    pub unsafe fn adjust_difference_in_allocated_bytes(this: *mut Self, diff: usize) {}

    /// PagedSpaces that should be included in snapshots have different, i.e.,
    /// smaller, initial pages.
    #[inline]
    pub unsafe fn snapshotable(this: *const Self) -> bool { true }

    #[inline(always)]
    pub unsafe fn dyn_notify_new_page(this: *mut Self, page: *mut NormalPage) {
        ((**(this as *const *const PagedSpaceBaseVtable)).notify_new_page)(this, page)
    }

    /// Spaces can use this method to get notified about pages added to it.
    #[inline]
    pub unsafe fn notify_new_page(this: *mut Self, page: *mut NormalPage) {}

    #[inline]
    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).committed_physical_memory.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }
}

impl ConcurrentAllocationMutex {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalMutexGuard::destroy(&raw mut (*this).guard); }
}

impl PagedSpaceBase {
    #[inline]
    pub unsafe fn supports_concurrent_allocation(this: *const Self) -> bool {
        !Self::is_compaction_space(this)
            && !matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE)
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
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: PagedSpaceBase::committed_physical_memory_2,
        size: PagedSpaceBase::size,
        destroy: PagedSpaceBase::destroy,
        delete: |p0| unsafe {
            PagedSpaceBase::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: PagedSpaceBase::available,
        get_object_iterator: PagedSpaceBase::get_object_iterator,
        first_page: PagedSpaceBase::first_page_mut,
        last_page: PagedSpaceBase::last_page_mut,
        first_page_2: PagedSpaceBase::first_page,
        last_page_2: PagedSpaceBase::last_page,
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: PagedSpaceBase::initialize_page,
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: |p0, p1| rt::pure_virtual(),
        remove_page_from_space: PagedSpaceBase::remove_page_from_space,
        add_page: PagedSpaceBase::add_page,
        remove_page: PagedSpaceBase::remove_page,
        refill_free_list: PagedSpaceBase::refill_free_list,
        adjust_difference_in_allocated_bytes: PagedSpaceBase::adjust_difference_in_allocated_bytes,
        snapshotable: PagedSpaceBase::snapshotable,
        notify_new_page: PagedSpaceBase::notify_new_page,
    },
},));

rt::forward!(PagedSpaceBase as Begin<NormalPage>: begin(this: *mut Self) -> PageIterator = Self::begin_mut);
rt::forward!(PagedSpaceBase as End<NormalPage>: end(this: *mut Self) -> PageIterator = Self::end_mut);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpace {
    pub base: PagedSpaceBase,
}

impl PagedSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PagedSpaceBase::destroy(this as *mut PagedSpaceBase); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        id: AllocationSpace,
        executable: Executability,
        mut free_list: unique_ptr<FreeList, default_delete<FreeList>>,
        compaction_space_kind: CompactionSpaceKind,
    ) {
        let _free_list = rt::guard(&raw mut free_list);
        PagedSpaceBase::construct(
            this as *mut PagedSpaceBase,
            heap,
            id,
            executable,
            unique_ptr::new_move(&raw mut free_list),
            compaction_space_kind,
        );
        *(this as *mut *const rt::Table) = rt::table!(PAGED_SPACE_VTABLE);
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
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| unsafe {
            PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
        },
        size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
        destroy: PagedSpace::destroy,
        delete: |p0| unsafe {
            PagedSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: |p0| unsafe { PagedSpaceBase::available(p0 as *const PagedSpaceBase) },
        get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { PagedSpaceBase::initialize_page(p0 as *mut PagedSpaceBase, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: PagedSpace::create_allocator_policy,
        remove_page_from_space: |p0, p1| unsafe {
            PagedSpaceBase::remove_page_from_space(p0 as *mut PagedSpaceBase, p1)
        },
        add_page: |p0, p1| unsafe { PagedSpaceBase::add_page(p0 as *mut PagedSpaceBase, p1) },
        remove_page: |p0, p1| unsafe { PagedSpaceBase::remove_page(p0 as *mut PagedSpaceBase, p1) },
        refill_free_list: |p0| unsafe { PagedSpaceBase::refill_free_list(p0 as *mut PagedSpaceBase) },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            PagedSpaceBase::adjust_difference_in_allocated_bytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        notify_new_page: |p0, p1| unsafe { PagedSpaceBase::notify_new_page(p0 as *mut PagedSpaceBase, p1) },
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
    pub new_pages: vector<*mut NormalPage, allocator<*mut NormalPage>>,
    pub destination_heap: DestinationHeap,
}

impl CompactionSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CompactionSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::destroy(&raw mut (*this).new_pages);
        PagedSpace::destroy(this as *mut PagedSpace);
    }
}

rt::forward!(CompactionSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(CompactionSpace as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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
        this: *mut Self,
        heap: *mut Heap,
        id: AllocationSpace,
        executable: Executability,
        compaction_space_kind: CompactionSpaceKind,
        destination_heap: DestinationHeap,
    ) {
        PagedSpace::construct(
            this as *mut PagedSpace,
            heap,
            id,
            executable,
            FreeList::create_free_list(),
            compaction_space_kind,
        );
        *(this as *mut *const rt::Table) = rt::table!(COMPACTION_SPACE_VTABLE);
        (*this).new_pages = vector::new();
        (*this).destination_heap = destination_heap;
        rt::dcheck!(PagedSpaceBase::is_compaction_space(this as *const PagedSpaceBase));
    }

    #[inline]
    pub unsafe fn get_new_pages(this: *mut Self) -> *const vector<*mut NormalPage, allocator<*mut NormalPage>> {
        &raw const (*this).new_pages
    }

    #[inline]
    pub unsafe fn destination_heap(this: *const Self) -> DestinationHeap { (*this).destination_heap }

    /// The space is temporary and not included in any snapshots.
    #[inline]
    pub unsafe fn snapshotable(this: *const Self) -> bool { false }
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
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| unsafe {
            PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
        },
        size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
        destroy: CompactionSpace::destroy,
        delete: |p0| unsafe {
            CompactionSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: |p0| unsafe { PagedSpaceBase::available(p0 as *const PagedSpaceBase) },
        get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { PagedSpaceBase::initialize_page(p0 as *mut PagedSpaceBase, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: |p0, p1| unsafe { PagedSpace::create_allocator_policy(p0 as *mut PagedSpace, p1) },
        remove_page_from_space: |p0, p1| unsafe {
            PagedSpaceBase::remove_page_from_space(p0 as *mut PagedSpaceBase, p1)
        },
        add_page: |p0, p1| unsafe { PagedSpaceBase::add_page(p0 as *mut PagedSpaceBase, p1) },
        remove_page: |p0, p1| unsafe { PagedSpaceBase::remove_page(p0 as *mut PagedSpaceBase, p1) },
        refill_free_list: CompactionSpace::refill_free_list,
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            PagedSpaceBase::adjust_difference_in_allocated_bytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: CompactionSpace::snapshotable,
        notify_new_page: CompactionSpace::notify_new_page,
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
    pub unsafe fn destroy(this: *mut Self) {
        CompactionSpace::destroy(&raw mut (*this).trusted_space);
        OptionalCompactionSpace::destroy(&raw mut (*this).shared_space);
        CompactionSpace::destroy(&raw mut (*this).code_space);
        CompactionSpace::destroy(&raw mut (*this).old_space);
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, space: AllocationSpace) -> *mut CompactionSpace {
        match space {
            AllocationSpace::OLD_SPACE => &raw mut (*this).old_space,
            AllocationSpace::CODE_SPACE => &raw mut (*this).code_space,
            // DCHECK(shared_space);
            AllocationSpace::SHARED_SPACE => OptionalCompactionSpace::deref_mut_2(&raw mut (*this).shared_space),
            AllocationSpace::TRUSTED_SPACE => &raw mut (*this).trusted_space,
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

impl OldSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const OldSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PagedSpace::destroy(this as *mut PagedSpace); }
}

rt::forward!(OldSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl OldSpace {
    /// Creates an old space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        PagedSpace::construct(
            this as *mut PagedSpace,
            heap,
            AllocationSpace::OLD_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *(this as *mut *const rt::Table) = rt::table!(OLD_SPACE_VTABLE);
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
    unsafe fn destroy(this: *mut OldSpace) { OldSpace::destroy(this) }
}

pub static OLD_SPACE_VTABLE: rt::Const<(rt::VTable<OldSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OldSpaceVtable {
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| unsafe {
            PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
        },
        size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
        destroy: OldSpace::destroy,
        delete: |p0| unsafe {
            OldSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: |p0| unsafe { PagedSpaceBase::available(p0 as *const PagedSpaceBase) },
        get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { PagedSpaceBase::initialize_page(p0 as *mut PagedSpaceBase, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: |p0, p1| unsafe { PagedSpace::create_allocator_policy(p0 as *mut PagedSpace, p1) },
        remove_page_from_space: |p0, p1| unsafe {
            PagedSpaceBase::remove_page_from_space(p0 as *mut PagedSpaceBase, p1)
        },
        add_page: |p0, p1| unsafe { PagedSpaceBase::add_page(p0 as *mut PagedSpaceBase, p1) },
        remove_page: |p0, p1| unsafe { PagedSpaceBase::remove_page(p0 as *mut PagedSpaceBase, p1) },
        refill_free_list: |p0| unsafe { PagedSpaceBase::refill_free_list(p0 as *mut PagedSpaceBase) },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            PagedSpaceBase::adjust_difference_in_allocated_bytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        notify_new_page: |p0, p1| unsafe { PagedSpaceBase::notify_new_page(p0 as *mut PagedSpaceBase, p1) },
    },
},));

rt::forward!(OldSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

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

impl StickySpace {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: *mut Heap) {
        OldSpace::construct(this as *mut OldSpace, p1);
        *(this as *mut *const rt::Table) = rt::table!(STICKY_SPACE_VTABLE);
        (*this).allocated_old_size = 0;
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StickySpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OldSpace::destroy(this as *mut OldSpace); }
}

rt::forward!(StickySpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StickySpace {
    #[inline]
    // DCHECK(v8_flags.sticky_mark_bits);
    pub unsafe fn from(space: *mut OldSpace) -> *mut Self { space as *mut Self }

    #[inline]
    // DCHECK_GE(Size(), allocated_old_size);
    pub unsafe fn young_objects_size(this: *const Self) -> usize {
        PagedSpaceBase::size(this as *const PagedSpaceBase).wrapping_sub((*this).allocated_old_size)
    }

    #[inline]
    // DCHECK_GE(Size(), allocated_old_size);
    pub unsafe fn old_objects_size(this: *const Self) -> usize { (*this).allocated_old_size }

    #[inline]
    pub unsafe fn set_old_objects_size(this: *mut Self, allocated_old_size: usize) {
        (*this).allocated_old_size = allocated_old_size;
    }

    #[inline]
    pub unsafe fn notify_black_area_created(this: *mut Self, size: usize) {
        rt::dcheck!(size <= PagedSpaceBase::capacity(this as *const PagedSpaceBase));
        (*this).allocated_old_size = (*this).allocated_old_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn notify_black_area_destroyed(this: *mut Self, size: usize) {
        rt::dcheck!(size <= PagedSpaceBase::capacity(this as *const PagedSpaceBase));
        (*this).allocated_old_size = (*this).allocated_old_size.wrapping_sub(size);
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
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| unsafe {
            PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
        },
        size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
        destroy: StickySpace::destroy,
        delete: |p0| unsafe {
            StickySpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: |p0| unsafe { PagedSpaceBase::available(p0 as *const PagedSpaceBase) },
        get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { PagedSpaceBase::initialize_page(p0 as *mut PagedSpaceBase, p1) },
        notify_black_area_created: StickySpace::notify_black_area_created,
        notify_black_area_destroyed: StickySpace::notify_black_area_destroyed,
        create_allocator_policy: |p0, p1| unsafe { PagedSpace::create_allocator_policy(p0 as *mut PagedSpace, p1) },
        remove_page_from_space: |p0, p1| unsafe {
            PagedSpaceBase::remove_page_from_space(p0 as *mut PagedSpaceBase, p1)
        },
        add_page: |p0, p1| unsafe { PagedSpaceBase::add_page(p0 as *mut PagedSpaceBase, p1) },
        remove_page: |p0, p1| unsafe { PagedSpaceBase::remove_page(p0 as *mut PagedSpaceBase, p1) },
        refill_free_list: |p0| unsafe { PagedSpaceBase::refill_free_list(p0 as *mut PagedSpaceBase) },
        adjust_difference_in_allocated_bytes: StickySpace::adjust_difference_in_allocated_bytes,
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        notify_new_page: |p0, p1| unsafe { PagedSpaceBase::notify_new_page(p0 as *mut PagedSpaceBase, p1) },
    },
},));

// -----------------------------------------------------------------------------
// Old generation code object space.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSpace {
    pub base: PagedSpace,
}

impl CodeSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CodeSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PagedSpace::destroy(this as *mut PagedSpace); }
}

rt::forward!(CodeSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CodeSpace {
    /// Creates a code space object. The constructor does not allocate pages from
    /// OS.
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        PagedSpace::construct(
            this as *mut PagedSpace,
            heap,
            AllocationSpace::CODE_SPACE,
            Executability::EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *(this as *mut *const rt::Table) = rt::table!(CODE_SPACE_VTABLE);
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
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| unsafe {
            PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
        },
        size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
        destroy: CodeSpace::destroy,
        delete: |p0| unsafe {
            CodeSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: |p0| unsafe { PagedSpaceBase::available(p0 as *const PagedSpaceBase) },
        get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { PagedSpaceBase::initialize_page(p0 as *mut PagedSpaceBase, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: |p0, p1| unsafe { PagedSpace::create_allocator_policy(p0 as *mut PagedSpace, p1) },
        remove_page_from_space: |p0, p1| unsafe {
            PagedSpaceBase::remove_page_from_space(p0 as *mut PagedSpaceBase, p1)
        },
        add_page: |p0, p1| unsafe { PagedSpaceBase::add_page(p0 as *mut PagedSpaceBase, p1) },
        remove_page: |p0, p1| unsafe { PagedSpaceBase::remove_page(p0 as *mut PagedSpaceBase, p1) },
        refill_free_list: |p0| unsafe { PagedSpaceBase::refill_free_list(p0 as *mut PagedSpaceBase) },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            PagedSpaceBase::adjust_difference_in_allocated_bytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        notify_new_page: |p0, p1| unsafe { PagedSpaceBase::notify_new_page(p0 as *mut PagedSpaceBase, p1) },
    },
},));

rt::forward!(CodeSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

// -----------------------------------------------------------------------------
// Shared space regular object space.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSpace {
    pub base: PagedSpace,
}

impl SharedSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SharedSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PagedSpace::destroy(this as *mut PagedSpace); }
}

rt::forward!(SharedSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedSpace {
    /// Creates a shared space object. The constructor does not allocate pages from
    /// OS.
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        PagedSpace::construct(
            this as *mut PagedSpace,
            heap,
            AllocationSpace::SHARED_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_SPACE_VTABLE);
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
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| unsafe {
            PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
        },
        size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
        destroy: SharedSpace::destroy,
        delete: |p0| unsafe {
            SharedSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: |p0| unsafe { PagedSpaceBase::available(p0 as *const PagedSpaceBase) },
        get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { PagedSpaceBase::initialize_page(p0 as *mut PagedSpaceBase, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: |p0, p1| unsafe { PagedSpace::create_allocator_policy(p0 as *mut PagedSpace, p1) },
        remove_page_from_space: |p0, p1| unsafe {
            PagedSpaceBase::remove_page_from_space(p0 as *mut PagedSpaceBase, p1)
        },
        add_page: |p0, p1| unsafe { PagedSpaceBase::add_page(p0 as *mut PagedSpaceBase, p1) },
        remove_page: |p0, p1| unsafe { PagedSpaceBase::remove_page(p0 as *mut PagedSpaceBase, p1) },
        refill_free_list: |p0| unsafe { PagedSpaceBase::refill_free_list(p0 as *mut PagedSpaceBase) },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            PagedSpaceBase::adjust_difference_in_allocated_bytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        notify_new_page: |p0, p1| unsafe { PagedSpaceBase::notify_new_page(p0 as *mut PagedSpaceBase, p1) },
    },
},));

rt::forward!(SharedSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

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

impl TrustedSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TrustedSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PagedSpace::destroy(this as *mut PagedSpace); }
}

rt::forward!(TrustedSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TrustedSpace {
    /// Creates a trusted space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        PagedSpace::construct(
            this as *mut PagedSpace,
            heap,
            AllocationSpace::TRUSTED_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *(this as *mut *const rt::Table) = rt::table!(TRUSTED_SPACE_VTABLE);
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
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| unsafe {
            PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
        },
        size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
        destroy: TrustedSpace::destroy,
        delete: |p0| unsafe {
            TrustedSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: |p0| unsafe { PagedSpaceBase::available(p0 as *const PagedSpaceBase) },
        get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { PagedSpaceBase::initialize_page(p0 as *mut PagedSpaceBase, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: |p0, p1| unsafe { PagedSpace::create_allocator_policy(p0 as *mut PagedSpace, p1) },
        remove_page_from_space: |p0, p1| unsafe {
            PagedSpaceBase::remove_page_from_space(p0 as *mut PagedSpaceBase, p1)
        },
        add_page: |p0, p1| unsafe { PagedSpaceBase::add_page(p0 as *mut PagedSpaceBase, p1) },
        remove_page: |p0, p1| unsafe { PagedSpaceBase::remove_page(p0 as *mut PagedSpaceBase, p1) },
        refill_free_list: |p0| unsafe { PagedSpaceBase::refill_free_list(p0 as *mut PagedSpaceBase) },
        adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
            PagedSpaceBase::adjust_difference_in_allocated_bytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        notify_new_page: |p0, p1| unsafe { PagedSpaceBase::notify_new_page(p0 as *mut PagedSpaceBase, p1) },
    },
},));

rt::forward!(TrustedSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpace {
    pub base: PagedSpace,
}

impl SharedTrustedSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SharedTrustedSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PagedSpace::destroy(this as *mut PagedSpace); }
}

rt::forward!(SharedTrustedSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedTrustedSpace {
    /// Creates a trusted space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        PagedSpace::construct(
            this as *mut PagedSpace,
            heap,
            AllocationSpace::SHARED_TRUSTED_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list(),
            CompactionSpaceKind::None,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_TRUSTED_SPACE_VTABLE);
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
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
            },
            size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
            destroy: SharedTrustedSpace::destroy,
            delete: |p0| unsafe {
                SharedTrustedSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
            available: |p0| unsafe { PagedSpaceBase::available(p0 as *const PagedSpaceBase) },
            get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
            first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
            last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
            first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
            last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: |p0, p1| unsafe { PagedSpaceBase::initialize_page(p0 as *mut PagedSpaceBase, p1) },
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            create_allocator_policy: |p0, p1| unsafe { PagedSpace::create_allocator_policy(p0 as *mut PagedSpace, p1) },
            remove_page_from_space: |p0, p1| unsafe {
                PagedSpaceBase::remove_page_from_space(p0 as *mut PagedSpaceBase, p1)
            },
            add_page: |p0, p1| unsafe { PagedSpaceBase::add_page(p0 as *mut PagedSpaceBase, p1) },
            remove_page: |p0, p1| unsafe { PagedSpaceBase::remove_page(p0 as *mut PagedSpaceBase, p1) },
            refill_free_list: |p0| unsafe { PagedSpaceBase::refill_free_list(p0 as *mut PagedSpaceBase) },
            adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
                PagedSpaceBase::adjust_difference_in_allocated_bytes(p0 as *mut PagedSpaceBase, p1)
            },
            snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
            notify_new_page: |p0, p1| unsafe { PagedSpaceBase::notify_new_page(p0 as *mut PagedSpaceBase, p1) },
        },
    },));

rt::forward!(SharedTrustedSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

/// Iterates over the chunks (pages and large object pages) that can contain
/// pointers to new space or to evacuation candidates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldGenerationMemoryChunkIterator {
    pub heap: *mut Heap,
    pub state: OldGenerationMemoryChunkIteratorState,
    /// The current type of {iterator} depends on {state}.
    pub iterator: variant_2<__traits<PageIterator, LargePageIterator>, UnionPageIterator>,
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
    pub unsafe fn for_all(heap: *mut Heap, callback: impl Fn(*mut MutablePage) + Copy) {
        let mut it = Self::new(heap);
        loop {
            let chunk = Self::next(&raw mut it);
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
    pub unsafe fn with_page(page: *const NormalPage) -> Self {
        let mut this = Self {
            cage_base: PtrComprCageBase::from_isolate(Isolate::from_heap(BasePage::heap(page as *const BasePage))),
            cur_addr: BasePage::area_start(page as *const BasePage),
            cur_size: 0,
            cur_end: BasePage::area_end(page as *const BasePage),
        };
        Self::advance_to_next_object(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::dcheck!((*this).cur_size > 0);
        (*this).cur_addr = (*this).cur_addr.wrapping_add((*this).cur_size as usize);
        Self::advance_to_next_object(this);
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let retval = *this;
        Self::inc(this);
        retval
    }

    #[inline]
    pub unsafe fn advance_to_next_object(this: *mut Self) {
        rt::dcheck!((*this).cur_addr != NULL_ADDRESS);
        while (*this).cur_addr != (*this).cur_end {
            rt::dcheck!((*this).cur_addr < (*this).cur_end);
            let obj = HeapObject::from_address((*this).cur_addr);
            (*this).cur_size = *SafeHeapObjectSize::value_move(&mut HeapObject::safe_size(obj.arrow()));
            rt::dcheck!((*this).cur_addr.wrapping_add((*this).cur_size as usize) <= (*this).cur_end);
            if is_free_space_or_filler(obj) {
                (*this).cur_addr = (*this).cur_addr.wrapping_add((*this).cur_size as usize);
            } else {
                return;
            }
        }
        (*this).cur_addr = NULL_ADDRESS;
    }
}

impl HeapObjectRange {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> HeapObjectRangeIterator { HeapObjectRangeIterator::with_page((*this).page) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> HeapObjectRangeIterator { HeapObjectRangeIterator::new() }
}

impl PagedSpaceObjectIterator {
    /// Advance to the next object, skipping free spaces and other fillers and
    /// skipping the special garbage section of which there is one per space.
    /// Returns nullptr when the iteration has ended.
    #[inline]
    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        loop {
            if HeapObjectRangeIterator::ne(&raw const (*this).cur, (*this).end) {
                return HeapObjectRangeIterator::deref(&mut HeapObjectRangeIterator::post_inc(&raw mut (*this).cur, 0));
            }
            if !Self::advance_to_next_page(this) {
                break;
            }
        }
        TaggedHeapObject::new()
    }
}

impl PagedSpaceBase {
    #[inline]
    pub unsafe fn contains(this: *const Self, o: TaggedObject) -> bool {
        if !is_heap_object(o) {
            return false;
        }
        BasePage::owner(BasePage::from_address_isolate(
            Isolate::from_heap(BaseSpace::heap(this as *const BaseSpace)),
            o.base.ptr(),
        )) as *const BaseSpace
            == this as *const BaseSpace
    }

    #[inline(always)]
    pub unsafe fn free_internal_no_during_sweep(this: *mut Self, start: usize, size_in_bytes: usize) -> usize {
        if size_in_bytes == 0 {
            return 0;
        }
        let wasted: usize = if !matches!((*this).executable, Executability::NOT_EXECUTABLE) {
            rt::object!(jit_page = WritableJitPage::construct(start, size_in_bytes));
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableJitPage::free_range(&raw mut free_space, jit_page, start, size_in_bytes);
            Heap::create_filler_object_at_background(BaseSpace::heap(this as *const BaseSpace), &raw const free_space);
            FreeList::free(
                (*this).base.base.free_list.arrow(),
                Isolate::from_heap(BaseSpace::heap(this as *const BaseSpace)),
                &raw const free_space,
                FreeMode::LinkCategory,
            )
        } else {
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableFreeSpace::for_non_executable_memory(&raw mut free_space, start, size_in_bytes);
            Heap::create_filler_object_at_background(BaseSpace::heap(this as *const BaseSpace), &raw const free_space);
            FreeList::free(
                (*this).base.base.free_list.arrow(),
                Isolate::from_heap(BaseSpace::heap(this as *const BaseSpace)),
                &raw const free_space,
                FreeMode::LinkCategory,
            )
        };
        let page = NormalPage::from_address(start);
        AllocationStats::decrease_allocated_bytes(
            &raw mut (*this).accounting_stats,
            size_in_bytes,
            page as *const BasePage,
        );
        FreeList::increase_wasted_bytes(Space::free_list(this as *mut Space), wasted);
        // DCHECK_GE(size_in_bytes, wasted);
        size_in_bytes.wrapping_sub(wasted)
    }

    #[inline(always)]
    pub unsafe fn free_internal_during_sweep(this: *mut Self, start: usize, size_in_bytes: usize) -> usize {
        if size_in_bytes == 0 {
            return 0;
        }
        let wasted: usize = if !matches!((*this).executable, Executability::NOT_EXECUTABLE) {
            rt::object!(jit_page = WritableJitPage::construct(start, size_in_bytes));
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableJitPage::free_range(&raw mut free_space, jit_page, start, size_in_bytes);
            Heap::create_filler_object_at_background(BaseSpace::heap(this as *const BaseSpace), &raw const free_space);
            FreeList::free(
                (*this).base.base.free_list.arrow(),
                Isolate::from_heap(BaseSpace::heap(this as *const BaseSpace)),
                &raw const free_space,
                FreeMode::DoNotLinkCategory,
            )
        } else {
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableFreeSpace::for_non_executable_memory(&raw mut free_space, start, size_in_bytes);
            Heap::create_filler_object_at_background(BaseSpace::heap(this as *const BaseSpace), &raw const free_space);
            FreeList::free(
                (*this).base.base.free_list.arrow(),
                Isolate::from_heap(BaseSpace::heap(this as *const BaseSpace)),
                &raw const free_space,
                FreeMode::DoNotLinkCategory,
            )
        };
        // DCHECK_GE(size_in_bytes, wasted);
        size_in_bytes.wrapping_sub(wasted)
    }

    /// Free a block of memory. During sweeping, we don't update the accounting
    /// stats and don't link the free list category.
    #[inline(always)]
    pub unsafe fn free(this: *mut Self, start: usize, size_in_bytes: usize) -> usize {
        // during_sweep=
        Self::free_internal_no_during_sweep(this, start, size_in_bytes)
    }

    #[inline(always)]
    pub unsafe fn free_during_sweep(this: *mut Self, start: usize, size_in_bytes: usize) -> usize {
        // during_sweep=
        Self::free_internal_during_sweep(this, start, size_in_bytes)
    }
}

impl PagedSpaceObjectIterator {
    // ----------------------------------------------------------------------------
    // PagedSpaceObjectIterator

    /// Creates a new object iterator in a given space.
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, space: *const PagedSpaceBase) {
        *(this as *mut ObjectIterator) = ObjectIterator::new();
        (*this).base.vptr = rt::table!(PAGED_SPACE_OBJECT_ITERATOR_VTABLE);
        (*this).cur = HeapObjectRangeIterator::new();
        (*this).end = HeapObjectRangeIterator::new();
        (*this).space = space;
        (*this).page_range = ConstPageRange::new(PagedSpaceBase::first_page(space), ptr::null());
        (*this).current_page = ConstPageRange::begin(&raw mut (*this).page_range);
        Heap::make_heap_iterable(heap, CompleteSweepingReason::HeapObjectIterator);
    }

    /// Slow path of next(), goes into the next page.  Returns false if the
    /// iteration has ended.
    /// We have hit the end of the page and should advance to the next block of
    /// objects.  This happens at the end of the page.
    pub unsafe fn advance_to_next_page(this: *mut Self) -> bool {
        if (*this).current_page.eq(ConstPageRange::end(&raw mut (*this).page_range)) {
            return false;
        }
        let cur_page = ConstPageIterator::deref(&mut ConstPageIterator::post_inc(&raw mut (*this).current_page, 0));
        let mut heap_objects = HeapObjectRange::new(cur_page);
        (*this).cur = HeapObjectRange::begin(&raw mut heap_objects);
        (*this).end = HeapObjectRange::end(&raw mut heap_objects);
        true
    }
}

impl PagedSpaceBase {
    // ----------------------------------------------------------------------------
    // PagedSpaceBase implementation

    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        space: AllocationSpace,
        executable: Executability,
        mut free_list: unique_ptr<FreeList, default_delete<FreeList>>,
        compaction_space_kind: CompactionSpaceKind,
    ) {
        let _free_list = rt::guard(&raw mut free_list);
        SpaceWithLinearArea::construct(
            this as *mut SpaceWithLinearArea,
            heap,
            space,
            unique_ptr::new_move(&raw mut free_list),
        );
        *(this as *mut *const rt::Table) = rt::table!(PAGED_SPACE_BASE_VTABLE);
        (*this).executable = executable;
        (*this).compaction_space_kind = compaction_space_kind;
        AllocationStats::construct(&raw mut (*this).accounting_stats);
        Mutex::construct(&raw mut (*this).space_mutex);
        (*this).committed_physical_memory = atomic::from_value(0);
        (*this).size_at_last_gc = 0;
        (*this).area_size = MemoryChunkLayout::allocatable_memory_in_memory_chunk(space);
        AllocationStats::clear(&raw mut (*this).accounting_stats);
    }

    pub unsafe fn initialize_page(this: *mut Self, mutable_page_metadata: *mut MutablePage) -> *mut NormalPage {
        let chunk = BasePage::chunk_mut(mutable_page_metadata as *mut BasePage);
        let page = sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(mutable_page_metadata);
        rt::dcheck!(
            MemoryChunkLayout::allocatable_memory_in_memory_chunk(BasePage::owner_identity(page as *const BasePage))
                == BasePage::area_size(page as *const BasePage)
        );
        // Make sure that categories are initialized before freeing the area.
        MutablePage::reset_allocation_statistics(page as *mut MutablePage);
        NormalPage::allocate_free_list_categories(page);
        NormalPage::initialize_free_list_categories(page);
        ListNode::initialize(MutablePage::list_node(page as *mut MutablePage));
        MemoryChunk::initialization_memory_fence(chunk);
        page
    }

    /// Cleans up the space, frees all pages in this space except those belonging
    /// to the initial chunk, uncommits addresses in the initial chunk.
    pub unsafe fn tear_down(this: *mut Self) {
        let is_marking =
            IsolateData::is_marking(Isolate::isolate_data_mut(Heap::isolate((*(this as *mut BaseSpace)).heap)));
        while !List::empty(&raw const (*this).base.base.memory_chunk_list) {
            let chunk = List::front_mut(&raw mut (*this).base.base.memory_chunk_list);
            List::remove(&raw mut (*this).base.base.memory_chunk_list, chunk);
            let mode: MemoryAllocatorFreeMode =
                if matches!((*(this as *mut BaseSpace)).id, AllocationSpace::NEW_SPACE | AllocationSpace::OLD_SPACE) {
                    MemoryAllocatorFreeMode::Pool
                } else {
                    MemoryAllocatorFreeMode::Immediately
                };
            if matches!(mode, MemoryAllocatorFreeMode::Pool) && is_marking {
                MutablePage::clear_liveness(chunk);
            }
            MemoryAllocator::free(Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)), mode, chunk);
        }
        AllocationStats::clear(&raw mut (*this).accounting_stats);
    }

    /// Merges {other} into the current space. Note that this modifies {other},
    /// e.g., removes its bump pointer area and resets statistics.
    pub unsafe fn merge_compaction_space(this: *mut Self, other: *mut CompactionSpace) {
        let _guard = rt::scoped(MutexGuard::new(Self::mutex(this)));
        rt::dcheck!(!matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE));
        rt::dcheck!(!matches!(BaseSpace::identity(other as *const BaseSpace), AllocationSpace::NEW_SPACE));
        // Move over pages.
        let mut it = Self::begin_mut(other as *mut Self);
        while it.ne(Self::end_mut(other as *mut Self)) {
            let p = PageIterator::deref(&mut PageIterator::post_inc(&raw mut it, 0));
            // Relinking requires the category to be unlinked.
            Self::remove_page(other as *mut Self, p);
            Self::dyn_add_page(this, p);
            // DCHECK_IMPLIES(!p->never_allocate_on_chunk(), p->available_in_free_list() ==
            //     p->AvailableInFreeListFromAllocatedBytes());
            // TODO(leszeks): Here we should allocation step, but:
            //   1. Allocation groups are currently not handled properly by the sampling
            //      allocation profiler, and
            //   2. Observers might try to take the space lock, which isn't reentrant.
            // We'll have to come up with a better solution for allocation stepping
            // before shipping, which will likely be using LocalHeap.
        }
        let is_from_client_heap = matches!(CompactionSpace::destination_heap(other), DestinationHeap::SharedSpaceHeap);
        rt::dcheck!(
            !is_from_client_heap
                || matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::SHARED_SPACE)
        );
        let range = CompactionSpace::get_new_pages(other);
        for p in rt::values(vector::begin(range).__i, vector::end(range).__i) {
            Heap::notify_old_generation_expansion(
                BaseSpace::heap(this as *const BaseSpace),
                Heap::main_thread_local_heap(BaseSpace::heap(this as *const BaseSpace)),
                BaseSpace::identity(this as *const BaseSpace),
                p as *mut MutablePage,
                if is_from_client_heap {
                    OldGenerationExpansionNotificationOrigin::FromClientHeap
                } else {
                    OldGenerationExpansionNotificationOrigin::FromSameHeap
                },
            );
        }
        rt::dcheck!(0 == Self::size(other as *const Self));
        rt::dcheck!(0 == Self::capacity(other as *const Self));
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn committed_physical_memory_2(this: *const Self) -> usize {
        if !OS::has_lazy_commits() {
            rt::dcheck!(0 == Self::committed_physical_memory(this));
            return BaseSpace::committed_memory(this as *const BaseSpace);
        }
        Self::committed_physical_memory(this)
    }

    pub unsafe fn increment_committed_physical_memory(this: *mut Self, increment_value: usize) {
        if !OS::has_lazy_commits() || increment_value == 0 {
            return;
        }
        AtomicBaseTrue::fetch_add(
            &raw mut (*this).committed_physical_memory.base,
            increment_value,
            MEMORY_ORDER_RELAXED,
        );
        // DCHECK_LT(old_value, old_value + increment_value);
    }

    pub unsafe fn decrement_committed_physical_memory(this: *mut Self, decrement_value: usize) {
        if !OS::has_lazy_commits() || decrement_value == 0 {
            return;
        }
        AtomicBaseTrue::fetch_sub(
            &raw mut (*this).committed_physical_memory.base,
            decrement_value,
            MEMORY_ORDER_RELAXED,
        );
        // DCHECK_GT(old_value, old_value - decrement_value);
    }

    pub unsafe fn contains_slow(this: *const Self, addr: usize) -> bool {
        let chunk = MemoryChunk::from_address(addr);
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while begin.ne(end) {
            let page = ConstPageIterator::deref(&raw mut begin);
            if BasePage::chunk(page as *const BasePage) == chunk as *const MemoryChunk {
                return true;
            }
            ConstPageIterator::inc(&raw mut begin);
        }
        false
    }

    pub unsafe fn refine_allocated_bytes_after_sweeping(this: *mut Self, page: *mut NormalPage) {
        check!(MutablePage::sweeping_done(page as *const MutablePage), c"page->SweepingDone()");
        // The live_byte on the page was accounted in the space allocated
        // bytes counter. After sweeping allocated_bytes() contains the
        // accurate live byte count on the page.
        let old_counter = MutablePage::live_bytes(page as *const MutablePage);
        let new_counter = BasePage::allocated_bytes(page as *const BasePage);
        rt::dcheck!(old_counter >= new_counter);
        if old_counter > new_counter {
            let counter_diff = old_counter.wrapping_sub(new_counter);
            if matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE) {
                (*this).size_at_last_gc = (*this).size_at_last_gc.wrapping_sub(counter_diff);
            }
            Self::decrease_allocated_bytes(this, counter_diff, page);
            // DCHECK_EQ(new_counter, accounting_stats.AllocatedOnPage(page));
            Self::dyn_adjust_difference_in_allocated_bytes(this, counter_diff);
        }
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            // With sticky mark-bits the counter is reset on unmarking.
            MutablePage::set_live_bytes(page as *mut MutablePage, 0);
        }
    }

    /// Remove a page if it has at least |size_in_bytes| bytes available that can
    /// be used for allocation.
    pub unsafe fn remove_page_safe(this: *mut Self, size_in_bytes: i32) -> *mut NormalPage {
        let _guard = rt::scoped(MutexGuard::new(Self::mutex(this)));
        let page = FreeList::get_page_for_size(Space::free_list(this as *mut Space), size_in_bytes as usize);
        if page.is_null() {
            return ptr::null_mut();
        }
        Self::dyn_remove_page(this, page);
        page
    }

    pub unsafe fn add_page_impl(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(!page.is_null());
        check!(MutablePage::sweeping_done(page as *const MutablePage), c"page->SweepingDone()");
        BasePage::set_owner(page as *mut BasePage, this as *mut BaseSpace);
        List::push_back(&raw mut (*this).base.base.memory_chunk_list, page as *mut MutablePage);
        BaseSpace::account_committed(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        Self::increase_capacity(this, BasePage::area_size(page as *const BasePage));
        Self::increase_allocated_bytes(this, BasePage::allocated_bytes(page as *const BasePage), page);
        Self::increment_committed_physical_memory(
            this,
            MutablePage::committed_physical_memory(page as *const MutablePage),
        );
    }

    /// Adds the page to this space and returns the number of bytes added to the
    /// free list of the space.
    pub unsafe fn add_page(this: *mut Self, page: *mut NormalPage) -> usize {
        Self::add_page_impl(this, page);
        Self::relink_free_list_categories(this, page)
    }

    #[inline(always)]
    pub unsafe fn dyn_remove_page(this: *mut Self, page: *mut NormalPage) {
        ((**(this as *const *const PagedSpaceBaseVtable)).remove_page)(this, page)
    }

    pub unsafe fn remove_page(this: *mut Self, page: *mut NormalPage) {
        check!(MutablePage::sweeping_done(page as *const MutablePage), c"page->SweepingDone()");
        List::remove(&raw mut (*this).base.base.memory_chunk_list, page as *mut MutablePage);
        Self::unlink_free_list_categories(this, page);
        // Pages are only removed from new space when they are promoted to old space
        // during a GC. This happens after sweeping as started and the allocation
        // counters have been reset.
        rt::dcheck!(
            !matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE)
                || !matches!(Heap::gc_state(BaseSpace::heap(this as *const BaseSpace)), HeapState::NOT_IN_GC)
        );
        if matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE) {
            NormalPage::release_free_list_categories(page);
        } else {
            Self::decrease_allocated_bytes(this, BasePage::allocated_bytes(page as *const BasePage), page);
            FreeList::decrease_wasted_bytes(
                Space::free_list(this as *mut Space),
                BasePage::wasted_memory(page as *const BasePage),
            );
        }
        Self::decrease_capacity(this, BasePage::area_size(page as *const BasePage));
        BaseSpace::account_uncommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        Self::decrement_committed_physical_memory(
            this,
            MutablePage::committed_physical_memory(page as *const MutablePage),
        );
    }

    pub unsafe fn reset_free_list(this: *mut Self) {
        let mut begin = Self::begin_mut(this);
        let end = Self::end_mut(this);
        while begin.ne(end) {
            let page = PageIterator::deref(&raw mut begin);
            FreeList::evict_free_list_items((*this).base.base.free_list.arrow(), page);
            PageIterator::inc(&raw mut begin);
        }
        // DCHECK(free_list->IsEmpty());
        // DCHECK_EQ(0, free_list->available());
    }

    /// Expands the space by a single page and returns true on success.
    pub unsafe fn try_expand(this: *mut Self, local_heap: *mut LocalHeap, origin: AllocationOrigin) -> bool {
        rt::dcheck!(local_heap.is_null() == matches!(origin, AllocationOrigin::GC));
        let accounted_size =
            MemoryChunkLayout::allocatable_memory_in_memory_chunk(BaseSpace::identity(this as *const BaseSpace));
        if !matches!(origin, AllocationOrigin::GC)
            && !matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE)
        {
            rt::scoped!(
                MutexGuard,
                expansion_guard = MutexGuard::new(Heap::heap_expansion_mutex((*(this as *mut BaseSpace)).heap))
            );
            if !Heap::is_old_generation_expansion_allowed(
                BaseSpace::heap(this as *const BaseSpace),
                accounted_size,
                &raw const expansion_guard,
            ) {
                return false;
            }
        }
        let allocation_mode: AllocationMode =
            if matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE)
                || matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::OLD_SPACE)
            {
                AllocationMode::TryDelayedAndPooled
            } else {
                AllocationMode::Regular
            };
        let page = MemoryAllocator::allocate_page(
            Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)),
            allocation_mode,
            this as *mut Space,
            Self::executable(this),
        );
        if page.is_null() {
            return false;
        }
        rt::dcheck!(BasePage::area_size(page as *const BasePage) == accounted_size);
        rt::object!(guard = ConcurrentAllocationMutex::construct(this));
        Self::dyn_add_page(this, page);
        if !matches!(origin, AllocationOrigin::GC)
            && !matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE)
        {
            Heap::notify_old_generation_expansion(
                BaseSpace::heap(this as *const BaseSpace),
                local_heap,
                BaseSpace::identity(this as *const BaseSpace),
                page as *mut MutablePage,
                OldGenerationExpansionNotificationOrigin::FromSameHeap,
            );
        }
        Self::free(this, BasePage::area_start(page as *const BasePage), BasePage::area_size(page as *const BasePage));
        Self::dyn_notify_new_page(this, page);
        true
    }

    /// Returns the number of total pages in this space.
    pub unsafe fn count_total_pages(this: *const Self) -> i32 {
        checked_cast_i32_isize(distance_const_page_iterator(Self::begin(this), Self::end(this)))
    }

    /// Available bytes without growing.  These are the bytes on the free list.
    /// The bytes in the linear allocation area are not included in this total
    /// because updating the stats would slow down allocation.  New pages are
    /// immediately added to the free list so they show up here.
    pub unsafe fn available(this: *const Self) -> usize {
        rt::object!(guard = ConcurrentAllocationMutex::construct(this));
        FreeList::available((*this).base.base.free_list.arrow())
    }

    /// Wasted bytes in this space.  These are just the bytes that were thrown away
    /// due to being too small to use for allocation.
    pub unsafe fn waste(this: *const Self) -> usize { FreeList::wasted_bytes((*this).base.base.free_list.arrow()) }

    pub unsafe fn remove_page_from_space(this: *mut Self, page: *mut NormalPage) {
        Self::remove_page_from_space_impl(this, page);
    }

    pub unsafe fn remove_page_from_space_impl(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(MutablePage::sweeping_done(page as *const MutablePage));
        rt::dcheck!(0 == MutablePage::live_bytes(page as *const MutablePage));
        rt::dcheck!(MutablePage::owner(page as *const MutablePage) == this as *mut Space);
        rt::dcheck!(
            !matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE)
                || MemoryChunk::is_to_page(BasePage::chunk_mut(page as *mut BasePage))
        );
        List::remove(&raw mut (*this).base.base.memory_chunk_list, page as *mut MutablePage);
        FreeList::evict_free_list_items((*this).base.base.free_list.arrow(), page);
        if matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::CODE_SPACE) {
            Isolate::remove_code_memory_chunk(
                Heap::isolate(BaseSpace::heap(this as *const BaseSpace)),
                page as *mut MutablePage,
            );
        }
        BaseSpace::account_uncommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        Self::decrement_committed_physical_memory(
            this,
            MutablePage::committed_physical_memory(page as *const MutablePage),
        );
        AllocationStats::decrease_capacity(
            &raw mut (*this).accounting_stats,
            BasePage::area_size(page as *const BasePage),
        );
    }

    pub unsafe fn get_object_iterator(
        this: *mut Self,
        heap: *mut Heap,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        let p = Malloced::operator_new(size_of::<PagedSpaceObjectIterator>()) as *mut PagedSpaceObjectIterator;
        PagedSpaceObjectIterator::construct(p, heap, this);
        unique_ptr::with_ptr(p as *mut ObjectIterator)
    }

    pub unsafe fn add_range_to_active_system_pages(this: *mut Self, page: *mut NormalPage, start: usize, end: usize) {
        let chunk = BasePage::chunk_mut(page as *mut BasePage);
        rt::dcheck!(MemoryChunk::address(chunk) <= start);
        rt::dcheck!(start < end);
        rt::dcheck!(end <= MemoryChunk::address(chunk).wrapping_add(NormalPage::PAGE_SIZE as usize));
        let added_pages = ActiveSystemPages::add(
            NormalPage::active_system_pages(page),
            MemoryChunk::offset(chunk, start),
            MemoryChunk::offset(chunk, end),
            MemoryAllocator::get_commit_page_size_bits() as usize,
        );
        Self::increment_committed_physical_memory(
            this,
            added_pages.wrapping_mul(MemoryAllocator::get_commit_page_size() as usize),
        );
    }

    pub unsafe fn reduce_active_system_pages(
        this: *mut Self,
        page: *mut NormalPage,
        active_system_pages: ActiveSystemPages,
    ) {
        let reduced_pages = ActiveSystemPages::reduce(NormalPage::active_system_pages(page), active_system_pages);
        Self::decrement_committed_physical_memory(
            this,
            reduced_pages.wrapping_mul(MemoryAllocator::get_commit_page_size() as usize),
        );
    }

    pub unsafe fn unlink_free_list_categories(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(this as *mut Space == MutablePage::owner(page as *const MutablePage));
        NormalPage::for_all_free_list_categories(page, move |category: *mut FreeListCategory| {
            FreeList::remove_category(Space::free_list(this as *mut Space), category);
        });
    }

    pub unsafe fn relink_free_list_categories(this: *mut Self, page: *mut NormalPage) -> usize {
        rt::dcheck!(this as *mut Space == MutablePage::owner(page as *const MutablePage));
        let mut added: usize = 0;
        NormalPage::for_all_free_list_categories(page, {
            let added = &raw mut added;
            move |category: *mut FreeListCategory| {
                *added = (*added).wrapping_add(FreeListCategory::available(category) as usize);
                FreeListCategory::relink(category, Space::free_list(this as *mut Space));
            }
        });
        FreeList::increase_wasted_bytes(
            Space::free_list(this as *mut Space),
            BasePage::wasted_memory(page as *const BasePage),
        );
        // DCHECK_IMPLIES(!page->never_allocate_on_chunk(), page->available_in_free_list() ==
        //     page->AvailableInFreeListFromAllocatedBytes());
        added
    }

    /// Refills the free list from the corresponding free list filled by the
    /// sweeper.
    pub unsafe fn refill_free_list(this: *mut Self) {
        // Any PagedSpace might invoke refill_free_list.
        rt::dcheck!(
            matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::OLD_SPACE)
                || matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::CODE_SPACE)
                || matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::SHARED_SPACE)
                || matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE)
                || matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::TRUSTED_SPACE)
                || matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::SHARED_TRUSTED_SPACE)
        );
        rt::dcheck!(
            !matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE)
                || Heap::is_main_thread((*(this as *mut BaseSpace)).heap)
        );
        rt::dcheck!(!Self::is_compaction_space(this));
        {
            rt::object!(
                vector<*mut NormalPage, allocator<*mut NormalPage>>,
                range =
                    Sweeper::get_all_swept_pages_safe(Heap::sweeper(BaseSpace::heap(this as *const BaseSpace)), this)
            );
            for p in rt::values(vector::begin_mut(range).__i, vector::end_mut(range).__i) {
                // We regularly sweep NEVER_ALLOCATE_ON_PAGE pages. We drop the freelist
                // entries here to make them unavailable for allocations.
                if BasePage::never_allocate_on_chunk(p as *const BasePage) {
                    FreeList::evict_free_list_items((*this).base.base.free_list.arrow(), p);
                }
                rt::object!(guard = ConcurrentAllocationMutex::construct(this));
                rt::dcheck!(this as *mut Space == MutablePage::owner(p as *const MutablePage));
                Self::refine_allocated_bytes_after_sweeping(this, p);
                Self::relink_free_list_categories(this, p);
            }
        }
    }
}

impl PagedSpace {
    pub unsafe fn create_allocator_policy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        let p = rt::operator_new(size_of::<PagedSpaceAllocatorPolicy>()) as *mut PagedSpaceAllocatorPolicy;
        PagedSpaceAllocatorPolicy::construct(p, this as *mut PagedSpaceBase, allocator);
        p as *mut AllocatorPolicy
    }
}

impl CompactionSpace {
    // -----------------------------------------------------------------------------
    // CompactionSpace implementation

    pub unsafe fn notify_new_page(this: *mut Self, page: *mut NormalPage) {
        // Incremental marking can be running on the main thread isolate, so when
        // allocating a new page for the client's compaction space we can get a black
        // allocated page. This is fine, since the page is not observed the main
        // isolate until it's merged.
        rt::dcheck!(
            !(!matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::SHARED_SPACE)
                || !matches!(Self::destination_heap(this), DestinationHeap::SharedSpaceHeap))
                || !BasePage::is_black_allocated(page as *const BasePage)
        );
        vector::push_back_copy(&raw mut (*this).new_pages, page);
    }

    pub unsafe fn refill_free_list(this: *mut Self) {
        rt::dcheck!(!matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE));
        let sweeper = Heap::sweeper(BaseSpace::heap(this as *const BaseSpace));
        let mut added: usize = 0;
        let mut p: *mut NormalPage = ptr::null_mut();
        while added <= PagedSpaceBase::COMPACTION_MEMORY_WANTED
            && !({
                p = Sweeper::get_swept_page_safe(sweeper, this as *mut PagedSpaceBase);
                p
            })
            .is_null()
        {
            // We regularly sweep NEVER_ALLOCATE_ON_PAGE pages. We drop the freelist
            // entries here to make them unavailable for allocations.
            if BasePage::never_allocate_on_chunk(p as *const BasePage) {
                FreeList::evict_free_list_items(Space::free_list(this as *mut Space), p);
            }
            // Only during compaction pages can actually change ownership. This is
            // safe because there exists no other competing action on the page links
            // during compaction.
            rt::dcheck!(this as *mut Space != MutablePage::owner(p as *const MutablePage));
            let owner = MutablePage::owner(p as *const MutablePage) as *mut PagedSpace;
            let _guard = rt::scoped(MutexGuard::new(PagedSpaceBase::mutex(owner as *mut PagedSpaceBase)));
            PagedSpaceBase::refine_allocated_bytes_after_sweeping(owner as *mut PagedSpaceBase, p);
            PagedSpaceBase::remove_page(owner as *mut PagedSpaceBase, p);
            added = added.wrapping_add(PagedSpaceBase::add_page(this as *mut PagedSpaceBase, p));
            added = added.wrapping_add(BasePage::wasted_memory(p as *const BasePage));
        }
    }
}

impl CompactionSpaceCollection {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, mut compaction_space_kind: CompactionSpaceKind) {
        CompactionSpace::construct(
            &raw mut (*this).old_space,
            heap,
            AllocationSpace::OLD_SPACE,
            Executability::NOT_EXECUTABLE,
            compaction_space_kind,
            DestinationHeap::SameHeap,
        );
        CompactionSpace::construct(
            &raw mut (*this).code_space,
            heap,
            AllocationSpace::CODE_SPACE,
            Executability::EXECUTABLE,
            compaction_space_kind,
            DestinationHeap::SameHeap,
        );
        OptionalCompactionSpace::construct(&raw mut (*this).shared_space);
        CompactionSpace::construct(
            &raw mut (*this).trusted_space,
            heap,
            AllocationSpace::TRUSTED_SPACE,
            Executability::NOT_EXECUTABLE,
            compaction_space_kind,
            DestinationHeap::SameHeap,
        );
        if Isolate::has_shared_space(Heap::isolate(heap)) {
            let dest_heap: DestinationHeap = if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
                DestinationHeap::SameHeap
            } else {
                DestinationHeap::SharedSpaceHeap
            };
            OptionalCompactionSpace::emplace_heap(
                &raw mut (*this).shared_space,
                &mut Isolate::heap_mut(Isolate::shared_space_isolate(Heap::isolate(heap))),
                &mut AllocationSpace::SHARED_SPACE,
                &mut Executability::NOT_EXECUTABLE,
                &raw mut compaction_space_kind,
                &raw const dest_heap,
            );
        }
    }
}

impl OldSpace {
    // -----------------------------------------------------------------------------
    // OldSpace implementation

    pub unsafe fn add_promoted_page(this: *mut Self, page: *mut NormalPage, free_mode: FreeMode) {
        rt::dcheck!(BasePage::area_size(page as *const BasePage) == BasePage::allocated_bytes(page as *const BasePage));
        if V8_FLAGS.minor_ms.to_value() {
            // Reset the page's allocated bytes. The page will be swept and the
            // allocated bytes will be updated to match the live bytes.
            BasePage::decrease_allocated_bytes(page as *mut BasePage, BasePage::area_size(page as *const BasePage));
        }
        PagedSpaceBase::add_page_impl(this as *mut PagedSpaceBase, page);
        if matches!(free_mode, FreeMode::LinkCategory) {
            PagedSpaceBase::relink_free_list_categories(this as *mut PagedSpaceBase, page);
        }
    }

    pub unsafe fn relink_quarantined_page_free_list(
        this: *mut Self,
        page: *mut NormalPage,
        filler_size_on_page: usize,
    ) {
        let _guard = rt::scoped(MutexGuard::new(PagedSpaceBase::mutex(this as *mut PagedSpaceBase)));
        rt::dcheck!(this as *mut Space == MutablePage::owner(page as *const MutablePage));
        rt::dcheck!(MutablePage::sweeping_done(page as *const MutablePage));
        rt::dcheck!(MutablePage::live_bytes(page as *const MutablePage) == 0);
        // DCHECK_EQ(accounting_stats.AllocatedOnPage(page),
        //     MemoryChunkLayout::allocatable_memory_in_memory_chunk(OLD_SPACE));
        PagedSpaceBase::decrease_allocated_bytes(this as *mut PagedSpaceBase, filler_size_on_page, page);
        PagedSpaceBase::relink_free_list_categories(this as *mut PagedSpaceBase, page);
    }
}

impl StickySpace {
    // -----------------------------------------------------------------------------
    // StickySpace implementation

    pub unsafe fn adjust_difference_in_allocated_bytes(this: *mut Self, diff: usize) {
        rt::dcheck!((*this).allocated_old_size >= diff);
        (*this).allocated_old_size = (*this).allocated_old_size.wrapping_sub(diff);
    }
}
