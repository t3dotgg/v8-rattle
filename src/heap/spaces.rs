// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/spaces-inl.h, src/heap/spaces.cc, src/heap/spaces.h

use std::ptr;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::AllocationSpace;
#[cfg(feature = "v8")]
use crate::lib::variant::{get_mut_2, variant_3};
#[cfg(feature = "v8")]
use crate::src::heap::base_space::BaseSpace;
#[cfg(feature = "v8")]
use crate::src::heap::free_list::FreeList;
#[cfg(feature = "v8")]
use crate::src::heap::heap::Heap;
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::list::List;
#[cfg(feature = "v8")]
use crate::src::heap::main_allocator::{AllocatorPolicy, MainAllocator};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, OldGenerationMemoryChunkIteratorState};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::TaggedHeapObject;
#[cfg(feature = "v8")]
use crate::src::utils::allocation::Malloced;
use rt::{Place as _, Ptr, Text as _};

/// ----------------------------------------------------------------------------
/// Space is the abstract superclass for all allocation spaces that are not
/// sealed after startup (i.e. not ReadOnlySpace).
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Space {
    pub base: BaseSpace,
    /// The List manages the pages that belong to the given space.
    pub memory_chunk_list: List<MutablePage>,
    pub free_list: unique_ptr<FreeList, default_delete<FreeList>>,
}

#[cfg(feature = "v8")]
rt::derives!(Space, base: BaseSpace);

#[cfg(feature = "v8")]
impl Space {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<Heap>,
        id: AllocationSpace,
        mut free_list: unique_ptr<FreeList, default_delete<FreeList>>,
    ) -> Self {
        let _free_list = rt::guard(free_list.p());
        let mut this = Self {
            base: BaseSpace::new(heap, id),
            memory_chunk_list: List::new(),
            free_list: unique_ptr::new_move(free_list.p()),
        };
        this.vptr = Ptr::new(rt::table!(SPACE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SPACE_VTABLE));
        self.free_list.destroy_2();
        BaseSpace::destroy(self);
    }

    #[inline(always)]
    pub unsafe fn dyn_size_of_objects(&self) -> usize {
        ((*self.p().cast::<Ptr<SpaceVtable>>()).size_of_objects)(self.p().raw())
    }

    /// Returns size of objects. Can differ from the allocated size
    /// (e.g. see OldLargeObjectSpace).
    #[inline]
    pub unsafe fn size_of_objects(&self) -> usize { self.size() }

    /// Return the available bytes without growing.
    #[inline(always)]
    pub unsafe fn available(&self) -> usize { ((*self.p().cast::<Ptr<SpaceVtable>>()).available)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn get_object_iterator(
        &self,
        heap: Ptr<Heap>,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        ((*self.p().cast::<Ptr<SpaceVtable>>()).get_object_iterator)(self.p().raw(), heap.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_first_page_mut(&self) -> Ptr<MutablePage> {
        Ptr::new(((*self.p().cast::<Ptr<SpaceVtable>>()).first_page)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn first_page_mut(&self) -> Ptr<MutablePage> { self.memory_chunk_list.front_mut() }

    #[inline]
    pub unsafe fn last_page_mut(&self) -> Ptr<MutablePage> { self.memory_chunk_list.back_mut() }

    #[inline(always)]
    pub unsafe fn dyn_first_page(&self) -> Ptr<MutablePage> {
        Ptr::new(((*self.p().cast::<Ptr<SpaceVtable>>()).first_page_2)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn first_page(&self) -> Ptr<MutablePage> { self.memory_chunk_list.front() }

    #[inline]
    pub unsafe fn last_page(&self) -> Ptr<MutablePage> { self.memory_chunk_list.back() }

    #[inline]
    pub unsafe fn memory_chunk_list(&self) -> Ptr<List<MutablePage>> { self.memory_chunk_list.p() }

    #[inline(always)]
    pub unsafe fn dyn_initialize_page(&self, chunk: Ptr<MutablePage>) -> Ptr<NormalPage> {
        Ptr::new(((*self.p().cast::<Ptr<SpaceVtable>>()).initialize_page)(self.p().raw(), chunk.raw()))
    }

    #[inline]
    pub unsafe fn initialize_page(&self, chunk: Ptr<MutablePage>) -> Ptr<NormalPage> { unreachable!() }

    #[inline(always)]
    pub unsafe fn dyn_notify_black_area_created(&self, size: usize) {
        ((*self.p().cast::<Ptr<SpaceVtable>>()).notify_black_area_created)(self.p().raw(), size)
    }

    #[inline]
    pub unsafe fn notify_black_area_created(&self, size: usize) {}

    #[inline(always)]
    pub unsafe fn dyn_notify_black_area_destroyed(&self, size: usize) {
        ((*self.p().cast::<Ptr<SpaceVtable>>()).notify_black_area_destroyed)(self.p().raw(), size)
    }

    #[inline]
    pub unsafe fn notify_black_area_destroyed(&self, size: usize) {}

    #[inline]
    pub unsafe fn free_list(&self) -> Ptr<FreeList> { self.free_list.get() }

    #[inline]
    // DCHECK_NOT_NULL(first_page());
    pub unsafe fn first_page_address(&self) -> usize { self.dyn_first_page().chunk_address() }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceVtable {
    pub committed_memory: unsafe fn(*const Space) -> usize,
    pub committed_physical_memory: unsafe fn(*const Space) -> usize,
    pub size: unsafe fn(*const Space) -> usize,
    pub destroy: unsafe fn(*mut Space),
    pub delete: unsafe fn(*mut Space),
    pub size_of_objects: unsafe fn(*const Space) -> usize,
    pub available: unsafe fn(*const Space) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut Space, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut Space) -> *mut MutablePage,
    pub last_page: unsafe fn(*mut Space) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const Space) -> *const MutablePage,
    pub last_page_2: unsafe fn(*const Space) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut Space) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut Space, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut Space, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut Space, usize),
}

#[cfg(feature = "v8")]
pub static SPACE_VTABLE: rt::Const<(rt::VTable<SpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        size_of_objects: |p0| unsafe { (*p0).size_of_objects() },
        available: |p0| rt::pure_virtual(),
        get_object_iterator: |p0, p1| rt::pure_virtual(),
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
            p_.raw() as *const MutablePage
        },
        last_page_2: |p0| unsafe {
            let p_ = (*p0).last_page();
            p_.raw() as *const MutablePage
        },
        memory_chunk_list: |p0| unsafe {
            let p_ = (*p0).memory_chunk_list();
            p_.raw()
        },
        initialize_page: |p0, p1| unsafe {
            let p_ = (*p0).initialize_page(Ptr::new(p1));
            p_.raw()
        },
        notify_black_area_created: |p0, p1| unsafe { (*p0).notify_black_area_created(p1) },
        notify_black_area_destroyed: |p0, p1| unsafe { (*p0).notify_black_area_destroyed(p1) },
    },
},));

// -----------------------------------------------------------------------------
// Interface for heap object iterator to be implemented by all object space
// object iterators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIterator {
    pub vptr: Ptr<rt::Table>,
}

impl ObjectIterator {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(OBJECT_ITERATOR_VTABLE)) } }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ObjectIteratorVtable>>()).delete)(self.p().raw()) }

    /// Note: The destructor can not be marked as `= default` as this causes
    /// the compiler on C++20 to define it as `constexpr` resulting in the
    /// compiler producing warnings about undefined inlines for Next()
    /// on classes inheriting from it.
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn next(&self) -> TaggedHeapObject {
        ((*self.p().cast::<Ptr<ObjectIteratorVtable>>()).next)(self.p().raw())
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIteratorVtable {
    pub destroy: unsafe fn(*mut ObjectIterator),
    pub delete: unsafe fn(*mut ObjectIterator),
    pub next: unsafe fn(*mut ObjectIterator) -> TaggedHeapObject,
}

#[cfg(feature = "v8")]
pub static OBJECT_ITERATOR_VTABLE: rt::Const<(rt::VTable<ObjectIteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectIteratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        next: |p0| rt::pure_virtual(),
    },
},));

#[cfg(feature = "v8")]
rt::derives!(ObjectIterator as Malloced);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageIteratorImpl<PageType> {
    pub p: Ptr<PageType>,
}

#[cfg(feature = "v8")]
pub type ConstLargePageIterator = PageIteratorImpl<LargePage>;

#[cfg(feature = "v8")]
pub type ConstPageIterator = PageIteratorImpl<NormalPage>;

impl<PageType: Copy> PageIteratorImpl<PageType> {
    #[inline]
    pub unsafe fn new(p: Ptr<PageType>) -> Self { Self { p } }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<PageType> { self.p }

    #[inline]
    pub unsafe fn ne(self, rhs: Self) -> bool { rhs.p != self.p }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self
    where
        Self: Inc,
    {
        let tmp = *self;
        <Self as Inc>::inc(self);
        tmp
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageRange {
    pub begin: Ptr<NormalPage>,
    pub end: Ptr<NormalPage>,
}

#[cfg(feature = "v8")]
impl PageRange {
    #[inline]
    pub unsafe fn new(begin: Ptr<NormalPage>, end: Ptr<NormalPage>) -> Self { Self { begin, end } }

    #[inline]
    pub unsafe fn begin(&self) -> ConstPageIterator { ConstPageIterator::new(self.begin) }

    #[inline]
    pub unsafe fn end(&self) -> ConstPageIterator { ConstPageIterator::new(self.end) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstPageRange {
    pub begin: Ptr<NormalPage>,
    pub end: Ptr<NormalPage>,
}

#[cfg(feature = "v8")]
impl ConstPageRange {
    #[inline]
    pub unsafe fn new(begin: Ptr<NormalPage>, end: Ptr<NormalPage>) -> Self { Self { begin, end } }

    #[inline]
    pub unsafe fn begin(&self) -> ConstPageIterator { ConstPageIterator::new(self.begin) }

    #[inline]
    pub unsafe fn end(&self) -> ConstPageIterator { ConstPageIterator::new(self.end) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceWithLinearArea {
    pub base: Space,
}

#[cfg(feature = "v8")]
rt::derives!(SpaceWithLinearArea, base: Space);

#[cfg(feature = "v8")]
impl SpaceWithLinearArea {
    #[inline]
    pub unsafe fn destroy(&self) { Space::destroy(self); }

    #[inline(always)]
    pub unsafe fn create_allocator_policy(&self, allocator: Ptr<MainAllocator>) -> Ptr<AllocatorPolicy> {
        Ptr::new(((*self.p().cast::<Ptr<SpaceWithLinearAreaVtable>>()).create_allocator_policy)(
            self.p().raw(),
            allocator.raw(),
        ))
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceWithLinearAreaVtable {
    pub committed_memory: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub committed_physical_memory: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub size: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub destroy: unsafe fn(*mut SpaceWithLinearArea),
    pub delete: unsafe fn(*mut SpaceWithLinearArea),
    pub size_of_objects: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub available: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub get_object_iterator:
        unsafe fn(*mut SpaceWithLinearArea, *mut Heap) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub first_page: unsafe fn(*mut SpaceWithLinearArea) -> *mut MutablePage,
    pub last_page: unsafe fn(*mut SpaceWithLinearArea) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const SpaceWithLinearArea) -> *const MutablePage,
    pub last_page_2: unsafe fn(*const SpaceWithLinearArea) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut SpaceWithLinearArea) -> *mut List<MutablePage>,
    pub initialize_page: unsafe fn(*mut SpaceWithLinearArea, *mut MutablePage) -> *mut NormalPage,
    pub notify_black_area_created: unsafe fn(*mut SpaceWithLinearArea, usize),
    pub notify_black_area_destroyed: unsafe fn(*mut SpaceWithLinearArea, usize),
    pub create_allocator_policy: unsafe fn(*mut SpaceWithLinearArea, *mut MainAllocator) -> *mut AllocatorPolicy,
}

#[cfg(feature = "v8")]
pub static SPACE_WITH_LINEAR_AREA_VTABLE: rt::Const<(rt::VTable<SpaceWithLinearAreaVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SpaceWithLinearAreaVtable {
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
        },
    },));

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceIterator {
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<Heap>,
    /// from enum AllocationSpace.
    pub current_space: i32,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceIteratorVtable {
    pub destroy: unsafe fn(*mut SpaceIterator),
    pub delete: unsafe fn(*mut SpaceIterator),
}

#[cfg(feature = "v8")]
impl rt::Destroy for SpaceIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceIterator) { SpaceIterator::destroy(&*this) }
}

#[cfg(feature = "v8")]
pub static SPACE_ITERATOR_VTABLE: rt::Const<(rt::VTable<SpaceIteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SpaceIteratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// Iterates over all memory chunks in the heap (across all spaces).
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkIterator {
    pub space_iterator: SpaceIterator,
    pub current_chunk: Ptr<MutablePage>,
}

#[cfg(feature = "v8")]
impl MemoryChunkIterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.space_iterator.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.space_iterator.construct(heap);
        self.m().current_chunk = Ptr::null();
    }
}

#[cfg(feature = "v8")]
impl rt::Destroy for MemoryChunkIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryChunkIterator) { MemoryChunkIterator::destroy(&*this) }
}

#[cfg(feature = "v8")]
rt::forward!(ConstPageIterator as Inc: inc(&self) -> Ptr<ConstPageIterator> = Self::inc_normal_page_const);
#[cfg(feature = "v8")]
rt::forward!(ConstLargePageIterator as Inc: inc(&self) -> Ptr<ConstLargePageIterator> = Self::inc_large_page);

pub trait Inc: Sized {
    unsafe fn inc(&self) -> Ptr<Self>;
}

#[cfg(feature = "v8")]
impl OldGenerationMemoryChunkIterator {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        Self {
            heap,
            state: OldGenerationMemoryChunkIteratorState::OldSpace,
            iterator: variant_3::from_0::<_, ConstPageIterator>(heap.old_space().begin_mut()),
        }
    }

    /// Return nullptr when the iterator is done.
    #[inline]
    pub unsafe fn next(&self) -> Ptr<MutablePage> {
        let on = self.state;
        match on {
            OldGenerationMemoryChunkIteratorState::OldSpace
            | OldGenerationMemoryChunkIteratorState::CodeSpace
            | OldGenerationMemoryChunkIteratorState::LargeObjectSpace
            | OldGenerationMemoryChunkIteratorState::CodeLargeObjectSpace
            | OldGenerationMemoryChunkIteratorState::TrustedSpace
            | OldGenerationMemoryChunkIteratorState::TrustedLargeObjectSpace
            | OldGenerationMemoryChunkIteratorState::Finished => {
                'case: {
                    'case2: {
                        'case3: {
                            'case4: {
                                'case5: {
                                    'case6: {
                                        match on {
                                            OldGenerationMemoryChunkIteratorState::OldSpace => {}
                                            OldGenerationMemoryChunkIteratorState::CodeSpace => break 'case6,
                                            OldGenerationMemoryChunkIteratorState::LargeObjectSpace => break 'case5,
                                            OldGenerationMemoryChunkIteratorState::CodeLargeObjectSpace => break 'case4,
                                            OldGenerationMemoryChunkIteratorState::TrustedSpace => break 'case3,
                                            OldGenerationMemoryChunkIteratorState::TrustedLargeObjectSpace => {
                                                break 'case2;
                                            }
                                            _ => break 'case,
                                        }
                                        let iterator = get_mut_2::<ConstPageIterator, _, 0, ()>(self.iterator.p());
                                        if (*iterator).ne(self.heap.old_space().end_mut()) {
                                            return (*Ptr::to(&mut iterator.post_inc_normal_page(0))).deref().cast();
                                        }
                                        self.m().state = OldGenerationMemoryChunkIteratorState::CodeSpace;
                                        self.iterator.assign::<ConstPageIterator, _, 0>(Ptr::to(
                                            &mut self.heap.code_space().begin_mut(),
                                        ));
                                    }
                                    let iterator = get_mut_2::<ConstPageIterator, _, 0, ()>(self.iterator.p());
                                    if (*iterator).ne(self.heap.code_space().end_mut()) {
                                        return (*Ptr::to(&mut iterator.post_inc_normal_page(0))).deref().cast();
                                    }
                                    self.m().state = OldGenerationMemoryChunkIteratorState::LargeObjectSpace;
                                    self.iterator.assign::<ConstLargePageIterator, _, 1>(Ptr::to(
                                        &mut self.heap.lo_space().begin_mut(),
                                    ));
                                }
                                let iterator = get_mut_2::<ConstLargePageIterator, _, 1, ()>(self.iterator.p());
                                if (*iterator).ne(self.heap.lo_space().end_mut()) {
                                    return (*Ptr::to(&mut iterator.post_inc(0))).deref().cast();
                                }
                                self.m().state = OldGenerationMemoryChunkIteratorState::CodeLargeObjectSpace;
                                self.iterator.assign::<ConstLargePageIterator, _, 1>(Ptr::to(
                                    &mut self.heap.code_lo_space().begin_mut(),
                                ));
                            }
                            let iterator = get_mut_2::<ConstLargePageIterator, _, 1, ()>(self.iterator.p());
                            if (*iterator).ne(self.heap.code_lo_space().end_mut()) {
                                return (*Ptr::to(&mut iterator.post_inc(0))).deref().cast();
                            }
                            self.m().state = OldGenerationMemoryChunkIteratorState::TrustedSpace;
                            self.iterator
                                .assign::<ConstPageIterator, _, 0>(Ptr::to(&mut self.heap.trusted_space().begin_mut()));
                        }
                        let iterator = get_mut_2::<ConstPageIterator, _, 0, ()>(self.iterator.p());
                        if (*iterator).ne(self.heap.trusted_space().end_mut()) {
                            return (*Ptr::to(&mut iterator.post_inc_normal_page(0))).deref().cast();
                        }
                        self.m().state = OldGenerationMemoryChunkIteratorState::TrustedLargeObjectSpace;
                        self.iterator.assign::<ConstLargePageIterator, _, 1>(Ptr::to(
                            &mut self.heap.trusted_lo_space().begin_mut(),
                        ));
                    }
                    let iterator = get_mut_2::<ConstLargePageIterator, _, 1, ()>(self.iterator.p());
                    if (*iterator).ne(self.heap.trusted_lo_space().end_mut()) {
                        return (*Ptr::to(&mut iterator.post_inc(0))).deref().cast();
                    }
                    self.m().state = OldGenerationMemoryChunkIteratorState::Finished;
                }
                Ptr::null()
            }
        }
    }
}

#[cfg(feature = "v8")]
impl MemoryChunkIterator {
    #[inline(always)]
    pub unsafe fn has_next(&self) -> bool {
        if !self.current_chunk.is_null() {
            return true;
        }
        while self.space_iterator.has_next() {
            let space = self.space_iterator.next();
            self.m().current_chunk = space.dyn_first_page_mut();
            if !self.current_chunk.is_null() {
                return true;
            }
        }
        false
    }

    #[inline(always)]
    pub unsafe fn next(&self) -> Ptr<MutablePage> {
        let chunk = self.current_chunk;
        self.m().current_chunk = chunk.list_node().next_mut();
        chunk
    }
}

#[cfg(feature = "v8")]
impl SpaceWithLinearArea {
    /// Creates this space and uses the existing `allocator`. It doesn't create a
    /// new MainAllocator instance.
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        id: AllocationSpace,
        mut free_list: unique_ptr<FreeList, default_delete<FreeList>>,
    ) {
        let _free_list = rt::guard(free_list.p());
        *self.p().cast::<Space>().m() = Space::new(heap, id, unique_ptr::new_move(free_list.p()));
        self.m().vptr = Ptr::new(rt::table!(SPACE_WITH_LINEAR_AREA_VTABLE));
    }
}

#[cfg(feature = "v8")]
impl SpaceIterator {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().vptr = Ptr::new(rt::table!(SPACE_ITERATOR_VTABLE));
        self.m().heap = heap;
        self.m().current_space = AllocationSpace::FIRST_MUTABLE_SPACE as i32;
    }

    pub unsafe fn destroy(&self) { self.m().vptr = Ptr::new(rt::table!(SPACE_ITERATOR_VTABLE)); }

    pub unsafe fn has_next(&self) -> bool {
        while self.current_space <= AllocationSpace::LAST_MUTABLE_SPACE as i32 {
            let space = self.heap.space(self.current_space);
            if !space.is_null() {
                return true;
            }
            self.m().current_space = self.current_space.wrapping_add(1);
        }
        // No more spaces left.
        false
    }

    pub unsafe fn next(&self) -> Ptr<Space> {
        rt::dcheck!(self.current_space <= AllocationSpace::LAST_MUTABLE_SPACE as i32);
        let space = self.heap.space({
            let v = self.current_space;
            self.m().current_space = v.wrapping_add(1);
            v
        });
        rt::dcheck!(!space.is_null());
        space
    }
}
