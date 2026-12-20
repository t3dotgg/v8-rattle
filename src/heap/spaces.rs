// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/spaces-inl.h, src/heap/spaces.cc, src/heap/spaces.h

use crate::lib::__memory::unique_ptr::{unique_ptr_FreeList, unique_ptr_ObjectIterator};
use crate::lib::variant::{__Cr_get_T_1393_0fdf7, __Cr_get_T_1393_53ea5, variant_PageIterator_LargePageIterator};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AllocationSpace, FIRST_MUTABLE_SPACE, LAST_MUTABLE_SPACE};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::{BaseSpace, BaseSpace_vtable};
use crate::src::heap::free_list::FreeList;
use crate::src::heap::heap::Heap;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::list::{List, ListNode};
use crate::src::heap::main_allocator::{AllocatorPolicy, MainAllocator};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, PagedSpaceBase};
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::utils::allocation::Malloced;

impl PageIteratorImpl<LargePage, *const LargePage> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn internal_op_inc_3275c(this: *mut Self) -> *mut Self {
        (*this).p_ = LargePage::next_page_const((*this).p_);
        this
    }
}

impl PageIteratorImpl<NormalPage, *const NormalPage> {
    #[inline]
    pub unsafe fn internal_op_inc_91afd(this: *mut Self) -> *mut Self {
        (*this).p_ = NormalPage::next_page_const((*this).p_);
        this
    }

    #[inline]
    pub unsafe fn internal_op_post_inc_i32_32e5e(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::internal_op_inc_91afd(this);
        tmp
    }

    #[inline]
    pub unsafe fn op_eq(self, rhs: Self) -> bool { rhs.p_ == self.p_ }
}

impl PageIteratorImpl<LargePage, *mut LargePage> {
    #[inline]
    pub unsafe fn internal_op_inc_79d15(this: *mut Self) -> *mut Self {
        (*this).p_ = LargePage::next_page((*this).p_);
        this
    }

    #[inline]
    pub unsafe fn internal_op_post_inc_i32_b3744(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::internal_op_inc_79d15(this);
        tmp
    }
}

impl PageIteratorImpl<NormalPage, *mut NormalPage> {
    #[inline]
    pub unsafe fn internal_op_inc_eee87(this: *mut Self) -> *mut Self {
        (*this).p_ = NormalPage::next_page((*this).p_);
        this
    }

    #[inline]
    pub unsafe fn internal_op_post_inc_i32_97e02(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::internal_op_inc_eee87(this);
        tmp
    }
}

impl OldGenerationMemoryChunkIterator {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self {
            heap_: heap,
            state_: Self::kOldSpace,
            iterator_: variant_PageIterator_LargePageIterator::__Cr_new_T_1199_190ad(PagedSpaceBase::begin(
                Heap::old_space(heap) as *mut PagedSpaceBase,
            )),
        }
    }

    /// Return nullptr when the iterator is done.
    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut MutablePage {
        let on_1 = (*this).state_;
        match on_1 {
            Self::kOldSpace
            | Self::kCodeSpace
            | Self::kLargeObjectSpace
            | Self::kCodeLargeObjectSpace
            | Self::kTrustedSpace
            | Self::kTrustedLargeObjectSpace
            | Self::kFinished => {
                'case: {
                    'case2: {
                        'case3: {
                            'case4: {
                                'case5: {
                                    'case6: {
                                        match on_1 {
                                            Self::kOldSpace => {}
                                            Self::kCodeSpace => break 'case6,
                                            Self::kLargeObjectSpace => break 'case5,
                                            Self::kCodeLargeObjectSpace => break 'case4,
                                            Self::kTrustedSpace => break 'case3,
                                            Self::kTrustedLargeObjectSpace => break 'case2,
                                            _ => break 'case,
                                        }
                                        let iterator =
                                            __Cr_get_T_1393_0fdf7::<
                                                PageIteratorImpl<NormalPage, *mut NormalPage>,
                                                PageIteratorImpl<LargePage, *mut LargePage>,
                                            >(&raw mut (*this).iterator_);
                                        if (*iterator).internal_op_ne_T_const_55b61(PagedSpaceBase::end(
                                            Heap::old_space((*this).heap_) as *mut PagedSpaceBase,
                                        )) {
                                            return PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&mut PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_post_inc_i32_97e02(iterator, 0)) as *mut MutablePage;
                                        }
                                        (*this).state_ = Self::kCodeSpace;
                                        variant_PageIterator_LargePageIterator::op_assign(
                                            &raw mut (*this).iterator_,
                                            &mut PagedSpaceBase::begin(
                                                Heap::code_space((*this).heap_) as *mut PagedSpaceBase
                                            ),
                                        );
                                    }
                                    let iterator = __Cr_get_T_1393_0fdf7::<
                                        PageIteratorImpl<NormalPage, *mut NormalPage>,
                                        PageIteratorImpl<LargePage, *mut LargePage>,
                                    >(&raw mut (*this).iterator_);
                                    if (*iterator).internal_op_ne_T_const_55b61(PagedSpaceBase::end(Heap::code_space(
                                        (*this).heap_,
                                    )
                                        as *mut PagedSpaceBase))
                                    {
                                        return PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&mut PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_post_inc_i32_97e02(iterator, 0)) as *mut MutablePage;
                                    }
                                    (*this).state_ = Self::kLargeObjectSpace;
                                    variant_PageIterator_LargePageIterator::op_assign_da0e(
                                        &raw mut (*this).iterator_,
                                        &mut LargeObjectSpace::begin(
                                            Heap::lo_space((*this).heap_) as *mut LargeObjectSpace
                                        ),
                                    );
                                }
                                let iterator = __Cr_get_T_1393_53ea5::<
                                    PageIteratorImpl<NormalPage, *mut NormalPage>,
                                    PageIteratorImpl<LargePage, *mut LargePage>,
                                >(&raw mut (*this).iterator_);
                                if (*iterator)
                                    .internal_op_ne_T_const_55b61(LargeObjectSpace::end(
                                        Heap::lo_space((*this).heap_) as *mut LargeObjectSpace
                                    ))
                                {
                                    return PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&mut PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_post_inc_i32_b3744(iterator, 0)) as *mut MutablePage;
                                }
                                (*this).state_ = Self::kCodeLargeObjectSpace;
                                variant_PageIterator_LargePageIterator::op_assign_da0e(
                                    &raw mut (*this).iterator_,
                                    &mut LargeObjectSpace::begin(
                                        Heap::code_lo_space((*this).heap_) as *mut LargeObjectSpace
                                    ),
                                );
                            }
                            let iterator = __Cr_get_T_1393_53ea5::<
                                PageIteratorImpl<NormalPage, *mut NormalPage>,
                                PageIteratorImpl<LargePage, *mut LargePage>,
                            >(&raw mut (*this).iterator_);
                            if (*iterator)
                                .internal_op_ne_T_const_55b61(LargeObjectSpace::end(
                                    Heap::code_lo_space((*this).heap_) as *mut LargeObjectSpace
                                ))
                            {
                                return PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(
                                    &mut PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_post_inc_i32_b3744(
                                        iterator, 0,
                                    ),
                                ) as *mut MutablePage;
                            }
                            (*this).state_ = Self::kTrustedSpace;
                            variant_PageIterator_LargePageIterator::op_assign(
                                &raw mut (*this).iterator_,
                                &mut PagedSpaceBase::begin(Heap::trusted_space((*this).heap_) as *mut PagedSpaceBase),
                            );
                        }
                        let iterator = __Cr_get_T_1393_0fdf7::<
                            PageIteratorImpl<NormalPage, *mut NormalPage>,
                            PageIteratorImpl<LargePage, *mut LargePage>,
                        >(&raw mut (*this).iterator_);
                        if (*iterator)
                            .internal_op_ne_T_const_55b61(PagedSpaceBase::end(
                                Heap::trusted_space((*this).heap_) as *mut PagedSpaceBase
                            ))
                        {
                            return PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(
                                &mut PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_post_inc_i32_97e02(
                                    iterator, 0,
                                ),
                            ) as *mut MutablePage;
                        }
                        (*this).state_ = Self::kTrustedLargeObjectSpace;
                        variant_PageIterator_LargePageIterator::op_assign_da0e(
                            &raw mut (*this).iterator_,
                            &mut LargeObjectSpace::begin(Heap::trusted_lo_space((*this).heap_) as *mut LargeObjectSpace),
                        );
                    }
                    let iterator = __Cr_get_T_1393_53ea5::<
                        PageIteratorImpl<NormalPage, *mut NormalPage>,
                        PageIteratorImpl<LargePage, *mut LargePage>,
                    >(&raw mut (*this).iterator_);
                    if (*iterator)
                        .internal_op_ne_T_const_55b61(LargeObjectSpace::end(
                            Heap::trusted_lo_space((*this).heap_) as *mut LargeObjectSpace
                        ))
                    {
                        return PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(
                            &mut PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_post_inc_i32_b3744(
                                iterator, 0,
                            ),
                        ) as *mut MutablePage;
                    }
                    (*this).state_ = Self::kFinished;
                }
                return std::ptr::null_mut::<MutablePage>();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl MemoryChunkIterator {
    #[inline(always)]
    pub unsafe fn HasNext(this: *mut Self) -> bool {
        if !(*this).current_chunk_.is_null() {
            return true;
        }
        while SpaceIterator::HasNext(&raw mut (*this).space_iterator_) {
            let space = SpaceIterator::Next(&raw mut (*this).space_iterator_);
            (*this).current_chunk_ = ((**(space as *const *const Space_vtable)).first_page)(space);
            if !(*this).current_chunk_.is_null() {
                return true;
            }
        }
        false
    }

    #[inline(always)]
    pub unsafe fn Next(this: *mut Self) -> *mut MutablePage {
        let chunk = (*this).current_chunk_;
        (*this).current_chunk_ = ListNode::<MutablePage>::next(MutablePage::list_node(chunk));
        chunk
    }
}

impl SpaceWithLinearArea {
    /// Creates this space and uses the existing `allocator`. It doesn't create a
    /// new MainAllocator instance.
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, id: AllocationSpace, mut free_list: unique_ptr_FreeList) {
        let _free_list = rt::guard(&raw mut free_list);
        *(this as *mut Space) = Space::new(heap, id, unique_ptr_FreeList::new(&raw mut free_list));
        (*this).base.base.vptr = &raw const SpaceWithLinearArea_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl SpaceIterator {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).vptr = &raw const SpaceIterator_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).current_space_ = FIRST_MUTABLE_SPACE as i32;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const SpaceIterator_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn HasNext(this: *mut Self) -> bool {
        while (*this).current_space_ <= LAST_MUTABLE_SPACE as i32 {
            let space = Heap::space((*this).heap_, (*this).current_space_);
            if !space.is_null() {
                return true;
            }
            (*this).current_space_ = (*this).current_space_.wrapping_add(1);
        }
        // No more spaces left.
        false
    }

    pub unsafe fn Next(this: *mut Self) -> *mut Space {
        let space = Heap::space((*this).heap_, {
            let v_1 = (*this).current_space_;
            (*this).current_space_ = v_1.wrapping_add(1);
            v_1
        });
        space
    }
}

/// ----------------------------------------------------------------------------
/// Space is the abstract superclass for all allocation spaces that are not
/// sealed after startup (i.e. not ReadOnlySpace).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Space_vtable {
    pub CommittedMemory: unsafe fn(*const Space) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const Space) -> usize,
    pub Size: unsafe fn(*const Space) -> usize,
    pub destroy: unsafe fn(*mut Space),
    pub delete: unsafe fn(*mut Space),
    pub SizeOfObjects: unsafe fn(*const Space) -> usize,
    pub Available: unsafe fn(*const Space) -> usize,
    pub GetObjectIterator: unsafe fn(*mut Space, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut Space) -> *mut MutablePage,
    pub last_page: unsafe fn(*mut Space) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const Space) -> *const MutablePage,
    pub last_page_2: unsafe fn(*const Space) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut Space) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut Space, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut Space, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut Space, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Space {
    pub base: BaseSpace,
    /// The List manages the pages that belong to the given space.
    pub memory_chunk_list_: List<MutablePage>,
    pub free_list_: unique_ptr_FreeList,
}

pub static Space_VTABLE: rt::Const<(rt::VTable<Space_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Space_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| rt::pure_virtual(),
        Size: |p0| rt::pure_virtual(),
        destroy: Space::dtor,
        delete: |p0| unsafe {
            Space::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: Space::SizeOfObjects,
        Available: |p0| rt::pure_virtual(),
        GetObjectIterator: |p0, p1| rt::pure_virtual(),
        first_page: Space::first_page,
        last_page: Space::last_page,
        first_page_2: Space::first_page_const,
        last_page_2: Space::last_page_const,
        memory_chunk_list: Space::memory_chunk_list,
        InitializePage: Space::InitializePage,
        NotifyBlackAreaCreated: Space::NotifyBlackAreaCreated,
        NotifyBlackAreaDestroyed: Space::NotifyBlackAreaDestroyed,
    },
},));

impl Space {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, id: AllocationSpace, mut free_list: unique_ptr_FreeList) -> Self {
        let _free_list = rt::guard(&raw mut free_list);
        let mut this = Self {
            base: BaseSpace::new(heap, id),
            memory_chunk_list_: List::<MutablePage>::new(),
            free_list_: unique_ptr_FreeList::new(&raw mut free_list),
        };
        this.base.vptr = &raw const Space_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Space_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_FreeList::__Cr_dtor_e449d(&raw mut (*this).free_list_);
        BaseSpace::dtor(this as *mut BaseSpace);
    }

    /// Returns size of objects. Can differ from the allocated size
    /// (e.g. see OldLargeObjectSpace).
    #[inline]
    pub unsafe fn SizeOfObjects(this: *const Self) -> usize {
        ((**(this as *const *const BaseSpace_vtable)).Size)(this as *const BaseSpace)
    }

    #[inline]
    pub unsafe fn first_page(this: *mut Self) -> *mut MutablePage {
        List::<MutablePage>::front(&raw mut (*this).memory_chunk_list_)
    }

    #[inline]
    pub unsafe fn last_page(this: *mut Self) -> *mut MutablePage {
        List::<MutablePage>::back(&raw mut (*this).memory_chunk_list_)
    }

    #[inline]
    pub unsafe fn first_page_const(this: *const Self) -> *const MutablePage {
        List::<MutablePage>::front_const(&raw const (*this).memory_chunk_list_)
    }

    #[inline]
    pub unsafe fn last_page_const(this: *const Self) -> *const MutablePage {
        List::<MutablePage>::back_const(&raw const (*this).memory_chunk_list_)
    }

    #[inline]
    pub unsafe fn memory_chunk_list(this: *mut Self) -> *mut List<MutablePage> { &raw mut (*this).memory_chunk_list_ }

    #[inline]
    pub unsafe fn InitializePage(this: *mut Self, chunk: *mut MutablePage) -> *mut NormalPage {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn NotifyBlackAreaCreated(this: *mut Self, size: usize) {}

    #[inline]
    pub unsafe fn NotifyBlackAreaDestroyed(this: *mut Self, size: usize) {}

    #[inline]
    pub unsafe fn free_list(this: *mut Self) -> *mut FreeList { (*this).free_list_.get() }

    #[inline]
    pub unsafe fn FirstPageAddress(this: *const Self) -> usize {
        BasePage::ChunkAddress(((**(this as *const *const Space_vtable)).first_page_2)(this) as *const BasePage)
    }
}

// -----------------------------------------------------------------------------
// Interface for heap object iterator to be implemented by all object space
// object iterators.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIterator_vtable {
    pub destroy: unsafe fn(*mut ObjectIterator),
    pub delete: unsafe fn(*mut ObjectIterator),
    pub Next: unsafe fn(*mut ObjectIterator) -> Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIterator {
    pub vptr: *const rt::Table,
}

pub static ObjectIterator_VTABLE: rt::Const<(rt::VTable<ObjectIterator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectIterator_vtable {
        destroy: ObjectIterator::dtor,
        delete: |p0| unsafe {
            ObjectIterator::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        Next: |p0| rt::pure_virtual(),
    },
},));

impl ObjectIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ObjectIterator_VTABLE.0.0.slots as *const rt::Table } }

    /// Note: The destructor can not be marked as `= default` as this causes
    /// the compiler on C++20 to define it as `constexpr` resulting in the
    /// compiler producing warnings about undefined inlines for Next()
    /// on classes inheriting from it.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageIteratorImpl<PageType, T> {
    pub p_: T,
    pub _of: std::marker::PhantomData<PageType>,
}

impl<PageType: Copy, T: Copy> PageIteratorImpl<PageType, T> {
    #[inline]
    pub unsafe fn new(p: T) -> Self { Self { p_: p, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> T { (*this).p_ }
}

impl<PageType: Copy> PageIteratorImpl<PageType, *const PageType> {
    #[inline]
    pub unsafe fn internal_op_ne_T_const_fff1b(self, rhs: Self) -> bool { rhs.p_ != self.p_ }
}

impl<PageType: Copy> PageIteratorImpl<PageType, *mut PageType> {
    #[inline]
    pub unsafe fn internal_op_ne_T_const_55b61(self, rhs: Self) -> bool { rhs.p_ != self.p_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageRange {
    pub begin_: *mut NormalPage,
    pub end_: *mut NormalPage,
}

impl PageRange {
    #[inline]
    pub unsafe fn new(begin: *mut NormalPage, end: *mut NormalPage) -> Self { Self { begin_: begin, end_: end } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PageIteratorImpl<NormalPage, *mut NormalPage> {
        PageIteratorImpl::<NormalPage, *mut NormalPage>::new((*this).begin_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> PageIteratorImpl<NormalPage, *mut NormalPage> {
        PageIteratorImpl::<NormalPage, *mut NormalPage>::new((*this).end_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstPageRange {
    pub begin_: *const NormalPage,
    pub end_: *const NormalPage,
}

impl ConstPageRange {
    #[inline]
    pub unsafe fn new(begin: *const NormalPage, end: *const NormalPage) -> Self { Self { begin_: begin, end_: end } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PageIteratorImpl<NormalPage, *const NormalPage> {
        PageIteratorImpl::<NormalPage, *const NormalPage>::new((*this).begin_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> PageIteratorImpl<NormalPage, *const NormalPage> {
        PageIteratorImpl::<NormalPage, *const NormalPage>::new((*this).end_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceWithLinearArea_vtable {
    pub CommittedMemory: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub Size: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub destroy: unsafe fn(*mut SpaceWithLinearArea),
    pub delete: unsafe fn(*mut SpaceWithLinearArea),
    pub SizeOfObjects: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub Available: unsafe fn(*const SpaceWithLinearArea) -> usize,
    pub GetObjectIterator: unsafe fn(*mut SpaceWithLinearArea, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut SpaceWithLinearArea) -> *mut MutablePage,
    pub last_page: unsafe fn(*mut SpaceWithLinearArea) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const SpaceWithLinearArea) -> *const MutablePage,
    pub last_page_2: unsafe fn(*const SpaceWithLinearArea) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut SpaceWithLinearArea) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut SpaceWithLinearArea, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut SpaceWithLinearArea, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut SpaceWithLinearArea, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut SpaceWithLinearArea, *mut MainAllocator) -> *mut AllocatorPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceWithLinearArea {
    pub base: Space,
}

pub static SpaceWithLinearArea_VTABLE: rt::Const<(rt::VTable<SpaceWithLinearArea_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpaceWithLinearArea_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| rt::pure_virtual(),
            Size: |p0| rt::pure_virtual(),
            destroy: SpaceWithLinearArea::dtor,
            delete: |p0| unsafe {
                SpaceWithLinearArea::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
            Available: |p0| rt::pure_virtual(),
            GetObjectIterator: |p0, p1| rt::pure_virtual(),
            first_page: |p0| unsafe { Space::first_page(p0 as *mut Space) },
            last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
            first_page_2: |p0| unsafe { Space::first_page_const(p0 as *const Space) },
            last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            CreateAllocatorPolicy: |p0, p1| rt::pure_virtual(),
        },
    },));

impl SpaceWithLinearArea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Space::dtor(this as *mut Space); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceIterator_vtable {
    pub destroy: unsafe fn(*mut SpaceIterator),
    pub delete: unsafe fn(*mut SpaceIterator),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceIterator {
    pub vptr: *const rt::Table,
    pub heap_: *mut Heap,
    /// from enum AllocationSpace.
    pub current_space_: i32,
}

impl rt::Destroy for SpaceIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceIterator) { SpaceIterator::dtor(this) }
}

pub static SpaceIterator_VTABLE: rt::Const<(rt::VTable<SpaceIterator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpaceIterator_vtable {
        destroy: SpaceIterator::dtor,
        delete: |p0| unsafe {
            SpaceIterator::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// Iterates over all memory chunks in the heap (across all spaces).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkIterator {
    pub space_iterator_: SpaceIterator,
    pub current_chunk_: *mut MutablePage,
}

impl rt::Destroy for MemoryChunkIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryChunkIterator) { MemoryChunkIterator::dtor(this) }
}

impl MemoryChunkIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SpaceIterator::dtor(&raw mut (*this).space_iterator_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        SpaceIterator::ctor(&raw mut (*this).space_iterator_, heap);
        (*this).current_chunk_ = std::ptr::null_mut::<MutablePage>();
    }
}
