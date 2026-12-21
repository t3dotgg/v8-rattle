// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/large-spaces.cc, src/heap/large-spaces.h

use std::ptr;
use crate::include::v8_callbacks::GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION;
use crate::lib::algorithm::max;
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::functional::function_2;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::optional_2;
use crate::src::base::macros::round_up_usize;
use crate::src::base::platform::mutex::{MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::common::globals::{AllocationHint, AllocationSpace, Executability};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::{Heap, OldGenerationExpansionNotificationOrigin};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::list::List;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::memory_allocator::{MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::{ConstLargePageIterator, ObjectIterator, Space};
use crate::src::logging::log::log;
use crate::src::objects::heap_object::is_free_space_or_filler;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::Malloced;
use rt::{Place as _, Ptr, Text as _};

// -----------------------------------------------------------------------------
// Large objects ( > MAX_REGULAR_HEAP_OBJECT_SIZE ) are allocated and managed by
// the large object space. Large objects do not move during garbage collections.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpace {
    pub base: Space,
    /// allocated bytes
    pub size: atomic<usize, __atomic_base<usize>>,
    /// number of chunks
    pub page_count: i32,
    /// size of objects
    pub objects_size: atomic<usize, __atomic_base<usize>>,
    /// The mutex has to be recursive because profiler tick might happen while
    /// holding this lock, then the profiler will try to iterate the call stack
    /// which might end up calling CodeLargeObjectSpace::FindPage() and thus
    /// trying to lock the mutex for a second time.
    pub allocation_mutex: RecursiveMutex,
    pub allocation_counter: AllocationCounter,
}

rt::derives!(LargeObjectSpace, base: Space);

impl LargeObjectSpace {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LARGE_OBJECT_SPACE_VTABLE));
        self.tear_down();
        self.allocation_counter.destroy();
        self.allocation_mutex.destroy();
        Space::destroy(self);
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size.to_value() }

    #[inline]
    pub unsafe fn size_of_objects(&self) -> usize { self.objects_size.to_value() }

    #[inline]
    pub unsafe fn page_count(&self) -> i32 { self.page_count }

    /// Checks whether the space is empty.
    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.first_page().is_null() }

    #[inline(always)]
    pub unsafe fn dyn_add_page(&self, page: Ptr<LargePage>, object_size: usize) {
        ((*self.p().cast::<Ptr<LargeObjectSpaceVtable>>()).add_page)(self.p().raw(), page.raw(), object_size)
    }

    #[inline]
    pub unsafe fn first_page_mut(&self) -> Ptr<LargePage> { self.memory_chunk_list.front_mut().cast() }

    #[inline]
    pub unsafe fn first_page(&self) -> Ptr<LargePage> { self.memory_chunk_list.front().cast() }

    #[inline]
    pub unsafe fn begin_mut(&self) -> ConstLargePageIterator { ConstLargePageIterator::new(self.first_page_mut()) }

    #[inline]
    pub unsafe fn end_mut(&self) -> ConstLargePageIterator { ConstLargePageIterator::new(Ptr::null()) }

    #[inline]
    pub unsafe fn begin(&self) -> ConstLargePageIterator { ConstLargePageIterator::new(self.first_page()) }

    #[inline]
    pub unsafe fn end(&self) -> ConstLargePageIterator { ConstLargePageIterator::new(Ptr::null()) }

    #[inline]
    pub unsafe fn set_objects_size(&self, objects_size: usize) { self.objects_size.assign(objects_size); }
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
            let p_ = Ptr::new(p0 as *mut Space).last_page_mut();
            p_.raw()
        },
        first_page_2: |p0| unsafe {
            let p_ = (*p0).first_page();
            p_.raw() as *const LargePage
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
        add_page: |p0, p1, p2| unsafe { (*p0).add_page(Ptr::new(p1), p2) },
        remove_page: |p0, p1| unsafe { (*p0).remove_page(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldLargeObjectSpace {
    pub base: LargeObjectSpace,
}

rt::derives!(OldLargeObjectSpace, base: LargeObjectSpace);

impl OldLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OldLargeObjectSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { LargeObjectSpace::destroy(self); }
}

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
            committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
            committed_physical_memory: |p0| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).committed_physical_memory()
            },
            size: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size_of_objects() },
            available: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).available() },
            get_object_iterator: |p0, p1| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).get_object_iterator(Ptr::new(p1))
            },
            first_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page_mut();
                p_.raw()
            },
            last_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Space).last_page_mut();
                p_.raw()
            },
            first_page_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page();
                p_.raw() as *const LargePage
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
            add_page: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).add_page(Ptr::new(p1), p2) },
            remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).remove_page(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

rt::derives!(SharedLargeObjectSpace, base: OldLargeObjectSpace);

impl SharedLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SharedLargeObjectSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { OldLargeObjectSpace::destroy(self); }
}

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
            committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
            committed_physical_memory: |p0| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).committed_physical_memory()
            },
            size: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size_of_objects() },
            available: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).available() },
            get_object_iterator: |p0, p1| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).get_object_iterator(Ptr::new(p1))
            },
            first_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page_mut();
                p_.raw()
            },
            last_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Space).last_page_mut();
                p_.raw()
            },
            first_page_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page();
                p_.raw() as *const LargePage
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
            add_page: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).add_page(Ptr::new(p1), p2) },
            remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).remove_page(Ptr::new(p1)) },
        },
    },));

/// Similar to the TrustedSpace, but for large objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

rt::derives!(TrustedLargeObjectSpace, base: OldLargeObjectSpace);

impl TrustedLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TrustedLargeObjectSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { OldLargeObjectSpace::destroy(self); }
}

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
            committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
            committed_physical_memory: |p0| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).committed_physical_memory()
            },
            size: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size_of_objects() },
            available: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).available() },
            get_object_iterator: |p0, p1| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).get_object_iterator(Ptr::new(p1))
            },
            first_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page_mut();
                p_.raw()
            },
            last_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Space).last_page_mut();
                p_.raw()
            },
            first_page_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page();
                p_.raw() as *const LargePage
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
            add_page: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).add_page(Ptr::new(p1), p2) },
            remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).remove_page(Ptr::new(p1)) },
        },
    },));

/// Similar to the TrustedLargeObjectSpace, but for shared objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

rt::derives!(SharedTrustedLargeObjectSpace, base: OldLargeObjectSpace);

impl SharedTrustedLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SharedTrustedLargeObjectSpaceVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { OldLargeObjectSpace::destroy(self); }
}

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
            committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
            committed_physical_memory: |p0| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).committed_physical_memory()
            },
            size: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size_of_objects() },
            available: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).available() },
            get_object_iterator: |p0, p1| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).get_object_iterator(Ptr::new(p1))
            },
            first_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page_mut();
                p_.raw()
            },
            last_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Space).last_page_mut();
                p_.raw()
            },
            first_page_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page();
                p_.raw() as *const LargePage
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
            add_page: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).add_page(Ptr::new(p1), p2) },
            remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).remove_page(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewLargeObjectSpace {
    pub base: LargeObjectSpace,
    pub capacity: usize,
}

rt::derives!(NewLargeObjectSpace, base: LargeObjectSpace);

impl NewLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NewLargeObjectSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { LargeObjectSpace::destroy(self); }
}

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
            committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
            committed_physical_memory: |p0| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).committed_physical_memory()
            },
            size: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size_of_objects() },
            available: |p0| unsafe { (*p0).available() },
            get_object_iterator: |p0, p1| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).get_object_iterator(Ptr::new(p1))
            },
            first_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page_mut();
                p_.raw()
            },
            last_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Space).last_page_mut();
                p_.raw()
            },
            first_page_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page();
                p_.raw() as *const LargePage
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
            add_page: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).add_page(Ptr::new(p1), p2) },
            remove_page: |p0, p1| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).remove_page(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

rt::derives!(CodeLargeObjectSpace, base: OldLargeObjectSpace);

impl CodeLargeObjectSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CodeLargeObjectSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { OldLargeObjectSpace::destroy(self); }
}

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
            committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
            committed_physical_memory: |p0| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).committed_physical_memory()
            },
            size: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            size_of_objects: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).size_of_objects() },
            available: |p0| unsafe { Ptr::new(p0 as *mut LargeObjectSpace).available() },
            get_object_iterator: |p0, p1| unsafe {
                Ptr::new(p0 as *mut LargeObjectSpace).get_object_iterator(Ptr::new(p1))
            },
            first_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page_mut();
                p_.raw()
            },
            last_page: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Space).last_page_mut();
                p_.raw()
            },
            first_page_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut LargeObjectSpace).first_page();
                p_.raw() as *const LargePage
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
            add_page: |p0, p1, p2| unsafe { (*p0).add_page(Ptr::new(p1), p2) },
            remove_page: |p0, p1| unsafe { (*p0).remove_page(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpaceObjectIterator {
    pub base: ObjectIterator,
    pub current: Ptr<LargePage>,
}

rt::derives!(LargeObjectSpaceObjectIterator, base: ObjectIterator);

impl LargeObjectSpaceObjectIterator {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectIterator::destroy(self); }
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
    unsafe fn destroy(this: *mut LargeObjectSpaceObjectIterator) { LargeObjectSpaceObjectIterator::destroy(&*this) }
}

pub static LARGE_OBJECT_SPACE_OBJECT_ITERATOR_VTABLE: rt::Const<(rt::VTable<LargeObjectSpaceObjectIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LargeObjectSpaceObjectIteratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            next: |p0| unsafe { (*p0).next() },
        },
    },));

impl LargeObjectSpaceObjectIterator {
    // -----------------------------------------------------------------------------
    // LargeObjectSpaceObjectIterator

    pub unsafe fn construct(&self, space: Ptr<LargeObjectSpace>) {
        *self.p().cast::<ObjectIterator>().m() = ObjectIterator::new();
        self.m().vptr = Ptr::new(rt::table!(LARGE_OBJECT_SPACE_OBJECT_ITERATOR_VTABLE));
        self.m().current = space.first_page_mut();
    }

    pub unsafe fn next(&self) -> TaggedHeapObject {
        while !self.current.is_null() {
            let object = self.current.get_object();
            self.m().current = self.current.next_page_mut();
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

    pub unsafe fn construct(&self, heap: Ptr<Heap>, id: AllocationSpace) {
        *self.p().cast::<Space>().m() = Space::new(heap, id, unique_ptr::from_ptrrtcvoid(Ptr::null()));
        self.m().vptr = Ptr::new(rt::table!(LARGE_OBJECT_SPACE_VTABLE));
        self.m().size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().page_count = 0;
        self.m().objects_size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.allocation_mutex.construct();
        self.m().allocation_counter = AllocationCounter::new();
    }

    /// Available bytes for objects in this space.
    pub unsafe fn available(&self) -> usize {
        // We return zero here since we cannot take advantage of already allocated
        // large object memory.
        0
    }

    /// Releases internal resources, frees objects in this space.
    pub unsafe fn tear_down(&self) {
        while !self.memory_chunk_list.empty() {
            let page = self.first_page_mut();
            log!(
                self.heap().isolate(),
                delete_event(c"LargeObjectChunk".p(), Ptr::new(page.chunk_address() as *mut rt::c_void))
            );
            self.memory_chunk_list.remove(page.cast());
            self.heap().memory_allocator_mut().free(MemoryAllocatorFreeMode::Immediately, page.cast());
        }
    }

    pub unsafe fn advance_and_invoke_allocation_observers(&self, soon_object: usize, object_size: usize) {
        if !self.heap().is_allocation_observer_active() {
            return;
        }
        if object_size >= self.allocation_counter.next_bytes() {
            // Ensure that there is a valid object
            self.heap.create_filler_object_at(
                soon_object,
                object_size as i32,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            self.allocation_counter.invoke_allocation_observers(soon_object, object_size, object_size);
        }
        // Large objects can be accounted immediately since no LAB is involved.
        self.allocation_counter.advance_allocation_observers(object_size);
    }

    pub unsafe fn add_allocation_observer(&self, observer: Ptr<AllocationObserver>) {
        self.allocation_counter.add_allocation_observer(observer);
    }

    pub unsafe fn remove_allocation_observer(&self, observer: Ptr<AllocationObserver>) {
        self.allocation_counter.remove_allocation_observer(observer);
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn allocate_raw(
        &self,
        local_heap: Ptr<LocalHeap>,
        object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        self.allocate_raw_executability(local_heap, object_size, Executability::NOT_EXECUTABLE, hint)
    }

    pub unsafe fn allocate_raw_executability(
        &self,
        local_heap: Ptr<LocalHeap>,
        object_size_in_bytes: i32,
        executable: Executability,
        hint: AllocationHint,
    ) -> AllocationResult {
        let object_size = object_size_in_bytes as u32;
        // DCHECK_IMPLIES(identity() == SHARED_LO_SPACE, !allocation_counter.HasAllocationObservers());
        // Check if we want to force a GC before growing the old space further.
        // If so, fail the allocation.
        if !self.heap().should_expand_old_generation_on_slow_allocation(local_heap, AllocationOrigin::Runtime)
            || !self.heap().can_expand_old_generation(object_size as usize)
        {
            return AllocationResult::failure();
        }
        self.heap().start_incremental_marking_if_allocation_limit_is_reached(
            local_heap,
            self.heap().gc_flags_for_incremental_marking(),
            GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
        );
        let page = self.allocate_large_page(object_size_in_bytes, executable, hint);
        if page.is_null() {
            return AllocationResult::failure();
        }
        let object = page.get_object();
        if FlagValues::STICKY_MARK_BITS.to_value() || self.heap().incremental_marking().black_allocation() {
            self.heap().marking_state().try_mark_and_account_live_bytes_with_object_size(object, object_size);
        }
        // DCHECK_IMPLIES(heap()->incremental_marking()->black_allocation(), heap()->marking_state()->is_marked(object));
        page.chunk_mut().initialization_memory_fence();
        self.heap().notify_old_generation_expansion(
            local_heap,
            self.identity(),
            page.cast(),
            OldGenerationExpansionNotificationOrigin::FromSameHeap,
        );
        if local_heap.is_main_thread() && !matches!(self.identity(), AllocationSpace::SHARED_LO_SPACE) {
            self.advance_and_invoke_allocation_observers(object.address(), object_size as usize);
        }
        AllocationResult::from_object(object)
    }
}

impl LargeObjectSpace {
    pub unsafe fn allocate_large_page(
        &self,
        object_size: i32,
        executable: Executability,
        hint: AllocationHint,
    ) -> Ptr<LargePage> {
        rt::scoped!(MutexGuard, expansion_guard = MutexGuard::new(self.heap.heap_expansion_mutex()));
        if !matches!(self.identity(), AllocationSpace::NEW_LO_SPACE)
            && !self.heap().is_old_generation_expansion_allowed(object_size as usize, expansion_guard.p())
        {
            return Ptr::null();
        }
        let page =
            self.heap().memory_allocator_mut().allocate_large_page(self.p(), object_size as usize, executable, hint);
        if page.is_null() {
            return Ptr::null();
        }
        rt::dcheck!(BasePage::area_size(&*page) >= object_size as usize);
        {
            let _guard = rt::scoped(RecursiveMutexGuard::new(self.allocation_mutex.p()));
            self.dyn_add_page(page, object_size as usize);
        }
        page
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn committed_physical_memory(&self) -> usize {
        // On a platform that provides lazy committing of memory, we over-account
        // the actually committed memory. There is no easy way right now to support
        // precise accounting of committed memory in large object space.
        self.committed_memory()
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn promote_new_large_object(&self, page: Ptr<LargePage>) {
        page.owner().cast::<LargeObjectSpace>().dyn_remove_page(page);
        page.clear_flag_non_executable(MemoryChunkFlag::FROM_PAGE);
        self.dyn_add_page(page, page.get_object().size() as usize);
        page.set_old_generation_page_flags(self.heap().incremental_marking().marking_mode());
    }
}

impl LargeObjectSpace {
    pub unsafe fn add_page(&self, page: Ptr<LargePage>, object_size: usize) {
        self.size.add_assign(page.size() as i32 as usize);
        self.account_committed(page.size());
        self.objects_size.add_assign(object_size);
        self.m().page_count = self.page_count.wrapping_add(1);
        self.memory_chunk_list.push_back(page.cast());
        page.set_owner(self.p().cast());
    }

    #[inline(always)]
    pub unsafe fn dyn_remove_page(&self, page: Ptr<LargePage>) {
        ((*self.p().cast::<Ptr<LargeObjectSpaceVtable>>()).remove_page)(self.p().raw(), page.raw())
    }

    pub unsafe fn remove_page(&self, page: Ptr<LargePage>) {
        self.size.sub_assign(page.size() as i32 as usize);
        self.account_uncommitted(page.size());
        self.m().page_count = self.page_count.wrapping_sub(1);
        self.memory_chunk_list.remove(page.cast());
        page.set_owner(Ptr::null());
    }

    pub unsafe fn shrink_page_to_object_size(
        &self,
        page: Ptr<LargePage>,
        object: TaggedHeapObject,
        object_size: usize,
    ) {
        let chunk = page.chunk_mut();
        let used_committed_size = round_up_usize(
            (*chunk).offset(object.address()).wrapping_add(object_size),
            MemoryAllocator::get_commit_page_size(),
        );
        // Object shrunk since last GC.
        if object_size < page.area_size() {
            page.clear_out_of_live_range_slots(object.address().wrapping_add(object_size));
            let new_area_end = page.area_start().wrapping_add(object_size);
            // Object shrunk enough that we can even free some OS pages.
            if used_committed_size < page.size() {
                let bytes_to_free = page.size().wrapping_sub(used_committed_size);
                self.heap().memory_allocator_mut().partial_free_memory(
                    page.cast(),
                    chunk.address().wrapping_add(used_committed_size),
                    bytes_to_free,
                    new_area_end,
                );
                self.size.sub_assign(bytes_to_free);
                self.account_uncommitted(bytes_to_free);
            } else {
                // Can't free OS page but keep object area up-to-date.
                page.set_area_end(new_area_end);
            }
        }
        rt::dcheck!(used_committed_size == BasePage::size(&*page));
        rt::dcheck!(object_size == BasePage::area_size(&*page));
    }

    pub unsafe fn update_accounting_after_resizing_object(&self, old_object_size: usize, new_object_size: usize) {
        rt::dcheck!(new_object_size >= old_object_size);
        let old_size_committed = round_up_usize(old_object_size, MemoryAllocator::get_commit_page_size());
        let new_size_committed = round_up_usize(new_object_size, MemoryAllocator::get_commit_page_size());
        rt::dcheck!(new_size_committed >= old_size_committed);
        self.size.add_assign(new_size_committed.wrapping_sub(old_size_committed));
        self.account_committed(new_size_committed.wrapping_sub(old_size_committed));
        self.objects_size.fetch_add(new_object_size.wrapping_sub(old_object_size), MEMORY_ORDER_SEQ_CST);
    }

    /// Checks whether a heap object is in this space; O(1).
    pub unsafe fn contains(&self, object: TaggedHeapObject) -> bool {
        let chunk = BasePage::from_heap_object_isolate(self.heap().isolate(), object);
        let owned = chunk.owner() == self.p().cast();
        owned
    }

    /// Checks whether an address is in the object area in this space. Iterates all
    /// objects in the space. May be slow.
    pub unsafe fn contains_slow(&self, addr: usize) -> bool {
        let chunk = MemoryChunk::from_address(addr);
        let begin = self.begin();
        let end = self.end();
        while begin.ne(end) {
            let page = begin.deref();
            if page.chunk() == chunk {
                return true;
            }
            begin.inc_large_page_const();
        }
        false
    }

    pub unsafe fn get_object_iterator(
        &self,
        heap: Ptr<Heap>,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        let p = Malloced::operator_new(size_of::<LargeObjectSpaceObjectIterator>())
            .cast::<LargeObjectSpaceObjectIterator>();
        p.construct(self.p());
        unique_ptr::with_ptr(p.cast())
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        LargeObjectSpace::construct(self, heap, AllocationSpace::LO_SPACE);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OLD_LARGE_OBJECT_SPACE_VTABLE));
    }

    pub unsafe fn construct_with_id(&self, heap: Ptr<Heap>, id: AllocationSpace) {
        LargeObjectSpace::construct(self, heap, id);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OLD_LARGE_OBJECT_SPACE_VTABLE));
    }
}

impl NewLargeObjectSpace {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, capacity: usize) {
        LargeObjectSpace::construct(self, heap, AllocationSpace::NEW_LO_SPACE);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NEW_LARGE_OBJECT_SPACE_VTABLE));
        self.m().capacity = capacity;
    }

    pub unsafe fn allocate_raw(
        &self,
        local_heap: Ptr<LocalHeap>,
        mut object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        object_size = object_size;
        rt::dcheck!(local_heap.is_main_thread());
        // Do not allocate more objects if promoting the existing object would exceed
        // the old generation capacity.
        if !self.heap().can_expand_old_generation(self.size_of_objects()) {
            return AllocationResult::failure();
        }
        // Allocation for the first object must succeed independent from the capacity.
        if self.size_of_objects() > 0 && object_size as usize > self.available() {
            if !self.heap().should_expand_young_generation_on_slow_allocation(object_size as usize) {
                return AllocationResult::failure();
            }
        }
        let page = self.allocate_large_page(object_size, Executability::NOT_EXECUTABLE, hint);
        if page.is_null() {
            return AllocationResult::failure();
        }
        // The size of the first object may exceed the capacity.
        self.m().capacity = *max(self.capacity.p(), Ptr::to(&mut self.size_of_objects()));
        let result = page.get_object();
        let chunk = page.chunk_mut();
        page.set_flag_non_executable(MemoryChunkFlag::TO_PAGE);
        if V8_FLAGS.minor_ms.to_value() {
            page.clear_liveness();
        }
        chunk.initialization_memory_fence();
        rt::dcheck!(BasePage::is_large(&*page));
        rt::dcheck!(matches!(BasePage::owner_identity(&*page), AllocationSpace::NEW_LO_SPACE));
        self.advance_and_invoke_allocation_observers(result.address(), object_size as usize);
        AllocationResult::from_object(result)
    }

    /// Available bytes for objects in this space.
    pub unsafe fn available(&self) -> usize {
        // Due to resizing of large objects, size_of_objects() can become larger than
        // capacity.
        let size_of_objects = self.size_of_objects();
        if self.capacity > size_of_objects { self.capacity.wrapping_sub(size_of_objects) } else { 0 }
    }

    pub unsafe fn flip(&self) {
        let mut page = self.first_page_mut();
        while !page.is_null() {
            page.set_flag_non_executable(MemoryChunkFlag::FROM_PAGE);
            page.clear_flag_non_executable(MemoryChunkFlag::TO_PAGE);
            page = page.next_page_mut();
        }
    }

    pub unsafe fn free_dead_objects(&self, is_dead: Ptr<function_2<*mut TaggedHeapObject>>) {
        rt::dcheck!(!BaseSpace::heap(self).incremental_marking().is_marking());
        let mut surviving_object_size: usize = 0;
        let free_mode: MemoryAllocatorFreeMode = if V8_FLAGS.large_page_pool.to_value() {
            MemoryAllocatorFreeMode::DelayThenPool
        } else {
            MemoryAllocatorFreeMode::Immediately
        };
        let it = self.begin_mut();
        while it.ne(self.end_mut()) {
            let page = it.deref();
            it.post_inc(0);
            let object = page.get_object();
            if is_dead.call(object) {
                self.remove_page(page);
                self.heap().memory_allocator_mut().free(free_mode, page.cast());
            } else {
                surviving_object_size = surviving_object_size.wrapping_add(object.size() as usize);
            }
        }
        // Right-trimming does not update the objects_size counter. We are lazily
        // updating it after every GC.
        self.objects_size.assign(surviving_object_size);
        self.heap().memory_allocator_mut().release_delayed_pages();
    }

    pub unsafe fn set_capacity(&self, capacity: usize) { self.m().capacity = capacity.max(self.size_of_objects()); }
}

impl CodeLargeObjectSpace {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        OldLargeObjectSpace::construct_with_id(self, heap, AllocationSpace::CODE_LO_SPACE);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_LARGE_OBJECT_SPACE_VTABLE));
    }

    pub unsafe fn allocate_raw(
        &self,
        local_heap: Ptr<LocalHeap>,
        object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        OldLargeObjectSpace::allocate_raw_executability(self, local_heap, object_size, Executability::EXECUTABLE, hint)
    }

    pub unsafe fn add_page(&self, page: Ptr<LargePage>, object_size: usize) {
        LargeObjectSpace::add_page(self, page, object_size);
    }

    pub unsafe fn remove_page(&self, page: Ptr<LargePage>) {
        self.heap().isolate().remove_code_memory_chunk(page.cast());
        LargeObjectSpace::remove_page(self, page);
    }
}

impl SharedLargeObjectSpace {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        OldLargeObjectSpace::construct_with_id(self, heap, AllocationSpace::SHARED_LO_SPACE);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_LARGE_OBJECT_SPACE_VTABLE));
    }
}

impl SharedTrustedLargeObjectSpace {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        OldLargeObjectSpace::construct_with_id(self, heap, AllocationSpace::SHARED_TRUSTED_LO_SPACE);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_TRUSTED_LARGE_OBJECT_SPACE_VTABLE));
    }
}

impl TrustedLargeObjectSpace {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        OldLargeObjectSpace::construct_with_id(self, heap, AllocationSpace::TRUSTED_LO_SPACE);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRUSTED_LARGE_OBJECT_SPACE_VTABLE));
    }
}
