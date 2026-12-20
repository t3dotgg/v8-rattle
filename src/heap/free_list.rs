// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/free-list-inl.h, src/heap/free-list.cc, src/heap/free-list.h

use crate::include::v8_internal::{KB, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::unique_ptr::unique_ptr_FreeList;
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_5d25d};
use crate::src::common::code_memory_access::{WritableFreeSpace, WritableJitPage};
use crate::src::common::globals::{kRelaxedLoad, kTaggedSize};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_FreeList_0;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::allocation_result::{AllocationOrigin, allocation_origin};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::PrintF;

impl FreeListCategory {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn is_linked(this: *const Self, owner: *mut FreeList) -> bool {
        !(*this).prev_.is_null()
            || !(*this).next_.is_null()
            || *(&raw mut (*owner).categories_ as *mut *mut Self).offset((*this).type_ as isize) as *const Self == this
    }

    /// Updates |available_|, |length_| and free_list_->Available() after an
    /// allocation of size |allocation_size|.
    #[inline]
    pub unsafe fn UpdateCountersAfterAllocation(this: *mut Self, allocation_size: usize) {
        (*this).available_ = (*this).available_.wrapping_sub(allocation_size as u32);
    }
}

impl FreeList {
    #[inline]
    pub unsafe fn GetPageForCategoryType(this: *mut Self, type_: i32) -> *mut NormalPage {
        let category_top = Self::top(this, type_);
        if !category_top.is_null() {
            NormalPage::FromHeapObject(FreeListCategory::top(category_top).base)
        } else {
            std::ptr::null_mut::<NormalPage>()
        }
    }
}

impl FreeListCategory {
    // -----------------------------------------------------------------------------
    // Free lists for old object spaces implementation

    /// Unlinks the category from the freelist.
    pub unsafe fn Unlink(this: *mut Self, owner: *mut FreeList) {
        if Self::is_linked(this, owner) && !Self::top(this).base.is_null() {
            FreeList::DecreaseAvailableBytes(owner, (*this).available_ as usize);
        }
        Self::set_prev(this, std::ptr::null_mut::<Self>());
        Self::set_next(this, std::ptr::null_mut::<Self>());
    }

    /// Resets all the fields of the category.
    pub unsafe fn Reset(this: *mut Self, owner: *mut FreeList) {
        Self::Unlink(this, owner);
        Self::set_top(this, internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new());
        (*this).available_ = 0;
    }

    pub unsafe fn PickNodeFromList(
        this: *mut Self,
        minimum_size: usize,
        node_size: *mut usize,
    ) -> internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject> {
        let node = Self::top(this);
        let size = FreeSpace::Size(node.op_arrow());
        let _cmp = CmpGTImpl_i32_i32(size, 0);
        rt::check!(_cmp, V8_Fatal, c"size > 0");
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<MemoryChunk>(
            MemoryChunk::FromHeapObject::<FreeSpace>(node),
            MemoryChunk::FromAddress(node.base.address().wrapping_add(size as usize).wrapping_sub(1)),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"MemoryChunk::FromHeapObject(node) == MemoryChunk::FromAddress(node.address() + size - 1)"
        );
        if (size as usize) < minimum_size {
            *node_size = 0;
            return internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new();
        }
        Self::set_top(this, FreeSpace::next(node.op_arrow()));
        *node_size = size as usize;
        Self::UpdateCountersAfterAllocation(this, size as usize);
        node
    }

    /// Picks a node of at least |minimum_size| from the category. Stores the
    /// actual size in |node_size|. Returns nullptr if no node is found.
    pub unsafe fn SearchForNodeInList(
        this: *mut Self,
        heap: *const Heap,
        minimum_size: usize,
        node_size: *mut usize,
    ) -> internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject> {
        let mut prev_non_evac_node = internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new();
        let mut cur_node = Self::top(this);
        while !cur_node.base.is_null() {
            let node_size_int = FreeSpace::size(cur_node.op_arrow(), kRelaxedLoad);
            let _cmp = CmpGTImpl_i32_i32(node_size_int, 0);
            rt::check!(_cmp, V8_Fatal, c"node_size_int > 0");
            let size = node_size_int as usize;
            let _cmp = base_CmpEQImpl_T_T_424_5d25d::<MemoryChunk>(
                MemoryChunk::FromHeapObject::<FreeSpace>(cur_node),
                MemoryChunk::FromAddress(cur_node.base.address().wrapping_add(size).wrapping_sub(1)),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"MemoryChunk::FromHeapObject(cur_node) == MemoryChunk::FromAddress(cur_node.address() + size - 1)"
            );
            if size >= minimum_size {
                Self::UpdateCountersAfterAllocation(this, size);
                if cur_node.base.base.op_eq::<1>(Self::top(this).base.base) {
                    Self::set_top(this, FreeSpace::next(cur_node.op_arrow()));
                }
                if !prev_non_evac_node.base.is_null() {
                    if BasePage::is_executable(MemoryChunk::Metadata(MemoryChunk::FromHeapObject::<FreeSpace>(
                        prev_non_evac_node,
                    ))) {
                        rt::local!(jit_page, WritableJitPage);
                        WritableJitPage::ctor(
                            jit_page,
                            HeapObject::address(prev_non_evac_node.op_arrow() as *const HeapObject),
                            FreeSpace::Size(prev_non_evac_node.op_arrow()) as usize,
                        );
                        let _jit_page = rt::guard(jit_page);
                        let mut free_space = rt::room!(WritableFreeSpace);
                        WritableJitPage::FreeRange(
                            &raw mut free_space,
                            jit_page,
                            HeapObject::address(prev_non_evac_node.op_arrow() as *const HeapObject),
                            FreeSpace::Size(prev_non_evac_node.op_arrow()) as usize,
                        );
                        FreeSpace::SetNext(
                            prev_non_evac_node.op_arrow(),
                            heap,
                            &raw const free_space,
                            FreeSpace::next(cur_node.op_arrow()),
                        );
                    } else {
                        {
                            let mut t_1 = rt::room!(WritableFreeSpace);
                            FreeSpace::SetNext(
                                prev_non_evac_node.op_arrow(),
                                heap,
                                {
                                    WritableFreeSpace::ForNonExecutableMemory(
                                        &raw mut t_1,
                                        HeapObject::address(prev_non_evac_node.op_arrow() as *const HeapObject),
                                        FreeSpace::Size(prev_non_evac_node.op_arrow()) as usize,
                                    );
                                    &raw mut t_1
                                },
                                FreeSpace::next(cur_node.op_arrow()),
                            );
                        }
                    }
                }
                *node_size = size;
                return cur_node;
            }
            prev_non_evac_node = cur_node;
            cur_node = FreeSpace::next(cur_node.op_arrow());
        }
        internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new()
    }

    pub unsafe fn Free(
        this: *mut Self,
        heap: *const Heap,
        writable_free_space: *const WritableFreeSpace,
        mode: FreeMode,
        owner: *mut FreeList,
    ) {
        let free_space = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FreeSpace>(
            HeapObject::FromAddress(WritableFreeSpace::Address(writable_free_space)),
            SourceLocation::CurrentIfDebug(),
        );
        FreeSpace::SetNext(free_space.op_arrow(), heap, writable_free_space, Self::top(this));
        Self::set_top(this, free_space);
        let size_in_bytes = WritableFreeSpace::Size(writable_free_space) as usize;
        (*this).available_ = (*this).available_.wrapping_add(size_in_bytes as u32);
        if mode == kLinkCategory {
            if Self::is_linked(this, owner) {
                FreeList::IncreaseAvailableBytes(owner, size_in_bytes);
            } else {
                FreeList::AddCategory(owner, this);
            }
        }
    }

    pub unsafe fn RepairFreeList(this: *mut Self, heap: *mut Heap) {
        let free_space_map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
            ReadOnlyRoots::new(heap).free_space_map(),
        );
        let mut n = Self::top(this);
        while !n.base.is_null() {
            let map_slot = HeapObject::map_slot(n.op_arrow() as *const HeapObject);
            if map_slot.contains_map_value(kNullAddress) {
                map_slot.store_map(free_space_map);
            }
            n = FreeSpace::next(n.op_arrow());
        }
    }

    /// Relinks the category into the currently owning free list. Requires that the
    /// category is currently unlinked.
    pub unsafe fn Relink(this: *mut Self, owner: *mut FreeList) {
        rt::check!(!Self::is_linked(this, owner), V8_Fatal, c"!is_linked(owner)");
        FreeList::AddCategory(owner, this);
    }
}

impl FreeList {
    pub unsafe fn ctor(this: *mut Self, small_blocks_mode: FreeList_SmallBlocksMode) {
        (*this).min_block_size_ = Self::kMinBlockSize;
        (*this).small_blocks_mode_ = small_blocks_mode;
        (*this).categories_ = [std::ptr::null_mut::<FreeListCategory>(); Self::kNumberOfCategories as usize];
        (*this).available_ = 0;
        (*this).wasted_bytes_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        if (*this).small_blocks_mode_ == free_list_small_blocks_mode::kProhibit {
            (*this).min_block_size_ =
                if (*v8_flags.p()).minor_ms.to_bool() && (*v8_flags.p()).minor_ms_min_lab_size_kb.to_usize() > 0 {
                    (*v8_flags.p()).minor_ms_min_lab_size_kb.to_usize().wrapping_mul(KB as usize)
                } else {
                    Self::kFastPathStart
                };
        }
        Self::Reset(this);
    }

    /// Creates a Freelist of the default class.
    pub unsafe fn CreateFreeList() -> unique_ptr_FreeList {
        make_unique_FreeList_0(free_list_small_blocks_mode::kAllow)
    }

    /// Creates a Freelist for new space.
    pub unsafe fn CreateFreeListForNewSpace() -> unique_ptr_FreeList {
        make_unique_FreeList_0(free_list_small_blocks_mode::kProhibit)
    }

    /// Tries to retrieve a node from the first category in a given |type|.
    /// Returns nullptr if the category is empty or the top entry is smaller
    /// than minimum_size.
    pub unsafe fn TryFindNodeIn(
        this: *mut Self,
        type_: i32,
        minimum_size: usize,
        node_size: *mut usize,
    ) -> internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject> {
        let category = *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize);
        if category.is_null() {
            return internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new();
        }
        let node = FreeListCategory::PickNodeFromList(category, minimum_size, node_size);
        if !node.base.is_null() {
            Self::DecreaseAvailableBytes(this, *node_size);
        }
        if FreeListCategory::is_empty(category) {
            Self::RemoveCategory(this, category);
        }
        node
    }

    /// Searches a given |type| for a node of at least |minimum_size|.
    pub unsafe fn SearchForNodeInList(
        this: *mut Self,
        heap: *const Heap,
        type_: i32,
        minimum_size: usize,
        node_size: *mut usize,
    ) -> internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject> {
        let mut it = FreeList_FreeListCategoryIterator::new(this, type_);
        let mut node = internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new();
        while it.HasNext() {
            let current = FreeList_FreeListCategoryIterator::Next(&raw mut it);
            node = FreeListCategory::SearchForNodeInList(current, heap, minimum_size, node_size);
            if !node.base.is_null() {
                Self::DecreaseAvailableBytes(this, *node_size);
                if FreeListCategory::is_empty(current) {
                    Self::RemoveCategory(this, current);
                }
                return node;
            }
        }
        node
    }

    /// Adds a node on the free list. The block of size {size_in_bytes} starting
    /// at {start} is placed on the free list. The return value is the number of
    /// bytes that were not added to the free list, because the freed memory block
    /// was too small. Bookkeeping information will be written to the block, i.e.,
    /// its contents will be destroyed. The start address should be word aligned,
    /// and the size should be a non-zero multiple of the word size.
    pub unsafe fn Free(
        this: *mut Self,
        isolate: *const Isolate,
        free_space: *const WritableFreeSpace,
        mode: FreeMode,
    ) -> usize {
        let start = WritableFreeSpace::Address(free_space);
        let size_in_bytes = WritableFreeSpace::Size(free_space) as usize;
        let page = NormalPage::FromAddress_Isolate_ptr(isolate, start);
        BasePage::DecreaseAllocatedBytes(page as *mut BasePage, size_in_bytes);
        // Blocks have to be a minimum size to hold free list items.
        if size_in_bytes < (*this).min_block_size_ {
            BasePage::add_wasted_memory(page as *mut BasePage, size_in_bytes);
            return size_in_bytes;
        }
        // Insert other blocks at the head of a free list of the appropriate
        // magnitude.
        let type_ = Self::SelectFreeListCategoryType(this, size_in_bytes);
        FreeListCategory::Free(
            NormalPage::free_list_category(page, type_),
            Isolate::heap_const(isolate),
            free_space,
            mode,
            this,
        );
        // Updating cache
        if mode == kLinkCategory {
            Self::UpdateCacheAfterAddition(this, type_);
        }
        0
    }

    /// Returns a page containing an entry for a given type, or nullptr otherwise.
    pub unsafe fn GetPageForSize(this: *mut Self, size_in_bytes: usize) -> *mut NormalPage {
        let minimum_category = Self::SelectFreeListCategoryType(this, size_in_bytes);
        let mut page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
        let mut cat = minimum_category.wrapping_add(1);
        while page.is_null() && cat <= Self::kLastCategory {
            page = Self::GetPageForCategoryType(this, cat);
            cat = cat.wrapping_add(1);
        }
        if page.is_null() {
            // Might return a page in which |size_in_bytes| will not fit.
            page = Self::GetPageForCategoryType(this, minimum_category);
        }
        page
    }

    /// Allocates a free space node from the free list of at least size_in_bytes
    /// bytes. Returns the actual node size in node_size which can be bigger than
    /// size_in_bytes. This method returns null if the allocation request cannot be
    /// handled by the free list.
    pub unsafe fn Allocate(
        this: *mut Self,
        heap: *const Heap,
        size_in_bytes: usize,
        node_size: *mut usize,
        origin: AllocationOrigin,
    ) -> internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject> {
        let mut node = internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new();
        let mut type_: i32;
        if origin == allocation_origin::kGC {
            type_ = Self::SelectFreeListCategoryType(this, size_in_bytes);
            type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_ as isize);
            while type_ < Self::kLastCategory {
                node = Self::TryFindNodeIn(this, type_, size_in_bytes, node_size);
                if !node.base.is_null() {
                    break;
                }
                type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_.wrapping_add(1) as isize);
            }
            if node.base.is_null() {
                // Searching each element of the last category.
                type_ = Self::kLastCategory;
                node = Self::SearchForNodeInList(this, heap, type_, size_in_bytes, node_size);
            }
        } else {
            // Fast path part 1: searching the last categories
            let mut first_category = Self::SelectFastAllocationFreeListCategoryType(this, size_in_bytes);
            type_ = first_category;
            type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_ as isize);
            while type_ <= Self::kLastCategory {
                node = Self::TryFindNodeIn(this, type_, size_in_bytes, node_size);
                if !node.base.is_null() {
                    break;
                }
                type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_.wrapping_add(1) as isize);
            }
            // Fast path part 2: searching the medium categories for tiny objects
            if (*this).small_blocks_mode_ == free_list_small_blocks_mode::kAllow {
                if node.base.is_null() {
                    if size_in_bytes <= Self::kTinyObjectMaxSize {
                        type_ = (*this).next_nonempty_category[15];
                        while type_ < Self::kFastPathFirstCategory {
                            node = Self::TryFindNodeIn(this, type_, size_in_bytes, node_size);
                            if !node.base.is_null() {
                                break;
                            }
                            type_ = *(&raw mut (*this).next_nonempty_category as *mut i32)
                                .offset(type_.wrapping_add(1) as isize);
                        }
                        first_category = Self::kFastPathFallBackTiny;
                    }
                }
            }
            // Searching the last category
            if node.base.is_null() {
                // Searching each element of the last category.
                type_ = Self::kLastCategory;
                node = Self::SearchForNodeInList(this, heap, type_, size_in_bytes, node_size);
            }
            // Finally, search the most precise category
            if node.base.is_null() {
                type_ = Self::SelectFreeListCategoryType(this, size_in_bytes);
                type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_ as isize);
                while type_ < first_category {
                    node = Self::TryFindNodeIn(this, type_, size_in_bytes, node_size);
                    if !node.base.is_null() {
                        break;
                    }
                    type_ =
                        *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_.wrapping_add(1) as isize);
                }
            }
        }
        if !node.base.is_null() {
            if (*(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize)).is_null() {
                Self::UpdateCacheAfterRemoval(this, type_);
            }
            BasePage::IncreaseAllocatedBytes(NormalPage::FromHeapObject(node.base) as *mut BasePage, *node_size);
        }
        node
    }

    // ------------------------------------------------
    // Generic FreeList methods (non alloc/free related)

    pub unsafe fn Reset(this: *mut Self) {
        Self::ResetCache(this);
        Self::internal_ForAllFreeListCategories_Lambda_Lambda_233_22064(this, FreeList_Reset_Lambda { this_: this });
        for i in kFirstCategory..Self::kNumberOfCategories {
            *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(i as isize) =
                std::ptr::null_mut::<FreeListCategory>();
        }
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).wasted_bytes_, 0);
        (*this).available_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList_Reset_Lambda {
    pub this_: *mut FreeList,
}

impl FreeList_Reset_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FreeListCategory::Reset(category, (*this).this_);
    }
}

impl FreeList {
    pub unsafe fn ResetForNonBlackAllocatedPages(this: *mut Self) {
        Self::ResetCache(this);
        Self::internal_ForAllFreeListCategories_Lambda_Lambda_233_6df92(
            this,
            FreeList_ResetForNonBlackAllocatedPages_Lambda { this_: this },
        );
        for i in kFirstCategory..Self::kNumberOfCategories {
            *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(i as isize) =
                std::ptr::null_mut::<FreeListCategory>();
        }
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).wasted_bytes_, 0);
        (*this).available_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList_ResetForNonBlackAllocatedPages_Lambda {
    pub this_: *mut FreeList,
}

impl FreeList_ResetForNonBlackAllocatedPages_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        if !FreeListCategory::is_empty(category) {
            let chunk = MemoryChunk::FromHeapObject::<FreeSpace>(FreeListCategory::top(category));
            if MemoryChunk::IsBlackAllocated(chunk) {
                FreeListCategory::Unlink(category, (*this).this_);
                return;
            }
        }
        FreeListCategory::Reset(category, (*this).this_);
    }
}

impl FreeList {
    pub unsafe fn EvictFreeListItems(this: *mut Self, page: *mut NormalPage) {
        let mut sum: usize = 0;
        NormalPage::internal_ForAllFreeListCategories_Lambda_Lambda_38_54a7f(
            page,
            FreeList_EvictFreeListItems_Lambda { this_: this, sum: &raw mut sum },
        );
        BasePage::add_wasted_memory(page as *mut BasePage, sum);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList_EvictFreeListItems_Lambda {
    pub this_: *mut FreeList,
    pub sum: *mut usize,
}

impl FreeList_EvictFreeListItems_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        *(*this).sum = (*(*this).sum).wrapping_add(FreeListCategory::available(category) as usize);
        FreeList::RemoveCategory((*this).this_, category);
        FreeListCategory::Reset(category, (*this).this_);
    }
}

impl FreeList {
    /// Used after booting the VM.
    pub unsafe fn RepairLists(this: *mut Self, heap: *mut Heap) {
        Self::internal_ForAllFreeListCategories_Lambda_Lambda_233_403db(this, FreeList_RepairLists_Lambda { heap });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList_RepairLists_Lambda {
    pub heap: *mut Heap,
}

impl FreeList_RepairLists_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FreeListCategory::RepairFreeList(category, (*this).heap);
    }
}

impl FreeList {
    pub unsafe fn AddCategory(this: *mut Self, category: *mut FreeListCategory) -> bool {
        let type_ = (*category).type_;
        let top = *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize);
        if FreeListCategory::is_empty(category) {
            return false;
        }
        // Common double-linked list insertion.
        if !top.is_null() {
            FreeListCategory::set_prev(top, category);
        }
        FreeListCategory::set_next(category, top);
        *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize) = category;
        Self::IncreaseAvailableBytes(this, FreeListCategory::available(category) as usize);
        // Updating cache
        Self::UpdateCacheAfterAddition(this, type_);
        true
    }

    pub unsafe fn RemoveCategory(this: *mut Self, category: *mut FreeListCategory) {
        let type_ = (*category).type_;
        let top = *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize);
        if FreeListCategory::is_linked(category, this) {
            Self::DecreaseAvailableBytes(this, FreeListCategory::available(category) as usize);
        }
        // Common double-linked list removal.
        if top == category {
            *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize) =
                FreeListCategory::next(category);
        }
        if !FreeListCategory::prev(category).is_null() {
            FreeListCategory::set_next(FreeListCategory::prev(category), FreeListCategory::next(category));
        }
        if !FreeListCategory::next(category).is_null() {
            FreeListCategory::set_prev(FreeListCategory::next(category), FreeListCategory::prev(category));
        }
        FreeListCategory::set_next(category, std::ptr::null_mut::<FreeListCategory>());
        FreeListCategory::set_prev(category, std::ptr::null_mut::<FreeListCategory>());
        // Updating cache
        if (*(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize)).is_null() {
            Self::UpdateCacheAfterRemoval(this, type_);
        }
    }

    pub unsafe fn PrintCategories(this: *mut Self, type_: i32) {
        let mut it = FreeList_FreeListCategoryIterator::new(this, type_);
        PrintF(
            c"FreeList[%p, top=%p, %d] ".as_ptr(),
            rt::va!(
                this as *mut rt::c_void,
                *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize) as *mut rt::c_void,
                type_
            ),
        );
        while it.HasNext() {
            let current = FreeList_FreeListCategoryIterator::Next(&raw mut it);
            PrintF(c"%p -> ".as_ptr(), rt::va!(current as *mut rt::c_void));
        }
        PrintF(c"null\n".as_ptr(), rt::va!());
    }
}

impl FreeListCategory {
    pub unsafe fn SumFreeList(this: *mut Self) -> usize {
        let mut sum: usize = 0;
        let mut cur = Self::top(this);
        while !cur.base.is_null() {
            // We can't use "cur->map()" here because both cur's map and the
            // root can be null during bootstrapping.
            sum = sum.wrapping_add(FreeSpace::size(cur.op_arrow(), kRelaxedLoad) as usize);
            cur = FreeSpace::next(cur.op_arrow());
        }
        sum
    }

    pub unsafe fn FreeListLength(this: *mut Self) -> i32 {
        let mut length: i32 = 0;
        let mut cur = Self::top(this);
        while !cur.base.is_null() {
            length = length.wrapping_add(1);
            cur = FreeSpace::next(cur.op_arrow());
        }
        length
    }
}

pub const kFirstCategory: i32 = 0;

pub const kInvalidCategory: i32 = -1;

pub type FreeMode = u32;
pub const kLinkCategory: FreeMode = 0;
pub const kDoNotLinkCategory: FreeMode = 1;

/// A free list category maintains a linked list of free memory blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListCategory {
    /// |type_|: The type of this free list category.
    pub type_: i32,
    /// |available_|: Total available bytes in all blocks of this free list
    /// category.
    pub available_: u32,
    /// |top_|: Points to the top FreeSpace in the free list category.
    pub top_: internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject>,
    pub prev_: *mut FreeListCategory,
    pub next_: *mut FreeListCategory,
}

impl FreeListCategory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: kInvalidCategory,
            available_: 0,
            top_: internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new(),
            prev_: std::ptr::null_mut::<Self>(),
            next_: std::ptr::null_mut::<Self>(),
        }
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, type_: i32) {
        (*this).type_ = type_;
        (*this).available_ = 0;
        (*this).prev_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
    }

    #[inline]
    pub unsafe fn is_empty(this: *mut Self) -> bool { Self::top(this).base.is_null() }

    #[inline]
    pub unsafe fn available(this: *const Self) -> u32 { (*this).available_ }

    #[inline]
    pub unsafe fn top(this: *mut Self) -> internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject> { (*this).top_ }

    #[inline]
    pub unsafe fn set_top(this: *mut Self, top: internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject>) {
        (*this).top_ = top;
    }

    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut Self { (*this).prev_ }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, prev: *mut Self) { (*this).prev_ = prev; }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut Self { (*this).next_ }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut Self) { (*this).next_ = next; }
}

/// A free list maintains free blocks of memory. The free list is organized in
/// a way to encourage objects allocated around the same time to be near each
/// other. The normal way to allocate is intended to be by bumping a 'top'
/// pointer until it hits a 'limit' pointer.  When the limit is hit we need to
/// find a new space to allocate from. This is done with the free list, which is
/// divided up into rough categories to cut down on waste. Having finer
/// categories would scatter allocation more.
///
/// Uses 24 Freelists: one per 16 bytes between 24 and 256, and then a few ones
/// for larger sizes. See the variable |categories_min| for the size of each
/// Freelist.
///
/// Uses a cache (|next_nonempty_category|) to know which categories are empty.
/// It is maintained in a way such that for each category c,
/// next_nonempty_category[c] contains the first non-empty category greater or
/// equal to c, that may hold an object of size c.
///
/// Allocation is done using different strategies depending on AllocationOrigin:
/// - In the GC (AllocationOrigin::kGC): Uses a best-fit strategy (considering
///   only the first element of each category though) to reduce fragmentation.
/// - Otherwise: Uses a fast path that overallocates by at least 1.85k bytes. The
///   idea of this 1.85k (= 2048 - 128) is that for tiny objects (size <= 128
///   bytes), the first category considered is the 18th (which holds objects of
///   2k to 4k), while for larger objects, the first category considered will be
///   one that guarantees a 1.85k+ bytes overallocation. A secondary fast path is
///   used for tiny objects (size <= 128) when SmallBlocksMode::kAllow is used,
///   in order to consider categories from 256 to 2048 bytes for them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList {
    pub min_block_size_: usize,
    pub small_blocks_mode_: FreeList_SmallBlocksMode,
    /// The cache is overallocated by one so that the last element is always
    /// defined, and when updating the cache, we can always use cache[i+1] as long
    /// as i is < kNumberOfCategories.
    pub next_nonempty_category: [i32; (FreeList::kNumberOfCategories + 1) as usize],
    pub categories_: [*mut FreeListCategory; FreeList::kNumberOfCategories as usize],
    /// The number of bytes in this freelist that are available for allocation.
    pub available_: usize,
    /// Number of wasted bytes in this free list that are not available for
    /// allocation.
    pub wasted_bytes_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

pub type FreeList_SmallBlocksMode = i32;
pub mod free_list_small_blocks_mode {
    pub const kAllow: i32 = 0;
    pub const kProhibit: i32 = 1;
}

impl FreeList {
    /// Return the number of bytes available on the free list.
    #[inline]
    pub unsafe fn Available(this: *mut Self) -> usize { (*this).available_ }

    /// Update number of available  bytes on the Freelists.
    #[inline]
    pub unsafe fn IncreaseAvailableBytes(this: *mut Self, bytes: usize) {
        (*this).available_ = (*this).available_.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn DecreaseAvailableBytes(this: *mut Self, bytes: usize) {
        (*this).available_ = (*this).available_.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn wasted_bytes(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).wasted_bytes_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn increase_wasted_bytes(this: *mut Self, bytes: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).wasted_bytes_.base,
            bytes,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn decrease_wasted_bytes(this: *mut Self, bytes: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            &raw mut (*this).wasted_bytes_.base,
            bytes,
            memory_order_relaxed,
        );
    }

    pub const kNumberOfCategories: i32 = 24;

    pub const kLastCategory: i32 = Self::kNumberOfCategories - 1;
}

pub static FreeList_kLastCategory_: rt::Const<i32> = rt::Const::new(FreeList::kLastCategory);

impl FreeList {
    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_i32_Lambda_223_a1be1(
        this: *mut Self,
        type_: i32,
        callback: FreeList_Reset_Lambda,
    ) {
        let mut current = *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize);
        while !current.is_null() {
            let next = FreeListCategory::next(current);
            FreeList_Reset_Lambda::call(&raw const callback, current);
            current = next;
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_i32_Lambda_223_40515(
        this: *mut Self,
        type_: i32,
        callback: FreeList_ResetForNonBlackAllocatedPages_Lambda,
    ) {
        let mut current = *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize);
        while !current.is_null() {
            let next = FreeListCategory::next(current);
            FreeList_ResetForNonBlackAllocatedPages_Lambda::call(&raw const callback, current);
            current = next;
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_i32_Lambda_223_bfc47(
        this: *mut Self,
        type_: i32,
        callback: FreeList_RepairLists_Lambda,
    ) {
        let mut current = *(&raw mut (*this).categories_ as *mut *mut FreeListCategory).offset(type_ as isize);
        while !current.is_null() {
            let next = FreeListCategory::next(current);
            FreeList_RepairLists_Lambda::call(&raw const callback, current);
            current = next;
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_233_22064(
        this: *mut Self,
        callback: FreeList_Reset_Lambda,
    ) {
        for i in kFirstCategory..Self::kNumberOfCategories {
            Self::internal_ForAllFreeListCategories_Lambda_i32_Lambda_223_a1be1(this, i, callback);
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_233_6df92(
        this: *mut Self,
        callback: FreeList_ResetForNonBlackAllocatedPages_Lambda,
    ) {
        for i in kFirstCategory..Self::kNumberOfCategories {
            Self::internal_ForAllFreeListCategories_Lambda_i32_Lambda_223_40515(this, i, callback);
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_233_403db(
        this: *mut Self,
        callback: FreeList_RepairLists_Lambda,
    ) {
        for i in kFirstCategory..Self::kNumberOfCategories {
            Self::internal_ForAllFreeListCategories_Lambda_i32_Lambda_223_bfc47(this, i, callback);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList_FreeListCategoryIterator {
    pub current_: *mut FreeListCategory,
}

impl FreeList_FreeListCategoryIterator {
    #[inline]
    pub unsafe fn new(free_list: *mut FreeList, type_: i32) -> Self {
        Self { current_: *(&raw mut (*free_list).categories_ as *mut *mut FreeListCategory).offset(type_ as isize) }
    }

    #[inline]
    pub unsafe fn HasNext(self) -> bool { !self.current_.is_null() }

    #[inline]
    pub unsafe fn Next(this: *mut Self) -> *mut FreeListCategory {
        let tmp = (*this).current_;
        (*this).current_ = FreeListCategory::next((*this).current_);
        tmp
    }
}

impl FreeList {
    pub const kMinBlockSize: usize = (3 * kTaggedSize) as usize;

    /// Largest size for which categories are still precise, and for which we can
    /// therefore compute the category in constant time.
    pub const kPreciseCategoryMaxSize: usize = 256;
}

/// Categories boundaries generated with:
/// perl -E '
///      @cat = (24, map {$_*16} 2..16, 48, 64);
///      while ($cat[-1] <= 32768) {
///        push @cat, $cat[-1]*2
///      }
///      say join ", ", @cat;
///      say "\n", scalar @cat'
pub static FreeList_categories_min: rt::Const<[u32; 24]> = rt::Const::new([
    24, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256, 512, 1024, 2048, 4096, 8192, 16384,
    32768, 65536,
]);

impl FreeList {
    /// Objects in the 18th category are at least 2048 bytes
    pub const kFastPathFirstCategory: i32 = 18;

    pub const kFastPathStart: usize = 2048;

    pub const kTinyObjectMaxSize: usize = 128;

    pub const kFastPathOffset: usize = Self::kFastPathStart - Self::kTinyObjectMaxSize;

    /// Objects in the 15th category are at least 256 bytes
    pub const kFastPathFallBackTiny: i32 = 15;

    /// Returns the smallest category in which an object of |size_in_bytes| could
    /// fit.
    #[inline]
    pub unsafe fn SelectFreeListCategoryType(this: *mut Self, size_in_bytes: usize) -> i32 {
        if size_in_bytes <= Self::kPreciseCategoryMaxSize {
            if size_in_bytes < (*FreeList_categories_min.p())[1] as usize {
                return 0;
            }
            return ((size_in_bytes >> 4) as i32).wrapping_sub(1);
        }
        for cat in ((Self::kPreciseCategoryMaxSize >> 4) - 1) as i32..Self::kLastCategory {
            if size_in_bytes
                < *(FreeList_categories_min.p() as *const u32).offset(cat.wrapping_add(1) as isize) as usize
            {
                return cat;
            }
        }
        Self::kLastCategory
    }

    #[inline]
    pub unsafe fn SelectFastAllocationFreeListCategoryType(this: *mut Self, mut size_in_bytes: usize) -> i32 {
        if size_in_bytes >= (*FreeList_categories_min.p())[23] as usize {
            return Self::kLastCategory;
        }
        size_in_bytes = size_in_bytes.wrapping_add(Self::kFastPathOffset);
        for cat in Self::kFastPathFirstCategory..Self::kLastCategory {
            if size_in_bytes <= *(FreeList_categories_min.p() as *const u32).offset(cat as isize) as usize {
                return cat;
            }
        }
        Self::kLastCategory
    }

    /// Updates the cache after adding something in the category |cat|.
    #[inline]
    pub unsafe fn UpdateCacheAfterAddition(this: *mut Self, cat: i32) {
        let mut i = cat;
        while i >= kFirstCategory && *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) > cat {
            *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) = cat;
            i = i.wrapping_sub(1);
        }
    }

    /// Updates the cache after emptying category |cat|.
    #[inline]
    pub unsafe fn UpdateCacheAfterRemoval(this: *mut Self, cat: i32) {
        let mut i = cat;
        while i >= kFirstCategory && *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) == cat {
            *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) =
                *(&raw mut (*this).next_nonempty_category as *mut i32).offset(cat.wrapping_add(1) as isize);
            i = i.wrapping_sub(1);
        }
    }

    #[inline]
    pub unsafe fn ResetCache(this: *mut Self) {
        for i in 0..Self::kNumberOfCategories {
            *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) = Self::kNumberOfCategories;
        }
        // Setting the after-last element as well, as explained in the cache's
        // declaration.
        (*this).next_nonempty_category[24] = Self::kNumberOfCategories;
    }

    #[inline]
    pub unsafe fn top(this: *const Self, type_: i32) -> *mut FreeListCategory {
        *(&raw const (*this).categories_ as *const *mut FreeListCategory).offset(type_ as isize)
    }
}
