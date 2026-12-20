// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/free-list-inl.h, src/heap/free-list.cc, src/heap/free-list.h

use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::lib::atomic::{AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_RELAXED};
use crate::lib::memory::UniquePtrFreeList;
use crate::src::base::logging::{check, cmp_eq_impl_ptr_ptr, cmp_gt_impl, v8_fatal};
use crate::src::common::code_memory_access::{WritableFreeSpace, WritableJitPage};
use crate::src::common::globals::{RELAXED_LOAD, TAGGED_SIZE};
use crate::src::copies::lib::memory::make_unique_free_list;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::casting::cast;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::print_f;
#[cfg(feature = "tests")]
use crate::test_::cctest::heap::heap_utils;

pub const FIRST_CATEGORY: i32 = 0;

pub const INVALID_CATEGORY: i32 = -1;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FreeMode {
    LinkCategory,
    DoNotLinkCategory,
}

/// A free list category maintains a linked list of free memory blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListCategory {
    /// |type_|: The type of this free list category.
    pub type_: i32,
    /// |available|: Total available bytes in all blocks of this free list
    /// category.
    pub available: u32,
    /// |top|: Points to the top FreeSpace in the free list category.
    pub top: Tagged<FreeSpace>,
    pub prev: *mut FreeListCategory,
    pub next: *mut FreeListCategory,
}

impl FreeListCategory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: INVALID_CATEGORY,
            available: 0,
            top: <Tagged<FreeSpace>>::new(),
            prev: std::ptr::null_mut::<Self>(),
            next: std::ptr::null_mut::<Self>(),
        }
    }

    #[inline]
    pub unsafe fn initialize(this: *mut Self, type_: i32) {
        (*this).type_ = type_;
        (*this).available = 0;
        (*this).prev = std::ptr::null_mut::<Self>();
        (*this).next = std::ptr::null_mut::<Self>();
    }

    #[inline]
    pub unsafe fn is_empty(this: *mut Self) -> bool { Self::top(this).base.is_null() }

    #[inline]
    pub unsafe fn available(this: *const Self) -> u32 { (*this).available }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn iterate_nodes_for_testing<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: heap_utils::Call,
    {
        let mut cur_node = Self::top(this);
        while !cur_node.base.is_null() {
            <Callback as heap_utils::Call>::call(&raw const callback, cur_node);
            cur_node = FreeSpace::next(cur_node.arrow());
        }
    }

    #[inline]
    pub unsafe fn top(this: *mut Self) -> Tagged<FreeSpace> { (*this).top }

    #[inline]
    pub unsafe fn set_top(this: *mut Self, top: Tagged<FreeSpace>) { (*this).top = top; }

    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut Self { (*this).prev }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, prev: *mut Self) { (*this).prev = prev; }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut Self { (*this).next }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut Self) { (*this).next = next; }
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
/// - In the GC (AllocationOrigin::GC): Uses a best-fit strategy (considering
///   only the first element of each category though) to reduce fragmentation.
/// - Otherwise: Uses a fast path that overallocates by at least 1.85k bytes. The
///   idea of this 1.85k (= 2048 - 128) is that for tiny objects (size <= 128
///   bytes), the first category considered is the 18th (which holds objects of
///   2k to 4k), while for larger objects, the first category considered will be
///   one that guarantees a 1.85k+ bytes overallocation. A secondary fast path is
///   used for tiny objects (size <= 128) when SmallBlocksMode::Allow is used,
///   in order to consider categories from 256 to 2048 bytes for them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList {
    pub min_block_size: usize,
    pub small_blocks_mode: SmallBlocksMode,
    /// The cache is overallocated by one so that the last element is always
    /// defined, and when updating the cache, we can always use cache[i+1] as long
    /// as i is < NUMBER_OF_CATEGORIES.
    pub next_nonempty_category: [i32; (FreeList::NUMBER_OF_CATEGORIES + 1) as usize],
    pub categories: [*mut FreeListCategory; FreeList::NUMBER_OF_CATEGORIES as usize],
    /// The number of bytes in this freelist that are available for allocation.
    pub available: usize,
    /// Number of wasted bytes in this free list that are not available for
    /// allocation.
    pub wasted_bytes: AtomicUsize,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SmallBlocksMode {
    Allow,
    Prohibit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListCategoryIterator {
    pub current: *mut FreeListCategory,
}

impl FreeListCategoryIterator {
    #[inline]
    pub unsafe fn new(free_list: *mut FreeList, type_: i32) -> Self {
        Self { current: *(&raw mut (*free_list).categories as *mut *mut FreeListCategory).offset(type_ as isize) }
    }

    #[inline]
    pub unsafe fn has_next(self) -> bool { !self.current.is_null() }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut FreeListCategory {
        let tmp = (*this).current;
        (*this).current = FreeListCategory::next((*this).current);
        tmp
    }
}

impl FreeList {
    /// Return the number of bytes available on the free list.
    #[inline]
    pub unsafe fn available(this: *mut Self) -> usize { (*this).available }

    /// Update number of available  bytes on the Freelists.
    #[inline]
    pub unsafe fn increase_available_bytes(this: *mut Self, bytes: usize) {
        (*this).available = (*this).available.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn decrease_available_bytes(this: *mut Self, bytes: usize) {
        (*this).available = (*this).available.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn wasted_bytes(this: *const Self) -> usize {
        AtomicBaseUsize::load(&raw const (*this).wasted_bytes.base.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn increase_wasted_bytes(this: *mut Self, bytes: usize) {
        AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).wasted_bytes.base, bytes, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn decrease_wasted_bytes(this: *mut Self, bytes: usize) {
        AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).wasted_bytes.base, bytes, MEMORY_ORDER_RELAXED);
    }

    pub const NUMBER_OF_CATEGORIES: i32 = 24;

    pub const LAST_CATEGORY: i32 = Self::NUMBER_OF_CATEGORIES - 1;
}

pub static LAST_CATEGORY_STATIC: rt::Const<i32> = rt::Const::new(FreeList::LAST_CATEGORY);

impl FreeList {
    #[inline]
    pub unsafe fn for_all_free_list_categories_i32<Callback: Copy>(this: *mut Self, type_: i32, callback: Callback)
    where
        Callback: Call_2,
    {
        let mut current = *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize);
        while !current.is_null() {
            let next = FreeListCategory::next(current);
            <Callback as Call_2>::call(&raw const callback, current);
            current = next;
        }
    }

    #[inline]
    pub unsafe fn for_all_free_list_categories<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call_2,
    {
        for i in FIRST_CATEGORY..Self::NUMBER_OF_CATEGORIES {
            Self::for_all_free_list_categories_i32::<Callback>(this, i, callback);
        }
    }

    pub const MIN_BLOCK_SIZE: usize = (3 * TAGGED_SIZE) as usize;

    /// Largest size for which categories are still precise, and for which we can
    /// therefore compute the category in constant time.
    pub const PRECISE_CATEGORY_MAX_SIZE: usize = 256;
}

/// Categories boundaries generated with:
/// perl -E '
///      @cat = (24, map {$_*16} 2..16, 48, 64);
///      while ($cat[-1] <= 32768) {
///        push @cat, $cat[-1]*2
///      }
///      say join ", ", @cat;
///      say "\n", scalar @cat'
pub static CATEGORIES_MIN: rt::Const<[u32; 24]> = rt::Const::new([
    24, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256, 512, 1024, 2048, 4096, 8192, 16384,
    32768, 65536,
]);

impl FreeList {
    /// Objects in the 18th category are at least 2048 bytes
    pub const FAST_PATH_FIRST_CATEGORY: i32 = 18;

    pub const FAST_PATH_START: usize = 2048;

    pub const TINY_OBJECT_MAX_SIZE: usize = 128;

    pub const FAST_PATH_OFFSET: usize = Self::FAST_PATH_START - Self::TINY_OBJECT_MAX_SIZE;

    /// Objects in the 15th category are at least 256 bytes
    pub const FAST_PATH_FALL_BACK_TINY: i32 = 15;

    /// Returns the smallest category in which an object of |size_in_bytes| could
    /// fit.
    #[inline]
    pub unsafe fn select_free_list_category_type(this: *mut Self, size_in_bytes: usize) -> i32 {
        if size_in_bytes <= Self::PRECISE_CATEGORY_MAX_SIZE {
            if size_in_bytes < (*CATEGORIES_MIN.p())[1] as usize {
                return 0;
            }
            return (size_in_bytes >> 4) as i32 - 1;
        }
        for cat in ((Self::PRECISE_CATEGORY_MAX_SIZE >> 4) - 1) as i32..Self::LAST_CATEGORY {
            if size_in_bytes < *(CATEGORIES_MIN.p() as *const u32).offset((cat + 1) as isize) as usize {
                return cat;
            }
        }
        Self::LAST_CATEGORY
    }

    #[inline]
    pub unsafe fn select_fast_allocation_free_list_category_type(this: *mut Self, mut size_in_bytes: usize) -> i32 {
        if size_in_bytes >= (*CATEGORIES_MIN.p())[23] as usize {
            return Self::LAST_CATEGORY;
        }
        size_in_bytes += Self::FAST_PATH_OFFSET;
        for cat in Self::FAST_PATH_FIRST_CATEGORY..Self::LAST_CATEGORY {
            if size_in_bytes <= *(CATEGORIES_MIN.p() as *const u32).offset(cat as isize) as usize {
                return cat;
            }
        }
        Self::LAST_CATEGORY
    }

    /// Updates the cache after adding something in the category |cat|.
    #[inline]
    pub unsafe fn update_cache_after_addition(this: *mut Self, cat: i32) {
        let mut i = cat;
        while i >= FIRST_CATEGORY && *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) > cat {
            *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) = cat;
            i -= 1;
        }
    }

    /// Updates the cache after emptying category |cat|.
    #[inline]
    pub unsafe fn update_cache_after_removal(this: *mut Self, cat: i32) {
        let mut i = cat;
        while i >= FIRST_CATEGORY && *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) == cat {
            *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) =
                *(&raw mut (*this).next_nonempty_category as *mut i32).offset(cat.wrapping_add(1) as isize);
            i -= 1;
        }
    }

    #[inline]
    pub unsafe fn reset_cache(this: *mut Self) {
        for i in 0..Self::NUMBER_OF_CATEGORIES {
            *(&raw mut (*this).next_nonempty_category as *mut i32).offset(i as isize) = Self::NUMBER_OF_CATEGORIES;
        }
        // Setting the after-last element as well, as explained in the cache's
        // declaration.
        (*this).next_nonempty_category[24] = Self::NUMBER_OF_CATEGORIES;
    }

    #[inline]
    pub unsafe fn top(this: *const Self, type_: i32) -> *mut FreeListCategory {
        *(&raw const (*this).categories as *const *mut FreeListCategory).offset(type_ as isize)
    }
}

impl FreeListCategory {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn is_linked(this: *const Self, owner: *mut FreeList) -> bool {
        !(*this).prev.is_null()
            || !(*this).next.is_null()
            || *(&raw mut (*owner).categories as *mut *mut Self).offset((*this).type_ as isize) as *const Self == this
    }

    /// Updates |available|, |length| and free_list->available() after an
    /// allocation of size |allocation_size|.
    #[inline]
    pub unsafe fn update_counters_after_allocation(this: *mut Self, allocation_size: usize) {
        (*this).available = (*this).available.wrapping_sub(allocation_size as u32);
    }
}

impl FreeList {
    #[inline]
    pub unsafe fn get_page_for_category_type(this: *mut Self, type_: i32) -> *mut NormalPage {
        let category_top = Self::top(this, type_);
        if !category_top.is_null() {
            NormalPage::from_heap_object(FreeListCategory::top(category_top).base)
        } else {
            std::ptr::null_mut::<NormalPage>()
        }
    }
}

impl FreeListCategory {
    // -----------------------------------------------------------------------------
    // Free lists for old object spaces implementation

    /// Unlinks the category from the freelist.
    pub unsafe fn unlink(this: *mut Self, owner: *mut FreeList) {
        if Self::is_linked(this, owner) && !Self::top(this).base.is_null() {
            FreeList::decrease_available_bytes(owner, (*this).available as usize);
        }
        Self::set_prev(this, std::ptr::null_mut::<Self>());
        Self::set_next(this, std::ptr::null_mut::<Self>());
    }

    /// Resets all the fields of the category.
    pub unsafe fn reset(this: *mut Self, owner: *mut FreeList) {
        Self::unlink(this, owner);
        Self::set_top(this, <Tagged<FreeSpace>>::new());
        (*this).available = 0;
    }

    pub unsafe fn pick_node_from_list(
        this: *mut Self,
        minimum_size: usize,
        node_size: *mut usize,
    ) -> Tagged<FreeSpace> {
        let node = Self::top(this);
        let size = FreeSpace::size(node.arrow());
        let _cmp = cmp_gt_impl(size, 0);
        rt::check!(_cmp, v8_fatal, c"size > 0");
        let _cmp = cmp_eq_impl_ptr_ptr::<MemoryChunk>(
            MemoryChunk::from_heap_object::<FreeSpace>(node),
            MemoryChunk::from_address(node.base.address().wrapping_add(size as usize).wrapping_sub(1)),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"MemoryChunk::FromHeapObject(node) == MemoryChunk::FromAddress(node.address() + size - 1)"
        );
        if (size as usize) < minimum_size {
            *node_size = 0;
            return <Tagged<FreeSpace>>::new();
        }
        Self::set_top(this, FreeSpace::next(node.arrow()));
        *node_size = size as usize;
        Self::update_counters_after_allocation(this, size as usize);
        node
    }

    /// Picks a node of at least |minimum_size| from the category. Stores the
    /// actual size in |node_size|. Returns nullptr if no node is found.
    pub unsafe fn search_for_node_in_list(
        this: *mut Self,
        heap: *const Heap,
        minimum_size: usize,
        node_size: *mut usize,
    ) -> Tagged<FreeSpace> {
        let mut prev_non_evac_node = <Tagged<FreeSpace>>::new();
        let mut cur_node = Self::top(this);
        while !cur_node.base.is_null() {
            let node_size_int = FreeSpace::size_with_relaxed_load_tag(cur_node.arrow(), RELAXED_LOAD);
            let _cmp = cmp_gt_impl(node_size_int, 0);
            rt::check!(_cmp, v8_fatal, c"node_size_int > 0");
            let size = node_size_int as usize;
            let _cmp = cmp_eq_impl_ptr_ptr::<MemoryChunk>(
                MemoryChunk::from_heap_object::<FreeSpace>(cur_node),
                MemoryChunk::from_address(cur_node.base.address().wrapping_add(size).wrapping_sub(1)),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"MemoryChunk::FromHeapObject(cur_node) == MemoryChunk::FromAddress(cur_node.address() + size - 1)"
            );
            if size >= minimum_size {
                Self::update_counters_after_allocation(this, size);
                if cur_node.base.base.eq(Self::top(this).base.base) {
                    Self::set_top(this, FreeSpace::next(cur_node.arrow()));
                }
                if !prev_non_evac_node.base.is_null() {
                    if BasePage::is_executable(MemoryChunk::metadata(MemoryChunk::from_heap_object::<FreeSpace>(
                        prev_non_evac_node,
                    ))) {
                        rt::object!(
                            jit_page = WritableJitPage::construct(
                                HeapObject::address(prev_non_evac_node.arrow() as *const HeapObject),
                                FreeSpace::size(prev_non_evac_node.arrow()) as usize
                            )
                        );
                        let mut free_space = rt::room!(WritableFreeSpace);
                        WritableJitPage::free_range(
                            &raw mut free_space,
                            jit_page,
                            HeapObject::address(prev_non_evac_node.arrow() as *const HeapObject),
                            FreeSpace::size(prev_non_evac_node.arrow()) as usize,
                        );
                        FreeSpace::set_next(
                            prev_non_evac_node.arrow(),
                            heap,
                            &raw const free_space,
                            FreeSpace::next(cur_node.arrow()),
                        );
                    } else {
                        {
                            let mut t = rt::room!(WritableFreeSpace);
                            FreeSpace::set_next(
                                prev_non_evac_node.arrow(),
                                heap,
                                {
                                    WritableFreeSpace::for_non_executable_memory(
                                        &raw mut t,
                                        HeapObject::address(prev_non_evac_node.arrow() as *const HeapObject),
                                        FreeSpace::size(prev_non_evac_node.arrow()) as usize,
                                    );
                                    &raw mut t
                                },
                                FreeSpace::next(cur_node.arrow()),
                            );
                        }
                    }
                }
                *node_size = size;
                return cur_node;
            }
            prev_non_evac_node = cur_node;
            cur_node = FreeSpace::next(cur_node.arrow());
        }
        <Tagged<FreeSpace>>::new()
    }

    pub unsafe fn free(
        this: *mut Self,
        heap: *const Heap,
        writable_free_space: *const WritableFreeSpace,
        mode: FreeMode,
        owner: *mut FreeList,
    ) {
        let free_space = cast::<TaggedHeapObject, Tagged<FreeSpace>, FreeSpace, HeapObject>(HeapObject::from_address(
            WritableFreeSpace::address(writable_free_space),
        ));
        FreeSpace::set_next(free_space.arrow(), heap, writable_free_space, Self::top(this));
        Self::set_top(this, free_space);
        let size_in_bytes = WritableFreeSpace::size(writable_free_space) as usize;
        (*this).available = (*this).available.wrapping_add(size_in_bytes as u32);
        if matches!(mode, FreeMode::LinkCategory) {
            if Self::is_linked(this, owner) {
                FreeList::increase_available_bytes(owner, size_in_bytes);
            } else {
                FreeList::add_category(owner, this);
            }
        }
    }

    pub unsafe fn repair_free_list(this: *mut Self, heap: *mut Heap) {
        let free_space_map = <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).free_space_map());
        let mut n = Self::top(this);
        while !n.base.is_null() {
            let map_slot = HeapObject::map_slot(n.arrow() as *const HeapObject);
            if map_slot.contains_map_value(NULL_ADDRESS) {
                map_slot.store_map(free_space_map);
            }
            n = FreeSpace::next(n.arrow());
        }
    }

    /// Relinks the category into the currently owning free list. Requires that the
    /// category is currently unlinked.
    pub unsafe fn relink(this: *mut Self, owner: *mut FreeList) {
        check!(!Self::is_linked(this, owner), c"!is_linked(owner)");
        FreeList::add_category(owner, this);
    }
}

impl FreeList {
    pub unsafe fn construct(this: *mut Self, small_blocks_mode: SmallBlocksMode) {
        (*this).min_block_size = Self::MIN_BLOCK_SIZE;
        (*this).small_blocks_mode = small_blocks_mode;
        (*this).categories = [std::ptr::null_mut::<FreeListCategory>(); Self::NUMBER_OF_CATEGORIES as usize];
        (*this).available = 0;
        (*this).wasted_bytes = AtomicUsize::from_d(0);
        if matches!((*this).small_blocks_mode, SmallBlocksMode::Prohibit) {
            (*this).min_block_size =
                if (*V8_FLAGS.p()).minor_ms.to_bool() && (*V8_FLAGS.p()).minor_ms_min_lab_size_kb.to_usize() > 0 {
                    (*V8_FLAGS.p()).minor_ms_min_lab_size_kb.to_usize().wrapping_mul(KB as usize)
                } else {
                    Self::FAST_PATH_START
                };
        }
        Self::reset(this);
    }

    /// Creates a Freelist of the default class.
    pub unsafe fn create_free_list() -> UniquePtrFreeList { make_unique_free_list(SmallBlocksMode::Allow) }

    /// Creates a Freelist for new space.
    pub unsafe fn create_free_list_for_new_space() -> UniquePtrFreeList {
        make_unique_free_list(SmallBlocksMode::Prohibit)
    }

    /// Tries to retrieve a node from the first category in a given |type|.
    /// Returns nullptr if the category is empty or the top entry is smaller
    /// than minimum_size.
    pub unsafe fn try_find_node_in(
        this: *mut Self,
        type_: i32,
        minimum_size: usize,
        node_size: *mut usize,
    ) -> Tagged<FreeSpace> {
        let category = *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize);
        if category.is_null() {
            return <Tagged<FreeSpace>>::new();
        }
        let node = FreeListCategory::pick_node_from_list(category, minimum_size, node_size);
        if !node.base.is_null() {
            Self::decrease_available_bytes(this, *node_size);
        }
        if FreeListCategory::is_empty(category) {
            Self::remove_category(this, category);
        }
        node
    }

    /// Searches a given |type| for a node of at least |minimum_size|.
    pub unsafe fn search_for_node_in_list(
        this: *mut Self,
        heap: *const Heap,
        type_: i32,
        minimum_size: usize,
        node_size: *mut usize,
    ) -> Tagged<FreeSpace> {
        let mut it = FreeListCategoryIterator::new(this, type_);
        let mut node = <Tagged<FreeSpace>>::new();
        while it.has_next() {
            let current = FreeListCategoryIterator::next(&raw mut it);
            node = FreeListCategory::search_for_node_in_list(current, heap, minimum_size, node_size);
            if !node.base.is_null() {
                Self::decrease_available_bytes(this, *node_size);
                if FreeListCategory::is_empty(current) {
                    Self::remove_category(this, current);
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
    pub unsafe fn free(
        this: *mut Self,
        isolate: *const Isolate,
        free_space: *const WritableFreeSpace,
        mode: FreeMode,
    ) -> usize {
        let start = WritableFreeSpace::address(free_space);
        let size_in_bytes = WritableFreeSpace::size(free_space) as usize;
        let page = NormalPage::from_address_isolate(isolate, start);
        BasePage::decrease_allocated_bytes(page as *mut BasePage, size_in_bytes);
        // Blocks have to be a minimum size to hold free list items.
        if size_in_bytes < (*this).min_block_size {
            BasePage::add_wasted_memory(page as *mut BasePage, size_in_bytes);
            return size_in_bytes;
        }
        // Insert other blocks at the head of a free list of the appropriate
        // magnitude.
        let type_ = Self::select_free_list_category_type(this, size_in_bytes);
        FreeListCategory::free(
            NormalPage::free_list_category(page, type_),
            Isolate::heap_const(isolate),
            free_space,
            mode,
            this,
        );
        // Updating cache
        if matches!(mode, FreeMode::LinkCategory) {
            Self::update_cache_after_addition(this, type_);
        }
        0
    }

    /// Returns a page containing an entry for a given type, or nullptr otherwise.
    pub unsafe fn get_page_for_size(this: *mut Self, size_in_bytes: usize) -> *mut NormalPage {
        let minimum_category = Self::select_free_list_category_type(this, size_in_bytes);
        let mut page: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
        let mut cat = minimum_category.wrapping_add(1);
        while page.is_null() && cat <= Self::LAST_CATEGORY {
            page = Self::get_page_for_category_type(this, cat);
            cat += 1;
        }
        if page.is_null() {
            // Might return a page in which |size_in_bytes| will not fit.
            page = Self::get_page_for_category_type(this, minimum_category);
        }
        page
    }

    /// Allocates a free space node from the free list of at least size_in_bytes
    /// bytes. Returns the actual node size in node_size which can be bigger than
    /// size_in_bytes. This method returns null if the allocation request cannot be
    /// handled by the free list.
    pub unsafe fn allocate(
        this: *mut Self,
        heap: *const Heap,
        size_in_bytes: usize,
        node_size: *mut usize,
        origin: AllocationOrigin,
    ) -> Tagged<FreeSpace> {
        let mut node = <Tagged<FreeSpace>>::new();
        let mut type_: i32;
        if matches!(origin, AllocationOrigin::GC) {
            type_ = Self::select_free_list_category_type(this, size_in_bytes);
            type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_ as isize);
            while type_ < Self::LAST_CATEGORY {
                node = Self::try_find_node_in(this, type_, size_in_bytes, node_size);
                if !node.base.is_null() {
                    break;
                }
                type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_.wrapping_add(1) as isize);
            }
            if node.base.is_null() {
                // Searching each element of the last category.
                type_ = Self::LAST_CATEGORY;
                node = Self::search_for_node_in_list(this, heap, type_, size_in_bytes, node_size);
            }
        } else {
            // Fast path part 1: searching the last categories
            let mut first_category = Self::select_fast_allocation_free_list_category_type(this, size_in_bytes);
            type_ = first_category;
            type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_ as isize);
            while type_ <= Self::LAST_CATEGORY {
                node = Self::try_find_node_in(this, type_, size_in_bytes, node_size);
                if !node.base.is_null() {
                    break;
                }
                type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_.wrapping_add(1) as isize);
            }
            // Fast path part 2: searching the medium categories for tiny objects
            if matches!((*this).small_blocks_mode, SmallBlocksMode::Allow) {
                if node.base.is_null() {
                    if size_in_bytes <= Self::TINY_OBJECT_MAX_SIZE {
                        type_ = (*this).next_nonempty_category[15];
                        while type_ < Self::FAST_PATH_FIRST_CATEGORY {
                            node = Self::try_find_node_in(this, type_, size_in_bytes, node_size);
                            if !node.base.is_null() {
                                break;
                            }
                            type_ = *(&raw mut (*this).next_nonempty_category as *mut i32)
                                .offset(type_.wrapping_add(1) as isize);
                        }
                        first_category = Self::FAST_PATH_FALL_BACK_TINY;
                    }
                }
            }
            // Searching the last category
            if node.base.is_null() {
                // Searching each element of the last category.
                type_ = Self::LAST_CATEGORY;
                node = Self::search_for_node_in_list(this, heap, type_, size_in_bytes, node_size);
            }
            // Finally, search the most precise category
            if node.base.is_null() {
                type_ = Self::select_free_list_category_type(this, size_in_bytes);
                type_ = *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_ as isize);
                while type_ < first_category {
                    node = Self::try_find_node_in(this, type_, size_in_bytes, node_size);
                    if !node.base.is_null() {
                        break;
                    }
                    type_ =
                        *(&raw mut (*this).next_nonempty_category as *mut i32).offset(type_.wrapping_add(1) as isize);
                }
            }
        }
        if !node.base.is_null() {
            if (*(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize)).is_null() {
                Self::update_cache_after_removal(this, type_);
            }
            BasePage::increase_allocated_bytes(NormalPage::from_heap_object(node.base) as *mut BasePage, *node_size);
        }
        node
    }

    // ------------------------------------------------
    // Generic FreeList methods (non alloc/free related)

    pub unsafe fn reset(this: *mut Self) {
        Self::reset_cache(this);
        Self::for_all_free_list_categories::<FreeListResetClosure>(this, FreeListResetClosure { this_: this });
        for i in FIRST_CATEGORY..Self::NUMBER_OF_CATEGORIES {
            *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(i as isize) =
                std::ptr::null_mut::<FreeListCategory>();
        }
        AtomicUsize::assign(&raw mut (*this).wasted_bytes, 0);
        (*this).available = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListResetClosure {
    pub this_: *mut FreeList,
}

impl FreeListResetClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FreeListCategory::reset(category, (*this).this_);
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, category: *mut FreeListCategory);
}

impl Call_2 for FreeListResetClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, category: *mut FreeListCategory) { FreeListResetClosure::call(this, category) }
}

impl FreeList {
    pub unsafe fn reset_for_non_black_allocated_pages(this: *mut Self) {
        Self::reset_cache(this);
        Self::for_all_free_list_categories::<ResetForNonBlackAllocatedPagesClosure>(
            this,
            ResetForNonBlackAllocatedPagesClosure { this_: this },
        );
        for i in FIRST_CATEGORY..Self::NUMBER_OF_CATEGORIES {
            *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(i as isize) =
                std::ptr::null_mut::<FreeListCategory>();
        }
        AtomicUsize::assign(&raw mut (*this).wasted_bytes, 0);
        (*this).available = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResetForNonBlackAllocatedPagesClosure {
    pub this_: *mut FreeList,
}

impl ResetForNonBlackAllocatedPagesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        if !FreeListCategory::is_empty(category) {
            let chunk = MemoryChunk::from_heap_object::<FreeSpace>(FreeListCategory::top(category));
            if MemoryChunk::is_black_allocated(chunk) {
                FreeListCategory::unlink(category, (*this).this_);
                return;
            }
        }
        FreeListCategory::reset(category, (*this).this_);
    }
}

impl Call_2 for ResetForNonBlackAllocatedPagesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        ResetForNonBlackAllocatedPagesClosure::call(this, category)
    }
}

impl FreeList {
    pub unsafe fn evict_free_list_items(this: *mut Self, page: *mut NormalPage) {
        let mut sum: usize = 0;
        NormalPage::for_all_free_list_categories::<EvictFreeListItemsClosure>(
            page,
            EvictFreeListItemsClosure { this_: this, sum: &raw mut sum },
        );
        BasePage::add_wasted_memory(page as *mut BasePage, sum);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvictFreeListItemsClosure {
    pub this_: *mut FreeList,
    pub sum: *mut usize,
}

impl EvictFreeListItemsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        *(*this).sum = (*(*this).sum).wrapping_add(FreeListCategory::available(category) as usize);
        FreeList::remove_category((*this).this_, category);
        FreeListCategory::reset(category, (*this).this_);
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, category: *mut FreeListCategory);
}

impl Call for EvictFreeListItemsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        EvictFreeListItemsClosure::call(this, category)
    }
}

impl FreeList {
    /// Used after booting the VM.
    pub unsafe fn repair_lists(this: *mut Self, heap: *mut Heap) {
        Self::for_all_free_list_categories::<RepairListsClosure>(this, RepairListsClosure { heap });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepairListsClosure {
    pub heap: *mut Heap,
}

impl RepairListsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FreeListCategory::repair_free_list(category, (*this).heap);
    }
}

impl Call_2 for RepairListsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, category: *mut FreeListCategory) { RepairListsClosure::call(this, category) }
}

impl FreeList {
    pub unsafe fn add_category(this: *mut Self, category: *mut FreeListCategory) -> bool {
        let type_ = (*category).type_;
        let top = *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize);
        if FreeListCategory::is_empty(category) {
            return false;
        }
        // Common double-linked list insertion.
        if !top.is_null() {
            FreeListCategory::set_prev(top, category);
        }
        FreeListCategory::set_next(category, top);
        *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize) = category;
        Self::increase_available_bytes(this, FreeListCategory::available(category) as usize);
        // Updating cache
        Self::update_cache_after_addition(this, type_);
        true
    }

    pub unsafe fn remove_category(this: *mut Self, category: *mut FreeListCategory) {
        let type_ = (*category).type_;
        let top = *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize);
        if FreeListCategory::is_linked(category, this) {
            Self::decrease_available_bytes(this, FreeListCategory::available(category) as usize);
        }
        // Common double-linked list removal.
        if top == category {
            *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize) =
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
        if (*(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize)).is_null() {
            Self::update_cache_after_removal(this, type_);
        }
    }

    pub unsafe fn print_categories(this: *mut Self, type_: i32) {
        let mut it = FreeListCategoryIterator::new(this, type_);
        print_f(
            c"FreeList[%p, top=%p, %d] ".as_ptr(),
            rt::va!(
                this as *mut rt::c_void,
                *(&raw mut (*this).categories as *mut *mut FreeListCategory).offset(type_ as isize) as *mut rt::c_void,
                type_
            ),
        );
        while it.has_next() {
            let current = FreeListCategoryIterator::next(&raw mut it);
            print_f(c"%p -> ".as_ptr(), rt::va!(current as *mut rt::c_void));
        }
        print_f(c"null\n".as_ptr(), rt::va!());
    }
}

impl FreeListCategory {
    pub unsafe fn sum_free_list(this: *mut Self) -> usize {
        let mut sum: usize = 0;
        let mut cur = Self::top(this);
        while !cur.base.is_null() {
            // We can't use "cur->map()" here because both cur's map and the
            // root can be null during bootstrapping.
            sum = sum.wrapping_add(FreeSpace::size_with_relaxed_load_tag(cur.arrow(), RELAXED_LOAD) as usize);
            cur = FreeSpace::next(cur.arrow());
        }
        sum
    }

    pub unsafe fn free_list_length(this: *mut Self) -> i32 {
        let mut length: i32 = 0;
        let mut cur = Self::top(this);
        while !cur.base.is_null() {
            length = length.wrapping_add(1);
            cur = FreeSpace::next(cur.arrow());
        }
        length
    }
}
