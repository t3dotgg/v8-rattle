// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/spaces-inl.h, src/heap/spaces.cc, src/heap/spaces.h

use crate::lib::memory::{Delete, default_delete, unique_ptr};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::AllocationSpace;
#[cfg(feature = "v8")]
use crate::lib::variant::{UnionPageIterator, __traits_2, get_mut_3, get_mut_4, variant_2};
#[cfg(feature = "v8")]
use crate::src::heap::base_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::base_space::BaseSpace;
#[cfg(feature = "v8")]
use crate::src::heap::free_list::FreeList;
#[cfg(feature = "v8")]
use crate::src::heap::heap::Heap;
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::large_spaces::LargeObjectSpace;
#[cfg(feature = "v8")]
use crate::src::heap::list::{List, ListNode};
#[cfg(feature = "v8")]
use crate::src::heap::main_allocator::{AllocatorPolicy, MainAllocator};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::paged_spaces::{
    OldGenerationMemoryChunkIterator, OldGenerationMemoryChunkIteratorState, PagedSpaceBase,
};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::TaggedHeapObject;
#[cfg(feature = "v8")]
use crate::src::utils::allocation::Malloced;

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
impl Space {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        id: AllocationSpace,
        mut free_list: unique_ptr<FreeList, default_delete<FreeList>>,
    ) -> Self {
        let _free_list = rt::guard(&raw mut free_list);
        let mut this = Self {
            base: BaseSpace::new(heap, id),
            memory_chunk_list: List::<MutablePage>::new(),
            free_list: unique_ptr::<FreeList, default_delete<FreeList>>::new_move(&raw mut free_list),
        };
        this.base.vptr = rt::table!(SPACE_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SPACE_VTABLE);
        unique_ptr::<FreeList, default_delete<FreeList>>::destroy_3(&raw mut (*this).free_list);
        BaseSpace::destroy(this as *mut BaseSpace);
    }

    #[inline(always)]
    pub unsafe fn dyn_size_of_objects(this: *const Self) -> usize {
        ((**(this as *const *const SpaceVtable)).size_of_objects)(this)
    }

    /// Returns size of objects. Can differ from the allocated size
    /// (e.g. see OldLargeObjectSpace).
    #[inline]
    pub unsafe fn size_of_objects(this: *const Self) -> usize { BaseSpace::size(this as *const BaseSpace) }

    /// Return the available bytes without growing.
    #[inline(always)]
    pub unsafe fn available(this: *const Self) -> usize { ((**(this as *const *const SpaceVtable)).available)(this) }

    #[inline(always)]
    pub unsafe fn get_object_iterator(
        this: *mut Self,
        heap: *mut Heap,
    ) -> unique_ptr<ObjectIterator, default_delete<ObjectIterator>> {
        ((**(this as *const *const SpaceVtable)).get_object_iterator)(this, heap)
    }

    #[inline(always)]
    pub unsafe fn dyn_first_page_mut(this: *mut Self) -> *mut MutablePage {
        ((**(this as *const *const SpaceVtable)).first_page)(this)
    }

    #[inline]
    pub unsafe fn first_page_mut(this: *mut Self) -> *mut MutablePage {
        List::<MutablePage>::front_mut(&raw mut (*this).memory_chunk_list)
    }

    #[inline]
    pub unsafe fn last_page_mut(this: *mut Self) -> *mut MutablePage {
        List::<MutablePage>::back_mut(&raw mut (*this).memory_chunk_list)
    }

    #[inline(always)]
    pub unsafe fn dyn_first_page(this: *const Self) -> *const MutablePage {
        ((**(this as *const *const SpaceVtable)).first_page_2)(this)
    }

    #[inline]
    pub unsafe fn first_page(this: *const Self) -> *const MutablePage {
        List::<MutablePage>::front(&raw const (*this).memory_chunk_list)
    }

    #[inline]
    pub unsafe fn last_page(this: *const Self) -> *const MutablePage {
        List::<MutablePage>::back(&raw const (*this).memory_chunk_list)
    }

    #[inline]
    pub unsafe fn memory_chunk_list(this: *mut Self) -> *mut List<MutablePage> { &raw mut (*this).memory_chunk_list }

    #[inline(always)]
    pub unsafe fn dyn_initialize_page(this: *mut Self, chunk: *mut MutablePage) -> *mut NormalPage {
        ((**(this as *const *const SpaceVtable)).initialize_page)(this, chunk)
    }

    #[inline]
    pub unsafe fn initialize_page(this: *mut Self, chunk: *mut MutablePage) -> *mut NormalPage { unreachable!() }

    #[inline(always)]
    pub unsafe fn dyn_notify_black_area_created(this: *mut Self, size: usize) {
        ((**(this as *const *const SpaceVtable)).notify_black_area_created)(this, size)
    }

    #[inline]
    pub unsafe fn notify_black_area_created(this: *mut Self, size: usize) {}

    #[inline(always)]
    pub unsafe fn dyn_notify_black_area_destroyed(this: *mut Self, size: usize) {
        ((**(this as *const *const SpaceVtable)).notify_black_area_destroyed)(this, size)
    }

    #[inline]
    pub unsafe fn notify_black_area_destroyed(this: *mut Self, size: usize) {}

    #[inline]
    pub unsafe fn free_list(this: *mut Self) -> *mut FreeList { (*this).free_list.get() }

    #[inline]
    pub unsafe fn first_page_address(this: *const Self) -> usize {
        BasePage::chunk_address(Self::dyn_first_page(this) as *const BasePage)
    }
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
    type_info: std::ptr::null(),
    slots: SpaceVtable {
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        destroy: Space::destroy,
        delete: |p0| unsafe {
            Space::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        size_of_objects: Space::size_of_objects,
        available: |p0| rt::pure_virtual(),
        get_object_iterator: |p0, p1| rt::pure_virtual(),
        first_page: Space::first_page_mut,
        last_page: Space::last_page_mut,
        first_page_2: Space::first_page,
        last_page_2: Space::last_page,
        memory_chunk_list: Space::memory_chunk_list,
        initialize_page: Space::initialize_page,
        notify_black_area_created: Space::notify_black_area_created,
        notify_black_area_destroyed: Space::notify_black_area_destroyed,
    },
},));

#[cfg(feature = "v8")]
rt::forward!(Space as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

// -----------------------------------------------------------------------------
// Interface for heap object iterator to be implemented by all object space
// object iterators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIterator {
    pub vptr: *const rt::Table,
}

impl ObjectIterator {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(OBJECT_ITERATOR_VTABLE) } }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ObjectIteratorVtable)).delete)(this) }

    /// Note: The destructor can not be marked as `= default` as this causes
    /// the compiler on C++20 to define it as `constexpr` resulting in the
    /// compiler producing warnings about undefined inlines for Next()
    /// on classes inheriting from it.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        ((**(this as *const *const ObjectIteratorVtable)).next)(this)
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
    type_info: std::ptr::null(),
    slots: ObjectIteratorVtable {
        destroy: ObjectIterator::destroy,
        delete: |p0| unsafe {
            ObjectIterator::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        next: |p0| rt::pure_virtual(),
    },
},));

#[cfg(feature = "v8")]
rt::forward!(ObjectIterator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageIteratorImpl<PageType, T = *const PageType> {
    pub p: T,
    pub _of: std::marker::PhantomData<PageType>,
}

#[cfg(feature = "v8")]
pub type ConstLargePageIterator = PageIteratorImpl<LargePage>;

#[cfg(feature = "v8")]
pub type ConstPageIterator = PageIteratorImpl<NormalPage>;

#[cfg(feature = "v8")]
pub type LargePageIterator = PageIteratorImpl<LargePage, *mut LargePage>;

#[cfg(feature = "v8")]
pub type PageIterator = PageIteratorImpl<NormalPage, *mut NormalPage>;

impl<PageType: Copy, T: Copy> PageIteratorImpl<PageType, T> {
    #[inline]
    pub unsafe fn new(p: T) -> Self { Self { p, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> T { (*this).p }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        PageType: NextPage<T>,
    {
        (*this).p = <PageType as NextPage<T>>::next_page((*this).p);
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self
    where
        PageType: NextPage<T>,
    {
        let tmp = *this;
        Self::inc(this);
        tmp
    }
}

impl<PageType: Copy> PageIteratorImpl<PageType> {
    #[inline]
    pub unsafe fn ne(self, rhs: Self) -> bool { rhs.p != self.p }
}

impl<PageType: Copy> PageIteratorImpl<PageType, *mut PageType> {
    #[inline]
    pub unsafe fn ne(self, rhs: Self) -> bool { rhs.p != self.p }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageRange {
    pub begin: *mut NormalPage,
    pub end: *mut NormalPage,
}

#[cfg(feature = "v8")]
impl PageRange {
    #[inline]
    pub unsafe fn new(begin: *mut NormalPage, end: *mut NormalPage) -> Self { Self { begin, end } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PageIterator { PageIterator::new((*this).begin) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> PageIterator { PageIterator::new((*this).end) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstPageRange {
    pub begin: *const NormalPage,
    pub end: *const NormalPage,
}

#[cfg(feature = "v8")]
impl ConstPageRange {
    #[inline]
    pub unsafe fn new(begin: *const NormalPage, end: *const NormalPage) -> Self { Self { begin, end } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ConstPageIterator { ConstPageIterator::new((*this).begin) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> ConstPageIterator { ConstPageIterator::new((*this).end) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceWithLinearArea {
    pub base: Space,
}

#[cfg(feature = "v8")]
impl SpaceWithLinearArea {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Space::destroy(this as *mut Space); }

    #[inline(always)]
    pub unsafe fn create_allocator_policy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        ((**(this as *const *const SpaceWithLinearAreaVtable)).create_allocator_policy)(this, allocator)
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
        type_info: std::ptr::null(),
        slots: SpaceWithLinearAreaVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| rt::pure_virtual(),
            size: |p0| rt::pure_virtual(),
            destroy: SpaceWithLinearArea::destroy,
            delete: |p0| unsafe {
                SpaceWithLinearArea::destroy(p0);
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
        },
    },));

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceIterator {
    pub vptr: *const rt::Table,
    pub heap: *mut Heap,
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
    unsafe fn destroy(this: *mut SpaceIterator) { SpaceIterator::destroy(this) }
}

#[cfg(feature = "v8")]
pub static SPACE_ITERATOR_VTABLE: rt::Const<(rt::VTable<SpaceIteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpaceIteratorVtable {
        destroy: SpaceIterator::destroy,
        delete: |p0| unsafe {
            SpaceIterator::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// Iterates over all memory chunks in the heap (across all spaces).
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkIterator {
    pub space_iterator: SpaceIterator,
    pub current_chunk: *mut MutablePage,
}

#[cfg(feature = "v8")]
impl MemoryChunkIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SpaceIterator::destroy(&raw mut (*this).space_iterator); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        SpaceIterator::construct(&raw mut (*this).space_iterator, heap);
        (*this).current_chunk = std::ptr::null_mut::<MutablePage>();
    }
}

#[cfg(feature = "v8")]
impl rt::Destroy for MemoryChunkIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryChunkIterator) { MemoryChunkIterator::destroy(this) }
}

pub trait NextPage<T>: Sized {
    unsafe fn next_page(this: T) -> T;
}

#[cfg(feature = "v8")]
impl OldGenerationMemoryChunkIterator {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self {
            heap,
            state: OldGenerationMemoryChunkIteratorState::OldSpace,
            iterator: variant_2::<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>::from_0::<
                PageIterator,
                PageIterator,
            >(PagedSpaceBase::begin_mut(Heap::old_space(heap) as *mut PagedSpaceBase)),
        }
    }

    /// Return nullptr when the iterator is done.
    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut MutablePage {
        let on = (*this).state;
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
                                        let iterator =
                                            get_mut_3::<PageIterator, LargePageIterator>(&raw mut (*this).iterator);
                                        if (*iterator).ne(PagedSpaceBase::end_mut(
                                            Heap::old_space((*this).heap) as *mut PagedSpaceBase
                                        )) {
                                            return PageIterator::deref(&mut PageIterator::post_inc(iterator, 0))
                                                as *mut MutablePage;
                                        }
                                        (*this).state = OldGenerationMemoryChunkIteratorState::CodeSpace;
                                        variant_2::<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>::assign::<PageIterator, 0, PageIterator>(&raw mut (*this).iterator, &mut PagedSpaceBase::begin_mut(Heap::code_space((*this).heap) as *mut PagedSpaceBase));
                                    }
                                    let iterator =
                                        get_mut_3::<PageIterator, LargePageIterator>(&raw mut (*this).iterator);
                                    if (*iterator).ne(PagedSpaceBase::end_mut(
                                        Heap::code_space((*this).heap) as *mut PagedSpaceBase
                                    )) {
                                        return PageIterator::deref(&mut PageIterator::post_inc(iterator, 0))
                                            as *mut MutablePage;
                                    }
                                    (*this).state = OldGenerationMemoryChunkIteratorState::LargeObjectSpace;
                                    variant_2::<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>::assign::<
                                        LargePageIterator,
                                        1,
                                        LargePageIterator,
                                    >(
                                        &raw mut (*this).iterator,
                                        &mut LargeObjectSpace::begin_mut(
                                            Heap::lo_space((*this).heap) as *mut LargeObjectSpace
                                        ),
                                    );
                                }
                                let iterator = get_mut_4::<PageIterator, LargePageIterator>(&raw mut (*this).iterator);
                                if (*iterator).ne(LargeObjectSpace::end_mut(
                                    Heap::lo_space((*this).heap) as *mut LargeObjectSpace
                                )) {
                                    return LargePageIterator::deref(&mut LargePageIterator::post_inc(iterator, 0))
                                        as *mut MutablePage;
                                }
                                (*this).state = OldGenerationMemoryChunkIteratorState::CodeLargeObjectSpace;
                                variant_2::<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>::assign::<
                                    LargePageIterator,
                                    1,
                                    LargePageIterator,
                                >(
                                    &raw mut (*this).iterator,
                                    &mut LargeObjectSpace::begin_mut(
                                        Heap::code_lo_space((*this).heap) as *mut LargeObjectSpace
                                    ),
                                );
                            }
                            let iterator = get_mut_4::<PageIterator, LargePageIterator>(&raw mut (*this).iterator);
                            if (*iterator).ne(LargeObjectSpace::end_mut(
                                Heap::code_lo_space((*this).heap) as *mut LargeObjectSpace
                            )) {
                                return LargePageIterator::deref(&mut LargePageIterator::post_inc(iterator, 0))
                                    as *mut MutablePage;
                            }
                            (*this).state = OldGenerationMemoryChunkIteratorState::TrustedSpace;
                            variant_2::<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>::assign::<
                                PageIterator,
                                0,
                                PageIterator,
                            >(
                                &raw mut (*this).iterator,
                                &mut PagedSpaceBase::begin_mut(Heap::trusted_space((*this).heap) as *mut PagedSpaceBase),
                            );
                        }
                        let iterator = get_mut_3::<PageIterator, LargePageIterator>(&raw mut (*this).iterator);
                        if (*iterator)
                            .ne(PagedSpaceBase::end_mut(Heap::trusted_space((*this).heap) as *mut PagedSpaceBase))
                        {
                            return PageIterator::deref(&mut PageIterator::post_inc(iterator, 0)) as *mut MutablePage;
                        }
                        (*this).state = OldGenerationMemoryChunkIteratorState::TrustedLargeObjectSpace;
                        variant_2::<__traits_2<PageIterator, LargePageIterator>, UnionPageIterator>::assign::<
                            LargePageIterator,
                            1,
                            LargePageIterator,
                        >(
                            &raw mut (*this).iterator,
                            &mut LargeObjectSpace::begin_mut(
                                Heap::trusted_lo_space((*this).heap) as *mut LargeObjectSpace
                            ),
                        );
                    }
                    let iterator = get_mut_4::<PageIterator, LargePageIterator>(&raw mut (*this).iterator);
                    if (*iterator)
                        .ne(LargeObjectSpace::end_mut(Heap::trusted_lo_space((*this).heap) as *mut LargeObjectSpace))
                    {
                        return LargePageIterator::deref(&mut LargePageIterator::post_inc(iterator, 0))
                            as *mut MutablePage;
                    }
                    (*this).state = OldGenerationMemoryChunkIteratorState::Finished;
                }
                std::ptr::null_mut::<MutablePage>()
            }
        }
    }
}

#[cfg(feature = "v8")]
impl MemoryChunkIterator {
    #[inline(always)]
    pub unsafe fn has_next(this: *mut Self) -> bool {
        if !(*this).current_chunk.is_null() {
            return true;
        }
        while SpaceIterator::has_next(&raw mut (*this).space_iterator) {
            let space = SpaceIterator::next(&raw mut (*this).space_iterator);
            (*this).current_chunk = Space::dyn_first_page_mut(space);
            if !(*this).current_chunk.is_null() {
                return true;
            }
        }
        false
    }

    #[inline(always)]
    pub unsafe fn next(this: *mut Self) -> *mut MutablePage {
        let chunk = (*this).current_chunk;
        (*this).current_chunk = ListNode::<MutablePage>::next_mut(MutablePage::list_node(chunk));
        chunk
    }
}

#[cfg(feature = "v8")]
impl SpaceWithLinearArea {
    /// Creates this space and uses the existing `allocator`. It doesn't create a
    /// new MainAllocator instance.
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        id: AllocationSpace,
        mut free_list: unique_ptr<FreeList, default_delete<FreeList>>,
    ) {
        let _free_list = rt::guard(&raw mut free_list);
        *(this as *mut Space) =
            Space::new(heap, id, unique_ptr::<FreeList, default_delete<FreeList>>::new_move(&raw mut free_list));
        (*this).base.base.vptr = rt::table!(SPACE_WITH_LINEAR_AREA_VTABLE);
    }
}

#[cfg(feature = "v8")]
impl SpaceIterator {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).vptr = rt::table!(SPACE_ITERATOR_VTABLE);
        (*this).heap = heap;
        (*this).current_space = AllocationSpace::FIRST_MUTABLE_SPACE as i32;
    }

    pub unsafe fn destroy(this: *mut Self) { (*this).vptr = rt::table!(SPACE_ITERATOR_VTABLE); }

    pub unsafe fn has_next(this: *mut Self) -> bool {
        while (*this).current_space <= AllocationSpace::LAST_MUTABLE_SPACE as i32 {
            let space = Heap::space((*this).heap, (*this).current_space);
            if !space.is_null() {
                return true;
            }
            (*this).current_space = (*this).current_space.wrapping_add(1);
        }
        // No more spaces left.
        false
    }

    pub unsafe fn next(this: *mut Self) -> *mut Space {
        let space = Heap::space((*this).heap, {
            let v = (*this).current_space;
            (*this).current_space = v.wrapping_add(1);
            v
        });
        space
    }
}
