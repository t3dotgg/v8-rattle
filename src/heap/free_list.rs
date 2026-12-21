// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/free-list-inl.h, src/heap/free-list.cc, src/heap/free-list.h

use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::common::code_memory_access::{WritableFreeSpace, WritableJitPage};
use crate::src::common::globals::{RELAXED_LOAD, TAGGED_SIZE};
use crate::src::copies::lib::memory::make_unique_free_list;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::casting::cast;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::base_page::BasePage};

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
    pub prev: Ptr<FreeListCategory>,
    pub next: Ptr<FreeListCategory>,
}

impl FreeListCategory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: INVALID_CATEGORY, available: 0, top: Tagged::new(), prev: Ptr::null(), next: Ptr::null() }
    }

    #[inline]
    pub unsafe fn initialize(&self, type_: i32) {
        self.m().type_ = type_;
        self.m().available = 0;
        self.m().prev = Ptr::null();
        self.m().next = Ptr::null();
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.top().base.is_null() }

    #[inline]
    pub unsafe fn available(&self) -> u32 { self.available }

    #[inline]
    pub unsafe fn iterate_nodes_for_testing(&self, callback: impl Fn(Tagged<FreeSpace>) + Copy) {
        let mut cur_node = self.top();
        while !cur_node.base.is_null() {
            callback(cur_node);
            cur_node = cur_node.next();
        }
    }

    #[inline]
    pub unsafe fn top(&self) -> Tagged<FreeSpace> { self.top }

    #[inline]
    pub unsafe fn set_top(&self, top: Tagged<FreeSpace>) { self.m().top = top; }

    #[inline]
    pub unsafe fn prev(&self) -> Ptr<Self> { self.prev }

    #[inline]
    pub unsafe fn set_prev(&self, prev: Ptr<Self>) { self.m().prev = prev; }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn set_next(&self, next: Ptr<Self>) { self.m().next = next; }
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
    pub categories: [Ptr<FreeListCategory>; FreeList::NUMBER_OF_CATEGORIES as usize],
    /// The number of bytes in this freelist that are available for allocation.
    pub available: usize,
    /// Number of wasted bytes in this free list that are not available for
    /// allocation.
    pub wasted_bytes: atomic<usize, __atomic_base<usize>>,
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
    pub current: Ptr<FreeListCategory>,
}

impl FreeListCategoryIterator {
    #[inline]
    pub unsafe fn new(free_list: Ptr<FreeList>, type_: i32) -> Self {
        Self { current: *free_list.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize) }
    }

    #[inline]
    pub unsafe fn has_next(self) -> bool { !self.current.is_null() }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<FreeListCategory> {
        rt::dcheck!(self.has_next());
        let tmp = self.current;
        self.m().current = self.current.next();
        tmp
    }
}

impl FreeList {
    /// Return the number of bytes available on the free list.
    #[inline]
    pub unsafe fn available(&self) -> usize { self.available }

    /// Update number of available  bytes on the Freelists.
    #[inline]
    pub unsafe fn increase_available_bytes(&self, bytes: usize) {
        self.m().available = self.available.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn decrease_available_bytes(&self, bytes: usize) {
        self.m().available = self.available.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn wasted_bytes(&self) -> usize { self.wasted_bytes.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn increase_wasted_bytes(&self, bytes: usize) {
        self.wasted_bytes.fetch_add(bytes, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn decrease_wasted_bytes(&self, bytes: usize) {
        self.wasted_bytes.fetch_sub(bytes, MEMORY_ORDER_RELAXED);
    }

    pub const NUMBER_OF_CATEGORIES: i32 = 24;

    pub const LAST_CATEGORY: i32 = Self::NUMBER_OF_CATEGORIES - 1;
}

pub static LAST_CATEGORY_STATIC: rt::Const<i32> = rt::Const::new(FreeList::LAST_CATEGORY);

impl FreeList {
    #[inline]
    pub unsafe fn for_all_free_list_categories_i32(&self, type_: i32, callback: impl Fn(Ptr<FreeListCategory>) + Copy) {
        let mut current = *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize);
        while !current.is_null() {
            let next = current.next();
            callback(current);
            current = next;
        }
    }

    #[inline]
    pub unsafe fn for_all_free_list_categories(&self, callback: impl Fn(Ptr<FreeListCategory>) + Copy) {
        for i in FIRST_CATEGORY..Self::NUMBER_OF_CATEGORIES {
            self.for_all_free_list_categories_i32(i, callback);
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
    pub unsafe fn select_free_list_category_type(&self, size_in_bytes: usize) -> i32 {
        if size_in_bytes <= Self::PRECISE_CATEGORY_MAX_SIZE {
            if size_in_bytes < CATEGORIES_MIN.p()[1] as usize {
                return 0;
            }
            return (size_in_bytes >> 4) as i32 - 1;
        }
        for cat in ((Self::PRECISE_CATEGORY_MAX_SIZE >> 4) - 1) as i32..Self::LAST_CATEGORY {
            if size_in_bytes < *CATEGORIES_MIN.p().cast::<u32>().offset((cat + 1) as isize) as usize {
                return cat;
            }
        }
        Self::LAST_CATEGORY
    }

    #[inline]
    pub unsafe fn select_fast_allocation_free_list_category_type(&self, mut size_in_bytes: usize) -> i32 {
        // DCHECK(size_in_bytes < kMaxBlockSize);
        if size_in_bytes >= CATEGORIES_MIN.p()[Self::LAST_CATEGORY as usize] as usize {
            return Self::LAST_CATEGORY;
        }
        size_in_bytes += Self::FAST_PATH_OFFSET;
        for cat in Self::FAST_PATH_FIRST_CATEGORY..Self::LAST_CATEGORY {
            if size_in_bytes <= *CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize) as usize {
                return cat;
            }
        }
        Self::LAST_CATEGORY
    }

    /// Updates the cache after adding something in the category |cat|.
    #[inline]
    pub unsafe fn update_cache_after_addition(&self, cat: i32) {
        let mut i = cat;
        while i >= FIRST_CATEGORY && *self.next_nonempty_category.p().cast::<i32>().offset(i as isize) > cat {
            *self.next_nonempty_category.p().cast::<i32>().offset(i as isize).m() = cat;
            i -= 1;
        }
    }

    /// Updates the cache after emptying category |cat|.
    #[inline]
    pub unsafe fn update_cache_after_removal(&self, cat: i32) {
        let mut i = cat;
        while i >= FIRST_CATEGORY && *self.next_nonempty_category.p().cast::<i32>().offset(i as isize) == cat {
            *self.next_nonempty_category.p().cast::<i32>().offset(i as isize).m() =
                *self.next_nonempty_category.p().cast::<i32>().offset(cat.wrapping_add(1) as isize);
            i -= 1;
        }
    }

    #[inline]
    pub unsafe fn reset_cache(&self) {
        for i in 0..Self::NUMBER_OF_CATEGORIES {
            *self.next_nonempty_category.p().cast::<i32>().offset(i as isize).m() = Self::NUMBER_OF_CATEGORIES;
        }
        // Setting the after-last element as well, as explained in the cache's
        // declaration.
        self.m().next_nonempty_category[Self::NUMBER_OF_CATEGORIES as usize] = Self::NUMBER_OF_CATEGORIES;
    }

    #[inline]
    pub unsafe fn top(&self, type_: i32) -> Ptr<FreeListCategory> {
        *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize)
    }
}

impl FreeListCategory {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn is_linked(&self, owner: Ptr<FreeList>) -> bool {
        !self.prev.is_null()
            || !self.next.is_null()
            || *owner.categories.p().cast::<Ptr<Self>>().offset(self.type_ as isize) == self.p()
    }

    /// Updates |available|, |length| and free_list->available() after an
    /// allocation of size |allocation_size|.
    #[inline]
    pub unsafe fn update_counters_after_allocation(&self, allocation_size: usize) {
        self.m().available = self.available.wrapping_sub(allocation_size as u32);
    }
}

impl FreeList {
    #[inline]
    pub unsafe fn get_page_for_category_type(&self, type_: i32) -> Ptr<NormalPage> {
        let category_top = self.top(type_);
        if !category_top.is_null() { NormalPage::from_heap_object(category_top.top().base) } else { Ptr::null() }
    }
}

impl FreeListCategory {
    // -----------------------------------------------------------------------------
    // Free lists for old object spaces implementation

    /// Unlinks the category from the freelist.
    pub unsafe fn unlink(&self, owner: Ptr<FreeList>) {
        if self.is_linked(owner) && !self.top().base.is_null() {
            owner.decrease_available_bytes(self.available as usize);
        }
        self.set_prev(Ptr::null());
        self.set_next(Ptr::null());
    }

    /// Resets all the fields of the category.
    pub unsafe fn reset(&self, owner: Ptr<FreeList>) {
        self.unlink(owner);
        self.set_top(Tagged::new());
        self.m().available = 0;
    }

    pub unsafe fn pick_node_from_list(&self, minimum_size: usize, node_size: Ptr<usize>) -> Tagged<FreeSpace> {
        let node = self.top();
        rt::dcheck!(!node.base.is_null());
        rt::dcheck!(BasePage::from_heap_object_isolate(Isolate::Current(), node.base).can_allocate_on_chunk());
        let size = node.size();
        let _cmp = size > 0;
        rt::check!(_cmp, v8_fatal, c"size > 0");
        sbxcheck_eq!(
            MemoryChunk::from_heap_object(node),
            MemoryChunk::from_address(node.base.address().wrapping_add(size as usize).wrapping_sub(1)),
            c"MemoryChunk::FromHeapObject(node) == MemoryChunk::FromAddress(node.address() + size - 1)"
        );
        if (size as usize) < minimum_size {
            *node_size.m() = 0;
            return Tagged::new();
        }
        self.set_top(node.next());
        *node_size.m() = size as usize;
        self.update_counters_after_allocation(size as usize);
        node
    }

    /// Picks a node of at least |minimum_size| from the category. Stores the
    /// actual size in |node_size|. Returns nullptr if no node is found.
    pub unsafe fn search_for_node_in_list(
        &self,
        heap: Ptr<Heap>,
        minimum_size: usize,
        node_size: Ptr<usize>,
    ) -> Tagged<FreeSpace> {
        let mut prev_non_evac_node = <Tagged<FreeSpace>>::new();
        let mut cur_node = self.top();
        while !cur_node.base.is_null() {
            rt::dcheck!(
                BasePage::from_heap_object_isolate(Isolate::from_heap(heap), cur_node.base).can_allocate_on_chunk()
            );
            let node_size_int = cur_node.size_with_relaxed_load_tag(RELAXED_LOAD);
            let _cmp = node_size_int > 0;
            rt::check!(_cmp, v8_fatal, c"node_size_int > 0");
            let size = node_size_int as usize;
            sbxcheck_eq!(
                MemoryChunk::from_heap_object(cur_node),
                MemoryChunk::from_address(cur_node.base.address().wrapping_add(size).wrapping_sub(1)),
                c"MemoryChunk::FromHeapObject(cur_node) == MemoryChunk::FromAddress(cur_node.address() + size - 1)"
            );
            if size >= minimum_size {
                rt::dcheck!(self.available as usize >= size);
                self.update_counters_after_allocation(size);
                if cur_node.base.base.eq(self.top().base.base) {
                    self.set_top(cur_node.next());
                }
                if !prev_non_evac_node.base.is_null() {
                    if MemoryChunk::from_heap_object(prev_non_evac_node).metadata().is_executable() {
                        rt::object!(
                            jit_page = WritableJitPage::construct(
                                prev_non_evac_node.address(),
                                prev_non_evac_node.size() as usize
                            )
                        );
                        rt::local!(WritableFreeSpace, mut free_space = jit_page.free_range(prev_non_evac_node.address(), prev_non_evac_node.size() as usize));
                        prev_non_evac_node.set_next(heap, free_space.p(), cur_node.next());
                    } else {
                        let mut t = rt::room!(WritableFreeSpace);
                        prev_non_evac_node.set_next(
                            heap,
                            {
                                WritableFreeSpace::for_non_executable_memory(
                                    t.p(),
                                    prev_non_evac_node.address(),
                                    prev_non_evac_node.size() as usize,
                                );
                                t.p()
                            },
                            cur_node.next(),
                        );
                    }
                }
                *node_size.m() = size;
                return cur_node;
            }
            prev_non_evac_node = cur_node;
            cur_node = cur_node.next();
        }
        Tagged::new()
    }

    pub unsafe fn free(
        &self,
        heap: Ptr<Heap>,
        writable_free_space: Ptr<WritableFreeSpace>,
        mode: FreeMode,
        owner: Ptr<FreeList>,
    ) {
        let free_space = cast::<FreeSpace, HeapObject, _, Tagged<FreeSpace>>(HeapObject::from_address(
            writable_free_space.address(),
        ));
        // DCHECK_EQ(free_space->Size(), writable_free_space.Size());
        free_space.set_next(heap, writable_free_space, self.top());
        self.set_top(free_space);
        let size_in_bytes = writable_free_space.size() as usize;
        self.m().available = self.available.wrapping_add(size_in_bytes as u32);
        if matches!(mode, FreeMode::LinkCategory) {
            if self.is_linked(owner) {
                owner.increase_available_bytes(size_in_bytes);
            } else {
                owner.add_category(self.p());
            }
        }
    }

    pub unsafe fn repair_free_list(&self, heap: Ptr<Heap>) {
        let free_space_map = Tagged::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).free_space_map());
        let mut n = self.top();
        while !n.base.is_null() {
            let map_slot = n.map_slot();
            if map_slot.contains_map_value(NULL_ADDRESS) {
                map_slot.store_map(free_space_map);
                // DCHECK(map_slot.contains_map_value(free_space_map.ptr()));
            }
            n = n.next();
        }
    }

    /// Relinks the category into the currently owning free list. Requires that the
    /// category is currently unlinked.
    pub unsafe fn relink(&self, owner: Ptr<FreeList>) {
        check!(!self.is_linked(owner), c"!is_linked(owner)");
        owner.add_category(self.p());
    }
}

impl FreeList {
    pub unsafe fn construct(&self, small_blocks_mode: SmallBlocksMode) {
        self.m().min_block_size = Self::MIN_BLOCK_SIZE;
        self.m().small_blocks_mode = small_blocks_mode;
        self.m().categories = [Ptr::null(); Self::NUMBER_OF_CATEGORIES as usize];
        self.m().available = 0;
        self.m().wasted_bytes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        if matches!(self.small_blocks_mode, SmallBlocksMode::Prohibit) {
            self.m().min_block_size =
                if V8_FLAGS.minor_ms.to_value() && V8_FLAGS.minor_ms_min_lab_size_kb.to_value() > 0 {
                    V8_FLAGS.minor_ms_min_lab_size_kb.to_value().wrapping_mul(KB as usize)
                } else {
                    Self::FAST_PATH_START
                };
        }
        self.reset();
    }

    /// Creates a Freelist of the default class.
    pub unsafe fn create_free_list() -> unique_ptr<Self, default_delete<Self>> {
        make_unique_free_list(SmallBlocksMode::Allow)
    }

    /// Creates a Freelist for new space.
    pub unsafe fn create_free_list_for_new_space() -> unique_ptr<Self, default_delete<Self>> {
        make_unique_free_list(SmallBlocksMode::Prohibit)
    }

    /// Tries to retrieve a node from the first category in a given |type|.
    /// Returns nullptr if the category is empty or the top entry is smaller
    /// than minimum_size.
    pub unsafe fn try_find_node_in(&self, type_: i32, minimum_size: usize, node_size: Ptr<usize>) -> Tagged<FreeSpace> {
        let category = *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize);
        if category.is_null() {
            return Tagged::new();
        }
        let node = category.pick_node_from_list(minimum_size, node_size);
        if !node.base.is_null() {
            self.decrease_available_bytes(*node_size);
        }
        if category.is_empty() {
            self.remove_category(category);
        }
        node
    }

    /// Searches a given |type| for a node of at least |minimum_size|.
    pub unsafe fn search_for_node_in_list(
        &self,
        heap: Ptr<Heap>,
        type_: i32,
        minimum_size: usize,
        node_size: Ptr<usize>,
    ) -> Tagged<FreeSpace> {
        let it = FreeListCategoryIterator::new(self.p(), type_);
        let mut node = <Tagged<FreeSpace>>::new();
        while it.has_next() {
            let current = it.next();
            node = current.search_for_node_in_list(heap, minimum_size, node_size);
            if !node.base.is_null() {
                self.decrease_available_bytes(*node_size);
                if current.is_empty() {
                    self.remove_category(current);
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
    pub unsafe fn free(&self, isolate: Ptr<Isolate>, free_space: Ptr<WritableFreeSpace>, mode: FreeMode) -> usize {
        let start = free_space.address();
        let size_in_bytes = free_space.size() as usize;
        let page = NormalPage::from_address_isolate(isolate, start);
        page.decrease_allocated_bytes(size_in_bytes);
        // Blocks have to be a minimum size to hold free list items.
        if size_in_bytes < self.min_block_size {
            page.add_wasted_memory(size_in_bytes);
            return size_in_bytes;
        }
        // Insert other blocks at the head of a free list of the appropriate
        // magnitude.
        let type_ = self.select_free_list_category_type(size_in_bytes);
        page.free_list_category(type_).free(isolate.heap(), free_space, mode, self.p());
        // Updating cache
        if matches!(mode, FreeMode::LinkCategory) {
            self.update_cache_after_addition(type_);
        }
        // DCHECK_EQ(page->available_in_free_list(), page->AvailableInFreeListFromAllocatedBytes());
        0
    }

    /// Returns a page containing an entry for a given type, or nullptr otherwise.
    pub unsafe fn get_page_for_size(&self, size_in_bytes: usize) -> Ptr<NormalPage> {
        let minimum_category = self.select_free_list_category_type(size_in_bytes);
        let mut page: Ptr<NormalPage> = Ptr::null();
        let mut cat = minimum_category.wrapping_add(1);
        while page.is_null() && cat <= Self::LAST_CATEGORY {
            page = self.get_page_for_category_type(cat);
            cat += 1;
        }
        if page.is_null() {
            // Might return a page in which |size_in_bytes| will not fit.
            page = self.get_page_for_category_type(minimum_category);
        }
        page
    }

    /// Allocates a free space node from the free list of at least size_in_bytes
    /// bytes. Returns the actual node size in node_size which can be bigger than
    /// size_in_bytes. This method returns null if the allocation request cannot be
    /// handled by the free list.
    pub unsafe fn allocate(
        &self,
        heap: Ptr<Heap>,
        size_in_bytes: usize,
        node_size: Ptr<usize>,
        origin: AllocationOrigin,
    ) -> Tagged<FreeSpace> {
        // DCHECK_GE(kMaxBlockSize, size_in_bytes);
        rt::dcheck!(
            !matches!(self.small_blocks_mode, SmallBlocksMode::Prohibit) || !matches!(origin, AllocationOrigin::GC)
        );
        let mut node = <Tagged<FreeSpace>>::new();
        let mut type_: i32;
        if matches!(origin, AllocationOrigin::GC) {
            type_ = self.select_free_list_category_type(size_in_bytes);
            type_ = *self.next_nonempty_category.p().cast::<i32>().offset(type_ as isize);
            while type_ < Self::LAST_CATEGORY {
                node = self.try_find_node_in(type_, size_in_bytes, node_size);
                if !node.base.is_null() {
                    break;
                }
                type_ = *self.next_nonempty_category.p().cast::<i32>().offset(type_.wrapping_add(1) as isize);
            }
            if node.base.is_null() {
                // Searching each element of the last category.
                type_ = Self::LAST_CATEGORY;
                node = self.search_for_node_in_list(heap, type_, size_in_bytes, node_size);
            }
        } else {
            // Fast path part 1: searching the last categories
            let mut first_category = self.select_fast_allocation_free_list_category_type(size_in_bytes);
            type_ = first_category;
            type_ = *self.next_nonempty_category.p().cast::<i32>().offset(type_ as isize);
            while type_ <= Self::LAST_CATEGORY {
                node = self.try_find_node_in(type_, size_in_bytes, node_size);
                if !node.base.is_null() {
                    break;
                }
                type_ = *self.next_nonempty_category.p().cast::<i32>().offset(type_.wrapping_add(1) as isize);
            }
            // Fast path part 2: searching the medium categories for tiny objects
            if matches!(self.small_blocks_mode, SmallBlocksMode::Allow) {
                if node.base.is_null() {
                    if size_in_bytes <= Self::TINY_OBJECT_MAX_SIZE {
                        rt::dcheck!(Self::FAST_PATH_FIRST_CATEGORY == first_category);
                        type_ = self.next_nonempty_category[Self::FAST_PATH_FALL_BACK_TINY as usize];
                        while type_ < Self::FAST_PATH_FIRST_CATEGORY {
                            node = self.try_find_node_in(type_, size_in_bytes, node_size);
                            if !node.base.is_null() {
                                break;
                            }
                            type_ =
                                *self.next_nonempty_category.p().cast::<i32>().offset(type_.wrapping_add(1) as isize);
                        }
                        first_category = Self::FAST_PATH_FALL_BACK_TINY;
                    }
                }
            }
            // Searching the last category
            if node.base.is_null() {
                // Searching each element of the last category.
                type_ = Self::LAST_CATEGORY;
                node = self.search_for_node_in_list(heap, type_, size_in_bytes, node_size);
            }
            // Finally, search the most precise category
            if node.base.is_null() {
                type_ = self.select_free_list_category_type(size_in_bytes);
                type_ = *self.next_nonempty_category.p().cast::<i32>().offset(type_ as isize);
                while type_ < first_category {
                    node = self.try_find_node_in(type_, size_in_bytes, node_size);
                    if !node.base.is_null() {
                        break;
                    }
                    type_ = *self.next_nonempty_category.p().cast::<i32>().offset(type_.wrapping_add(1) as isize);
                }
            }
        }
        if !node.base.is_null() {
            if (*self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize)).is_null() {
                self.update_cache_after_removal(type_);
            }
            NormalPage::from_heap_object(node.base).increase_allocated_bytes(*node_size);
        }
        node
    }

    // ------------------------------------------------
    // Generic FreeList methods (non alloc/free related)

    pub unsafe fn reset(&self) {
        self.reset_cache();
        self.for_all_free_list_categories(move |category: Ptr<FreeListCategory>| {
            category.reset(self.p());
        });
        for i in FIRST_CATEGORY..Self::NUMBER_OF_CATEGORIES {
            *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(i as isize).m() = Ptr::null();
        }
        self.wasted_bytes.assign(0);
        self.m().available = 0;
    }

    pub unsafe fn reset_for_non_black_allocated_pages(&self) {
        // DCHECK(v8_flags.black_allocated_pages);
        self.reset_cache();
        self.for_all_free_list_categories(move |category: Ptr<FreeListCategory>| {
            if !category.is_empty() {
                let chunk = MemoryChunk::from_heap_object(category.top());
                if chunk.is_black_allocated() {
                    category.unlink(self.p());
                    return;
                }
            }
            category.reset(self.p());
        });
        for i in FIRST_CATEGORY..Self::NUMBER_OF_CATEGORIES {
            *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(i as isize).m() = Ptr::null();
        }
        self.wasted_bytes.assign(0);
        self.m().available = 0;
    }

    pub unsafe fn evict_free_list_items(&self, page: Ptr<NormalPage>) {
        let mut sum: usize = 0;
        page.for_all_free_list_categories({
            let sum = sum.p();
            move |category: Ptr<FreeListCategory>| {
                *sum.m() = (*sum).wrapping_add(category.available() as usize);
                self.remove_category(category);
                category.reset(self.p());
            }
        });
        page.add_wasted_memory(sum);
    }

    /// Used after booting the VM.
    pub unsafe fn repair_lists(&self, heap: Ptr<Heap>) {
        self.for_all_free_list_categories(move |category: Ptr<FreeListCategory>| {
            category.repair_free_list(heap);
        });
    }

    pub unsafe fn add_category(&self, category: Ptr<FreeListCategory>) -> bool {
        let type_ = category.type_;
        rt::dcheck!(type_ < Self::NUMBER_OF_CATEGORIES);
        let top = *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize);
        if category.is_empty() {
            return false;
        }
        rt::dcheck!(top != category);
        // Common double-linked list insertion.
        if !top.is_null() {
            top.set_prev(category);
        }
        category.set_next(top);
        *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize).m() = category;
        self.increase_available_bytes(category.available() as usize);
        // Updating cache
        self.update_cache_after_addition(type_);
        true
    }

    pub unsafe fn remove_category(&self, category: Ptr<FreeListCategory>) {
        let type_ = category.type_;
        rt::dcheck!(type_ < Self::NUMBER_OF_CATEGORIES);
        let top = *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize);
        if category.is_linked(self.p()) {
            self.decrease_available_bytes(category.available() as usize);
        }
        // Common double-linked list removal.
        if top == category {
            *self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize).m() = category.next();
        }
        if !category.prev().is_null() {
            category.prev().set_next(category.next());
        }
        if !category.next().is_null() {
            category.next().set_prev(category.prev());
        }
        category.set_next(Ptr::null());
        category.set_prev(Ptr::null());
        // Updating cache
        if (*self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize)).is_null() {
            self.update_cache_after_removal(type_);
        }
    }

    pub unsafe fn print_categories(&self, type_: i32) {
        let it = FreeListCategoryIterator::new(self.p(), type_);
        printf(
            c"FreeList[%p, top=%p, %d] ".p(),
            rt::va!(
                self.p().cast::<rt::c_void>(),
                (*self.categories.p().cast::<Ptr<FreeListCategory>>().offset(type_ as isize)).cast::<rt::c_void>(),
                type_
            ),
        );
        while it.has_next() {
            let current = it.next();
            printf(c"%p -> ".p(), rt::va!(current.cast::<rt::c_void>()));
        }
        printf(c"null\n".p(), rt::va!());
    }
}

impl FreeListCategory {
    pub unsafe fn sum_free_list(&self) -> usize {
        let mut sum: usize = 0;
        let mut cur = self.top();
        while !cur.base.is_null() {
            // We can't use "cur->map()" here because both cur's map and the
            // root can be null during bootstrapping.
            // DCHECK(cur->map_slot().contains_map_value(Isolate::from_heap(NormalPage::from_heap_object(cur)->heap())
            //     ->root(RootIndex::FreeSpaceMap) .ptr()));
            sum = sum.wrapping_add(cur.size_with_relaxed_load_tag(RELAXED_LOAD) as usize);
            cur = cur.next();
        }
        sum
    }

    pub unsafe fn free_list_length(&self) -> i32 {
        let mut length: i32 = 0;
        let mut cur = self.top();
        while !cur.base.is_null() {
            length = length.wrapping_add(1);
            cur = cur.next();
        }
        length
    }
}
