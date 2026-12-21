// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/new-spaces-inl.h, src/heap/new-spaces.cc, src/heap/new-spaces.h

use std::ptr;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::lib::atomic::MEMORY_ORDER_SEQ_CST;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseUsizePair, optional, optional_2};
use crate::lib::utility::{pair, swap_mut};
use crate::lib::vector::VectorI32PairUsize;
use crate::src::base::atomic_utils::{AsAtomicImplCastHelper, AsAtomicWord};
use crate::src::base::flags::bitor;
use crate::src::base::logging::{check, check_not_null, unreachable};
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::common::globals::{AllocationAlignment, AllocationSpace, CompactionSpaceKind, Executability};
use crate::src::copies::lib::utility::swap_mut_mutable_page;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FreeList, FreeMode};
use crate::src::heap::heap::{Heap, HeapState};
use crate::src::heap::list::List;
use crate::src::heap::main_allocator::{
    AllocatorPolicy, MainAllocator, PagedNewSpaceAllocatorPolicy, SemiSpaceNewSpaceAllocatorPolicy,
};
use crate::src::heap::memory_allocator::{AllocationMode, MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::spaces::{ConstPageIterator, ObjectIterator, PageRange, Space, SpaceWithLinearArea};
use crate::src::heap::zapping::{should_zap_garbage, zap_block, zap_value};
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::utils::allocation::Malloced;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_usize_i32};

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
    pub current_page: Ptr<NormalPage>,
    /// The number of quarantined pages in this space. Those pages are at the front
    /// of memory_chunk_list.
    pub quarantined_pages_count: usize,
}

rt::derives!(SemiSpace, base: Space);

impl SemiSpace {
    #[inline]
    pub unsafe fn is_committed(&self) -> bool { !self.memory_chunk_list.empty() }

    /// Returns the start address of the first page of the space.
    #[inline]
    pub unsafe fn space_start(&self) -> usize {
        let page = self.first_page();
        if !page.is_null() { page.area_start() } else { NULL_ADDRESS }
    }

    #[inline]
    pub unsafe fn current_page(&self) -> Ptr<NormalPage> { self.current_page }

    /// Returns the start address of the current page of the space.
    #[inline]
    pub unsafe fn page_low(&self) -> usize { self.current_page.area_start() }

    /// Returns one past the end address of the current page of the space.
    #[inline]
    pub unsafe fn page_high(&self) -> usize { self.current_page.area_end() }

    /// Returns the current capacity of the semispace.
    #[inline]
    pub unsafe fn current_capacity(&self) -> usize { self.current_capacity }

    /// Returns the current capacity of the semispace using an atomic load.
    #[inline]
    pub unsafe fn current_capacity_safe(&self) -> usize { AsAtomicWord::relaxed_load(self.current_capacity.p()) }

    #[inline]
    pub unsafe fn id(&self) -> SemiSpaceId { self.id }

    // If we don't have these here then SemiSpace will be abstract.  However
    // they should never be called:

    #[inline]
    pub unsafe fn size(&self) -> usize { unreachable!() }

    #[inline]
    pub unsafe fn size_of_objects(&self) -> usize { self.size() }

    #[inline]
    pub unsafe fn available(&self) -> usize { unreachable!() }

    #[inline]
    pub unsafe fn first_page_mut(&self) -> Ptr<NormalPage> {
        sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(self.memory_chunk_list.front_mut())
    }

    #[inline]
    pub unsafe fn last_page_mut(&self) -> Ptr<NormalPage> {
        sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(self.memory_chunk_list.back_mut())
    }

    #[inline]
    pub unsafe fn first_page(&self) -> Ptr<NormalPage> { self.memory_chunk_list.front().cast() }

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
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { (*p0).committed_physical_memory() },
        size: |p0| unsafe { (*p0).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { (*p0).size_of_objects() },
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
    },
},));

/// A SemiSpaceObjectIterator is an ObjectIterator that iterates over the active
/// semispace of the heap's new space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceObjectIterator {
    pub base: ObjectIterator,
    pub current_page: Ptr<NormalPage>,
    pub current_object: usize,
}

rt::derives!(SemiSpaceObjectIterator, base: ObjectIterator);

impl SemiSpaceObjectIterator {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectIterator::destroy(self); }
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
pub struct NewSpace {
    pub base: SpaceWithLinearArea,
    pub mutex: Mutex,
}

rt::derives!(NewSpace, base: SpaceWithLinearArea);

impl NewSpace {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NEW_SPACE_VTABLE));
        self.mutex.destroy();
        SpaceWithLinearArea::destroy(self);
    }

    #[inline]
    pub unsafe fn mutex(&self) -> Ptr<Mutex> { self.mutex.p() }

    #[inline(always)]
    pub unsafe fn contains(&self, object: TaggedHeapObject) -> bool {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).contains)(self.p().raw(), rt::same_bytes(object))
    }

    #[inline(always)]
    pub unsafe fn contains_slow(&self, a: usize) -> bool {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).contains_slow)(self.p().raw(), a)
    }

    #[inline(always)]
    pub unsafe fn capacity(&self) -> usize { ((*self.p().cast::<Ptr<NewSpaceVtable>>()).capacity)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn total_capacity(&self) -> usize {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).total_capacity)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn minimum_capacity(&self) -> usize {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).minimum_capacity)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn maximum_capacity(&self) -> usize {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).maximum_capacity)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn allocated_since_last_gc(&self) -> usize {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).allocated_since_last_gc)(self.p().raw())
    }

    /// Grow the capacity of the space.
    #[inline(always)]
    pub unsafe fn grow(&self, new_capacity: usize) {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).grow)(self.p().raw(), new_capacity)
    }

    #[inline(always)]
    pub unsafe fn make_iterable(&self) { ((*self.p().cast::<Ptr<NewSpaceVtable>>()).make_iterable)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn begin(&self) -> ConstPageIterator {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).begin)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn end(&self) -> ConstPageIterator { ((*self.p().cast::<Ptr<NewSpaceVtable>>()).end)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_garbage_collection_prologue(&self) {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).garbage_collection_prologue)(self.p().raw())
    }

    #[inline]
    pub unsafe fn garbage_collection_prologue(&self) {}

    #[inline(always)]
    pub unsafe fn garbage_collection_epilogue(&self) {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).garbage_collection_epilogue)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn is_promotion_candidate(&self, page: Ptr<MutablePage>) -> bool {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).is_promotion_candidate)(self.p().raw(), page.raw())
    }

    #[inline(always)]
    pub unsafe fn grow_to_maximum_capacity_for_testing(&self) {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).grow_to_maximum_capacity_for_testing)(self.p().raw())
    }

    pub const ALLOCATION_BUFFER_PARKING_THRESHOLD: i32 = 4 * KB;

    #[inline(always)]
    pub unsafe fn remove_page(&self, page: Ptr<NormalPage>) {
        ((*self.p().cast::<Ptr<NewSpaceVtable>>()).remove_page)(self.p().raw(), page.raw())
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
    pub begin: unsafe fn(*mut NewSpace) -> ConstPageIterator,
    pub end: unsafe fn(*mut NewSpace) -> ConstPageIterator,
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
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut Space).size_of_objects() },
        available: |p0| rt::pure_virtual(),
        get_object_iterator: |p0, p1| rt::pure_virtual(),
        first_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).first_page_mut();
            p_.raw()
        },
        last_page: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).first_page();
            p_.raw() as *const MutablePage
        },
        last_page_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).last_page();
            p_.raw() as *const MutablePage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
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
        garbage_collection_prologue: |p0| unsafe { (*p0).garbage_collection_prologue() },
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

rt::derives!(SemiSpaceNewSpace, base: NewSpace);

impl SemiSpaceNewSpace {
    #[inline]
    // DCHECK(!v8_flags.minor_ms);
    pub unsafe fn from(space: Ptr<NewSpace>) -> Ptr<Self> { space.cast() }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SemiSpaceNewSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.parked_allocation_buffers.destroy();
        self.from_space.destroy();
        self.to_space.destroy();
        NewSpace::destroy(self);
    }

    #[inline]
    pub unsafe fn size_of_objects(&self) -> usize { self.size() }

    /// Return the allocatable capacity of a semispace.
    #[inline]
    pub unsafe fn capacity(&self) -> usize {
        let actual_capacity = self.to_space.current_capacity().max(self.target_capacity);
        (actual_capacity / NormalPage::PAGE_SIZE as usize)
            .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
    }

    /// Return the capacity of pages currently used for allocations. This is
    /// a capped overapproximation of the size of objects.
    #[inline]
    pub unsafe fn current_capacity_safe(&self) -> usize {
        (self.to_space.current_capacity_safe() / NormalPage::PAGE_SIZE as usize)
            .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
    }

    /// Return the current size of a semispace, allocatable and non-allocatable
    /// memory.
    #[inline]
    pub unsafe fn total_capacity(&self) -> usize { self.target_capacity }

    /// Committed memory for NewSpace is the committed memory of both semi-spaces
    /// combined.
    #[inline]
    pub unsafe fn committed_memory(&self) -> usize {
        self.from_space.committed_memory().wrapping_add(self.to_space.committed_memory())
    }

    #[inline]
    pub unsafe fn reached_target_capacity(&self) -> bool { self.to_space.current_capacity >= self.target_capacity }

    /// Return the maximum capacity of a semispace.
    #[inline]
    pub unsafe fn maximum_capacity(&self) -> usize { self.maximum_capacity }

    /// Returns the minimum capacity of a semispace.
    #[inline]
    pub unsafe fn minimum_capacity(&self) -> usize { self.minimum_capacity }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(&self) -> usize { self.to_space.space_start() }

    /// Get the age mark of the inactive semispace.
    #[inline]
    pub unsafe fn age_mark(&self) -> usize { self.age_mark }

    #[inline]
    pub unsafe fn first_page_mut(&self) -> Ptr<NormalPage> { self.to_space.first_page_mut() }

    #[inline]
    pub unsafe fn last_page_mut(&self) -> Ptr<NormalPage> { self.to_space.last_page_mut() }

    #[inline]
    pub unsafe fn first_page(&self) -> Ptr<NormalPage> { self.to_space.first_page() }

    #[inline]
    pub unsafe fn last_page(&self) -> Ptr<NormalPage> { self.to_space.last_page() }

    #[inline]
    pub unsafe fn begin_mut(&self) -> ConstPageIterator { self.to_space.begin_mut() }

    #[inline]
    pub unsafe fn end_mut(&self) -> ConstPageIterator { self.to_space.end_mut() }

    #[inline]
    pub unsafe fn begin(&self) -> ConstPageIterator { self.to_space.begin() }

    #[inline]
    pub unsafe fn end(&self) -> ConstPageIterator { self.to_space.end() }

    #[inline]
    pub unsafe fn from_space_mut(&self) -> Ptr<SemiSpace> { self.from_space.p() }

    #[inline]
    pub unsafe fn from_space(&self) -> Ptr<SemiSpace> { self.from_space.p() }

    #[inline]
    pub unsafe fn to_space_mut(&self) -> Ptr<SemiSpace> { self.to_space.p() }

    #[inline]
    pub unsafe fn to_space(&self) -> Ptr<SemiSpace> { self.to_space.p() }

    #[inline]
    pub unsafe fn quarantined_size(&self) -> usize { self.quarantined_size }

    #[inline]
    pub unsafe fn quarantined_page_count(&self) -> usize { self.to_space.quarantined_pages_count }

    #[inline]
    pub unsafe fn set_quarantined_size(&self, quarantined_size: usize) { self.m().quarantined_size = quarantined_size; }

    #[inline]
    pub unsafe fn is_from_space_committed(&self) -> bool { self.from_space.is_committed() }

    #[inline]
    pub unsafe fn reset_allocation_top_to_current_page_start(&self) {
        self.m().allocation_top =
            if !self.to_space.current_page().is_null() { self.to_space.page_low() } else { NULL_ADDRESS };
    }

    #[inline]
    pub unsafe fn set_allocation_top(&self, top: usize) { self.m().allocation_top = top; }

    #[inline]
    pub unsafe fn allocation_top(&self) -> usize { self.allocation_top }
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
    pub begin: unsafe fn(*mut SemiSpaceNewSpace) -> ConstPageIterator,
    pub end: unsafe fn(*mut SemiSpaceNewSpace) -> ConstPageIterator,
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
            committed_memory: |p0| unsafe { (*p0).committed_memory() },
            committed_physical_memory: |p0| unsafe { (*p0).committed_physical_memory() },
            size: |p0| unsafe { (*p0).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            size_of_objects: |p0| unsafe { (*p0).size_of_objects() },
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
                let p_ = Ptr::new(p0 as *mut Space).initialize_page(Ptr::new(p1));
                p_.raw()
            },
            notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
            create_allocator_policy: |p0, p1| unsafe {
                let p_ = (*p0).create_allocator_policy(Ptr::new(p1));
                p_.raw()
            },
            contains: |p0, p1| unsafe { (*p0).contains(rt::same_bytes(p1)) },
            contains_slow: |p0, p1| unsafe { (*p0).contains_slow(p1) },
            capacity: |p0| unsafe { (*p0).capacity() },
            total_capacity: |p0| unsafe { (*p0).total_capacity() },
            minimum_capacity: |p0| unsafe { (*p0).minimum_capacity() },
            maximum_capacity: |p0| unsafe { (*p0).maximum_capacity() },
            allocated_since_last_gc: |p0| unsafe { (*p0).allocated_since_last_gc() },
            grow: |p0, p1| unsafe { (*p0).grow(p1) },
            make_iterable: |p0| unsafe { (*p0).make_iterable() },
            begin: |p0| unsafe { (*p0).begin_mut() },
            end: |p0| unsafe { (*p0).end_mut() },
            begin_2: |p0| unsafe { (*p0).begin() },
            end_2: |p0| unsafe { (*p0).end() },
            first_allocatable_address: |p0| unsafe { (*p0).first_allocatable_address() },
            garbage_collection_prologue: |p0| unsafe { (*p0).garbage_collection_prologue() },
            garbage_collection_epilogue: |p0| unsafe { (*p0).garbage_collection_epilogue() },
            is_promotion_candidate: |p0, p1| unsafe { (*p0).is_promotion_candidate(Ptr::new(p1)) },
            grow_to_maximum_capacity_for_testing: |p0| unsafe { (*p0).grow_to_maximum_capacity_for_testing() },
            remove_page: |p0, p1| unsafe { (*p0).remove_page(Ptr::new(p1)) },
        },
    },));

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
    pub last_lab_page: Ptr<NormalPage>,
}

rt::derives!(PagedSpaceForNewSpace, base: PagedSpaceBase);

impl PagedSpaceForNewSpace {
    #[inline]
    pub unsafe fn destroy(&self) { PagedSpaceBase::destroy(self); }

    #[inline]
    pub unsafe fn tear_down(&self) { PagedSpaceBase::tear_down(self); }

    /// Return the minimum capacity of the space.
    #[inline]
    pub unsafe fn minimum_capacity(&self) -> usize { self.min_capacity }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn maximum_capacity(&self) -> usize { self.max_capacity }

    #[inline]
    pub unsafe fn total_capacity(&self) -> usize { self.target_capacity }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(&self) -> usize { self.first_page().area_start() }

    /// Reset the allocation pointer.
    #[inline]
    pub unsafe fn garbage_collection_epilogue(&self) {
        self.m().size_at_last_gc = self.size();
        self.m().last_lab_page = Ptr::null();
    }

    #[inline]
    pub unsafe fn make_iterable(&self) { self.free_list().repair_lists(self.heap()); }

    #[inline]
    // DCHECK_LE(free_list->wasted_bytes(), current_capacity);
    pub unsafe fn usable_capacity(&self) -> usize { self.current_capacity.wrapping_sub(self.free_list.wasted_bytes()) }

    #[inline]
    pub unsafe fn create_allocator_policy(&self, allocator: Ptr<MainAllocator>) -> Ptr<AllocatorPolicy> {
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
            available: |p0| unsafe { (*p0).available() },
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
                let p_ = (*p0).initialize_page(Ptr::new(p1));
                p_.raw()
            },
            notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
            create_allocator_policy: |p0, p1| unsafe {
                let p_ = (*p0).create_allocator_policy(Ptr::new(p1));
                p_.raw()
            },
            remove_page_from_space: |p0, p1| unsafe { (*p0).remove_page_from_space(Ptr::new(p1)) },
            add_page: |p0, p1| unsafe { (*p0).add_page(Ptr::new(p1)) },
            remove_page: |p0, p1| unsafe { (*p0).remove_page(Ptr::new(p1)) },
            refill_free_list: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).refill_free_list() },
            adjust_difference_in_allocated_bytes: |p0, p1| unsafe {
                Ptr::new(p0 as *mut PagedSpaceBase).adjust_difference_in_allocated_bytes(p1)
            },
            snapshotable: |p0| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).snapshotable() },
            notify_new_page: |p0, p1| unsafe { Ptr::new(p0 as *mut PagedSpaceBase).notify_new_page(Ptr::new(p1)) },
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

rt::derives!(PagedNewSpace, base: NewSpace);

impl PagedNewSpace {
    #[inline]
    // DCHECK(v8_flags.minor_ms);
    pub unsafe fn from(space: Ptr<NewSpace>) -> Ptr<Self> { space.cast() }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PagedNewSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn contains_slow(&self, a: usize) -> bool { self.paged_space.contains_slow(a) }

    /// Grow the capacity of the space.
    #[inline]
    pub unsafe fn grow(&self, new_capacity: usize) { self.paged_space.grow(new_capacity); }

    /// Shrink the capacity of the space.
    #[inline]
    pub unsafe fn start_shrinking(&self, new_target_capacity: usize) -> bool {
        self.paged_space.start_shrinking(new_target_capacity)
    }

    #[inline]
    pub unsafe fn finish_shrinking(&self) { self.paged_space.finish_shrinking(); }

    /// Return the allocated bytes in the active space.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.paged_space.size() }

    #[inline]
    pub unsafe fn size_of_objects(&self) -> usize { self.paged_space.size_of_objects() }

    /// Return the allocatable capacity of the space.
    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.paged_space.capacity() }

    /// Return the current size of the space, allocatable and non-allocatable
    /// memory.
    #[inline]
    pub unsafe fn total_capacity(&self) -> usize { self.paged_space.total_capacity() }

    /// Committed memory for PagedNewSpace.
    #[inline]
    pub unsafe fn committed_memory(&self) -> usize { self.paged_space.committed_memory() }

    /// Approximate amount of physical memory committed for this space.
    #[inline]
    pub unsafe fn committed_physical_memory(&self) -> usize { self.paged_space.committed_physical_memory_2() }

    /// Return the available bytes without growing.
    #[inline]
    pub unsafe fn available(&self) -> usize { self.paged_space.available() }

    #[inline]
    pub unsafe fn allocated_since_last_gc(&self) -> usize { self.paged_space.allocated_since_last_gc() }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn minimum_capacity(&self) -> usize { self.paged_space.minimum_capacity() }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn maximum_capacity(&self) -> usize { self.paged_space.maximum_capacity() }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(&self) -> usize { self.paged_space.first_allocatable_address() }

    #[inline]
    pub unsafe fn first_page_mut(&self) -> Ptr<NormalPage> { self.paged_space.first_page_mut() }

    #[inline]
    pub unsafe fn last_page_mut(&self) -> Ptr<NormalPage> { self.paged_space.last_page_mut() }

    #[inline]
    pub unsafe fn first_page(&self) -> Ptr<NormalPage> { self.paged_space.first_page() }

    #[inline]
    pub unsafe fn last_page(&self) -> Ptr<NormalPage> { self.paged_space.last_page() }

    #[inline]
    pub unsafe fn begin_mut(&self) -> ConstPageIterator { self.paged_space.begin_mut() }

    #[inline]
    pub unsafe fn end_mut(&self) -> ConstPageIterator { self.paged_space.end_mut() }

    #[inline]
    pub unsafe fn begin(&self) -> ConstPageIterator { self.paged_space.begin() }

    #[inline]
    pub unsafe fn end(&self) -> ConstPageIterator { self.paged_space.end() }

    #[inline]
    pub unsafe fn get_object_iterator(
        &self,
        heap: Ptr<Heap>,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        self.paged_space.get_object_iterator(heap)
    }

    #[inline]
    pub unsafe fn garbage_collection_epilogue(&self) { self.paged_space.garbage_collection_epilogue(); }

    #[inline]
    pub unsafe fn is_promotion_candidate(&self, page: Ptr<MutablePage>) -> bool {
        self.paged_space.is_promotion_candidate(page)
    }

    #[inline]
    pub unsafe fn grow_to_maximum_capacity_for_testing(&self) {
        self.paged_space.grow_to_maximum_capacity_for_testing();
    }

    #[inline]
    pub unsafe fn paged_space_mut(&self) -> Ptr<PagedSpaceForNewSpace> { self.paged_space.p() }

    #[inline]
    pub unsafe fn paged_space(&self) -> Ptr<PagedSpaceForNewSpace> { self.paged_space.p() }

    #[inline]
    pub unsafe fn make_iterable(&self) { self.paged_space.make_iterable(); }

    /// All operations on `memory_chunk_list` should go through `paged_space`.
    #[inline]
    pub unsafe fn memory_chunk_list(&self) -> Ptr<List<MutablePage>> { unreachable!() }

    #[inline]
    pub unsafe fn should_release_empty_page(&self) -> bool { self.paged_space.should_release_empty_page() }

    #[inline]
    pub unsafe fn remove_page(&self, page: Ptr<NormalPage>) { self.paged_space.remove_page(page); }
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
    pub begin: unsafe fn(*mut PagedNewSpace) -> ConstPageIterator,
    pub end: unsafe fn(*mut PagedNewSpace) -> ConstPageIterator,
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
        committed_memory: |p0| unsafe { (*p0).committed_memory() },
        committed_physical_memory: |p0| unsafe { (*p0).committed_physical_memory() },
        size: |p0| unsafe { (*p0).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { (*p0).size_of_objects() },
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
            let p_ = (*p0).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut Space).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Ptr::new(p0 as *mut Space).notify_black_area_destroyed(p1) },
        create_allocator_policy: |p0, p1| unsafe {
            let p_ = (*p0).create_allocator_policy(Ptr::new(p1));
            p_.raw()
        },
        contains: |p0, p1| unsafe { (*p0).contains(rt::same_bytes(p1)) },
        contains_slow: |p0, p1| unsafe { (*p0).contains_slow(p1) },
        capacity: |p0| unsafe { (*p0).capacity() },
        total_capacity: |p0| unsafe { (*p0).total_capacity() },
        minimum_capacity: |p0| unsafe { (*p0).minimum_capacity() },
        maximum_capacity: |p0| unsafe { (*p0).maximum_capacity() },
        allocated_since_last_gc: |p0| unsafe { (*p0).allocated_since_last_gc() },
        grow: |p0, p1| unsafe { (*p0).grow(p1) },
        make_iterable: |p0| unsafe { (*p0).make_iterable() },
        begin: |p0| unsafe { (*p0).begin_mut() },
        end: |p0| unsafe { (*p0).end_mut() },
        begin_2: |p0| unsafe { (*p0).begin() },
        end_2: |p0| unsafe { (*p0).end() },
        first_allocatable_address: |p0| unsafe { (*p0).first_allocatable_address() },
        garbage_collection_prologue: |p0| unsafe { Ptr::new(p0 as *mut NewSpace).garbage_collection_prologue() },
        garbage_collection_epilogue: |p0| unsafe { (*p0).garbage_collection_epilogue() },
        is_promotion_candidate: |p0, p1| unsafe { (*p0).is_promotion_candidate(Ptr::new(p1)) },
        grow_to_maximum_capacity_for_testing: |p0| unsafe { (*p0).grow_to_maximum_capacity_for_testing() },
        remove_page: |p0, p1| unsafe { (*p0).remove_page(Ptr::new(p1)) },
    },
},));

impl SemiSpaceObjectIterator {
    // Include the non-inl header before the rest of the headers.

    /// Create an iterator over the objects in the given to-space.
    #[inline]
    pub unsafe fn new(space: Ptr<SemiSpaceNewSpace>) -> Self {
        let mut this = Self { base: ObjectIterator::new(), current_page: space.first_page(), current_object: 0 };
        this.vptr = Ptr::new(rt::table!(SEMI_SPACE_OBJECT_ITERATOR_VTABLE));
        this.current_object = if !this.current_page.is_null() { this.current_page.area_start() } else { NULL_ADDRESS };
        this
    }

    #[inline]
    pub unsafe fn next(&self) -> TaggedHeapObject {
        if self.current_page.is_null() {
            return TaggedHeapObject::new();
        }
        rt::dcheck!(BasePage::contains_limit(&*self.current_page, self.current_object));
        loop {
            while self.current_object < self.current_page.area_end() {
                let object = HeapObject::from_address(self.current_object);
                let object_size = object.safe_size();
                // DCHECK_LE(object_size.value(), NormalPage::PAGE_SIZE);
                let next_object = self.current_object.wrapping_add(*object_size.value_mut() as usize);
                rt::dcheck!(next_object > self.current_object);
                self.m().current_object = next_object;
                if !is_free_space_or_filler(object) {
                    return object;
                }
            }
            self.m().current_page = self.current_page.next_page();
            if self.current_page.is_null() {
                return TaggedHeapObject::new();
            }
            self.m().current_object = self.current_page.area_start();
        }
    }
}

impl SemiSpaceNewSpace {
    // -----------------------------------------------------------------------------
    // SemiSpaceNewSpace

    #[inline(always)]
    pub unsafe fn increment_allocation_top(&self, new_top: usize) {
        rt::dcheck!(self.allocation_top <= new_top);
        rt::dcheck!(
            NormalPage::from_allocation_area_address(self.allocation_top)
                == NormalPage::from_allocation_area_address(new_top)
        );
        self.m().allocation_top = new_top;
    }

    #[inline(always)]
    pub unsafe fn decrement_allocation_top(&self, new_top: usize) {
        rt::dcheck!(new_top <= self.allocation_top);
        rt::dcheck!(
            NormalPage::from_allocation_area_address(self.allocation_top)
                == NormalPage::from_allocation_area_address(new_top)
        );
        self.m().allocation_top = new_top;
    }

    #[inline(always)]
    pub unsafe fn is_address_below_age_mark(&self, address: usize) -> bool {
        // Note that we use MemoryChunk here on purpose to avoid the page metadata
        // table lookup for performance reasons.
        let chunk = MemoryChunk::from_address(address);
        if !chunk.in_new_space_below_age_mark() {
            return false;
        }
        let age_mark = self.age_mark;
        let on_age_mark_page =
            chunk.address() < age_mark && age_mark <= chunk.address().wrapping_add(NormalPage::PAGE_SIZE as usize);
        rt::dcheck!(chunk.metadata().contains_limit(age_mark) == on_age_mark_page);
        !on_age_mark_page || address < age_mark
    }

    #[inline(always)]
    pub unsafe fn should_be_promoted(&self, object: usize) -> bool { self.is_address_below_age_mark(object) }
}

impl SemiSpace {
    // -----------------------------------------------------------------------------
    // SemiSpace implementation

    pub unsafe fn initialize_page(&self, mutable_page: Ptr<MutablePage>) -> Ptr<NormalPage> {
        let in_to_space = !matches!(self.id(), SemiSpaceId::FromSpace);
        let chunk = mutable_page.chunk_mut();
        mutable_page.set_flag_non_executable(if in_to_space {
            MemoryChunkFlag::TO_PAGE
        } else {
            MemoryChunkFlag::FROM_PAGE
        });
        let page = sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(mutable_page);
        page.list_node().initialize();
        check!(page.is_liveness_clear(), c"page->IsLivenessClear()");
        chunk.initialization_memory_fence();
        page
    }

    pub unsafe fn construct(&self, heap: Ptr<Heap>, semispace: SemiSpaceId) {
        *self.p().cast::<Space>().m() =
            Space::new(heap, AllocationSpace::NEW_SPACE, unique_ptr::from_ptrrtcvoid(Ptr::null()));
        self.m().vptr = Ptr::new(rt::table!(SEMI_SPACE_VTABLE));
        self.m().current_capacity = 0;
        self.m().committed_physical_memory = 0;
        self.m().id = semispace;
        self.m().current_page = Ptr::null();
        self.m().quarantined_pages_count = 0;
    }

    pub unsafe fn destroy(&self) {
        let is_marking = self.heap.isolate().isolate_data_mut().is_marking();
        while !self.memory_chunk_list.empty() {
            let page = self.memory_chunk_list.front_mut();
            self.memory_chunk_list.remove(page);
            if is_marking {
                page.clear_liveness();
            }
            self.heap.memory_allocator_mut().free(MemoryAllocatorFreeMode::Pool, page);
        }
        Space::destroy(self);
    }

    pub unsafe fn contains_slow(&self, address: usize) -> bool {
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end) {
            let page = begin.deref();
            if page.cast() == BasePage::from_address_isolate(self.heap().isolate(), address) {
                return true;
            }
            begin.inc_normal_page_const();
        }
        false
    }

    pub unsafe fn shrink_capacity_to(&self, capacity: usize) {
        rt::dcheck!(!!self.is_committed() || BaseSpace::committed_memory(self) == 0);
        // Only the to-space is allowed to have quarantined pages.
        rt::dcheck!(!!matches!(self.id, SemiSpaceId::ToSpace) || self.quarantined_pages_count == 0);
        // DCHECK_GE(memory_chunk_list.size(), quarantined_pages_count);
        let quarantined_pages: usize =
            if matches!(self.id, SemiSpaceId::ToSpace) { self.quarantined_pages_count } else { 0 };
        // Quarantined pages are not accounted against the capacity of the space.
        let pages_available_for_allocation = self.memory_chunk_list.size().wrapping_sub(quarantined_pages) as i32;
        let num_pages =
            ((capacity / NormalPage::PAGE_SIZE as usize) as i32).wrapping_sub(pages_available_for_allocation);
        if num_pages >= 0 {
            // The space is already smaller than it needs to be.
            return;
        }
        self.rewind_pages(num_pages.wrapping_neg());
        rt::dcheck!(
            capacity.wrapping_add(quarantined_pages.wrapping_mul(NormalPage::PAGE_SIZE as usize))
                == BaseSpace::committed_memory(self)
        );
        // DCHECK_EQ(static_cast<int>(capacity / NormalPage::PAGE_SIZE) + quarantined_pages, memory_chunk_list.size());
    }

    pub unsafe fn uncommit(&self) {
        // DCHECK_EQ(committed_memory(), memory_chunk_list.size() * NormalPage::PAGE_SIZE);
        if !self.memory_chunk_list.empty() {
            self.rewind_pages(self.memory_chunk_list.size() as i32);
        }
        self.m().current_page = Ptr::null();
        self.m().current_capacity = 0;
        self.m().quarantined_pages_count = 0;
        rt::dcheck!(self.committed_physical_memory() == 0);
        rt::dcheck!(BaseSpace::committed_memory(self) == 0);
        rt::dcheck!(!self.is_committed());
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn committed_physical_memory(&self) -> usize {
        if !self.is_committed() {
            return 0;
        }
        if !OS::has_lazy_commits() {
            return self.committed_memory();
        }
        self.committed_physical_memory
    }

    pub unsafe fn allocate_fresh_page(&self) -> bool {
        let new_page = self.heap().memory_allocator_mut().allocate_page(
            AllocationMode::TryDelayedAndPooled,
            self.p().cast(),
            Executability::NOT_EXECUTABLE,
        );
        if new_page.is_null() {
            return false;
        }
        self.memory_chunk_list.push_back(new_page.cast());
        self.increment_committed_physical_memory(new_page.committed_physical_memory());
        self.account_committed(NormalPage::PAGE_SIZE as usize);
        self.heap().create_filler_object_at(
            new_page.area_start(),
            new_page.area_size() as i32,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        true
    }

    pub unsafe fn rewind_pages(&self, mut num_pages: i32) {
        rt::dcheck!(num_pages > 0);
        rt::dcheck!(!self.last_page_mut().is_null());
        self.account_uncommitted(num_pages.wrapping_mul(NormalPage::PAGE_SIZE) as usize);
        let mut uncommitted_physical_memory: usize = 0;
        while num_pages > 0 {
            let last = self.last_page_mut().cast::<MutablePage>();
            check_not_null!(last, c"(last) != nullptr");
            uncommitted_physical_memory = uncommitted_physical_memory.wrapping_add(last.committed_physical_memory());
            self.memory_chunk_list.remove(last);
            self.heap().memory_allocator_mut().free(MemoryAllocatorFreeMode::Pool, last);
            num_pages -= 1;
        }
        self.decrement_committed_physical_memory(uncommitted_physical_memory);
    }

    /// Iterates all pages and properly initializes page flags for this space.
    pub unsafe fn fix_pages_flags(&self) {
        let to_space_flags = bitor(
            MutablePage::young_generation_page_flags(self.heap().incremental_marking().marking_mode()),
            MemoryChunkFlag::TO_PAGE,
        );
        let begin = self.begin_mut();
        let end = self.end_mut();
        while begin.ne(end) {
            let page = begin.deref();
            page.set_owner(self.p().cast());
            if matches!(self.id, SemiSpaceId::ToSpace) {
                page.set_flags_non_executable(to_space_flags, MemoryChunk::ALL_FLAGS_MASK);
            } else {
                rt::dcheck!(matches!(self.id, SemiSpaceId::FromSpace));
                // From space must preserve `NEW_SPACE_BELOW_AGE_MARK` which is used for
                // deciding on whether to copy or promote an object.
                page.set_flag_non_executable(MemoryChunkFlag::FROM_PAGE);
                page.clear_flag_non_executable(MemoryChunkFlag::TO_PAGE);
            }
            rt::dcheck!(BasePage::chunk_mut(&*page).in_young_generation());
            begin.inc_normal_page();
        }
    }

    pub unsafe fn remove_page(&self, page: Ptr<NormalPage>) {
        if self.current_page == page {
            if !page.prev_page().is_null() {
                self.m().current_page = page.prev_page();
            }
        }
        self.memory_chunk_list.remove(page.cast());
        self.account_uncommitted(NormalPage::PAGE_SIZE as usize);
        self.decrement_committed_physical_memory(page.committed_physical_memory());
    }

    pub unsafe fn move_page_to_the_end(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(MutablePage::owner(&*page) == self.p().cast());
        self.memory_chunk_list.remove(page.cast());
        self.memory_chunk_list.push_back(page.cast());
        self.m().current_page = page;
    }

    pub unsafe fn swap(from: Ptr<Self>, to: Ptr<Self>) {
        // We swap all properties but id.
        swap_mut_mutable_page(from.memory_chunk_list.p(), to.memory_chunk_list.p());
        swap_mut(from.current_page.p(), to.current_page.p());
        swap_mut(from.committed_physical_memory.p(), to.committed_physical_memory.p());
        // Swap committed atomic counters.
        let to_commited = to.committed.load(MEMORY_ORDER_SEQ_CST);
        to.committed.store(from.committed.load(MEMORY_ORDER_SEQ_CST), MEMORY_ORDER_SEQ_CST);
        from.committed.store(to_commited, MEMORY_ORDER_SEQ_CST);
        swap_mut(from.quarantined_pages_count.p(), to.quarantined_pages_count.p());
        // Swapping the `memory_cunk_list` essentially swaps out the pages (actual
        // payload) from to and from space.
        to.fix_pages_flags();
        from.fix_pages_flags();
    }

    pub unsafe fn advance_page(&self, target_capacity: usize) -> bool {
        let mut next_page: Ptr<NormalPage>;
        if !self.current_page.is_null() {
            next_page = self.current_page.next_page_mut();
        } else {
            // Start allocating on the first page but skip the quarantined pages.
            // DCHECK_GE(memory_chunk_list.size(), quarantined_pages_count);
            next_page = self.first_page_mut();
            for _ in 0..self.quarantined_pages_count {
                rt::dcheck!(!next_page.is_null());
                next_page = next_page.next_page_mut();
            }
        }
        if next_page.is_null() && self.current_capacity < target_capacity {
            rt::dcheck!(self.current_page.is_null() || self.current_page == self.last_page_mut());
            if !self.allocate_fresh_page() {
                return false;
            }
            next_page = self.last_page_mut();
            rt::dcheck!(!next_page.is_null());
        }
        if next_page.is_null() {
            return false;
        }
        self.m().current_page = next_page;
        AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelper<isize, usize>>(
            self.current_capacity.p(),
            self.current_capacity.wrapping_add(NormalPage::PAGE_SIZE as usize),
        );
        rt::dcheck!(
            !(self.current_capacity > target_capacity)
                || BaseSpace::heap(self).is_new_space_allowed_to_grow_above_target_capacity()
        );
        true
    }

    pub unsafe fn increment_committed_physical_memory(&self, increment_value: usize) {
        if !OS::has_lazy_commits() {
            return;
        }
        rt::dcheck!(self.committed_physical_memory <= self.committed_physical_memory.wrapping_add(increment_value));
        self.m().committed_physical_memory = self.committed_physical_memory.wrapping_add(increment_value);
    }

    pub unsafe fn decrement_committed_physical_memory(&self, decrement_value: usize) {
        if !OS::has_lazy_commits() {
            return;
        }
        rt::dcheck!(decrement_value <= self.committed_physical_memory);
        self.m().committed_physical_memory = self.committed_physical_memory.wrapping_sub(decrement_value);
    }

    pub unsafe fn add_range_to_active_system_pages(&self, start: usize, end: usize) {
        let page = self.current_page();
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

    pub unsafe fn get_object_iterator(
        &self,
        heap: Ptr<Heap>,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        // Use the SemiSpaceNewSpace::NewObjectIterator to iterate the ToSpace.
        unreachable!()
    }

    pub unsafe fn reset(&self) {
        self.m().current_page = Ptr::null();
        self.m().current_capacity = 0;
        self.m().quarantined_pages_count = 0;
    }

    pub unsafe fn move_quarantined_page(&self, metadata: Ptr<NormalPage>) {
        let from_space = self.heap.semi_space_new_space().from_space_mut();
        rt::dcheck!(from_space.cast() == MutablePage::owner(&*metadata));
        rt::dcheck!(from_space != self.p());
        from_space.remove_page(metadata);
        metadata.set_is_quarantined(false);
        metadata.clear_flag_non_executable(MemoryChunkFlag::FROM_PAGE);
        metadata.set_flag_non_executable(MemoryChunkFlag::TO_PAGE);
        metadata.set_owner(self.p().cast());
        self.account_committed(NormalPage::PAGE_SIZE as usize);
        self.increment_committed_physical_memory(metadata.committed_physical_memory());
        self.memory_chunk_list.push_front(metadata.cast());
        self.m().quarantined_pages_count = self.quarantined_pages_count.wrapping_add(1);
    }
}

impl NewSpace {
    // -----------------------------------------------------------------------------
    // NewSpace implementation

    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        SpaceWithLinearArea::construct(
            self,
            heap,
            AllocationSpace::NEW_SPACE,
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NEW_SPACE_VTABLE));
        self.mutex.construct();
    }

    /// Promotes a young generation page to the old generation.
    ///
    /// Does not clear `will_be_promoted()` to allow for different collector
    /// handling.
    pub unsafe fn promote_page_to_old_space(&self, page: Ptr<NormalPage>, free_mode: FreeMode) {
        rt::dcheck!(BasePage::will_be_promoted(&*page));
        rt::dcheck!(BasePage::chunk_mut(&*page).in_young_generation());
        if page.is_quarantined() {
            page.set_is_quarantined(false);
        }
        if page.evacuation_was_aborted() {
            page.set_evacuation_was_aborted(false);
        }
        page.set_will_be_promoted(false);
        page.set_never_allocate_on_chunk(false);
        self.remove_page(page);
        NormalPage::convert_new_to_old(page, free_mode);
        // DCHECK(!new_page->Chunk()->in_young_generation());
    }
}

impl SemiSpaceNewSpace {
    // -----------------------------------------------------------------------------
    // SemiSpaceNewSpace implementation

    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        initial_semispace_capacity: usize,
        min_semispace_capacity: usize,
        max_semispace_capacity: usize,
    ) {
        NewSpace::construct(self, heap);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SEMI_SPACE_NEW_SPACE_VTABLE));
        self.to_space.construct(heap, SemiSpaceId::ToSpace);
        self.from_space.construct(heap, SemiSpaceId::FromSpace);
        self.m().allocation_top = NULL_ADDRESS;
        self.m().parked_allocation_buffers = VectorI32PairUsize::new();
        self.m().quarantined_size = 0;
        self.m().size_after_last_gc = 0;
        self.m().minimum_capacity = min_semispace_capacity;
        self.m().maximum_capacity = max_semispace_capacity;
        self.m().age_mark = NULL_ADDRESS;
        self.m().target_capacity = initial_semispace_capacity;
        rt::dcheck!(is_aligned_usize_i32(initial_semispace_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(is_aligned_usize_i32(self.minimum_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(is_aligned_usize_i32(self.maximum_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(NormalPage::PAGE_SIZE as usize <= self.minimum_capacity);
        rt::dcheck!(self.minimum_capacity <= self.target_capacity);
        rt::dcheck!(self.target_capacity <= self.maximum_capacity);
    }

    /// Grow the capacity of the semispaces.  Assumes that they are not at
    /// their maximum capacity.
    pub unsafe fn grow(&self, new_capacity: usize) {
        rt::dcheck!(MemoryChunk::is_aligned(new_capacity));
        rt::dcheck!(self.target_capacity <= new_capacity);
        rt::dcheck!(new_capacity <= self.maximum_capacity);
        self.m().target_capacity = new_capacity;
    }

    pub unsafe fn grow_to_maximum_capacity_for_testing(&self) { self.grow(self.maximum_capacity); }

    /// Sets the age mark to the current top pointer. It also sets proper page
    /// flags for all pages before the age mark.
    pub unsafe fn set_age_mark_and_below_age_mark_page_flags(&self) {
        self.m().age_mark = self.allocation_top();
        let mut current_page = self.to_space_mut().first_page_mut();
        let mut i: usize = 0;
        while i < self.to_space.quarantined_pages_count {
            rt::dcheck!(!current_page.is_null());
            current_page.set_flag_non_executable(MemoryChunkFlag::NEW_SPACE_BELOW_AGE_MARK);
            current_page = current_page.next_page_mut();
            i += 1;
        }
        if self.age_mark != 0 {
            let age_mark_page = NormalPage::from_allocation_area_address(self.age_mark);
            rt::dcheck!(MutablePage::owner(&*age_mark_page) == self.to_space_mut().cast());
            // Mark all pages up to (and including) the one containing mark.
            while current_page != age_mark_page {
                current_page.set_flag_non_executable(MemoryChunkFlag::NEW_SPACE_BELOW_AGE_MARK);
                current_page = current_page.next_page_mut();
            }
            rt::dcheck!(current_page == age_mark_page);
            current_page.set_flag_non_executable(MemoryChunkFlag::NEW_SPACE_BELOW_AGE_MARK);
        }
    }

    /// Shrink the capacity of the semispaces.
    pub unsafe fn shrink(&self, new_capacity: usize) {
        rt::dcheck!(MemoryChunk::is_aligned(new_capacity));
        rt::dcheck!(self.minimum_capacity <= new_capacity);
        rt::dcheck!(new_capacity <= self.target_capacity);
        rt::dcheck!(self.target_capacity <= self.maximum_capacity);
        self.m().target_capacity = new_capacity;
        self.to_space.shrink_capacity_to(new_capacity);
        if self.allocation_top() != 0 {}
        self.from_space.uncommit();
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn committed_physical_memory(&self) -> usize {
        if !OS::has_lazy_commits() {
            return self.committed_memory();
        }
        let mut size = self.to_space.committed_physical_memory();
        if self.from_space.is_committed() {
            size = size.wrapping_add(self.from_space.committed_physical_memory());
        }
        size
    }

    /// Try to switch the active semispace to a new, empty, page.
    /// Returns false if this isn't possible or reasonable (i.e., there
    /// are no pages, or the current page is already empty), or true
    /// if successful.
    pub unsafe fn add_fresh_page(&self) -> bool {
        rt::dcheck!(self.allocation_top() == 0 || self.allocation_top() == self.to_space.page_high());
        if self.to_space.advance_page(self.target_capacity) {
            self.reset_allocation_top_to_current_page_start();
            return true;
        }
        false
    }

    pub unsafe fn allocate_on_new_page_beyond_capacity(
        &self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> optional<pair<usize, usize>, OptionalMoveBaseUsizePair> {
        rt::dcheck!((self.available() as i128) < size_in_bytes as i128);
        rt::dcheck!(!self.add_fresh_page());
        if !self.to_space.allocate_fresh_page() {
            return optional::from_nullopt_t(NULLOPT);
        }
        self.allocate(size_in_bytes, alignment)
    }

    pub unsafe fn add_parked_allocation_buffer(&self, size_in_bytes: i32, alignment: AllocationAlignment) -> bool {
        let mut parked_size: i32 = 0;
        let mut start: usize = 0;
        let it = self.parked_allocation_buffers.begin_mut();
        while !eq_wrap_iter(it, self.parked_allocation_buffers.end_mut()) {
            parked_size = it.first;
            start = it.second;
            let filler_size = MainAllocator::get_fill_to_align(start, alignment);
            if size_in_bytes.wrapping_add(filler_size) <= parked_size {
                self.parked_allocation_buffers.erase_pair(__wrap_iter::from_ptr(it));
                let page = NormalPage::from_address(start);
                // We move a page with a parked allocation to the end of the pages list
                // to maintain the invariant that the last page is the used one.
                self.to_space.move_page_to_the_end(page);
                self.set_allocation_top(start);
                return true;
            } else {
                it.post_inc(0);
            }
        }
        false
    }

    pub unsafe fn reset_parked_allocation_buffers(&self) { self.parked_allocation_buffers.clear(); }

    pub unsafe fn get_space_remaining_on_current_page_for_testing(&self) -> i32 {
        if self.allocation_top() == 0 {
            return 0;
        }
        self.to_space.page_high().wrapping_sub(self.allocation_top()) as i32
    }

    pub unsafe fn fill_current_page_for_testing(&self) {
        let remaining = self.get_space_remaining_on_current_page_for_testing();
        self.heap().create_filler_object_at(
            self.allocation_top(),
            remaining,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        self.increment_allocation_top(self.to_space.page_high());
    }

    pub unsafe fn make_iterable(&self) {
        self.make_all_pages_in_from_space_iterable();
        self.make_unused_pages_in_to_space_iterable();
    }

    pub unsafe fn make_all_pages_in_from_space_iterable(&self) {
        if !self.is_from_space_committed() {
            return;
        }
        // Fix all pages in the "from" semispace.
        let range = self.from_space_mut();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while begin.ne(end) {
            let page = begin.deref();
            self.heap().create_filler_object_at(
                page.area_start(),
                page.area_size() as i32,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            begin.inc_normal_page();
        }
    }

    pub unsafe fn make_unused_pages_in_to_space_iterable(&self) {
        if self.to_space_mut().current_page().is_null() {
            // DCHECK(to_space().memory_chunk_list().Empty());
            return;
        }
        let it = ConstPageIterator::new(self.to_space_mut().current_page());
        // Fix the remaining unused pages in the "to" semispace.
        let mut page = (*it.inc_normal_page()).deref();
        while !page.is_null() {
            self.heap().create_filler_object_at(
                page.area_start(),
                page.area_size() as i32,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            page = (*it.inc_normal_page()).deref();
        }
    }

    /// Used for conservative stack scanning to determine if a page with pinned
    /// objects should remain in new space or move to old space.
    pub unsafe fn should_page_be_promoted(&self, chunk: Ptr<MemoryChunk>) -> bool {
        if !chunk.in_new_space_below_age_mark() {
            return false;
        }
        // If the page contains the current age mark, it contains both objects in the
        // interemediate generation (that could be promoted to old space) and new
        // objects (that should remain in new space). When pinning an intermediate
        // generation object on this page, we don't yet know whether or not the page
        // will also contain pinned new objects (that will prevent us from promoting
        // the page). Thus, we conservatively keep the page in new space. Pinned
        // objects on it will either die or be promoted in the next GC cycle.
        !chunk.metadata_with_isolate(self.heap().isolate()).contains_limit(self.age_mark)
    }

    pub unsafe fn get_object_iterator(
        &self,
        heap: Ptr<Heap>,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        unique_ptr::with_ptr(
            rt::new_at(
                Malloced::operator_new(size_of::<SemiSpaceObjectIterator>()).cast::<SemiSpaceObjectIterator>(),
                SemiSpaceObjectIterator::new(self.p()),
            )
            .cast(),
        )
    }

    pub unsafe fn contains(&self, object: TaggedHeapObject) -> bool {
        // Don't delegate to SemiSpace to avoid the repeated metadata lookup.
        let owner = BasePage::from_heap_object_isolate(self.heap().isolate(), object).owner();
        owner == self.to_space.p().cast() || owner == self.from_space.p().cast()
    }

    pub unsafe fn contains_slow(&self, a: usize) -> bool {
        self.from_space.contains_slow(a) || self.to_space.contains_slow(a)
    }

    /// Return the allocated bytes in the active semispace.
    pub unsafe fn size(&self) -> usize {
        let top = self.allocation_top();
        let quarantined = self.quarantined_size();
        if top != 0 {
            quarantined
                .wrapping_add(
                    (self.to_space.current_capacity().wrapping_sub(NormalPage::PAGE_SIZE as usize)
                        / NormalPage::PAGE_SIZE as usize)
                        .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page()),
                )
                .wrapping_add(top.wrapping_sub(self.to_space.page_low()))
        } else {
            quarantined
        }
    }

    /// Return the available bytes without growing.
    // DCHECK_GE(capacity(), Size() - quarantined_size());
    pub unsafe fn available(&self) -> usize {
        self.capacity().wrapping_sub(self.size().wrapping_sub(self.quarantined_size()))
    }

    pub unsafe fn allocated_since_last_gc(&self) -> usize {
        let current_size = self.size();
        rt::dcheck!(current_size >= self.size_after_last_gc);
        current_size.wrapping_sub(self.size_after_last_gc)
    }

    pub unsafe fn garbage_collection_prologue(&self) { self.reset_parked_allocation_buffers(); }

    /// Invoked at the beginning of a GC to swap from- and to-space.
    pub unsafe fn swap_semi_spaces(&self) {
        // Flip the semispaces. After flipping, to space is empty and from space has
        // live objects.
        SemiSpace::swap(self.from_space.p(), self.to_space.p());
        self.to_space.reset();
        self.from_space.reset();
        self.m().quarantined_size = 0;
        self.m().allocation_top = NULL_ADDRESS;
        rt::dcheck!(0 == self.size());
    }

    pub unsafe fn garbage_collection_epilogue(&self) {
        rt::dcheck!(!BaseSpace::heap(self).allocator().new_space_allocator().is_lab_valid());
        self.set_age_mark_and_below_age_mark_page_flags();
        self.m().size_after_last_gc = self.size();
        if should_zap_garbage() || V8_FLAGS.clear_free_memory.to_value() {
            self.zap_unused_memory();
        }
        // Shrink from-space down to target_capacity if necessary.
        self.from_space.shrink_capacity_to(self.target_capacity);
        // to-space always fits into target_capacity after the GC.
        rt::dcheck!(self.to_space.current_capacity() <= self.target_capacity);
        self.make_all_pages_in_from_space_iterable();
    }

    pub unsafe fn zap_unused_memory(&self) {
        if !self.is_from_space_committed() {
            return;
        }
        let range = PageRange::new(self.from_space_mut().first_page_mut(), Ptr::null());
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let page = begin.deref();
            zap_block(page.area_start(), page.high_water_mark().wrapping_sub(page.area_start()), zap_value());
            begin.inc_normal_page();
        }
    }

    /// Removes a page from the space. Assumes the page is in the `from_space` semi
    /// space.
    pub unsafe fn remove_page(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(!BasePage::chunk_mut(&*page).is_to_page());
        rt::dcheck!(BasePage::chunk_mut(&*page).is_from_page());
        self.from_space_mut().remove_page(page);
    }

    pub unsafe fn is_promotion_candidate(&self, page: Ptr<MutablePage>) -> bool { !page.contains(self.age_mark()) }

    pub unsafe fn allocate(
        &self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> optional<pair<usize, usize>, OptionalMoveBaseUsizePair> {
        size_in_bytes = size_in_bytes;
        let top = self.allocation_top();
        if top != 0 {
            let high = self.to_space.page_high();
            let filler_size = MainAllocator::get_fill_to_align(top, alignment);
            let aligned_size_in_bytes = size_in_bytes.wrapping_add(filler_size);
            if top.wrapping_add(aligned_size_in_bytes as usize) <= high {
                self.increment_allocation_top(high);
                return optional::<pair<usize, usize>, OptionalMoveBaseUsizePair>::from_value(pair::with_u1(top, high));
            }
            let remaining_in_page = high.wrapping_sub(top) as i32;
            self.heap().create_filler_object_at(
                top,
                remaining_in_page,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            self.set_allocation_top(high);
            // We park unused allocation buffer space of allocations happening from the
            // mutator.
            if V8_FLAGS.allocation_buffer_parking.to_value()
                && matches!(self.heap().gc_state(), HeapState::NOT_IN_GC)
                && remaining_in_page >= NewSpace::ALLOCATION_BUFFER_PARKING_THRESHOLD
            {
                self.parked_allocation_buffers.push_back_move(pair::with_u1(remaining_in_page, top));
            }
        }
        if self.add_fresh_page() {
            let start = self.allocation_top();
            let end = self.to_space.page_high();
            self.increment_allocation_top(end);
            return optional::<pair<usize, usize>, OptionalMoveBaseUsizePair>::from_value(pair::with_u1(start, end));
        }
        if V8_FLAGS.allocation_buffer_parking.to_value() && self.add_parked_allocation_buffer(size_in_bytes, alignment)
        {
            let start = self.allocation_top();
            let end = self.to_space.page_high();
            rt::dcheck!(start < end);
            self.increment_allocation_top(end);
            return optional::<pair<usize, usize>, OptionalMoveBaseUsizePair>::from_value(pair::with_u1(start, end));
        }
        optional::from_nullopt_t(NULLOPT)
    }

    /// Frees the given memory region. Will be resuable for allocation if this was
    /// the last allocation.
    pub unsafe fn free(&self, start: usize, end: usize) {
        rt::dcheck!(start <= end);
        self.heap().create_filler_object_at(
            start,
            end.wrapping_sub(start) as i32,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        if end == self.allocation_top() {
            self.decrement_allocation_top(start);
        }
    }

    pub unsafe fn create_allocator_policy(&self, allocator: Ptr<MainAllocator>) -> Ptr<AllocatorPolicy> {
        let p =
            rt::operator_new(size_of::<SemiSpaceNewSpaceAllocatorPolicy>()).cast::<SemiSpaceNewSpaceAllocatorPolicy>();
        p.construct(self.p(), allocator);
        p.cast()
    }

    pub unsafe fn move_quarantined_page(&self, metadata: Ptr<NormalPage>) {
        self.to_space.move_quarantined_page(metadata);
    }
}

impl PagedSpaceForNewSpace {
    // -----------------------------------------------------------------------------
    // PagedSpaceForNewSpace implementation

    /// Creates an old space object. The constructor does not allocate pages
    /// from OS.
    pub unsafe fn construct(&self, heap: Ptr<Heap>, initial_capacity: usize, min_capacity: usize, max_capacity: usize) {
        PagedSpaceBase::construct(
            self,
            heap,
            AllocationSpace::NEW_SPACE,
            Executability::NOT_EXECUTABLE,
            FreeList::create_free_list_for_new_space(),
            CompactionSpaceKind::None,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGED_SPACE_FOR_NEW_SPACE_VTABLE));
        self.m().min_capacity = min_capacity;
        self.m().max_capacity = max_capacity;
        self.m().target_capacity = initial_capacity;
        self.m().current_capacity = 0;
        self.m().last_lab_page = Ptr::null();
        rt::dcheck!(is_aligned_usize_i32(self.target_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(is_aligned_usize_i32(self.min_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(is_aligned_usize_i32(self.max_capacity, NormalPage::PAGE_SIZE));
        rt::dcheck!(self.min_capacity <= self.target_capacity);
        rt::dcheck!(self.target_capacity <= self.max_capacity);
    }

    pub unsafe fn initialize_page(&self, mutable_page_metadata: Ptr<MutablePage>) -> Ptr<NormalPage> {
        rt::dcheck!(matches!(BaseSpace::identity(self), AllocationSpace::NEW_SPACE));
        let chunk = mutable_page_metadata.chunk_mut();
        let page = sbx_cast_ptr::<NormalPage, _, CastTraitsNormalPage>(mutable_page_metadata);
        rt::dcheck!(
            MemoryChunkLayout::allocatable_memory_in_memory_chunk(BasePage::owner_identity(&*page))
                == BasePage::area_size(&*page)
        );
        // Make sure that categories are initialized before freeing the area.
        page.reset_allocation_statistics();
        page.set_flag_non_executable(MemoryChunkFlag::TO_PAGE);
        page.clear_liveness();
        page.allocate_free_list_categories();
        page.initialize_free_list_categories();
        page.list_node().initialize();
        chunk.initialization_memory_fence();
        page
    }

    /// Grow the capacity of the space.
    pub unsafe fn grow(&self, new_capacity: usize) {
        rt::dcheck!(self.total_capacity() <= self.maximum_capacity());
        rt::dcheck!(new_capacity <= self.maximum_capacity());
        self.m().target_capacity = new_capacity;
    }

    pub unsafe fn grow_to_maximum_capacity_for_testing(&self) { self.grow(self.max_capacity); }

    /// Shrink the capacity of the space.
    pub unsafe fn start_shrinking(&self, new_target_capacity: usize) -> bool {
        // DCHECK(heap()->tracer()->is_in_atomic_pause());
        if new_target_capacity > self.target_capacity {
            return false;
        }
        self.m().target_capacity = new_target_capacity;
        true
    }

    pub unsafe fn finish_shrinking(&self) {
        // DCHECK(heap()->tracer()->is_in_atomic_pause());
        if self.current_capacity > self.target_capacity {
            // After a minor GC current_capacity could be still above max_capacity
            // when not enough pages got promoted or died.
            self.m().target_capacity = self.current_capacity.min(self.max_capacity);
        }
    }

    pub unsafe fn add_page(&self, page: Ptr<NormalPage>) -> usize {
        self.m().current_capacity = self.current_capacity.wrapping_add(NormalPage::PAGE_SIZE as usize);
        PagedSpaceBase::add_page(self, page)
    }

    pub unsafe fn remove_page(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(NormalPage::PAGE_SIZE as usize <= self.current_capacity);
        self.m().current_capacity = self.current_capacity.wrapping_sub(NormalPage::PAGE_SIZE as usize);
        PagedSpaceBase::remove_page(self, page);
    }

    pub unsafe fn remove_page_from_space(&self, page: Ptr<NormalPage>) {
        rt::dcheck!(NormalPage::PAGE_SIZE as usize <= self.current_capacity);
        self.m().current_capacity = self.current_capacity.wrapping_sub(NormalPage::PAGE_SIZE as usize);
        self.remove_page_from_space_impl(page);
    }

    pub unsafe fn should_release_empty_page(&self) -> bool { self.current_capacity > self.target_capacity }

    /// Allocates pages as long as current capacity is below the target capacity.
    pub unsafe fn allocate_page_up_to_capacity_for_testing(&self) {
        while self.current_capacity < self.target_capacity {
            if !self.allocate_page() {
                return;
            }
        }
    }

    pub unsafe fn allocate_page(&self) -> bool {
        // Verify that the free space map is already initialized. Otherwise, new free
        // list entries will be invalid.
        // DCHECK_NE(NULL_ADDRESS, heap()->isolate()->root(RootIndex::FreeSpaceMap).ptr());
        self.try_expand(self.heap().main_thread_local_heap(), AllocationOrigin::Runtime)
    }

    pub unsafe fn is_promotion_candidate(&self, page: Ptr<MutablePage>) -> bool {
        rt::dcheck!(self.p().cast() == page.owner());
        if page == self.last_lab_page.cast() {
            return false;
        }
        page.allocated_lab_size()
            <= (NormalPage::PAGE_SIZE.wrapping_mul(V8_FLAGS.minor_ms_page_promotion_max_lab_threshold.to_value()) / 100)
                as usize
    }

    pub unsafe fn allocated_since_last_gc(&self) -> usize { self.size().wrapping_sub(self.size_at_last_gc) }

    /// Return the available bytes without growing.
    pub unsafe fn available(&self) -> usize { PagedSpaceBase::available(self) }
}

impl PagedNewSpace {
    // -----------------------------------------------------------------------------
    // PagedNewSpace implementation

    pub unsafe fn construct(&self, heap: Ptr<Heap>, initial_capacity: usize, min_capacity: usize, max_capacity: usize) {
        NewSpace::construct(self, heap);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGED_NEW_SPACE_VTABLE));
        self.paged_space.construct(heap, initial_capacity, min_capacity, max_capacity);
    }

    pub unsafe fn destroy(&self) {
        self.paged_space.tear_down();
        self.paged_space.destroy();
        NewSpace::destroy(self);
    }

    pub unsafe fn create_allocator_policy(&self, allocator: Ptr<MainAllocator>) -> Ptr<AllocatorPolicy> {
        let p = rt::operator_new(size_of::<PagedNewSpaceAllocatorPolicy>()).cast::<PagedNewSpaceAllocatorPolicy>();
        p.construct(self.p(), allocator);
        p.cast()
    }

    pub unsafe fn contains(&self, object: TaggedHeapObject) -> bool {
        self.paged_space.contains(TaggedObject::from_tagged_impl(object.base))
    }
}
