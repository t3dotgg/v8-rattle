// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/large-spaces.cc, src/heap/large-spaces.h

use std::ptr;
use crate::include::v8_callbacks::GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION;
use crate::lib::algorithm::max;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::functional::function_3;
use crate::lib::memory::{ConstructWithHeap, Delete, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::src::base::macros::round_up_usize;
use crate::src::base::platform::mutex::{MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::common::globals::{AccessMode, AllocationHint, AllocationSpace, AllocationType, Executability};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::{Begin, End, Heap, OldGenerationExpansionNotificationOrigin};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::list::List;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::memory_allocator::{MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::{ConstLargePageIterator, LargePageIterator, ObjectIterator, Space};
use crate::src::logging::log::log;
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::Malloced;

// -----------------------------------------------------------------------------
// Large objects ( > MAX_REGULAR_HEAP_OBJECT_SIZE ) are allocated and managed by
// the large object space. Large objects do not move during garbage collections.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpace {
    pub base: Space,
    /// allocated bytes
    pub size: atomic<usize, AtomicBaseTrue<usize>>,
    /// number of chunks
    pub page_count: i32,
    /// size of objects
    pub objects_size: atomic<usize, AtomicBaseTrue<usize>>,
    /// The mutex has to be recursive because profiler tick might happen while
    /// holding this lock, then the profiler will try to iterate the call stack
    /// which might end up calling CodeLargeObjectSpace::FindPage() and thus
    /// trying to lock the mutex for a second time.
    pub allocation_mutex: RecursiveMutex,
    pub allocation_counter: AllocationCounter,
}

impl LargeObjectSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(LARGE_OBJECT_SPACE_VTABLE);
        Self::tear_down(this);
        AllocationCounter::destroy(&raw mut (*this).allocation_counter);
        RecursiveMutex::destroy(&raw mut (*this).allocation_mutex);
        Space::destroy(this as *mut Space);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).size.base.base)
    }

    #[inline]
    pub unsafe fn size_of_objects(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).objects_size.base.base)
    }

    #[inline]
    pub unsafe fn page_count(this: *const Self) -> i32 { (*this).page_count }

    /// Checks whether the space is empty.
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { Self::first_page(this).is_null() }

    #[inline(always)]
    pub unsafe fn dyn_add_page(this: *mut Self, page: *mut LargePage, object_size: usize) {
        ((**(this as *const *const LargeObjectSpaceVtable)).add_page)(this, page, object_size)
    }

    #[inline]
    pub unsafe fn first_page_mut(this: *mut Self) -> *mut LargePage {
        List::front_mut(&raw mut (*this).base.memory_chunk_list) as *mut LargePage
    }

    #[inline]
    pub unsafe fn first_page(this: *const Self) -> *const LargePage {
        List::<MutablePage>::front(&raw const (*this).base.memory_chunk_list) as *const LargePage
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> LargePageIterator { LargePageIterator::new(Self::first_page_mut(this)) }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> LargePageIterator { LargePageIterator::new(ptr::null_mut()) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> ConstLargePageIterator {
        ConstLargePageIterator::new(Self::first_page(this))
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ConstLargePageIterator { ConstLargePageIterator::new(ptr::null()) }

    #[inline]
    pub unsafe fn set_objects_size(this: *mut Self, objects_size: usize) {
        atomic::assign(&raw mut (*this).objects_size, objects_size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpaceVtable {
    pub committed_memory: unsafe fn(*const LargeObjectSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const LargeObjectSpace) -> usize,
    pub size: unsafe fn(*const LargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut LargeObjectSpace),
    pub delete: unsafe fn(*mut LargeObjectSpace),
    pub size_of_objects: unsafe fn(*const LargeObjectSpace) -> usize,
    pub available: unsafe fn(*const LargeObjectSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut LargeObjectSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut LargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut LargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const LargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const LargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut LargeObjectSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut LargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut LargeObjectSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut LargeObjectSpace, usize),
    pub add_page: unsafe fn(*mut LargeObjectSpace, *mut LargePage, usize),
    pub remove_page: unsafe fn(*mut LargeObjectSpace, *mut LargePage),
}

pub static LARGE_OBJECT_SPACE_VTABLE: rt::Const<(rt::VTable<LargeObjectSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LargeObjectSpaceVtable {
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: LargeObjectSpace::committed_physical_memory,
        size: LargeObjectSpace::size,
        destroy: LargeObjectSpace::destroy,
        delete: |p0| unsafe {
            LargeObjectSpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: LargeObjectSpace::size_of_objects,
        available: LargeObjectSpace::available,
        get_object_iterator: LargeObjectSpace::get_object_iterator,
        first_page: LargeObjectSpace::first_page_mut,
        last_page: |p0| unsafe { Space::last_page_mut(p0 as *mut Space) },
        first_page_2: LargeObjectSpace::first_page,
        last_page_2: |p0| unsafe { Space::last_page(p0 as *const Space) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
        notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
        add_page: LargeObjectSpace::add_page,
        remove_page: LargeObjectSpace::remove_page,
    },
},));

rt::forward!(LargeObjectSpace as Begin<LargePage>: begin(this: *mut Self) -> LargePageIterator = Self::begin_mut);
rt::forward!(LargeObjectSpace as End<LargePage>: end(this: *mut Self) -> LargePageIterator = Self::end_mut);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldLargeObjectSpace {
    pub base: LargeObjectSpace,
}

impl OldLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const OldLargeObjectSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LargeObjectSpace::destroy(this as *mut LargeObjectSpace); }
}

rt::forward!(OldLargeObjectSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldLargeObjectSpaceVtable {
    pub committed_memory: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub size: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut OldLargeObjectSpace),
    pub delete: unsafe fn(*mut OldLargeObjectSpace),
    pub size_of_objects: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub available: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut OldLargeObjectSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut OldLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut OldLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const OldLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const OldLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut OldLargeObjectSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut OldLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut OldLargeObjectSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut OldLargeObjectSpace, usize),
    pub add_page: unsafe fn(*mut OldLargeObjectSpace, *mut LargePage, usize),
    pub remove_page: unsafe fn(*mut OldLargeObjectSpace, *mut LargePage),
}

pub static OLD_LARGE_OBJECT_SPACE_VTABLE: rt::Const<(rt::VTable<OldLargeObjectSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OldLargeObjectSpaceVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                LargeObjectSpace::committed_physical_memory(p0 as *const LargeObjectSpace)
            },
            size: |p0| unsafe { LargeObjectSpace::size(p0 as *const LargeObjectSpace) },
            destroy: OldLargeObjectSpace::destroy,
            delete: |p0| unsafe {
                OldLargeObjectSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: |p0| unsafe { LargeObjectSpace::size_of_objects(p0 as *const LargeObjectSpace) },
            available: |p0| unsafe { LargeObjectSpace::available(p0 as *const LargeObjectSpace) },
            get_object_iterator: |p0, p1| unsafe {
                LargeObjectSpace::get_object_iterator(p0 as *mut LargeObjectSpace, p1)
            },
            first_page: |p0| unsafe { LargeObjectSpace::first_page_mut(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page_mut(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            add_page: |p0, p1, p2| unsafe { LargeObjectSpace::add_page(p0 as *mut LargeObjectSpace, p1, p2) },
            remove_page: |p0, p1| unsafe { LargeObjectSpace::remove_page(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

impl SharedLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SharedLargeObjectSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OldLargeObjectSpace::destroy(this as *mut OldLargeObjectSpace); }
}

rt::forward!(SharedLargeObjectSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeObjectSpaceVtable {
    pub committed_memory: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub size: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut SharedLargeObjectSpace),
    pub delete: unsafe fn(*mut SharedLargeObjectSpace),
    pub size_of_objects: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub available: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut SharedLargeObjectSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut SharedLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut SharedLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const SharedLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const SharedLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut SharedLargeObjectSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut SharedLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut SharedLargeObjectSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut SharedLargeObjectSpace, usize),
    pub add_page: unsafe fn(*mut SharedLargeObjectSpace, *mut LargePage, usize),
    pub remove_page: unsafe fn(*mut SharedLargeObjectSpace, *mut LargePage),
}

pub static SHARED_LARGE_OBJECT_SPACE_VTABLE: rt::Const<(rt::VTable<SharedLargeObjectSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedLargeObjectSpaceVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                LargeObjectSpace::committed_physical_memory(p0 as *const LargeObjectSpace)
            },
            size: |p0| unsafe { LargeObjectSpace::size(p0 as *const LargeObjectSpace) },
            destroy: SharedLargeObjectSpace::destroy,
            delete: |p0| unsafe {
                SharedLargeObjectSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: |p0| unsafe { LargeObjectSpace::size_of_objects(p0 as *const LargeObjectSpace) },
            available: |p0| unsafe { LargeObjectSpace::available(p0 as *const LargeObjectSpace) },
            get_object_iterator: |p0, p1| unsafe {
                LargeObjectSpace::get_object_iterator(p0 as *mut LargeObjectSpace, p1)
            },
            first_page: |p0| unsafe { LargeObjectSpace::first_page_mut(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page_mut(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            add_page: |p0, p1, p2| unsafe { LargeObjectSpace::add_page(p0 as *mut LargeObjectSpace, p1, p2) },
            remove_page: |p0, p1| unsafe { LargeObjectSpace::remove_page(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

/// Similar to the TrustedSpace, but for large objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

impl TrustedLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TrustedLargeObjectSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OldLargeObjectSpace::destroy(this as *mut OldLargeObjectSpace); }
}

rt::forward!(TrustedLargeObjectSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedLargeObjectSpaceVtable {
    pub committed_memory: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub size: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut TrustedLargeObjectSpace),
    pub delete: unsafe fn(*mut TrustedLargeObjectSpace),
    pub size_of_objects: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub available: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub get_object_iterator: unsafe fn(
        *mut TrustedLargeObjectSpace,
        *mut Heap,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut TrustedLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut TrustedLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const TrustedLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const TrustedLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut TrustedLargeObjectSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut TrustedLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut TrustedLargeObjectSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut TrustedLargeObjectSpace, usize),
    pub add_page: unsafe fn(*mut TrustedLargeObjectSpace, *mut LargePage, usize),
    pub remove_page: unsafe fn(*mut TrustedLargeObjectSpace, *mut LargePage),
}

pub static TRUSTED_LARGE_OBJECT_SPACE_VTABLE: rt::Const<(rt::VTable<TrustedLargeObjectSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TrustedLargeObjectSpaceVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                LargeObjectSpace::committed_physical_memory(p0 as *const LargeObjectSpace)
            },
            size: |p0| unsafe { LargeObjectSpace::size(p0 as *const LargeObjectSpace) },
            destroy: TrustedLargeObjectSpace::destroy,
            delete: |p0| unsafe {
                TrustedLargeObjectSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: |p0| unsafe { LargeObjectSpace::size_of_objects(p0 as *const LargeObjectSpace) },
            available: |p0| unsafe { LargeObjectSpace::available(p0 as *const LargeObjectSpace) },
            get_object_iterator: |p0, p1| unsafe {
                LargeObjectSpace::get_object_iterator(p0 as *mut LargeObjectSpace, p1)
            },
            first_page: |p0| unsafe { LargeObjectSpace::first_page_mut(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page_mut(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            add_page: |p0, p1, p2| unsafe { LargeObjectSpace::add_page(p0 as *mut LargeObjectSpace, p1, p2) },
            remove_page: |p0, p1| unsafe { LargeObjectSpace::remove_page(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

/// Similar to the TrustedLargeObjectSpace, but for shared objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

impl SharedTrustedLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SharedTrustedLargeObjectSpaceVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OldLargeObjectSpace::destroy(this as *mut OldLargeObjectSpace); }
}

rt::forward!(SharedTrustedLargeObjectSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceVtable {
    pub committed_memory: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub size: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut SharedTrustedLargeObjectSpace),
    pub delete: unsafe fn(*mut SharedTrustedLargeObjectSpace),
    pub size_of_objects: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub available: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub get_object_iterator: unsafe fn(
        *mut SharedTrustedLargeObjectSpace,
        *mut Heap,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut SharedTrustedLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut SharedTrustedLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const SharedTrustedLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const SharedTrustedLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut SharedTrustedLargeObjectSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut SharedTrustedLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut SharedTrustedLargeObjectSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut SharedTrustedLargeObjectSpace, usize),
    pub add_page: unsafe fn(*mut SharedTrustedLargeObjectSpace, *mut LargePage, usize),
    pub remove_page: unsafe fn(*mut SharedTrustedLargeObjectSpace, *mut LargePage),
}

pub static SHARED_TRUSTED_LARGE_OBJECT_SPACE_VTABLE: rt::Const<(rt::VTable<SharedTrustedLargeObjectSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedTrustedLargeObjectSpaceVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                LargeObjectSpace::committed_physical_memory(p0 as *const LargeObjectSpace)
            },
            size: |p0| unsafe { LargeObjectSpace::size(p0 as *const LargeObjectSpace) },
            destroy: SharedTrustedLargeObjectSpace::destroy,
            delete: |p0| unsafe {
                SharedTrustedLargeObjectSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: |p0| unsafe { LargeObjectSpace::size_of_objects(p0 as *const LargeObjectSpace) },
            available: |p0| unsafe { LargeObjectSpace::available(p0 as *const LargeObjectSpace) },
            get_object_iterator: |p0, p1| unsafe {
                LargeObjectSpace::get_object_iterator(p0 as *mut LargeObjectSpace, p1)
            },
            first_page: |p0| unsafe { LargeObjectSpace::first_page_mut(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page_mut(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            add_page: |p0, p1, p2| unsafe { LargeObjectSpace::add_page(p0 as *mut LargeObjectSpace, p1, p2) },
            remove_page: |p0, p1| unsafe { LargeObjectSpace::remove_page(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewLargeObjectSpace {
    pub base: LargeObjectSpace,
    pub capacity: usize,
}

impl NewLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NewLargeObjectSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LargeObjectSpace::destroy(this as *mut LargeObjectSpace); }
}

rt::forward!(NewLargeObjectSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewLargeObjectSpaceVtable {
    pub committed_memory: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub size: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut NewLargeObjectSpace),
    pub delete: unsafe fn(*mut NewLargeObjectSpace),
    pub size_of_objects: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub available: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut NewLargeObjectSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut NewLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut NewLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const NewLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const NewLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut NewLargeObjectSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut NewLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut NewLargeObjectSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut NewLargeObjectSpace, usize),
    pub add_page: unsafe fn(*mut NewLargeObjectSpace, *mut LargePage, usize),
    pub remove_page: unsafe fn(*mut NewLargeObjectSpace, *mut LargePage),
}

pub static NEW_LARGE_OBJECT_SPACE_VTABLE: rt::Const<(rt::VTable<NewLargeObjectSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NewLargeObjectSpaceVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                LargeObjectSpace::committed_physical_memory(p0 as *const LargeObjectSpace)
            },
            size: |p0| unsafe { LargeObjectSpace::size(p0 as *const LargeObjectSpace) },
            destroy: NewLargeObjectSpace::destroy,
            delete: |p0| unsafe {
                NewLargeObjectSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: |p0| unsafe { LargeObjectSpace::size_of_objects(p0 as *const LargeObjectSpace) },
            available: NewLargeObjectSpace::available,
            get_object_iterator: |p0, p1| unsafe {
                LargeObjectSpace::get_object_iterator(p0 as *mut LargeObjectSpace, p1)
            },
            first_page: |p0| unsafe { LargeObjectSpace::first_page_mut(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page_mut(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            add_page: |p0, p1, p2| unsafe { LargeObjectSpace::add_page(p0 as *mut LargeObjectSpace, p1, p2) },
            remove_page: |p0, p1| unsafe { LargeObjectSpace::remove_page(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

impl CodeLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CodeLargeObjectSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OldLargeObjectSpace::destroy(this as *mut OldLargeObjectSpace); }
}

rt::forward!(CodeLargeObjectSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLargeObjectSpaceVtable {
    pub committed_memory: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub size: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut CodeLargeObjectSpace),
    pub delete: unsafe fn(*mut CodeLargeObjectSpace),
    pub size_of_objects: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub available: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut CodeLargeObjectSpace, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut CodeLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut CodeLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const CodeLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const CodeLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut CodeLargeObjectSpace) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut CodeLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut CodeLargeObjectSpace, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut CodeLargeObjectSpace, usize),
    pub add_page: unsafe fn(*mut CodeLargeObjectSpace, *mut LargePage, usize),
    pub remove_page: unsafe fn(*mut CodeLargeObjectSpace, *mut LargePage),
}

pub static CODE_LARGE_OBJECT_SPACE_VTABLE: rt::Const<(rt::VTable<CodeLargeObjectSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CodeLargeObjectSpaceVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                LargeObjectSpace::committed_physical_memory(p0 as *const LargeObjectSpace)
            },
            size: |p0| unsafe { LargeObjectSpace::size(p0 as *const LargeObjectSpace) },
            destroy: CodeLargeObjectSpace::destroy,
            delete: |p0| unsafe {
                CodeLargeObjectSpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            size_of_objects: |p0| unsafe { LargeObjectSpace::size_of_objects(p0 as *const LargeObjectSpace) },
            available: |p0| unsafe { LargeObjectSpace::available(p0 as *const LargeObjectSpace) },
            get_object_iterator: |p0, p1| unsafe {
                LargeObjectSpace::get_object_iterator(p0 as *mut LargeObjectSpace, p1)
            },
            first_page: |p0| unsafe { LargeObjectSpace::first_page_mut(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page_mut(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            initialize_page: |p0, p1| unsafe { Space::initialize_page(p0 as *mut Space, p1) },
            notify_black_area_created: |p0, p1| unsafe { Space::notify_black_area_created(p0 as *mut Space, p1) },
            notify_black_area_destroyed: |p0, p1| unsafe { Space::notify_black_area_destroyed(p0 as *mut Space, p1) },
            add_page: CodeLargeObjectSpace::add_page,
            remove_page: CodeLargeObjectSpace::remove_page,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpaceObjectIterator {
    pub base: ObjectIterator,
    pub current: *mut LargePage,
}

impl LargeObjectSpaceObjectIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectIterator::destroy(this as *mut ObjectIterator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpaceObjectIteratorVtable {
    pub destroy: unsafe fn(*mut LargeObjectSpaceObjectIterator),
    pub delete: unsafe fn(*mut LargeObjectSpaceObjectIterator),
    pub next: unsafe fn(*mut LargeObjectSpaceObjectIterator) -> TaggedHeapObject,
}

impl rt::Destroy for LargeObjectSpaceObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut LargeObjectSpaceObjectIterator) { LargeObjectSpaceObjectIterator::destroy(this) }
}

pub static LARGE_OBJECT_SPACE_OBJECT_ITERATOR_VTABLE: rt::Const<(rt::VTable<LargeObjectSpaceObjectIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LargeObjectSpaceObjectIteratorVtable {
            destroy: LargeObjectSpaceObjectIterator::destroy,
            delete: |p0| unsafe {
                LargeObjectSpaceObjectIterator::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            next: LargeObjectSpaceObjectIterator::next,
        },
    },));

impl LargeObjectSpaceObjectIterator {
    // -----------------------------------------------------------------------------
    // LargeObjectSpaceObjectIterator

    pub unsafe fn construct(this: *mut Self, space: *mut LargeObjectSpace) {
        *(this as *mut ObjectIterator) = ObjectIterator::new();
        (*this).base.vptr = rt::table!(LARGE_OBJECT_SPACE_OBJECT_ITERATOR_VTABLE);
        (*this).current = LargeObjectSpace::first_page_mut(space);
    }

    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        while !(*this).current.is_null() {
            let object = LargePage::get_object((*this).current);
            (*this).current = LargePage::next_page_mut((*this).current);
            if !is_free_space_or_filler(object) {
                return object;
            }
        }
        TaggedHeapObject::new()
    }
}

impl LargeObjectSpace {
    // -----------------------------------------------------------------------------
    // OldLargeObjectSpace

    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, id: AllocationSpace) {
        *(this as *mut Space) = Space::new(heap, id, unique_ptr::from_mutrtcvoid(ptr::null_mut()));
        (*this).base.base.vptr = rt::table!(LARGE_OBJECT_SPACE_VTABLE);
        (*this).size = atomic::from_value(0);
        (*this).page_count = 0;
        (*this).objects_size = atomic::from_value(0);
        RecursiveMutex::construct(&raw mut (*this).allocation_mutex);
        (*this).allocation_counter = AllocationCounter::new();
    }

    /// Available bytes for objects in this space.
    pub unsafe fn available(this: *const Self) -> usize {
        // We return zero here since we cannot take advantage of already allocated
        // large object memory.
        0
    }

    /// Releases internal resources, frees objects in this space.
    pub unsafe fn tear_down(this: *mut Self) {
        while !List::empty(&raw const (*this).base.memory_chunk_list) {
            let page = Self::first_page_mut(this);
            log!(
                Heap::isolate(BaseSpace::heap(this as *const BaseSpace)),
                delete_event(
                    c"LargeObjectChunk".as_ptr(),
                    BasePage::chunk_address(page as *const BasePage) as *mut rt::c_void
                )
            );
            List::remove(&raw mut (*this).base.memory_chunk_list, page as *mut MutablePage);
            MemoryAllocator::free(
                Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)),
                MemoryAllocatorFreeMode::Immediately,
                page as *mut MutablePage,
            );
        }
    }

    pub unsafe fn advance_and_invoke_allocation_observers(this: *mut Self, soon_object: usize, object_size: usize) {
        if !Heap::is_allocation_observer_active(BaseSpace::heap(this as *const BaseSpace)) {
            return;
        }
        if object_size >= AllocationCounter::next_bytes(&raw const (*this).allocation_counter) {
            // Ensure that there is a valid object
            Heap::create_filler_object_at(
                (*this).base.base.heap,
                soon_object,
                object_size as i32,
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            AllocationCounter::invoke_allocation_observers(
                &raw mut (*this).allocation_counter,
                soon_object,
                object_size,
                object_size,
            );
        }
        // Large objects can be accounted immediately since no LAB is involved.
        AllocationCounter::advance_allocation_observers(&raw mut (*this).allocation_counter, object_size);
    }

    pub unsafe fn add_allocation_observer(this: *mut Self, observer: *mut AllocationObserver) {
        AllocationCounter::add_allocation_observer(&raw mut (*this).allocation_counter, observer);
    }

    pub unsafe fn remove_allocation_observer(this: *mut Self, observer: *mut AllocationObserver) {
        AllocationCounter::remove_allocation_observer(&raw mut (*this).allocation_counter, observer);
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn allocate_raw(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        Self::allocate_raw_executability(this, local_heap, object_size, Executability::NOT_EXECUTABLE, hint)
    }

    pub unsafe fn allocate_raw_executability(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        object_size_in_bytes: i32,
        executable: Executability,
        hint: AllocationHint,
    ) -> AllocationResult {
        let object_size = object_size_in_bytes as u32;
        // DCHECK_IMPLIES(identity() == SHARED_LO_SPACE, !allocation_counter.HasAllocationObservers());
        // Check if we want to force a GC before growing the old space further.
        // If so, fail the allocation.
        if !Heap::should_expand_old_generation_on_slow_allocation(
            BaseSpace::heap(this as *const BaseSpace),
            local_heap,
            AllocationOrigin::Runtime,
        ) || !Heap::can_expand_old_generation(BaseSpace::heap(this as *const BaseSpace), object_size as usize)
        {
            return AllocationResult::failure();
        }
        Heap::start_incremental_marking_if_allocation_limit_is_reached(
            BaseSpace::heap(this as *const BaseSpace),
            local_heap,
            Heap::gc_flags_for_incremental_marking(BaseSpace::heap(this as *const BaseSpace)),
            GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
        );
        let page = LargeObjectSpace::allocate_large_page(
            this as *mut LargeObjectSpace,
            object_size_in_bytes,
            executable,
            hint,
        );
        if page.is_null() {
            return AllocationResult::failure();
        }
        let object = LargePage::get_object(page);
        if FlagValues::STICKY_MARK_BITS.to_value()
            || IncrementalMarking::black_allocation(Heap::incremental_marking(BaseSpace::heap(
                this as *const BaseSpace,
            )))
        {
            MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark_and_account_live_bytes_with_object_size(Heap::marking_state(BaseSpace::heap(this as *const BaseSpace)) as *mut MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>, object, object_size);
        }
        rt::dcheck!(
            !IncrementalMarking::black_allocation(Heap::incremental_marking(BaseSpace::heap(this as *const BaseSpace)))
                || (*Heap::marking_state(BaseSpace::heap(this as *const BaseSpace))).base.is_marked(object)
        );
        MemoryChunk::initialization_memory_fence(BasePage::chunk_mut(page as *mut BasePage));
        Heap::notify_old_generation_expansion(
            BaseSpace::heap(this as *const BaseSpace),
            local_heap,
            BaseSpace::identity(this as *const BaseSpace),
            page as *mut MutablePage,
            OldGenerationExpansionNotificationOrigin::FromSameHeap,
        );
        if LocalHeap::is_main_thread(local_heap)
            && !matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::SHARED_LO_SPACE)
        {
            LargeObjectSpace::advance_and_invoke_allocation_observers(
                this as *mut LargeObjectSpace,
                object.address(),
                object_size as usize,
            );
        }
        AllocationResult::from_object(object)
    }
}

impl LargeObjectSpace {
    pub unsafe fn allocate_large_page(
        this: *mut Self,
        object_size: i32,
        executable: Executability,
        hint: AllocationHint,
    ) -> *mut LargePage {
        rt::scoped!(MutexGuard, expansion_guard = MutexGuard::new(Heap::heap_expansion_mutex((*this).base.base.heap)));
        if !matches!(BaseSpace::identity(this as *const BaseSpace), AllocationSpace::NEW_LO_SPACE)
            && !Heap::is_old_generation_expansion_allowed(
                BaseSpace::heap(this as *const BaseSpace),
                object_size as usize,
                &raw const expansion_guard,
            )
        {
            return ptr::null_mut();
        }
        let page = MemoryAllocator::allocate_large_page(
            Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)),
            this,
            object_size as usize,
            executable,
            hint,
        );
        if page.is_null() {
            return ptr::null_mut();
        }
        rt::dcheck!(BasePage::area_size(page as *const BasePage) >= object_size as usize);
        {
            let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
            Self::dyn_add_page(this, page, object_size as usize);
        }
        page
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        // On a platform that provides lazy committing of memory, we over-account
        // the actually committed memory. There is no easy way right now to support
        // precise accounting of committed memory in large object space.
        BaseSpace::committed_memory(this as *const BaseSpace)
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn promote_new_large_object(this: *mut Self, page: *mut LargePage) {
        LargeObjectSpace::dyn_remove_page(
            MutablePage::owner(page as *const MutablePage) as *mut LargeObjectSpace,
            page,
        );
        MutablePage::clear_flag_non_executable(page as *mut MutablePage, MemoryChunkFlag::FROM_PAGE);
        LargeObjectSpace::dyn_add_page(
            this as *mut LargeObjectSpace,
            page,
            HeapObject::size(LargePage::get_object(page).arrow()) as usize,
        );
        MutablePage::set_old_generation_page_flags(
            page as *mut MutablePage,
            IncrementalMarking::marking_mode(Heap::incremental_marking(BaseSpace::heap(this as *const BaseSpace))),
        );
    }
}

impl LargeObjectSpace {
    pub unsafe fn add_page(this: *mut Self, page: *mut LargePage, object_size: usize) {
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*this).size.base,
            BasePage::size(page as *const BasePage) as i32 as usize,
        );
        BaseSpace::account_committed(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).objects_size.base, object_size);
        (*this).page_count = (*this).page_count.wrapping_add(1);
        List::push_back(&raw mut (*this).base.memory_chunk_list, page as *mut MutablePage);
        BasePage::set_owner(page as *mut BasePage, this as *mut BaseSpace);
    }

    #[inline(always)]
    pub unsafe fn dyn_remove_page(this: *mut Self, page: *mut LargePage) {
        ((**(this as *const *const LargeObjectSpaceVtable)).remove_page)(this, page)
    }

    pub unsafe fn remove_page(this: *mut Self, page: *mut LargePage) {
        AtomicBaseTrue::<usize>::sub_assign(
            &raw mut (*this).size.base,
            BasePage::size(page as *const BasePage) as i32 as usize,
        );
        BaseSpace::account_uncommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        (*this).page_count = (*this).page_count.wrapping_sub(1);
        List::remove(&raw mut (*this).base.memory_chunk_list, page as *mut MutablePage);
        BasePage::set_owner(page as *mut BasePage, ptr::null_mut());
    }

    pub unsafe fn shrink_page_to_object_size(
        this: *mut Self,
        page: *mut LargePage,
        object: TaggedHeapObject,
        object_size: usize,
    ) {
        let chunk = BasePage::chunk_mut(page as *mut BasePage);
        let used_committed_size = round_up_usize(
            MemoryChunk::offset(chunk, object.address()).wrapping_add(object_size),
            MemoryAllocator::get_commit_page_size(),
        );
        // Object shrunk since last GC.
        if object_size < BasePage::area_size(page as *const BasePage) {
            LargePage::clear_out_of_live_range_slots(page, object.address().wrapping_add(object_size));
            let new_area_end = BasePage::area_start(page as *const BasePage).wrapping_add(object_size);
            // Object shrunk enough that we can even free some OS pages.
            if used_committed_size < BasePage::size(page as *const BasePage) {
                let bytes_to_free = BasePage::size(page as *const BasePage).wrapping_sub(used_committed_size);
                MemoryAllocator::partial_free_memory(
                    Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)),
                    page as *mut BasePage,
                    MemoryChunk::address(chunk).wrapping_add(used_committed_size),
                    bytes_to_free,
                    new_area_end,
                );
                AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).size.base, bytes_to_free);
                BaseSpace::account_uncommitted(this as *mut BaseSpace, bytes_to_free);
            } else {
                // Can't free OS page but keep object area up-to-date.
                BasePage::set_area_end(page as *mut BasePage, new_area_end);
            }
        }
        rt::dcheck!(used_committed_size == BasePage::size(page as *const BasePage));
        rt::dcheck!(object_size == BasePage::area_size(page as *const BasePage));
    }

    pub unsafe fn update_accounting_after_resizing_object(
        this: *mut Self,
        old_object_size: usize,
        new_object_size: usize,
    ) {
        rt::dcheck!(new_object_size >= old_object_size);
        let old_size_committed = round_up_usize(old_object_size, MemoryAllocator::get_commit_page_size());
        let new_size_committed = round_up_usize(new_object_size, MemoryAllocator::get_commit_page_size());
        rt::dcheck!(new_size_committed >= old_size_committed);
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*this).size.base,
            new_size_committed.wrapping_sub(old_size_committed),
        );
        BaseSpace::account_committed(this as *mut BaseSpace, new_size_committed.wrapping_sub(old_size_committed));
        AtomicBaseTrue::fetch_add(
            &raw mut (*this).objects_size.base,
            new_object_size.wrapping_sub(old_object_size),
            MEMORY_ORDER_SEQ_CST,
        );
    }

    /// Checks whether a heap object is in this space; O(1).
    pub unsafe fn contains(this: *const Self, object: TaggedHeapObject) -> bool {
        let chunk =
            BasePage::from_heap_object_isolate(Heap::isolate(BaseSpace::heap(this as *const BaseSpace)), object);
        let owned = BasePage::owner(chunk) as *const BaseSpace == this as *const BaseSpace;
        owned
    }

    /// Checks whether an address is in the object area in this space. Iterates all
    /// objects in the space. May be slow.
    pub unsafe fn contains_slow(this: *const Self, addr: usize) -> bool {
        let chunk = MemoryChunk::from_address(addr);
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while begin.ne(end) {
            let page = ConstLargePageIterator::deref(&raw mut begin);
            if BasePage::chunk(page as *const BasePage) == chunk as *const MemoryChunk {
                return true;
            }
            ConstLargePageIterator::inc(&raw mut begin);
        }
        false
    }

    pub unsafe fn get_object_iterator(
        this: *mut Self,
        heap: *mut Heap,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        let p =
            Malloced::operator_new(size_of::<LargeObjectSpaceObjectIterator>()) as *mut LargeObjectSpaceObjectIterator;
        LargeObjectSpaceObjectIterator::construct(p, this);
        unique_ptr::with_ptr(p as *mut ObjectIterator)
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        LargeObjectSpace::construct(this as *mut LargeObjectSpace, heap, AllocationSpace::LO_SPACE);
        *(this as *mut *const rt::Table) = rt::table!(OLD_LARGE_OBJECT_SPACE_VTABLE);
    }
}

rt::forward!(OldLargeObjectSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl OldLargeObjectSpace {
    pub unsafe fn construct_with_id(this: *mut Self, heap: *mut Heap, id: AllocationSpace) {
        LargeObjectSpace::construct(this as *mut LargeObjectSpace, heap, id);
        *(this as *mut *const rt::Table) = rt::table!(OLD_LARGE_OBJECT_SPACE_VTABLE);
    }
}

impl NewLargeObjectSpace {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, capacity: usize) {
        LargeObjectSpace::construct(this as *mut LargeObjectSpace, heap, AllocationSpace::NEW_LO_SPACE);
        *(this as *mut *const rt::Table) = rt::table!(NEW_LARGE_OBJECT_SPACE_VTABLE);
        (*this).capacity = capacity;
    }

    pub unsafe fn allocate_raw(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        mut object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        object_size = object_size;
        rt::dcheck!(LocalHeap::is_main_thread(local_heap));
        // Do not allocate more objects if promoting the existing object would exceed
        // the old generation capacity.
        if !Heap::can_expand_old_generation(
            BaseSpace::heap(this as *const BaseSpace),
            LargeObjectSpace::size_of_objects(this as *const LargeObjectSpace),
        ) {
            return AllocationResult::failure();
        }
        // Allocation for the first object must succeed independent from the capacity.
        if LargeObjectSpace::size_of_objects(this as *const LargeObjectSpace) > 0
            && object_size as usize > Self::available(this)
        {
            if !Heap::should_expand_young_generation_on_slow_allocation(
                BaseSpace::heap(this as *const BaseSpace),
                object_size as usize,
            ) {
                return AllocationResult::failure();
            }
        }
        let page = LargeObjectSpace::allocate_large_page(
            this as *mut LargeObjectSpace,
            object_size,
            Executability::NOT_EXECUTABLE,
            hint,
        );
        if page.is_null() {
            return AllocationResult::failure();
        }
        // The size of the first object may exceed the capacity.
        (*this).capacity =
            *max(&raw const (*this).capacity, &LargeObjectSpace::size_of_objects(this as *const LargeObjectSpace));
        let result = LargePage::get_object(page);
        let chunk = BasePage::chunk_mut(page as *mut BasePage);
        MutablePage::set_flag_non_executable(page as *mut MutablePage, MemoryChunkFlag::TO_PAGE);
        if V8_FLAGS.minor_ms.to_value() {
            MutablePage::clear_liveness(page as *mut MutablePage);
        }
        MemoryChunk::initialization_memory_fence(chunk);
        rt::dcheck!(BasePage::is_large(page as *const BasePage));
        rt::dcheck!(matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::NEW_LO_SPACE));
        LargeObjectSpace::advance_and_invoke_allocation_observers(
            this as *mut LargeObjectSpace,
            result.address(),
            object_size as usize,
        );
        AllocationResult::from_object(result)
    }

    /// Available bytes for objects in this space.
    pub unsafe fn available(this: *const Self) -> usize {
        // Due to resizing of large objects, size_of_objects() can become larger than
        // capacity.
        let size_of_objects = LargeObjectSpace::size_of_objects(this as *const LargeObjectSpace);
        if (*this).capacity > size_of_objects { (*this).capacity.wrapping_sub(size_of_objects) } else { 0 }
    }

    pub unsafe fn flip(this: *mut Self) {
        let mut page = LargeObjectSpace::first_page_mut(this as *mut LargeObjectSpace);
        while !page.is_null() {
            MutablePage::set_flag_non_executable(page as *mut MutablePage, MemoryChunkFlag::FROM_PAGE);
            MutablePage::clear_flag_non_executable(page as *mut MutablePage, MemoryChunkFlag::TO_PAGE);
            page = LargePage::next_page_mut(page);
        }
    }

    pub unsafe fn free_dead_objects(this: *mut Self, is_dead: *const function_3<*mut TaggedHeapObject>) {
        rt::dcheck!(!IncrementalMarking::is_marking(Heap::incremental_marking(BaseSpace::heap(
            this as *const BaseSpace
        ))));
        let mut surviving_object_size: usize = 0;
        let free_mode: MemoryAllocatorFreeMode = if V8_FLAGS.large_page_pool.to_value() {
            MemoryAllocatorFreeMode::DelayThenPool
        } else {
            MemoryAllocatorFreeMode::Immediately
        };
        let mut it = LargeObjectSpace::begin_mut(this as *mut LargeObjectSpace);
        while it.ne(LargeObjectSpace::end_mut(this as *mut LargeObjectSpace)) {
            let page = LargePageIterator::deref(&raw mut it);
            LargePageIterator::post_inc(&raw mut it, 0);
            let object = LargePage::get_object(page);
            if function_3::call_2(is_dead, object) {
                LargeObjectSpace::remove_page(this as *mut LargeObjectSpace, page);
                MemoryAllocator::free(
                    Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)),
                    free_mode,
                    page as *mut MutablePage,
                );
            } else {
                surviving_object_size = surviving_object_size.wrapping_add(HeapObject::size(object.arrow()) as usize);
            }
        }
        // Right-trimming does not update the objects_size counter. We are lazily
        // updating it after every GC.
        atomic::assign(&raw mut (*this).base.objects_size, surviving_object_size);
        MemoryAllocator::release_delayed_pages(Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)));
    }

    pub unsafe fn set_capacity(this: *mut Self, capacity: usize) {
        (*this).capacity = capacity.max(LargeObjectSpace::size_of_objects(this as *const LargeObjectSpace));
    }
}

impl CodeLargeObjectSpace {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        OldLargeObjectSpace::construct_with_id(this as *mut OldLargeObjectSpace, heap, AllocationSpace::CODE_LO_SPACE);
        *(this as *mut *const rt::Table) = rt::table!(CODE_LARGE_OBJECT_SPACE_VTABLE);
    }
}

rt::forward!(CodeLargeObjectSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl CodeLargeObjectSpace {
    pub unsafe fn allocate_raw(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        OldLargeObjectSpace::allocate_raw_executability(
            this as *mut OldLargeObjectSpace,
            local_heap,
            object_size,
            Executability::EXECUTABLE,
            hint,
        )
    }

    pub unsafe fn add_page(this: *mut Self, page: *mut LargePage, object_size: usize) {
        LargeObjectSpace::add_page(this as *mut LargeObjectSpace, page, object_size);
    }

    pub unsafe fn remove_page(this: *mut Self, page: *mut LargePage) {
        Isolate::remove_code_memory_chunk(
            Heap::isolate(BaseSpace::heap(this as *const BaseSpace)),
            page as *mut MutablePage,
        );
        LargeObjectSpace::remove_page(this as *mut LargeObjectSpace, page);
    }
}

impl SharedLargeObjectSpace {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        OldLargeObjectSpace::construct_with_id(
            this as *mut OldLargeObjectSpace,
            heap,
            AllocationSpace::SHARED_LO_SPACE,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_LARGE_OBJECT_SPACE_VTABLE);
    }
}

rt::forward!(SharedLargeObjectSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl SharedTrustedLargeObjectSpace {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        OldLargeObjectSpace::construct_with_id(
            this as *mut OldLargeObjectSpace,
            heap,
            AllocationSpace::SHARED_TRUSTED_LO_SPACE,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_TRUSTED_LARGE_OBJECT_SPACE_VTABLE);
    }
}

rt::forward!(SharedTrustedLargeObjectSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl TrustedLargeObjectSpace {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        OldLargeObjectSpace::construct_with_id(
            this as *mut OldLargeObjectSpace,
            heap,
            AllocationSpace::TRUSTED_LO_SPACE,
        );
        *(this as *mut *const rt::Table) = rt::table!(TRUSTED_LARGE_OBJECT_SPACE_VTABLE);
    }
}

rt::forward!(TrustedLargeObjectSpace as ConstructWithHeap: construct(this: *mut Self, heap: *mut Heap) = Self::construct);
