// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/new-spaces-inl.h, src/heap/new-spaces.cc, src/heap/new-spaces.h

use std::ptr;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{Delete, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseUsizePair, optional, optional_2};
use crate::lib::utility::{pair, swap_mut};
use crate::lib::vector::VectorI32PairUsize;
use crate::src::base::atomic_utils::{AsAtomicImplCastHelper, AsAtomicWord};
use crate::src::base::flags::bitor;
use crate::src::base::logging::{check, check_not_null, unreachable};
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize};
use crate::src::common::globals::{
    AllocationAlignment, AllocationSpace, AllocationType, CompactionSpaceKind, Executability,
};
use crate::src::copies::lib::utility::swap_mut_mutable_page;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FreeList, FreeMode};
use crate::src::heap::heap::{Heap, HeapState};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::list::{List, ListNode};
use crate::src::heap::main_allocator::{
    AllocatorPolicy, MainAllocator, PagedNewSpaceAllocatorPolicy, SemiSpaceNewSpaceAllocatorPolicy,
};
use crate::src::heap::memory_allocator::{AllocationMode, MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::spaces::{ConstPageIterator, ObjectIterator, PageIterator, PageRange, Space, SpaceWithLinearArea};
use crate::src::heap::zapping::{should_zap_garbage, zap_block, zap_value};
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::utils::allocation::Malloced;
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_usize_i32, src::heap::heap_allocator::HeapAllocator};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SemiSpaceId {
    FromSpace = 0,
    ToSpace = 1,
}

/// -----------------------------------------------------------------------------
/// SemiSpace in young generation
///
/// A SemiSpace is a contiguous chunk of memory holding page-like memory chunks.
/// The mark-compact collector  uses the memory of the first page in the from
/// space as a marking stack when tracing live objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpace {
    pub base: Space,
    /// The currently committed space capacity.
    pub current_capacity: usize,
    pub committed_physical_memory: usize,
    pub id: SemiSpaceId,
    pub current_page: *mut NormalPage,
    /// The number of quarantined pages in this space. Those pages are at the front
    /// of memory_chunk_list.
    pub quarantined_pages_count: usize,
}

impl SemiSpace {
    #[inline]
    pub unsafe fn is_committed(this: *const Self) -> bool { !List::empty(&raw const (*this).base.memory_chunk_list) }

    /// Returns the start address of the first page of the space.
    #[inline]
    pub unsafe fn space_start(this: *const Self) -> usize {
        let page = Self::first_page(this);
        if !page.is_null() { BasePage::area_start(page as *const BasePage) } else { NULL_ADDRESS }
    }

    #[inline]
    pub unsafe fn current_page(this: *const Self) -> *mut NormalPage { (*this).current_page }

    /// Returns the start address of the current page of the space.
    #[inline]
    pub unsafe fn page_low(this: *const Self) -> usize { BasePage::area_start((*this).current_page as *const BasePage) }

    /// Returns one past the end address of the current page of the space.
    #[inline]
    pub unsafe fn page_high(this: *const Self) -> usize { BasePage::area_end((*this).current_page as *const BasePage) }

    /// Returns the current capacity of the semispace.
    #[inline]
    pub unsafe fn current_capacity(this: *const Self) -> usize { (*this).current_capacity }

    /// Returns the current capacity of the semispace using an atomic load.
    #[inline]
    pub unsafe fn current_capacity_safe(this: *const Self) -> usize {
        AsAtomicWord::relaxed_load(&raw const (*this).current_capacity)
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> SemiSpaceId { (*this).id }

    // If we don't have these here then SemiSpace will be abstract.  However
    // they should never be called:

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { unreachable!() }

    #[inline]
    pub unsafe fn size_of_objects(this: *const Self) -> usize { Self::size(this) }

    #[inline]
    pub unsafe fn available(this: *const Self) -> usize { unreachable!() }

    #[inline]
    pub unsafe fn first_page_mut(this: *mut Self) -> *mut NormalPage {
        sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(List::front_mut(
            &raw mut (*this).base.memory_chunk_list,
        ))
    }

    #[inline]
    pub unsafe fn last_page_mut(this: *mut Self) -> *mut NormalPage {
        sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(List::back_mut(
            &raw mut (*this).base.memory_chunk_list,
        ))
    }

    #[inline]
    pub unsafe fn first_page(this: *const Self) -> *const NormalPage {
        List::<MutablePage>::front(&raw const (*this).base.memory_chunk_list) as *const NormalPage
    }

    #[inline]
    pub unsafe fn last_page(this: *const Self) -> *const NormalPage {
        List::<MutablePage>::back(&raw const (*this).base.memory_chunk_list) as *const NormalPage
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> PageIterator { PageIterator::new(Self::first_page_mut(this)) }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> PageIterator { PageIterator::new(ptr::null_mut()) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> ConstPageIterator { ConstPageIterator::new(Self::first_page(this)) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ConstPageIterator { ConstPageIterator::new(ptr::null()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceVtable {
    pub committed_memory: unsafe fn(*const SemiSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const SemiSpace) -> usize,
    pub size: unsafe fn(*const SemiSpace) -> usize,
    pub destroy: unsafe fn(*mut SemiSpace),
    pub delete: unsafe fn(*mut SemiSpace),
    pub size_of_objects: unsafe fn(*const SemiSpace) -> usize,
    pub available: unsafe fn(*const SemiSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut SemiSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut SemiSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut SemiSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const SemiSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const SemiSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut SemiSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut SemiSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut SemiSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut SemiSpace, usize),
}

pub static SEMI_SPACE_VTABLE: rt::Const<(rt::VTable<SemiSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SemiSpaceVtable {
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: SemiSpace::committed_physical_memory,
        size: SemiSpace::size,
        destroy: SemiSpace::destroy,
        delete: |p0| unsafe {
            SemiSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: SemiSpace::size_of_objects,
        available: SemiSpace::available,
        get_object_iterator: SemiSpace::get_object_iterator,
        first_page: SemiSpace::first_page_mut,
        last_page: SemiSpace::last_page_mut,
        first_page_2: SemiSpace::first_page,
        last_page_2: SemiSpace::last_page,
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: SemiSpace::initialize_page,
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
    },
},));

/// A SemiSpaceObjectIterator is an ObjectIterator that iterates over the active
/// semispace of the heap's new space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceObjectIterator {
    pub base: ObjectIterator,
    pub current_page: *const NormalPage,
    pub current_object: usize,
}

impl SemiSpaceObjectIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectIterator::destroy(this as *mut ObjectIterator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceObjectIteratorVtable {
    pub destroy: unsafe fn(*mut SemiSpaceObjectIterator),
    pub delete: unsafe fn(*mut SemiSpaceObjectIterator),
    pub next: unsafe fn(*mut SemiSpaceObjectIterator) -> TaggedHeapObject,
}

pub static SEMI_SPACE_OBJECT_ITERATOR_VTABLE: rt::Const<(rt::VTable<SemiSpaceObjectIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SemiSpaceObjectIteratorVtable {
            destroy: SemiSpaceObjectIterator::destroy,
            delete: |p0| unsafe {
                SemiSpaceObjectIterator::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            next: SemiSpaceObjectIterator::next,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewSpace {
    pub base: SpaceWithLinearArea,
    pub mutex: Mutex,
}

impl NewSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(NEW_SPACE_VTABLE);
        Mutex::destroy(&raw mut (*this).mutex);
        SpaceWithLinearArea::destroy(this as *mut SpaceWithLinearArea);
    }

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).mutex }

    #[inline(always)]
    pub unsafe fn contains(this: *const Self, object: TaggedHeapObject) -> bool {
        ((**(this as *const *const NewSpaceVtable)).contains)(this, rt::same_bytes(object))
    }

    #[inline(always)]
    pub unsafe fn contains_slow(this: *const Self, a: usize) -> bool {
        ((**(this as *const *const NewSpaceVtable)).contains_slow)(this, a)
    }

    #[inline(always)]
    pub unsafe fn capacity(this: *const Self) -> usize { ((**(this as *const *const NewSpaceVtable)).capacity)(this) }

    #[inline(always)]
    pub unsafe fn total_capacity(this: *const Self) -> usize {
        ((**(this as *const *const NewSpaceVtable)).total_capacity)(this)
    }

    #[inline(always)]
    pub unsafe fn minimum_capacity(this: *const Self) -> usize {
        ((**(this as *const *const NewSpaceVtable)).minimum_capacity)(this)
    }

    #[inline(always)]
    pub unsafe fn maximum_capacity(this: *const Self) -> usize {
        ((**(this as *const *const NewSpaceVtable)).maximum_capacity)(this)
    }

    #[inline(always)]
    pub unsafe fn allocated_since_last_gc(this: *const Self) -> usize {
        ((**(this as *const *const NewSpaceVtable)).allocated_since_last_gc)(this)
    }

    /// Grow the capacity of the space.
    #[inline(always)]
    pub unsafe fn grow(this: *mut Self, new_capacity: usize) {
        ((**(this as *const *const NewSpaceVtable)).grow)(this, new_capacity)
    }

    #[inline(always)]
    pub unsafe fn make_iterable(this: *mut Self) { ((**(this as *const *const NewSpaceVtable)).make_iterable)(this) }

    #[inline(always)]
    pub unsafe fn begin(this: *mut Self) -> PageIterator { ((**(this as *const *const NewSpaceVtable)).begin)(this) }

    #[inline(always)]
    pub unsafe fn end(this: *mut Self) -> PageIterator { ((**(this as *const *const NewSpaceVtable)).end)(this) }

    #[inline(always)]
    pub unsafe fn dyn_garbage_collection_prologue(this: *mut Self) {
        ((**(this as *const *const NewSpaceVtable)).garbage_collection_prologue)(this)
    }

    #[inline]
    pub unsafe fn garbage_collection_prologue(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn garbage_collection_epilogue(this: *mut Self) {
        ((**(this as *const *const NewSpaceVtable)).garbage_collection_epilogue)(this)
    }

    #[inline(always)]
    pub unsafe fn is_promotion_candidate(this: *const Self, page: *const MutablePage) -> bool {
        ((**(this as *const *const NewSpaceVtable)).is_promotion_candidate)(this, page)
    }

    #[inline(always)]
    pub unsafe fn grow_to_maximum_capacity_for_testing(this: *mut Self) {
        ((**(this as *const *const NewSpaceVtable)).grow_to_maximum_capacity_for_testing)(this)
    }

    pub const ALLOCATION_BUFFER_PARKING_THRESHOLD: i32 = 4 * KB;

    #[inline(always)]
    pub unsafe fn remove_page(this: *mut Self, page: *mut NormalPage) {
        ((**(this as *const *const NewSpaceVtable)).remove_page)(this, page)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewSpaceVtable {
    pub committed_memory: unsafe fn(*const NewSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const NewSpace) -> usize,
    pub size: unsafe fn(*const NewSpace) -> usize,
    pub destroy: unsafe fn(*mut NewSpace),
    pub delete: unsafe fn(*mut NewSpace),
    pub size_of_objects: unsafe fn(*const NewSpace) -> usize,
    pub available: unsafe fn(*const NewSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut NewSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut NewSpace) -> *mut MutablePage,
    pub last_page: unsafe fn(*mut NewSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const NewSpace) -> *const MutablePage,
    pub last_page_2: unsafe fn(*const NewSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut NewSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut NewSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut NewSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut NewSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut NewSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub contains: unsafe fn(*const NewSpace, usize) -> bool,
    pub contains_slow: unsafe fn(*const NewSpace, usize) -> bool,
    pub capacity: unsafe fn(*const NewSpace) -> usize,
    pub total_capacity: unsafe fn(*const NewSpace) -> usize,
    pub minimum_capacity: unsafe fn(*const NewSpace) -> usize,
    pub maximum_capacity: unsafe fn(*const NewSpace) -> usize,
    pub allocated_since_last_gc: unsafe fn(*const NewSpace) -> usize,
    pub grow: unsafe fn(*mut NewSpace, usize),
    pub make_iterable: unsafe fn(*mut NewSpace),
    pub begin: unsafe fn(*mut NewSpace) -> PageIterator,
    pub end: unsafe fn(*mut NewSpace) -> PageIterator,
    pub begin_2: unsafe fn(*const NewSpace) -> ConstPageIterator,
    pub end_2: unsafe fn(*const NewSpace) -> ConstPageIterator,
    pub first_allocatable_address: unsafe fn(*const NewSpace) -> usize,
    pub garbage_collection_prologue: unsafe fn(*mut NewSpace),
    pub garbage_collection_epilogue: unsafe fn(*mut NewSpace),
    pub is_promotion_candidate: unsafe fn(*const NewSpace, *const MutablePage) -> bool,
    pub grow_to_maximum_capacity_for_testing: unsafe fn(*mut NewSpace),
    pub remove_page: unsafe fn(*mut NewSpace, *mut NormalPage),
}

pub static NEW_SPACE_VTABLE: rt::Const<(rt::VTable<NewSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NewSpaceVtable {
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        destroy: NewSpace::destroy,
        delete: |p0| unsafe {
            NewSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
        available: |p0| rt::pure_virtual(),
        get_object_iterator: |p0, p1| rt::pure_virtual(),
        first_page: |p0| unsafe { Space::first_page_mut(p0 as *mut Space) },
        last_page: |p0| unsafe { Space::last_page_mut(p0 as *mut Space) },
        first_page_2: |p0| unsafe { Space::first_page(p0 as *const Space) },
        last_page_2: |p0| unsafe { Space::last_page(p0 as *const Space) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: |p0, p1| rt::pure_virtual(),
        contains: |p0, p1| rt::pure_virtual(),
        contains_slow: |p0, p1| rt::pure_virtual(),
        capacity: |p0| rt::pure_virtual(),
        total_capacity: |p0| rt::pure_virtual(),
        minimum_capacity: |p0| rt::pure_virtual(),
        maximum_capacity: |p0| rt::pure_virtual(),
        allocated_since_last_gc: |p0| rt::pure_virtual(),
        grow: |p0, p1| rt::pure_virtual(),
        make_iterable: |p0| rt::pure_virtual(),
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        begin_2: |p0| rt::pure_virtual(),
        end_2: |p0| rt::pure_virtual(),
        first_allocatable_address: |p0| rt::pure_virtual(),
        garbage_collection_prologue: NewSpace::garbage_collection_prologue,
        garbage_collection_epilogue: |p0| rt::pure_virtual(),
        is_promotion_candidate: |p0, p1| rt::pure_virtual(),
        grow_to_maximum_capacity_for_testing: |p0| rt::pure_virtual(),
        remove_page: |p0, p1| rt::pure_virtual(),
    },
},));

// -----------------------------------------------------------------------------
// The young generation space.
//
// The new space consists of a contiguous pair of semispaces.  It simply
// forwards most functions to the appropriate semispace.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpace {
    pub base: NewSpace,
    /// The semispaces.
    pub to_space: SemiSpace,
    pub from_space: SemiSpace,
    /// Bump pointer for allocation. to_space.page_low() <= allocation_top <=
    /// to_space.page_high() always holds.
    pub allocation_top: usize,
    pub parked_allocation_buffers: VectorI32PairUsize,
    /// Current overall size of objects that were quarantined in the last GC.
    pub quarantined_size: usize,
    /// Size right after the last GC. Used for computing `allocated_since_last_gc()`.
    pub size_after_last_gc: usize,
    /// The minimum semi space capacity. A semi space cannot shrink below this
    /// size.
    pub minimum_capacity: usize,
    /// The maximum capacity of a semi space. A space cannot grow beyond that size.
    pub maximum_capacity: usize,
    /// Used to govern object promotion during mark-compact collection.
    pub age_mark: usize,
    /// The target capacity of a semi space.
    pub target_capacity: usize,
}

impl SemiSpaceNewSpace {
    #[inline]
    // DCHECK(!v8_flags.minor_ms);
    pub unsafe fn from(space: *mut NewSpace) -> *mut Self { space as *mut Self }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SemiSpaceNewSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI32PairUsize::destroy(&raw mut (*this).parked_allocation_buffers);
        SemiSpace::destroy(&raw mut (*this).from_space);
        SemiSpace::destroy(&raw mut (*this).to_space);
        NewSpace::destroy(this as *mut NewSpace);
    }

    #[inline]
    pub unsafe fn size_of_objects(this: *const Self) -> usize { Self::size(this) }

    /// Return the allocatable capacity of a semispace.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        let actual_capacity = SemiSpace::current_capacity(&raw const (*this).to_space).max((*this).target_capacity);
        (actual_capacity / NormalPage::PAGE_SIZE as usize)
            .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
    }

    /// Return the capacity of pages currently used for allocations. This is
    /// a capped overapproximation of the size of objects.
    #[inline]
    pub unsafe fn current_capacity_safe(this: *const Self) -> usize {
        (SemiSpace::current_capacity_safe(&raw const (*this).to_space) / NormalPage::PAGE_SIZE as usize)
            .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
    }

    /// Return the current size of a semispace, allocatable and non-allocatable
    /// memory.
    #[inline]
    pub unsafe fn total_capacity(this: *const Self) -> usize { (*this).target_capacity }

    /// Committed memory for NewSpace is the committed memory of both semi-spaces
    /// combined.
    #[inline]
    pub unsafe fn committed_memory(this: *const Self) -> usize {
        BaseSpace::committed_memory(&raw const (*this).from_space.base.base)
            .wrapping_add(BaseSpace::committed_memory(&raw const (*this).to_space.base.base))
    }

    #[inline]
    pub unsafe fn reached_target_capacity(this: *const Self) -> bool {
        (*this).to_space.current_capacity >= (*this).target_capacity
    }

    /// Return the maximum capacity of a semispace.
    #[inline]
    pub unsafe fn maximum_capacity(this: *const Self) -> usize { (*this).maximum_capacity }

    /// Returns the minimum capacity of a semispace.
    #[inline]
    pub unsafe fn minimum_capacity(this: *const Self) -> usize { (*this).minimum_capacity }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(this: *const Self) -> usize {
        SemiSpace::space_start(&raw const (*this).to_space)
    }

    /// Get the age mark of the inactive semispace.
    #[inline]
    pub unsafe fn age_mark(this: *const Self) -> usize { (*this).age_mark }

    #[inline]
    pub unsafe fn first_page_mut(this: *mut Self) -> *mut NormalPage {
        SemiSpace::first_page_mut(&raw mut (*this).to_space)
    }

    #[inline]
    pub unsafe fn last_page_mut(this: *mut Self) -> *mut NormalPage {
        SemiSpace::last_page_mut(&raw mut (*this).to_space)
    }

    #[inline]
    pub unsafe fn first_page(this: *const Self) -> *const NormalPage {
        SemiSpace::first_page(&raw const (*this).to_space)
    }

    #[inline]
    pub unsafe fn last_page(this: *const Self) -> *const NormalPage {
        SemiSpace::last_page(&raw const (*this).to_space)
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> PageIterator { SemiSpace::begin_mut(&raw mut (*this).to_space) }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> PageIterator { SemiSpace::end_mut(&raw mut (*this).to_space) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> ConstPageIterator { SemiSpace::begin(&raw const (*this).to_space) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ConstPageIterator { SemiSpace::end(&raw const (*this).to_space) }

    #[inline]
    pub unsafe fn from_space_mut(this: *mut Self) -> *mut SemiSpace { &raw mut (*this).from_space }

    #[inline]
    pub unsafe fn from_space(this: *const Self) -> *const SemiSpace { &raw const (*this).from_space }

    #[inline]
    pub unsafe fn to_space_mut(this: *mut Self) -> *mut SemiSpace { &raw mut (*this).to_space }

    #[inline]
    pub unsafe fn to_space(this: *const Self) -> *const SemiSpace { &raw const (*this).to_space }

    #[inline]
    pub unsafe fn quarantined_size(this: *const Self) -> usize { (*this).quarantined_size }

    #[inline]
    pub unsafe fn quarantined_page_count(this: *const Self) -> usize { (*this).to_space.quarantined_pages_count }

    #[inline]
    pub unsafe fn set_quarantined_size(this: *mut Self, quarantined_size: usize) {
        (*this).quarantined_size = quarantined_size;
    }

    #[inline]
    pub unsafe fn is_from_space_committed(this: *const Self) -> bool {
        SemiSpace::is_committed(&raw const (*this).from_space)
    }

    #[inline]
    pub unsafe fn reset_allocation_top_to_current_page_start(this: *mut Self) {
        (*this).allocation_top = if !SemiSpace::current_page(&raw const (*this).to_space).is_null() {
            SemiSpace::page_low(&raw const (*this).to_space)
        } else {
            NULL_ADDRESS
        };
    }

    #[inline]
    pub unsafe fn set_allocation_top(this: *mut Self, top: usize) { (*this).allocation_top = top; }

    #[inline]
    pub unsafe fn allocation_top(this: *const Self) -> usize { (*this).allocation_top }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpaceVtable {
    pub committed_memory: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub size: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub destroy: unsafe fn(*mut SemiSpaceNewSpace),
    pub delete: unsafe fn(*mut SemiSpaceNewSpace),
    pub size_of_objects: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub available: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut SemiSpaceNewSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut SemiSpaceNewSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut SemiSpaceNewSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const SemiSpaceNewSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const SemiSpaceNewSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut SemiSpaceNewSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut SemiSpaceNewSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut SemiSpaceNewSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut SemiSpaceNewSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut SemiSpaceNewSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub contains: unsafe fn(*const SemiSpaceNewSpace, usize) -> bool,
    pub contains_slow: unsafe fn(*const SemiSpaceNewSpace, usize) -> bool,
    pub capacity: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub total_capacity: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub minimum_capacity: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub maximum_capacity: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub allocated_since_last_gc: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub grow: unsafe fn(*mut SemiSpaceNewSpace, usize),
    pub make_iterable: unsafe fn(*mut SemiSpaceNewSpace),
    pub begin: unsafe fn(*mut SemiSpaceNewSpace) -> PageIterator,
    pub end: unsafe fn(*mut SemiSpaceNewSpace) -> PageIterator,
    pub begin_2: unsafe fn(*const SemiSpaceNewSpace) -> ConstPageIterator,
    pub end_2: unsafe fn(*const SemiSpaceNewSpace) -> ConstPageIterator,
    pub first_allocatable_address: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub garbage_collection_prologue: unsafe fn(*mut SemiSpaceNewSpace),
    pub garbage_collection_epilogue: unsafe fn(*mut SemiSpaceNewSpace),
    pub is_promotion_candidate: unsafe fn(*const SemiSpaceNewSpace, *const MutablePage) -> bool,
    pub grow_to_maximum_capacity_for_testing: unsafe fn(*mut SemiSpaceNewSpace),
    pub remove_page: unsafe fn(*mut SemiSpaceNewSpace, *mut NormalPage),
}

pub static SEMI_SPACE_NEW_SPACE_VTABLE: rt::Const<(rt::VTable<SemiSpaceNewSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SemiSpaceNewSpaceVtable {
            committed_memory: SemiSpaceNewSpace::committed_memory,
            committed_physical_memory: SemiSpaceNewSpace::committed_physical_memory,
            size: SemiSpaceNewSpace::size,
            destroy: SemiSpaceNewSpace::destroy,
            delete: |p0| unsafe {
                SemiSpaceNewSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: SemiSpaceNewSpace::size_of_objects,
            available: SemiSpaceNewSpace::available,
            get_object_iterator: SemiSpaceNewSpace::get_object_iterator,
            first_page: SemiSpaceNewSpace::first_page_mut,
            last_page: SemiSpaceNewSpace::last_page_mut,
            first_page_2: SemiSpaceNewSpace::first_page,
            last_page_2: SemiSpaceNewSpace::last_page,
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            create_allocator_policy: SemiSpaceNewSpace::create_allocator_policy,
            contains: |p0, p1| unsafe { SemiSpaceNewSpace::contains(p0, rt::same_bytes(p1)) },
            contains_slow: SemiSpaceNewSpace::contains_slow,
            capacity: SemiSpaceNewSpace::capacity,
            total_capacity: SemiSpaceNewSpace::total_capacity,
            minimum_capacity: SemiSpaceNewSpace::minimum_capacity,
            maximum_capacity: SemiSpaceNewSpace::maximum_capacity,
            allocated_since_last_gc: SemiSpaceNewSpace::allocated_since_last_gc,
            grow: SemiSpaceNewSpace::grow,
            make_iterable: SemiSpaceNewSpace::make_iterable,
            begin: SemiSpaceNewSpace::begin_mut,
            end: SemiSpaceNewSpace::end_mut,
            begin_2: SemiSpaceNewSpace::begin,
            end_2: SemiSpaceNewSpace::end,
            first_allocatable_address: SemiSpaceNewSpace::first_allocatable_address,
            garbage_collection_prologue: SemiSpaceNewSpace::garbage_collection_prologue,
            garbage_collection_epilogue: SemiSpaceNewSpace::garbage_collection_epilogue,
            is_promotion_candidate: SemiSpaceNewSpace::is_promotion_candidate,
            grow_to_maximum_capacity_for_testing: SemiSpaceNewSpace::grow_to_maximum_capacity_for_testing,
            remove_page: SemiSpaceNewSpace::remove_page,
        },
    },));

rt::forward!(SemiSpaceNewSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

// -----------------------------------------------------------------------------
// PagedNewSpace

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceForNewSpace {
    pub base: PagedSpaceBase,
    pub min_capacity: usize,
    pub max_capacity: usize,
    pub target_capacity: usize,
    pub current_capacity: usize,
    pub last_lab_page: *mut NormalPage,
}

impl PagedSpaceForNewSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PagedSpaceBase::destroy(this as *mut PagedSpaceBase); }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) { PagedSpaceBase::tear_down(this as *mut PagedSpaceBase); }

    /// Return the minimum capacity of the space.
    #[inline]
    pub unsafe fn minimum_capacity(this: *const Self) -> usize { (*this).min_capacity }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn maximum_capacity(this: *const Self) -> usize { (*this).max_capacity }

    #[inline]
    pub unsafe fn total_capacity(this: *const Self) -> usize { (*this).target_capacity }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(this: *const Self) -> usize {
        BasePage::area_start(PagedSpaceBase::first_page(this as *const PagedSpaceBase) as *const BasePage)
    }

    /// Reset the allocation pointer.
    #[inline]
    pub unsafe fn garbage_collection_epilogue(this: *mut Self) {
        (*this).base.size_at_last_gc = PagedSpaceBase::size(this as *const PagedSpaceBase);
        (*this).last_lab_page = ptr::null_mut();
    }

    #[inline]
    pub unsafe fn make_iterable(this: *mut Self) {
        FreeList::repair_lists(Space::free_list(this as *mut Space), BaseSpace::heap(this as *const BaseSpace));
    }

    #[inline]
    // DCHECK_LE(free_list->wasted_bytes(), current_capacity);
    pub unsafe fn usable_capacity(this: *const Self) -> usize {
        (*this).current_capacity.wrapping_sub(FreeList::wasted_bytes((*(this as *const Space)).free_list.arrow()))
    }

    #[inline]
    pub unsafe fn create_allocator_policy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceForNewSpaceVtable {
    pub committed_memory: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub size: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub destroy: unsafe fn(*mut PagedSpaceForNewSpace),
    pub delete: unsafe fn(*mut PagedSpaceForNewSpace),
    pub size_of_objects: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub available: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut PagedSpaceForNewSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut PagedSpaceForNewSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut PagedSpaceForNewSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const PagedSpaceForNewSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const PagedSpaceForNewSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut PagedSpaceForNewSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut PagedSpaceForNewSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut PagedSpaceForNewSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut PagedSpaceForNewSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut PagedSpaceForNewSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub remove_page_from_space: unsafe fn(*mut PagedSpaceForNewSpace, *mut NormalPage),
    pub add_page: unsafe fn(*mut PagedSpaceForNewSpace, *mut NormalPage) -> usize,
    pub remove_page: unsafe fn(*mut PagedSpaceForNewSpace, *mut NormalPage),
    pub refill_free_list: unsafe fn(*mut PagedSpaceForNewSpace),
    pub adjust_difference_in_allocated_bytes: unsafe fn(*mut PagedSpaceForNewSpace, usize),
    pub snapshotable: unsafe fn(*const PagedSpaceForNewSpace) -> bool,
    pub notify_new_page: unsafe fn(*mut PagedSpaceForNewSpace, *mut NormalPage),
}

pub static PAGED_SPACE_FOR_NEW_SPACE_VTABLE: rt::Const<(rt::VTable<PagedSpaceForNewSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PagedSpaceForNewSpaceVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                PagedSpaceBase::committed_physical_memory_2(p0 as *const PagedSpaceBase)
            },
            size: |p0| unsafe { PagedSpaceBase::size(p0 as *const PagedSpaceBase) },
            destroy: PagedSpaceForNewSpace::destroy,
            delete: |p0| unsafe {
                PagedSpaceForNewSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: |p0| unsafe { Space::size_of_objects(p0 as *const Space) },
            available: PagedSpaceForNewSpace::available,
            get_object_iterator: |p0, p1| unsafe { PagedSpaceBase::get_object_iterator(p0 as *mut PagedSpaceBase, p1) },
            first_page: |p0| unsafe { PagedSpaceBase::first_page_mut(p0 as *mut PagedSpaceBase) },
            last_page: |p0| unsafe { PagedSpaceBase::last_page_mut(p0 as *mut PagedSpaceBase) },
            first_page_2: |p0| unsafe { PagedSpaceBase::first_page(p0 as *const PagedSpaceBase) },
            last_page_2: |p0| unsafe { PagedSpaceBase::last_page(p0 as *const PagedSpaceBase) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: PagedSpaceForNewSpace::initialize_page,
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            create_allocator_policy: PagedSpaceForNewSpace::create_allocator_policy,
            remove_page_from_space: PagedSpaceForNewSpace::remove_page_from_space,
            add_page: PagedSpaceForNewSpace::add_page,
            remove_page: PagedSpaceForNewSpace::remove_page,
            refill_free_list: |p0| unsafe { PagedSpaceBase::refill_free_list(p0 as *mut PagedSpaceBase) },
            adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
                PagedSpaceBase::adjust_difference_in_allocated_bytes(p0 as *mut PagedSpaceBase, p1)
            },
            snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
            notify_new_page: |p0, p1| unsafe { PagedSpaceBase::notify_new_page(p0 as *mut PagedSpaceBase, p1) },
        },
    },));

/// TODO(v8:12612): PagedNewSpace is a bridge between the NewSpace interface and
/// the PagedSpaceForNewSpace implementation. Once we settle on a single new
/// space implementation, we can merge these 3 classes into 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpace {
    pub base: NewSpace,
    pub paged_space: PagedSpaceForNewSpace,
}

impl PagedNewSpace {
    #[inline]
    // DCHECK(v8_flags.minor_ms);
    pub unsafe fn from(space: *mut NewSpace) -> *mut Self { space as *mut Self }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PagedNewSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn contains_slow(this: *const Self, a: usize) -> bool {
        PagedSpaceBase::contains_slow(&raw const (*this).paged_space.base, a)
    }

    /// Grow the capacity of the space.
    #[inline]
    pub unsafe fn grow(this: *mut Self, new_capacity: usize) {
        PagedSpaceForNewSpace::grow(&raw mut (*this).paged_space, new_capacity);
    }

    /// Shrink the capacity of the space.
    #[inline]
    pub unsafe fn start_shrinking(this: *mut Self, new_target_capacity: usize) -> bool {
        PagedSpaceForNewSpace::start_shrinking(&raw mut (*this).paged_space, new_target_capacity)
    }

    #[inline]
    pub unsafe fn finish_shrinking(this: *mut Self) {
        PagedSpaceForNewSpace::finish_shrinking(&raw mut (*this).paged_space);
    }

    /// Return the allocated bytes in the active space.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { PagedSpaceBase::size(&raw const (*this).paged_space.base) }

    #[inline]
    pub unsafe fn size_of_objects(this: *const Self) -> usize {
        Space::size_of_objects(&raw const (*this).paged_space.base.base.base)
    }

    /// Return the allocatable capacity of the space.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { PagedSpaceBase::capacity(&raw const (*this).paged_space.base) }

    /// Return the current size of the space, allocatable and non-allocatable
    /// memory.
    #[inline]
    pub unsafe fn total_capacity(this: *const Self) -> usize {
        PagedSpaceForNewSpace::total_capacity(&raw const (*this).paged_space)
    }

    /// Committed memory for PagedNewSpace.
    #[inline]
    pub unsafe fn committed_memory(this: *const Self) -> usize {
        BaseSpace::committed_memory(&raw const (*this).paged_space.base.base.base.base)
    }

    /// Approximate amount of physical memory committed for this space.
    #[inline]
    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        PagedSpaceBase::committed_physical_memory_2(&raw const (*this).paged_space.base)
    }

    /// Return the available bytes without growing.
    #[inline]
    pub unsafe fn available(this: *const Self) -> usize {
        PagedSpaceForNewSpace::available(&raw const (*this).paged_space)
    }

    #[inline]
    pub unsafe fn allocated_since_last_gc(this: *const Self) -> usize {
        PagedSpaceForNewSpace::allocated_since_last_gc(&raw const (*this).paged_space)
    }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn minimum_capacity(this: *const Self) -> usize {
        PagedSpaceForNewSpace::minimum_capacity(&raw const (*this).paged_space)
    }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn maximum_capacity(this: *const Self) -> usize {
        PagedSpaceForNewSpace::maximum_capacity(&raw const (*this).paged_space)
    }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(this: *const Self) -> usize {
        PagedSpaceForNewSpace::first_allocatable_address(&raw const (*this).paged_space)
    }

    #[inline]
    pub unsafe fn first_page_mut(this: *mut Self) -> *mut NormalPage {
        PagedSpaceBase::first_page_mut(&raw mut (*this).paged_space.base)
    }

    #[inline]
    pub unsafe fn last_page_mut(this: *mut Self) -> *mut NormalPage {
        PagedSpaceBase::last_page_mut(&raw mut (*this).paged_space.base)
    }

    #[inline]
    pub unsafe fn first_page(this: *const Self) -> *const NormalPage {
        PagedSpaceBase::first_page(&raw const (*this).paged_space.base)
    }

    #[inline]
    pub unsafe fn last_page(this: *const Self) -> *const NormalPage {
        PagedSpaceBase::last_page(&raw const (*this).paged_space.base)
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> PageIterator {
        PagedSpaceBase::begin_mut(&raw mut (*this).paged_space.base)
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> PageIterator {
        PagedSpaceBase::end_mut(&raw mut (*this).paged_space.base)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> ConstPageIterator {
        PagedSpaceBase::begin(&raw const (*this).paged_space.base)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ConstPageIterator {
        PagedSpaceBase::end(&raw const (*this).paged_space.base)
    }

    #[inline]
    pub unsafe fn get_object_iterator(
        this: *mut Self,
        heap: *mut Heap,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        PagedSpaceBase::get_object_iterator(&raw mut (*this).paged_space.base, heap)
    }

    #[inline]
    pub unsafe fn garbage_collection_epilogue(this: *mut Self) {
        PagedSpaceForNewSpace::garbage_collection_epilogue(&raw mut (*this).paged_space);
    }

    #[inline]
    pub unsafe fn is_promotion_candidate(this: *const Self, page: *const MutablePage) -> bool {
        PagedSpaceForNewSpace::is_promotion_candidate(&raw const (*this).paged_space, page)
    }

    #[inline]
    pub unsafe fn grow_to_maximum_capacity_for_testing(this: *mut Self) {
        PagedSpaceForNewSpace::grow_to_maximum_capacity_for_testing(&raw mut (*this).paged_space);
    }

    #[inline]
    pub unsafe fn paged_space_mut(this: *mut Self) -> *mut PagedSpaceForNewSpace { &raw mut (*this).paged_space }

    #[inline]
    pub unsafe fn paged_space(this: *const Self) -> *const PagedSpaceForNewSpace { &raw const (*this).paged_space }

    #[inline]
    pub unsafe fn make_iterable(this: *mut Self) { PagedSpaceForNewSpace::make_iterable(&raw mut (*this).paged_space); }

    /// All operations on `memory_chunk_list` should go through `paged_space`.
    #[inline]
    pub unsafe fn memory_chunk_list(this: *mut Self) -> *mut List<MutablePage> { unreachable!() }

    #[inline]
    pub unsafe fn should_release_empty_page(this: *mut Self) -> bool {
        PagedSpaceForNewSpace::should_release_empty_page(&raw const (*this).paged_space)
    }

    #[inline]
    pub unsafe fn remove_page(this: *mut Self, page: *mut NormalPage) {
        PagedSpaceForNewSpace::remove_page(&raw mut (*this).paged_space, page);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpaceVtable {
    pub committed_memory: unsafe fn(*const PagedNewSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const PagedNewSpace) -> usize,
    pub size: unsafe fn(*const PagedNewSpace) -> usize,
    pub destroy: unsafe fn(*mut PagedNewSpace),
    pub delete: unsafe fn(*mut PagedNewSpace),
    pub size_of_objects: unsafe fn(*const PagedNewSpace) -> usize,
    pub available: unsafe fn(*const PagedNewSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut PagedNewSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut PagedNewSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut PagedNewSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const PagedNewSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const PagedNewSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut PagedNewSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut PagedNewSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut PagedNewSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut PagedNewSpace, usize),
    pub create_allocator_policy: unsafe fn(*mut PagedNewSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub contains: unsafe fn(*const PagedNewSpace, usize) -> bool,
    pub contains_slow: unsafe fn(*const PagedNewSpace, usize) -> bool,
    pub capacity: unsafe fn(*const PagedNewSpace) -> usize,
    pub total_capacity: unsafe fn(*const PagedNewSpace) -> usize,
    pub minimum_capacity: unsafe fn(*const PagedNewSpace) -> usize,
    pub maximum_capacity: unsafe fn(*const PagedNewSpace) -> usize,
    pub allocated_since_last_gc: unsafe fn(*const PagedNewSpace) -> usize,
    pub grow: unsafe fn(*mut PagedNewSpace, usize),
    pub make_iterable: unsafe fn(*mut PagedNewSpace),
    pub begin: unsafe fn(*mut PagedNewSpace) -> PageIterator,
    pub end: unsafe fn(*mut PagedNewSpace) -> PageIterator,
    pub begin_2: unsafe fn(*const PagedNewSpace) -> ConstPageIterator,
    pub end_2: unsafe fn(*const PagedNewSpace) -> ConstPageIterator,
    pub first_allocatable_address: unsafe fn(*const PagedNewSpace) -> usize,
    pub garbage_collection_prologue: unsafe fn(*mut PagedNewSpace),
    pub garbage_collection_epilogue: unsafe fn(*mut PagedNewSpace),
    pub is_promotion_candidate: unsafe fn(*const PagedNewSpace, *const MutablePage) -> bool,
    pub grow_to_maximum_capacity_for_testing: unsafe fn(*mut PagedNewSpace),
    pub remove_page: unsafe fn(*mut PagedNewSpace, *mut NormalPage),
}

pub static PAGED_NEW_SPACE_VTABLE: rt::Const<(rt::VTable<PagedNewSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PagedNewSpaceVtable {
        committed_memory: PagedNewSpace::committed_memory,
        committed_physical_memory: PagedNewSpace::committed_physical_memory,
        size: PagedNewSpace::size,
        destroy: PagedNewSpace::destroy,
        delete: |p0| unsafe {
            PagedNewSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: PagedNewSpace::size_of_objects,
        available: PagedNewSpace::available,
        get_object_iterator: PagedNewSpace::get_object_iterator,
        first_page: PagedNewSpace::first_page_mut,
        last_page: PagedNewSpace::last_page_mut,
        first_page_2: PagedNewSpace::first_page,
        last_page_2: PagedNewSpace::last_page,
        memory_chunk_list: PagedNewSpace::memory_chunk_list,
        initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        create_allocator_policy: PagedNewSpace::create_allocator_policy,
        contains: |p0, p1| unsafe { PagedNewSpace::contains(p0, rt::same_bytes(p1)) },
        contains_slow: PagedNewSpace::contains_slow,
        capacity: PagedNewSpace::capacity,
        total_capacity: PagedNewSpace::total_capacity,
        minimum_capacity: PagedNewSpace::minimum_capacity,
        maximum_capacity: PagedNewSpace::maximum_capacity,
        allocated_since_last_gc: PagedNewSpace::allocated_since_last_gc,
        grow: PagedNewSpace::grow,
        make_iterable: PagedNewSpace::make_iterable,
        begin: PagedNewSpace::begin_mut,
        end: PagedNewSpace::end_mut,
        begin_2: PagedNewSpace::begin,
        end_2: PagedNewSpace::end,
        first_allocatable_address: PagedNewSpace::first_allocatable_address,
        garbage_collection_prologue: |p0| unsafe { NewSpace::garbage_collection_prologue(p0 as *mut NewSpace) },
        garbage_collection_epilogue: PagedNewSpace::garbage_collection_epilogue,
        is_promotion_candidate: PagedNewSpace::is_promotion_candidate,
        grow_to_maximum_capacity_for_testing: PagedNewSpace::grow_to_maximum_capacity_for_testing,
        remove_page: PagedNewSpace::remove_page,
    },
},));

rt::forward!(PagedNewSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SemiSpaceObjectIterator {
    // Include the non-inl header before the rest of the headers.

    /// Create an iterator over the objects in the given to-space.
    #[inline]
    pub unsafe fn new(space: *const SemiSpaceNewSpace) -> Self {
        let mut this =
            Self { base: ObjectIterator::new(), current_page: SemiSpaceNewSpace::first_page(space), current_object: 0 };
        this.base.vptr = rt::table!(SEMI_SPACE_OBJECT_ITERATOR_VTABLE);
        this.current_object = if !this.current_page.is_null() {
            BasePage::area_start(this.current_page as *const BasePage)
        } else {
            NULL_ADDRESS
        };
        this
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        if (*this).current_page.is_null() {
            return TaggedHeapObject::new();
        }
        rt::dcheck!(BasePage::contains_limit((*this).current_page as *const BasePage, (*this).current_object));
        loop {
            while (*this).current_object < BasePage::area_end((*this).current_page as *const BasePage) {
                let object = HeapObject::from_address((*this).current_object);
                let mut object_size = HeapObject::safe_size(object.arrow());
                // DCHECK_LE(object_size.value(), NormalPage::PAGE_SIZE);
                let next_object =
                    (*this).current_object.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut object_size) as usize);
                rt::dcheck!(next_object > (*this).current_object);
                (*this).current_object = next_object;
                if !is_free_space_or_filler(object) {
                    return object;
                }
            }
            (*this).current_page = NormalPage::next_page((*this).current_page);
            if (*this).current_page.is_null() {
                return TaggedHeapObject::new();
            }
            (*this).current_object = BasePage::area_start((*this).current_page as *const BasePage);
        }
    }
}

impl SemiSpaceNewSpace {
    // -----------------------------------------------------------------------------
    // SemiSpaceNewSpace

    #[inline(always)]
    pub unsafe fn increment_allocation_top(this: *mut Self, new_top: usize) {
        rt::dcheck!((*this).allocation_top <= new_top);
        rt::dcheck!(
            NormalPage::from_allocation_area_address((*this).allocation_top)
                == NormalPage::from_allocation_area_address(new_top)
        );
        (*this).allocation_top = new_top;
    }

    #[inline(always)]
    pub unsafe fn decrement_allocation_top(this: *mut Self, new_top: usize) {
        rt::dcheck!(new_top <= (*this).allocation_top);
        rt::dcheck!(
            NormalPage::from_allocation_area_address((*this).allocation_top)
                == NormalPage::from_allocation_area_address(new_top)
        );
        (*this).allocation_top = new_top;
    }

    #[inline(always)]
    pub unsafe fn is_address_below_age_mark(this: *const Self, address: usize) -> bool {
        // Note that we use MemoryChunk here on purpose to avoid the page metadata
        // table lookup for performance reasons.
        let chunk = MemoryChunk::from_address(address);
        if !MemoryChunk::in_new_space_below_age_mark(chunk) {
            return false;
        }
        let age_mark = (*this).age_mark;
        let on_age_mark_page = MemoryChunk::address(chunk) < age_mark
            && age_mark <= MemoryChunk::address(chunk).wrapping_add(NormalPage::PAGE_SIZE as usize);
        rt::dcheck!(BasePage::contains_limit(MemoryChunk::metadata(chunk), age_mark) == on_age_mark_page);
        !on_age_mark_page || address < age_mark
    }

    #[inline(always)]
    pub unsafe fn should_be_promoted(this: *const Self, object: usize) -> bool {
        Self::is_address_below_age_mark(this, object)
    }
}

impl SemiSpace {
    // -----------------------------------------------------------------------------
    // SemiSpace implementation

    pub unsafe fn initialize_page(this: *mut Self, mutable_page: *mut MutablePage) -> *mut NormalPage {
        let in_to_space = !matches!(Self::id(this), SemiSpaceId::FromSpace);
        let chunk = BasePage::chunk_mut(mutable_page as *mut BasePage);
        MutablePage::set_flag_non_executable(
            mutable_page,
            if in_to_space { MemoryChunkFlag::TO_PAGE } else { MemoryChunkFlag::FROM_PAGE },
        );
        let page = sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(mutable_page);
        ListNode::initialize(MutablePage::list_node(page as *mut MutablePage));
        check!(MutablePage::is_liveness_clear(page as *const MutablePage), c"page->IsLivenessClear()");
        MemoryChunk::initialization_memory_fence(chunk);
        page
    }

    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, semispace: SemiSpaceId) {
        *(this as *mut Space) =
            Space::new(heap, AllocationSpace::NEW_SPACE, unique_ptr::from_mutrtcvoid(ptr::null_mut()));
        (*this).base.base.vptr = rt::table!(SEMI_SPACE_VTABLE);
        (*this).current_capacity = 0;
        (*this).committed_physical_memory = 0;
        (*this).id = semispace;
        (*this).current_page = ptr::null_mut();
        (*this).quarantined_pages_count = 0;
    }

    pub unsafe fn destroy(this: *mut Self) {
        let is_marking = IsolateData::is_marking(Isolate::isolate_data_mut(Heap::isolate((*this).base.base.heap)));
        while !List::empty(&raw const (*this).base.memory_chunk_list) {
            let page = List::front_mut(&raw mut (*this).base.memory_chunk_list);
            List::remove(&raw mut (*this).base.memory_chunk_list, page);
            if is_marking {
                MutablePage::clear_liveness(page);
            }
            MemoryAllocator::free(
                Heap::memory_allocator_mut((*this).base.base.heap),
                MemoryAllocatorFreeMode::Pool,
                page,
            );
        }
        Space::destroy(this as *mut Space);
    }

    pub unsafe fn contains_slow(this: *const Self, address: usize) -> bool {
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while begin.ne(end) {
            let page = ConstPageIterator::deref(&raw mut begin);
            if page as *const BasePage
                == BasePage::from_address_isolate(Heap::isolate(BaseSpace::heap(this as *const BaseSpace)), address)
                    as *const BasePage
            {
                return true;
            }
            ConstPageIterator::inc(&raw mut begin);
        }
        false
    }

    pub unsafe fn shrink_capacity_to(this: *mut Self, capacity: usize) {
        rt::dcheck!(!!Self::is_committed(this) || BaseSpace::committed_memory(this as *const BaseSpace) == 0);
        // Only the to-space is allowed to have quarantined pages.
        rt::dcheck!(!!matches!((*this).id, SemiSpaceId::ToSpace) || (*this).quarantined_pages_count == 0);
        // DCHECK_GE(memory_chunk_list.size(), quarantined_pages_count);
        let quarantined_pages: usize =
            if matches!((*this).id, SemiSpaceId::ToSpace) { (*this).quarantined_pages_count } else { 0 };
        // Quarantined pages are not accounted against the capacity of the space.
        let pages_available_for_allocation =
            List::size(&raw const (*this).base.memory_chunk_list).wrapping_sub(quarantined_pages) as i32;
        let num_pages =
            ((capacity / NormalPage::PAGE_SIZE as usize) as i32).wrapping_sub(pages_available_for_allocation);
        if num_pages >= 0 {
            // The space is already smaller than it needs to be.
            return;
        }
        Self::rewind_pages(this, num_pages.wrapping_neg());
        rt::dcheck!(
            capacity.wrapping_add(quarantined_pages.wrapping_mul(NormalPage::PAGE_SIZE as usize))
                == BaseSpace::committed_memory(this as *const BaseSpace)
        );
        // DCHECK_EQ(static_cast<int>(capacity / NormalPage::PAGE_SIZE) + quarantined_pages, memory_chunk_list.size());
    }

    pub unsafe fn uncommit(this: *mut Self) {
        // DCHECK_EQ(committed_memory(), memory_chunk_list.size() * NormalPage::PAGE_SIZE);
        if !List::empty(&raw const (*this).base.memory_chunk_list) {
            Self::rewind_pages(this, List::size(&raw const (*this).base.memory_chunk_list) as i32);
        }
        (*this).current_page = ptr::null_mut();
        (*this).current_capacity = 0;
        (*this).quarantined_pages_count = 0;
        rt::dcheck!(Self::committed_physical_memory(this) == 0);
        rt::dcheck!(BaseSpace::committed_memory(this as *const BaseSpace) == 0);
        rt::dcheck!(!Self::is_committed(this));
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        if !Self::is_committed(this) {
            return 0;
        }
        if !OS::has_lazy_commits() {
            return BaseSpace::committed_memory(this as *const BaseSpace);
        }
        (*this).committed_physical_memory
    }

    pub unsafe fn allocate_fresh_page(this: *mut Self) -> bool {
        let new_page = MemoryAllocator::allocate_page(
            Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)),
            AllocationMode::TryDelayedAndPooled,
            this as *mut Space,
            Executability::NOT_EXECUTABLE,
        );
        if new_page.is_null() {
            return false;
        }
        List::push_back(&raw mut (*this).base.memory_chunk_list, new_page as *mut MutablePage);
        Self::increment_committed_physical_memory(
            this,
            MutablePage::committed_physical_memory(new_page as *const MutablePage),
        );
        BaseSpace::account_committed(this as *mut BaseSpace, NormalPage::PAGE_SIZE as usize);
        Heap::create_filler_object_at(
            BaseSpace::heap(this as *const BaseSpace),
            BasePage::area_start(new_page as *const BasePage),
            BasePage::area_size(new_page as *const BasePage) as i32,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        true
    }

    pub unsafe fn rewind_pages(this: *mut Self, mut num_pages: i32) {
        rt::dcheck!(num_pages > 0);
        rt::dcheck!(!Self::last_page_mut(this).is_null());
        BaseSpace::account_uncommitted(this as *mut BaseSpace, num_pages.wrapping_mul(NormalPage::PAGE_SIZE) as usize);
        let mut uncommitted_physical_memory: usize = 0;
        while num_pages > 0 {
            let last = Self::last_page_mut(this) as *mut MutablePage;
            check_not_null!(last, c"(last) != nullptr");
            uncommitted_physical_memory =
                uncommitted_physical_memory.wrapping_add(MutablePage::committed_physical_memory(last));
            List::remove(&raw mut (*this).base.memory_chunk_list, last);
            MemoryAllocator::free(
                Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)),
                MemoryAllocatorFreeMode::Pool,
                last,
            );
            num_pages -= 1;
        }
        Self::decrement_committed_physical_memory(this, uncommitted_physical_memory);
    }

    /// Iterates all pages and properly initializes page flags for this space.
    pub unsafe fn fix_pages_flags(this: *mut Self) {
        let to_space_flags = bitor(
            MutablePage::young_generation_page_flags(IncrementalMarking::marking_mode(Heap::incremental_marking(
                BaseSpace::heap(this as *const BaseSpace),
            ))),
            MemoryChunkFlag::TO_PAGE,
        );
        let mut begin = Self::begin_mut(this);
        let end = Self::end_mut(this);
        while begin.ne(end) {
            let page = PageIterator::deref(&raw mut begin);
            BasePage::set_owner(page as *mut BasePage, this as *mut BaseSpace);
            if matches!((*this).id, SemiSpaceId::ToSpace) {
                MutablePage::set_flags_non_executable(
                    page as *mut MutablePage,
                    to_space_flags,
                    MemoryChunk::ALL_FLAGS_MASK,
                );
            } else {
                rt::dcheck!(matches!((*this).id, SemiSpaceId::FromSpace));
                // From space must preserve `NEW_SPACE_BELOW_AGE_MARK` which is used for
                // deciding on whether to copy or promote an object.
                MutablePage::set_flag_non_executable(page as *mut MutablePage, MemoryChunkFlag::FROM_PAGE);
                MutablePage::clear_flag_non_executable(page as *mut MutablePage, MemoryChunkFlag::TO_PAGE);
            }
            rt::dcheck!((*BasePage::chunk_mut(page as *mut BasePage)).in_young_generation());
            PageIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn remove_page(this: *mut Self, page: *mut NormalPage) {
        if (*this).current_page == page {
            if !NormalPage::prev_page(page).is_null() {
                (*this).current_page = NormalPage::prev_page(page);
            }
        }
        List::remove(&raw mut (*this).base.memory_chunk_list, page as *mut MutablePage);
        BaseSpace::account_uncommitted(this as *mut BaseSpace, NormalPage::PAGE_SIZE as usize);
        Self::decrement_committed_physical_memory(
            this,
            MutablePage::committed_physical_memory(page as *const MutablePage),
        );
    }

    pub unsafe fn move_page_to_the_end(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(MutablePage::owner(page as *const MutablePage) == this as *mut Space);
        List::remove(&raw mut (*this).base.memory_chunk_list, page as *mut MutablePage);
        List::push_back(&raw mut (*this).base.memory_chunk_list, page as *mut MutablePage);
        (*this).current_page = page;
    }

    pub unsafe fn swap(from: *mut Self, to: *mut Self) {
        // We swap all properties but id.
        swap_mut_mutable_page(&raw mut (*from).base.memory_chunk_list, &raw mut (*to).base.memory_chunk_list);
        swap_mut(&raw mut (*from).current_page, &raw mut (*to).current_page);
        swap_mut(&raw mut (*from).committed_physical_memory, &raw mut (*to).committed_physical_memory);
        // Swap committed atomic counters.
        let to_commited = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*to).base.base.committed.base.base,
            MEMORY_ORDER_SEQ_CST,
        );
        __atomic_base::store(
            &raw mut (*to).base.base.committed.base.base,
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                &raw const (*from).base.base.committed.base.base,
                MEMORY_ORDER_SEQ_CST,
            ),
            MEMORY_ORDER_SEQ_CST,
        );
        __atomic_base::store(&raw mut (*from).base.base.committed.base.base, to_commited, MEMORY_ORDER_SEQ_CST);
        swap_mut(&raw mut (*from).quarantined_pages_count, &raw mut (*to).quarantined_pages_count);
        // Swapping the `memory_cunk_list` essentially swaps out the pages (actual
        // payload) from to and from space.
        Self::fix_pages_flags(to);
        Self::fix_pages_flags(from);
    }

    pub unsafe fn advance_page(this: *mut Self, target_capacity: usize) -> bool {
        let mut next_page: *mut NormalPage;
        if !(*this).current_page.is_null() {
            next_page = NormalPage::next_page_mut((*this).current_page);
        } else {
            // Start allocating on the first page but skip the quarantined pages.
            // DCHECK_GE(memory_chunk_list.size(), quarantined_pages_count);
            next_page = Self::first_page_mut(this);
            for _ in 0..(*this).quarantined_pages_count {
                rt::dcheck!(!next_page.is_null());
                next_page = NormalPage::next_page_mut(next_page);
            }
        }
        if next_page.is_null() && (*this).current_capacity < target_capacity {
            rt::dcheck!((*this).current_page.is_null() || (*this).current_page == Self::last_page_mut(this));
            if !Self::allocate_fresh_page(this) {
                return false;
            }
            next_page = Self::last_page_mut(this);
            rt::dcheck!(!next_page.is_null());
        }
        if next_page.is_null() {
            return false;
        }
        (*this).current_page = next_page;
        AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelper<isize, usize>>(
            &raw mut (*this).current_capacity,
            (*this).current_capacity.wrapping_add(NormalPage::PAGE_SIZE as usize),
        );
        rt::dcheck!(
            !((*this).current_capacity > target_capacity)
                || Heap::is_new_space_allowed_to_grow_above_target_capacity(BaseSpace::heap(this as *const BaseSpace))
        );
        true
    }

    pub unsafe fn increment_committed_physical_memory(this: *mut Self, increment_value: usize) {
        if !OS::has_lazy_commits() {
            return;
        }
        rt::dcheck!(
            (*this).committed_physical_memory <= (*this).committed_physical_memory.wrapping_add(increment_value)
        );
        (*this).committed_physical_memory = (*this).committed_physical_memory.wrapping_add(increment_value);
    }

    pub unsafe fn decrement_committed_physical_memory(this: *mut Self, decrement_value: usize) {
        if !OS::has_lazy_commits() {
            return;
        }
        rt::dcheck!(decrement_value <= (*this).committed_physical_memory);
        (*this).committed_physical_memory = (*this).committed_physical_memory.wrapping_sub(decrement_value);
    }

    pub unsafe fn add_range_to_active_system_pages(this: *mut Self, start: usize, end: usize) {
        let page = Self::current_page(this);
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

    pub unsafe fn get_object_iterator(
        this: *mut Self,
        heap: *mut Heap,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        // Use the SemiSpaceNewSpace::NewObjectIterator to iterate the ToSpace.
        unreachable!()
    }

    pub unsafe fn reset(this: *mut Self) {
        (*this).current_page = ptr::null_mut();
        (*this).current_capacity = 0;
        (*this).quarantined_pages_count = 0;
    }

    pub unsafe fn move_quarantined_page(this: *mut Self, metadata: *mut NormalPage) {
        let from_space = SemiSpaceNewSpace::from_space_mut(Heap::semi_space_new_space((*this).base.base.heap));
        rt::dcheck!(from_space as *mut Space == MutablePage::owner(metadata as *const MutablePage));
        rt::dcheck!(from_space != this);
        Self::remove_page(from_space, metadata);
        BasePage::set_is_quarantined(metadata as *mut BasePage, false);
        MutablePage::clear_flag_non_executable(metadata as *mut MutablePage, MemoryChunkFlag::FROM_PAGE);
        MutablePage::set_flag_non_executable(metadata as *mut MutablePage, MemoryChunkFlag::TO_PAGE);
        BasePage::set_owner(metadata as *mut BasePage, this as *mut BaseSpace);
        BaseSpace::account_committed(this as *mut BaseSpace, NormalPage::PAGE_SIZE as usize);
        Self::increment_committed_physical_memory(
            this,
            MutablePage::committed_physical_memory(metadata as *const MutablePage),
        );
        List::push_front(&raw mut (*this).base.memory_chunk_list, metadata as *mut MutablePage);
        (*this).quarantined_pages_count = (*this).quarantined_pages_count.wrapping_add(1);
    }
}

impl NewSpace {
    // -----------------------------------------------------------------------------
    // NewSpace implementation

    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        SpaceWithLinearArea::construct(
            this as *mut SpaceWithLinearArea,
            heap,
            AllocationSpace::NEW_SPACE,
            unique_ptr::from_mutrtcvoid(ptr::null_mut()),
        );
        *(this as *mut *const rt::Table) = rt::table!(NEW_SPACE_VTABLE);
        Mutex::construct(&raw mut (*this).mutex);
    }

    /// Promotes a young generation page to the old generation.
    ///
    /// Does not clear `will_be_promoted()` to allow for different collector
    /// handling.
    pub unsafe fn promote_page_to_old_space(this: *mut Self, page: *mut NormalPage, free_mode: FreeMode) {
        rt::dcheck!(BasePage::will_be_promoted(page as *const BasePage));
        rt::dcheck!((*BasePage::chunk_mut(page as *mut BasePage)).in_young_generation());
        if BasePage::is_quarantined(page as *const BasePage) {
            BasePage::set_is_quarantined(page as *mut BasePage, false);
        }
        if BasePage::evacuation_was_aborted(page as *const BasePage) {
            BasePage::set_evacuation_was_aborted(page as *mut BasePage, false);
        }
        BasePage::set_will_be_promoted(page as *mut BasePage, false);
        BasePage::set_never_allocate_on_chunk(page as *mut BasePage, false);
        Self::remove_page(this, page);
        NormalPage::convert_new_to_old(page, free_mode);
        // DCHECK(!new_page->Chunk()->in_young_generation());
    }
}

impl SemiSpaceNewSpace {
    // -----------------------------------------------------------------------------
    // SemiSpaceNewSpace implementation

    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        initial_semispace_capacity: usize,
        min_semispace_capacity: usize,
        max_semispace_capacity: usize,
    ) {
        NewSpace::construct(this as *mut NewSpace, heap);
        *(this as *mut *const rt::Table) = rt::table!(SEMI_SPACE_NEW_SPACE_VTABLE);
        SemiSpace::construct(&raw mut (*this).to_space, heap, SemiSpaceId::ToSpace);
        SemiSpace::construct(&raw mut (*this).from_space, heap, SemiSpaceId::FromSpace);
        (*this).allocation_top = NULL_ADDRESS;
        (*this).parked_allocation_buffers = VectorI32PairUsize::new();
        (*this).quarantined_size = 0;
        (*this).size_after_last_gc = 0;
        (*this).minimum_capacity = min_semispace_capacity;
        (*this).maximum_capacity = max_semispace_capacity;
        (*this).age_mark = NULL_ADDRESS;
        (*this).target_capacity = initial_semispace_capacity;
        rt::dcheck!(is_aligned_usize_i32(initial_semispace_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(is_aligned_usize_i32((*this).minimum_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(is_aligned_usize_i32((*this).maximum_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(NormalPage::PAGE_SIZE as usize <= (*this).minimum_capacity);
        rt::dcheck!((*this).minimum_capacity <= (*this).target_capacity);
        rt::dcheck!((*this).target_capacity <= (*this).maximum_capacity);
    }

    /// Grow the capacity of the semispaces.  Assumes that they are not at
    /// their maximum capacity.
    pub unsafe fn grow(this: *mut Self, new_capacity: usize) {
        rt::dcheck!(MemoryChunk::is_aligned(new_capacity));
        rt::dcheck!((*this).target_capacity <= new_capacity);
        rt::dcheck!(new_capacity <= (*this).maximum_capacity);
        (*this).target_capacity = new_capacity;
    }

    pub unsafe fn grow_to_maximum_capacity_for_testing(this: *mut Self) { Self::grow(this, (*this).maximum_capacity); }

    /// Sets the age mark to the current top pointer. It also sets proper page
    /// flags for all pages before the age mark.
    pub unsafe fn set_age_mark_and_below_age_mark_page_flags(this: *mut Self) {
        (*this).age_mark = Self::allocation_top(this);
        let mut current_page = SemiSpace::first_page_mut(Self::to_space_mut(this));
        let mut i: usize = 0;
        while i < (*this).to_space.quarantined_pages_count {
            rt::dcheck!(!current_page.is_null());
            MutablePage::set_flag_non_executable(
                current_page as *mut MutablePage,
                MemoryChunkFlag::NEW_SPACE_BELOW_AGE_MARK,
            );
            current_page = NormalPage::next_page_mut(current_page);
            i += 1;
        }
        if (*this).age_mark != 0 {
            let age_mark_page = NormalPage::from_allocation_area_address((*this).age_mark);
            rt::dcheck!(
                MutablePage::owner(age_mark_page as *const MutablePage) == Self::to_space_mut(this) as *mut Space
            );
            // Mark all pages up to (and including) the one containing mark.
            while current_page != age_mark_page {
                MutablePage::set_flag_non_executable(
                    current_page as *mut MutablePage,
                    MemoryChunkFlag::NEW_SPACE_BELOW_AGE_MARK,
                );
                current_page = NormalPage::next_page_mut(current_page);
            }
            rt::dcheck!(current_page == age_mark_page);
            MutablePage::set_flag_non_executable(
                current_page as *mut MutablePage,
                MemoryChunkFlag::NEW_SPACE_BELOW_AGE_MARK,
            );
        }
    }

    /// Shrink the capacity of the semispaces.
    pub unsafe fn shrink(this: *mut Self, new_capacity: usize) {
        rt::dcheck!(MemoryChunk::is_aligned(new_capacity));
        rt::dcheck!((*this).minimum_capacity <= new_capacity);
        rt::dcheck!(new_capacity <= (*this).target_capacity);
        rt::dcheck!((*this).target_capacity <= (*this).maximum_capacity);
        (*this).target_capacity = new_capacity;
        SemiSpace::shrink_capacity_to(&raw mut (*this).to_space, new_capacity);
        if Self::allocation_top(this) != 0 {}
        SemiSpace::uncommit(&raw mut (*this).from_space);
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        if !OS::has_lazy_commits() {
            return Self::committed_memory(this);
        }
        let mut size = SemiSpace::committed_physical_memory(&raw const (*this).to_space);
        if SemiSpace::is_committed(&raw const (*this).from_space) {
            size = size.wrapping_add(SemiSpace::committed_physical_memory(&raw const (*this).from_space));
        }
        size
    }

    /// Try to switch the active semispace to a new, empty, page.
    /// Returns false if this isn't possible or reasonable (i.e., there
    /// are no pages, or the current page is already empty), or true
    /// if successful.
    pub unsafe fn add_fresh_page(this: *mut Self) -> bool {
        rt::dcheck!(
            Self::allocation_top(this) == 0
                || Self::allocation_top(this) == SemiSpace::page_high(&raw const (*this).to_space)
        );
        if SemiSpace::advance_page(&raw mut (*this).to_space, (*this).target_capacity) {
            Self::reset_allocation_top_to_current_page_start(this);
            return true;
        }
        false
    }

    pub unsafe fn allocate_on_new_page_beyond_capacity(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> optional_2<pair<usize, usize>, OptionalMoveBaseUsizePair> {
        rt::dcheck!((Self::available(this) as i128) < size_in_bytes as i128);
        rt::dcheck!(!Self::add_fresh_page(this));
        if !SemiSpace::allocate_fresh_page(&raw mut (*this).to_space) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        Self::allocate(this, size_in_bytes, alignment)
    }

    pub unsafe fn add_parked_allocation_buffer(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> bool {
        let mut parked_size: i32 = 0;
        let mut start: usize = 0;
        let mut it = VectorI32PairUsize::begin_mut(&raw mut (*this).parked_allocation_buffers);
        while !eq_wrap_iter(it, VectorI32PairUsize::end_mut(&raw mut (*this).parked_allocation_buffers)) {
            parked_size = (*it.arrow()).first;
            start = (*it.arrow()).second;
            let filler_size = MainAllocator::get_fill_to_align(start, alignment);
            if size_in_bytes.wrapping_add(filler_size) <= parked_size {
                VectorI32PairUsize::erase_pair(&raw mut (*this).parked_allocation_buffers, __wrap_iter::from_ptr(it));
                let page = NormalPage::from_address(start);
                // We move a page with a parked allocation to the end of the pages list
                // to maintain the invariant that the last page is the used one.
                SemiSpace::move_page_to_the_end(&raw mut (*this).to_space, page);
                Self::set_allocation_top(this, start);
                return true;
            } else {
                __wrap_iter::post_inc(&raw mut it, 0);
            }
        }
        false
    }

    pub unsafe fn reset_parked_allocation_buffers(this: *mut Self) {
        VectorI32PairUsize::clear(&raw mut (*this).parked_allocation_buffers);
    }

    pub unsafe fn get_space_remaining_on_current_page_for_testing(this: *mut Self) -> i32 {
        if Self::allocation_top(this) == 0 {
            return 0;
        }
        SemiSpace::page_high(&raw const (*this).to_space).wrapping_sub(Self::allocation_top(this)) as i32
    }

    pub unsafe fn fill_current_page_for_testing(this: *mut Self) {
        let remaining = Self::get_space_remaining_on_current_page_for_testing(this);
        Heap::create_filler_object_at(
            BaseSpace::heap(this as *const BaseSpace),
            Self::allocation_top(this),
            remaining,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        Self::increment_allocation_top(this, SemiSpace::page_high(&raw const (*this).to_space));
    }

    pub unsafe fn make_iterable(this: *mut Self) {
        Self::make_all_pages_in_from_space_iterable(this);
        Self::make_unused_pages_in_to_space_iterable(this);
    }

    pub unsafe fn make_all_pages_in_from_space_iterable(this: *mut Self) {
        if !Self::is_from_space_committed(this) {
            return;
        }
        // Fix all pages in the "from" semispace.
        let range = Self::from_space_mut(this);
        let mut begin = SemiSpace::begin_mut(range);
        let end = SemiSpace::end_mut(range);
        while begin.ne(end) {
            let page = PageIterator::deref(&raw mut begin);
            Heap::create_filler_object_at(
                BaseSpace::heap(this as *const BaseSpace),
                BasePage::area_start(page as *const BasePage),
                BasePage::area_size(page as *const BasePage) as i32,
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            PageIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn make_unused_pages_in_to_space_iterable(this: *mut Self) {
        if SemiSpace::current_page(Self::to_space_mut(this)).is_null() {
            // DCHECK(to_space().memory_chunk_list().Empty());
            return;
        }
        let mut it = PageIterator::new(SemiSpace::current_page(Self::to_space_mut(this)));
        // Fix the remaining unused pages in the "to" semispace.
        let mut page = PageIterator::deref(PageIterator::inc(&raw mut it));
        while !page.is_null() {
            Heap::create_filler_object_at(
                BaseSpace::heap(this as *const BaseSpace),
                BasePage::area_start(page as *const BasePage),
                BasePage::area_size(page as *const BasePage) as i32,
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            page = PageIterator::deref(PageIterator::inc(&raw mut it));
        }
    }

    /// Used for conservative stack scanning to determine if a page with pinned
    /// objects should remain in new space or move to old space.
    pub unsafe fn should_page_be_promoted(this: *const Self, chunk: *const MemoryChunk) -> bool {
        if !MemoryChunk::in_new_space_below_age_mark(chunk) {
            return false;
        }
        // If the page contains the current age mark, it contains both objects in the
        // interemediate generation (that could be promoted to old space) and new
        // objects (that should remain in new space). When pinning an intermediate
        // generation object on this page, we don't yet know whether or not the page
        // will also contain pinned new objects (that will prevent us from promoting
        // the page). Thus, we conservatively keep the page in new space. Pinned
        // objects on it will either die or be promoted in the next GC cycle.
        !BasePage::contains_limit(
            MemoryChunk::metadata_with_isolate(chunk, Heap::isolate(BaseSpace::heap(this as *const BaseSpace))),
            (*this).age_mark,
        )
    }

    pub unsafe fn get_object_iterator(
        this: *mut Self,
        heap: *mut Heap,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        unique_ptr::with_ptr(rt::new_at(
            Malloced::operator_new(size_of::<SemiSpaceObjectIterator>()) as *mut SemiSpaceObjectIterator,
            SemiSpaceObjectIterator::new(this),
        ) as *mut ObjectIterator)
    }

    pub unsafe fn contains(this: *const Self, object: TaggedHeapObject) -> bool {
        // Don't delegate to SemiSpace to avoid the repeated metadata lookup.
        let owner = BasePage::owner(BasePage::from_heap_object_isolate(
            Heap::isolate(BaseSpace::heap(this as *const BaseSpace)),
            object,
        )) as *const BaseSpace;
        owner == &raw const (*this).to_space as *const BaseSpace
            || owner == &raw const (*this).from_space as *const BaseSpace
    }

    pub unsafe fn contains_slow(this: *const Self, a: usize) -> bool {
        SemiSpace::contains_slow(&raw const (*this).from_space, a)
            || SemiSpace::contains_slow(&raw const (*this).to_space, a)
    }

    /// Return the allocated bytes in the active semispace.
    pub unsafe fn size(this: *const Self) -> usize {
        let top = Self::allocation_top(this);
        let quarantined = Self::quarantined_size(this);
        if top != 0 {
            quarantined
                .wrapping_add(
                    (SemiSpace::current_capacity(&raw const (*this).to_space)
                        .wrapping_sub(NormalPage::PAGE_SIZE as usize)
                        / NormalPage::PAGE_SIZE as usize)
                        .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page()),
                )
                .wrapping_add(top.wrapping_sub(SemiSpace::page_low(&raw const (*this).to_space)))
        } else {
            quarantined
        }
    }

    /// Return the available bytes without growing.
    // DCHECK_GE(Capacity(), Size() - quarantined_size());
    pub unsafe fn available(this: *const Self) -> usize {
        Self::capacity(this).wrapping_sub(Self::size(this).wrapping_sub(Self::quarantined_size(this)))
    }

    pub unsafe fn allocated_since_last_gc(this: *const Self) -> usize {
        let current_size = Self::size(this);
        rt::dcheck!(current_size >= (*this).size_after_last_gc);
        current_size.wrapping_sub((*this).size_after_last_gc)
    }

    pub unsafe fn garbage_collection_prologue(this: *mut Self) { Self::reset_parked_allocation_buffers(this); }

    /// Invoked at the beginning of a GC to swap from- and to-space.
    pub unsafe fn swap_semi_spaces(this: *mut Self) {
        // Flip the semispaces. After flipping, to space is empty and from space has
        // live objects.
        SemiSpace::swap(&raw mut (*this).from_space, &raw mut (*this).to_space);
        SemiSpace::reset(&raw mut (*this).to_space);
        SemiSpace::reset(&raw mut (*this).from_space);
        (*this).quarantined_size = 0;
        (*this).allocation_top = NULL_ADDRESS;
        rt::dcheck!(0 == Self::size(this));
    }

    pub unsafe fn garbage_collection_epilogue(this: *mut Self) {
        rt::dcheck!(!MainAllocator::is_lab_valid(HeapAllocator::new_space_allocator(Heap::allocator(
            BaseSpace::heap(this as *const BaseSpace)
        ))));
        Self::set_age_mark_and_below_age_mark_page_flags(this);
        (*this).size_after_last_gc = Self::size(this);
        if should_zap_garbage() || V8_FLAGS.clear_free_memory.to_value() {
            Self::zap_unused_memory(this);
        }
        // Shrink from-space down to target_capacity if necessary.
        SemiSpace::shrink_capacity_to(&raw mut (*this).from_space, (*this).target_capacity);
        // to-space always fits into target_capacity after the GC.
        rt::dcheck!(SemiSpace::current_capacity(&raw const (*this).to_space) <= (*this).target_capacity);
        Self::make_all_pages_in_from_space_iterable(this);
    }

    pub unsafe fn zap_unused_memory(this: *mut Self) {
        if !Self::is_from_space_committed(this) {
            return;
        }
        let mut range = PageRange::new(SemiSpace::first_page_mut(Self::from_space_mut(this)), ptr::null_mut());
        let mut begin = PageRange::begin(&raw mut range);
        let end = PageRange::end(&raw mut range);
        while begin.ne(end) {
            let page = PageIterator::deref(&raw mut begin);
            zap_block(
                BasePage::area_start(page as *const BasePage),
                BasePage::high_water_mark(page as *const BasePage)
                    .wrapping_sub(BasePage::area_start(page as *const BasePage)),
                zap_value(),
            );
            PageIterator::inc(&raw mut begin);
        }
    }

    /// Removes a page from the space. Assumes the page is in the `from_space` semi
    /// space.
    pub unsafe fn remove_page(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(!MemoryChunk::is_to_page(BasePage::chunk_mut(page as *mut BasePage)));
        rt::dcheck!(MemoryChunk::is_from_page(BasePage::chunk_mut(page as *mut BasePage)));
        SemiSpace::remove_page(Self::from_space_mut(this), page);
    }

    pub unsafe fn is_promotion_candidate(this: *const Self, page: *const MutablePage) -> bool {
        !BasePage::contains(page as *const BasePage, Self::age_mark(this))
    }

    pub unsafe fn allocate(
        this: *mut Self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> optional_2<pair<usize, usize>, OptionalMoveBaseUsizePair> {
        size_in_bytes = size_in_bytes;
        let top = Self::allocation_top(this);
        if top != 0 {
            let high = SemiSpace::page_high(&raw const (*this).to_space);
            let filler_size = MainAllocator::get_fill_to_align(top, alignment);
            let aligned_size_in_bytes = size_in_bytes.wrapping_add(filler_size);
            if top.wrapping_add(aligned_size_in_bytes as usize) <= high {
                Self::increment_allocation_top(this, high);
                return optional_2::<pair<usize, usize>, OptionalMoveBaseUsizePair>::from_value(pair::with_u1(
                    top, high,
                ));
            }
            let remaining_in_page = high.wrapping_sub(top) as i32;
            Heap::create_filler_object_at(
                BaseSpace::heap(this as *const BaseSpace),
                top,
                remaining_in_page,
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            Self::set_allocation_top(this, high);
            // We park unused allocation buffer space of allocations happening from the
            // mutator.
            if V8_FLAGS.allocation_buffer_parking.to_value()
                && matches!(Heap::gc_state(BaseSpace::heap(this as *const BaseSpace)), HeapState::NOT_IN_GC)
                && remaining_in_page >= NewSpace::ALLOCATION_BUFFER_PARKING_THRESHOLD
            {
                VectorI32PairUsize::push_back(
                    &raw mut (*this).parked_allocation_buffers,
                    pair::with_u1(remaining_in_page, top),
                );
            }
        }
        if Self::add_fresh_page(this) {
            let start = Self::allocation_top(this);
            let end = SemiSpace::page_high(&raw const (*this).to_space);
            Self::increment_allocation_top(this, end);
            return optional_2::<pair<usize, usize>, OptionalMoveBaseUsizePair>::from_value(pair::with_u1(start, end));
        }
        if V8_FLAGS.allocation_buffer_parking.to_value()
            && Self::add_parked_allocation_buffer(this, size_in_bytes, alignment)
        {
            let start = Self::allocation_top(this);
            let end = SemiSpace::page_high(&raw const (*this).to_space);
            rt::dcheck!(start < end);
            Self::increment_allocation_top(this, end);
            return optional_2::<pair<usize, usize>, OptionalMoveBaseUsizePair>::from_value(pair::with_u1(start, end));
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    /// Frees the given memory region. Will be resuable for allocation if this was
    /// the last allocation.
    pub unsafe fn free(this: *mut Self, start: usize, end: usize) {
        rt::dcheck!(start <= end);
        Heap::create_filler_object_at(
            BaseSpace::heap(this as *const BaseSpace),
            start,
            end.wrapping_sub(start) as i32,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        if end == Self::allocation_top(this) {
            Self::decrement_allocation_top(this, start);
        }
    }

    pub unsafe fn create_allocator_policy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        let p =
            rt::operator_new(size_of::<SemiSpaceNewSpaceAllocatorPolicy>()) as *mut SemiSpaceNewSpaceAllocatorPolicy;
        SemiSpaceNewSpaceAllocatorPolicy::construct(p, this, allocator);
        p as *mut AllocatorPolicy
    }

    pub unsafe fn move_quarantined_page(this: *mut Self, metadata: *mut NormalPage) {
        SemiSpace::move_quarantined_page(&raw mut (*this).to_space, metadata);
    }
}

impl PagedSpaceForNewSpace {
    // -----------------------------------------------------------------------------
    // PagedSpaceForNewSpace implementation

    /// Creates an old space object. The constructor does not allocate pages
    /// from OS.
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        initial_capacity: usize,
        min_capacity: usize,
        max_capacity: usize,
    ) {
        PagedSpaceBase::construct(
            this as *mut PagedSpaceBase,
            heap,
            AllocationSpace::NEW_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list_for_new_space(),
            CompactionSpaceKind::None,
        );
        *(this as *mut *const rt::Table) = rt::table!(PAGED_SPACE_FOR_NEW_SPACE_VTABLE);
        (*this).min_capacity = min_capacity;
        (*this).max_capacity = max_capacity;
        (*this).target_capacity = initial_capacity;
        (*this).current_capacity = 0;
        (*this).last_lab_page = ptr::null_mut();
        rt::dcheck!(is_aligned_usize_i32((*this).target_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(is_aligned_usize_i32((*this).min_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(is_aligned_usize_i32((*this).max_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!((*this).min_capacity <= (*this).target_capacity);
        rt::dcheck!((*this).target_capacity <= (*this).max_capacity);
    }

    pub unsafe fn initialize_page(this: *mut Self, mutable_page_metadata: *mut MutablePage) -> *mut NormalPage {
        rt::dcheck!(matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_SPACE));
        let chunk = BasePage::chunk_mut(mutable_page_metadata as *mut BasePage);
        let page = sbx_cast_ptr::<NormalPage, MutablePage, CastTraitsNormalPage>(mutable_page_metadata);
        rt::dcheck!(
            MemoryChunkLayout::allocatable_memory_in_memory_chunk(BasePage::owner_identity(page as *const BasePage))
                == BasePage::area_size(page as *const BasePage)
        );
        // Make sure that categories are initialized before freeing the area.
        MutablePage::reset_allocation_statistics(page as *mut MutablePage);
        MutablePage::set_flag_non_executable(page as *mut MutablePage, MemoryChunkFlag::TO_PAGE);
        MutablePage::clear_liveness(page as *mut MutablePage);
        NormalPage::allocate_free_list_categories(page);
        NormalPage::initialize_free_list_categories(page);
        ListNode::initialize(MutablePage::list_node(page as *mut MutablePage));
        MemoryChunk::initialization_memory_fence(chunk);
        page
    }

    /// Grow the capacity of the space.
    pub unsafe fn grow(this: *mut Self, new_capacity: usize) {
        rt::dcheck!(Self::total_capacity(this) <= Self::maximum_capacity(this));
        rt::dcheck!(new_capacity <= Self::maximum_capacity(this));
        (*this).target_capacity = new_capacity;
    }

    pub unsafe fn grow_to_maximum_capacity_for_testing(this: *mut Self) { Self::grow(this, (*this).max_capacity); }

    /// Shrink the capacity of the space.
    pub unsafe fn start_shrinking(this: *mut Self, new_target_capacity: usize) -> bool {
        // DCHECK(heap()->tracer()->is_in_atomic_pause());
        if new_target_capacity > (*this).target_capacity {
            return false;
        }
        (*this).target_capacity = new_target_capacity;
        true
    }

    pub unsafe fn finish_shrinking(this: *mut Self) {
        // DCHECK(heap()->tracer()->is_in_atomic_pause());
        if (*this).current_capacity > (*this).target_capacity {
            // After a minor GC current_capacity could be still above max_capacity
            // when not enough pages got promoted or died.
            (*this).target_capacity = (*this).current_capacity.min((*this).max_capacity);
        }
    }

    pub unsafe fn add_page(this: *mut Self, page: *mut NormalPage) -> usize {
        (*this).current_capacity = (*this).current_capacity.wrapping_add(NormalPage::PAGE_SIZE as usize);
        PagedSpaceBase::add_page(this as *mut PagedSpaceBase, page)
    }

    pub unsafe fn remove_page(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(NormalPage::PAGE_SIZE as usize <= (*this).current_capacity);
        (*this).current_capacity = (*this).current_capacity.wrapping_sub(NormalPage::PAGE_SIZE as usize);
        PagedSpaceBase::remove_page(this as *mut PagedSpaceBase, page);
    }

    pub unsafe fn remove_page_from_space(this: *mut Self, page: *mut NormalPage) {
        rt::dcheck!(NormalPage::PAGE_SIZE as usize <= (*this).current_capacity);
        (*this).current_capacity = (*this).current_capacity.wrapping_sub(NormalPage::PAGE_SIZE as usize);
        PagedSpaceBase::remove_page_from_space_impl(this as *mut PagedSpaceBase, page);
    }

    pub unsafe fn should_release_empty_page(this: *const Self) -> bool {
        (*this).current_capacity > (*this).target_capacity
    }

    /// Allocates pages as long as current capacity is below the target capacity.
    pub unsafe fn allocate_page_up_to_capacity_for_testing(this: *mut Self) {
        while (*this).current_capacity < (*this).target_capacity {
            if !Self::allocate_page(this) {
                return;
            }
        }
    }

    pub unsafe fn allocate_page(this: *mut Self) -> bool {
        // Verify that the free space map is already initialized. Otherwise, new free
        // list entries will be invalid.
        // DCHECK_NE(NULL_ADDRESS, heap()->isolate()->root(RootIndex::FreeSpaceMap).ptr());
        PagedSpaceBase::try_expand(
            this as *mut PagedSpaceBase,
            Heap::main_thread_local_heap(BaseSpace::heap(this as *const BaseSpace)),
            AllocationOrigin::Runtime,
        )
    }

    pub unsafe fn is_promotion_candidate(this: *const Self, page: *const MutablePage) -> bool {
        rt::dcheck!(this as *const Space == MutablePage::owner(page) as *const Space);
        if page == (*this).last_lab_page as *const MutablePage {
            return false;
        }
        MutablePage::allocated_lab_size(page)
            <= (NormalPage::PAGE_SIZE.wrapping_mul(V8_FLAGS.minor_ms_page_promotion_max_lab_threshold.to_value()) / 100)
                as usize
    }

    pub unsafe fn allocated_since_last_gc(this: *const Self) -> usize {
        PagedSpaceBase::size(this as *const PagedSpaceBase).wrapping_sub((*this).base.size_at_last_gc)
    }

    /// Return the available bytes without growing.
    pub unsafe fn available(this: *const Self) -> usize { PagedSpaceBase::available(this as *const PagedSpaceBase) }
}

impl PagedNewSpace {
    // -----------------------------------------------------------------------------
    // PagedNewSpace implementation

    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        initial_capacity: usize,
        min_capacity: usize,
        max_capacity: usize,
    ) {
        NewSpace::construct(this as *mut NewSpace, heap);
        *(this as *mut *const rt::Table) = rt::table!(PAGED_NEW_SPACE_VTABLE);
        PagedSpaceForNewSpace::construct(
            &raw mut (*this).paged_space,
            heap,
            initial_capacity,
            min_capacity,
            max_capacity,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        PagedSpaceForNewSpace::tear_down(&raw mut (*this).paged_space);
        PagedSpaceForNewSpace::destroy(&raw mut (*this).paged_space);
        NewSpace::destroy(this as *mut NewSpace);
    }

    pub unsafe fn create_allocator_policy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        let p = rt::operator_new(size_of::<PagedNewSpaceAllocatorPolicy>()) as *mut PagedNewSpaceAllocatorPolicy;
        PagedNewSpaceAllocatorPolicy::construct(p, this, allocator);
        p as *mut AllocatorPolicy
    }

    pub unsafe fn contains(this: *const Self, object: TaggedHeapObject) -> bool {
        PagedSpaceBase::contains(&raw const (*this).paged_space.base, TaggedObject::from_tagged_impl(object.base))
    }
}
