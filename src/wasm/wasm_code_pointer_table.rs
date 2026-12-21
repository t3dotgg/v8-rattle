// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-pointer-table-inl.h, src/wasm/wasm-code-pointer-table.cc, src/wasm/wasm-code-pointer-table.h

use std::marker::PhantomData;
use crate::include::v8_internal::WASM_CODE_POINTER_TABLE_RESERVATION_SIZE;
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::atomic::{
    AtomicBaseFreelistHead_5, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST,
    __atomic_base, atomic,
};
use crate::lib::map::{MapWasmCodePointer, ne};
use crate::lib::memory::allocator;
use crate::lib::tree::TreeNodeWasmCodePointer;
use crate::lib::utility::{PairSegmentedTableSegment, pair};
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, WasmCodePointer};
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTable, SegmentedTableBase, SegmentedTableSegment};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Defines the entries in the WasmCodePointerTable and specifies the encoding.
/// When entries are in use, they contain the address of a valid Wasm code entry,
/// while free entries contain an index to the next element in the freelist.
///
/// All reads and writes use relaxed memory ordering and need to be synchronized
/// by the caller.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableEntry {
    pub entrypoint: atomic<usize, __atomic_base<usize>>,
    pub signature_hash: usize,
}

impl WasmCodePointerTableEntry {
    /// We write-protect the WasmCodePointerTable on platforms that support it for
    /// forward-edge CFI.
    pub const IS_WRITE_PROTECTED: bool = true;
}

/// A table for storing valid Wasm code entrypoints. This table allows enforcing
/// forward-edge CFI for Wasm calls:
/// * The table gets write-protected (e.g. with pkeys) to prevent corruption of
///   entries.
/// * At write time, we will check that the value is a valid entrypoint as
///   tracked in our CFI metadata.
/// * Wasm calls can then be replaced with a bounds-checked table lookup + call
///   to enforce that only valid entrypoints can be called.
///
/// All methods are thread-safe if not specified otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTable {
    pub base: SegmentedTable<WasmCodePointerTableEntry, 134217728>,
    pub freelist_head: atomic<FreelistHead<WasmCodePointerTableEntry, 134217728>, AtomicBaseFreelistHead_5>,
    /// The mutex is used to avoid two threads from concurrently allocating
    /// segments and using more memory than needed.
    pub segment_allocation_mutex: Mutex,
    pub native_function_map_mutex: Mutex,
    pub native_function_map: MapWasmCodePointer,
}

rt::derives!(WasmCodePointerTable, base: SegmentedTable<WasmCodePointerTableEntry, 134217728>);
const _: () =
    assert!(WasmCodePointer::WASM_CODE_POINTER_TABLE_ENTRY_SIZE as usize == size_of::<WasmCodePointerTableEntry>());

impl WasmCodePointerTable {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<SegmentedTable<WasmCodePointerTableEntry, 134217728>>().m() = SegmentedTable::new();
        self.m().freelist_head =
            atomic::<FreelistHead<WasmCodePointerTableEntry, 134217728>, AtomicBaseFreelistHead_5>::from_value(
                FreelistHead::<WasmCodePointerTableEntry, 134217728>::new(),
            );
        self.segment_allocation_mutex.construct();
        self.native_function_map_mutex.construct();
        self.native_function_map.construct();
    }

    pub const OFFSET_OF_SIGNATURE_HASH: i32 = offset_of!(WasmCodePointerTableEntry, signature_hash) as i32;

    /// This marker is used to temporarily unlink the freelist to get exclusive
    /// access.
    pub const RETRY_MARKER: FreelistHead<WasmCodePointerTableEntry, 134217728> =
        FreelistHead::<WasmCodePointerTableEntry, 134217728> { next: 0xffffffff, length: 0, _of: PhantomData };

    #[inline]
    pub unsafe fn is_retry_marker(freelist: FreelistHead<WasmCodePointerTableEntry, 134217728>) -> bool {
        freelist.length() == Self::RETRY_MARKER.length() && freelist.next() == Self::RETRY_MARKER.next()
    }
}

impl WasmCodePointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Set the entry to point to a given entrypoint.
    #[inline]
    pub unsafe fn make_code_pointer_entry(&self, entrypoint: usize, signature_hash: usize) {
        self.entrypoint.store(entrypoint, MEMORY_ORDER_RELAXED);
        self.m().signature_hash = signature_hash;
    }

    #[inline]
    pub unsafe fn update_code_pointer_entry(&self, entrypoint: usize, signature_hash: usize) {
        sbxcheck_eq!(self.signature_hash, signature_hash, c"signature_hash_ == signature_hash");
        self.entrypoint.store(entrypoint, MEMORY_ORDER_RELAXED);
    }

    /// Load code entrypoint pointer stored in this entry.
    #[inline]
    pub unsafe fn get_entrypoint_without_signature_check(&self) -> usize { self.entrypoint.load(MEMORY_ORDER_RELAXED) }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(&self, next_entry_index: u32) {
        self.entrypoint.store(next_entry_index as usize, MEMORY_ORDER_RELAXED);
        self.m().signature_hash = INVALID_WASM_SIGNATURE_HASH;
    }

    /// Get the index of the next entry on the freelist.
    #[inline]
    pub unsafe fn get_next_freelist_entry_index(&self) -> u32 { self.entrypoint.load(MEMORY_ORDER_RELAXED) as u32 }
}

impl WasmCodePointerTable {
    /// Read the entrypoint at a given index.
    #[inline]
    pub unsafe fn get_entrypoint_without_signature_check(&self, index: WasmCodePointer) -> usize {
        self.at(index.value()).get_entrypoint_without_signature_check()
    }

    /// Sets the entrypoint of the entry referenced by the given index.
    /// You need to hold a `WriteScope` while calling it.
    #[inline]
    pub unsafe fn update_entrypoint_unlocked(&self, index: WasmCodePointer, value: usize, signature_hash: usize) {
        self.at_mut(index.value()).update_code_pointer_entry(value, signature_hash);
    }

    #[inline]
    pub unsafe fn set_entrypoint_and_signature(&self, index: WasmCodePointer, value: usize, signature_hash: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"WasmCodePointerTable write".p()));
        self.at_mut(index.value()).make_code_pointer_entry(value, signature_hash);
    }

    #[inline]
    pub unsafe fn set_entrypoint_with_write_scope(
        &self,
        index: WasmCodePointer,
        value: usize,
        signature_hash: usize,
        write_scope: Ptr<RwxMemoryWriteScope>,
    ) {
        self.at_mut(index.value()).make_code_pointer_entry(value, signature_hash);
    }

    /// Allocates a new entry in the table and optionally initialize it.
    #[inline]
    pub unsafe fn allocate_and_initialize_entry(&self, entrypoint: usize, signature_hash: usize) -> WasmCodePointer {
        let index = self.allocate_uninitialized_entry();
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"WasmCodePointerTable write".p()));
        self.at_mut(index.value()).make_code_pointer_entry(entrypoint, signature_hash);
        index
    }

    /// Access the Freelist head, retrying if the retry marker is seen.
    #[inline(always)]
    pub unsafe fn read_freelist_head(&self) -> FreelistHead<WasmCodePointerTableEntry, 134217728> {
        loop {
            let freelist = self.freelist_head.load(MEMORY_ORDER_ACQUIRE);
            if Self::is_retry_marker(freelist) {
                // The retry marker will only be stored for a short amount of time. We can
                // check for it in a busy loop.
                continue;
            }
            return freelist;
        }
    }

    #[inline]
    pub unsafe fn allocate_uninitialized_entry(&self) -> WasmCodePointer {
        rt::dcheck!(SegmentedTableBase::is_initialized(self));
        loop {
            // Fast path, try to take an entry from the freelist.
            let mut allocated_entry: u32 = 0;
            if self.try_allocate_from_freelist(allocated_entry.p()) {
                return WasmCodePointer::with_value(allocated_entry);
            }
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in
            // AllocateTableSegment() to prevent reordering of memory accesses, which
            // could for example cause one thread to read a freelist entry before it
            // has been properly initialized.

            // The freelist is empty. We take a lock to avoid another thread from
            // allocating a new segment in the meantime. However, the freelist can
            // still grow if another thread frees an entry, so we'll merge the
            // freelists atomically in the end.
            let _guard = rt::scoped(MutexGuard::new(self.segment_allocation_mutex.p()));
            // Reload freelist head in case another thread already grew the table.
            if !self.freelist_head.load(MEMORY_ORDER_RELAXED).is_empty() {
                // Something changed, retry.
                continue;
            }
            // Freelist is (still) empty so extend this space by another segment.
            let PairSegmentedTableSegment { first: segment, second: mut freelist } =
                self.allocate_and_initialize_segment();
            // Do not allocate the last segment, as `INVALID_WASM_CODE_POINTER` (-1) masks
            // to its last entry (`INDEX_SPACE_SIZE - 1`) and must remain unmapped so
            // calls to invalid code pointers reliably crash.
            if segment.last_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT }>()
                == WasmCodePointer::INDEX_SPACE_SIZE - 1
            {
                V8::fatal_process_out_of_memory(
                    Ptr::null(),
                    c"WasmCodePointerTable::AllocateUninitializedEntry".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            // Take out the first entry before we link it to the freelist_head.
            allocated_entry = self.allocate_entry_from_freelist_non_atomic(freelist.p());
            // Merge the new freelist entries into our freelist.
            self.link_freelist(
                freelist,
                segment.last_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT }>(),
            );
            return WasmCodePointer::with_value(allocated_entry);
        }
    }

    /// Try to allocate the first entry of the freelist.
    ///
    /// This method is mostly a wrapper around an atomic compare-and-swap which
    /// replaces the current freelist head with the next entry in the freelist,
    /// thereby allocating the entry at the start of the freelist.
    #[inline(always)]
    pub unsafe fn try_allocate_from_freelist(&self, index: Ptr<u32>) -> bool {
        loop {
            let mut current_freelist_head = self.read_freelist_head();
            if current_freelist_head.is_empty() {
                return false;
            }
            // Temporarily replace the freelist head with a marker to gain exclusive
            // access to it. This avoids a race condition where another thread could
            // unmap the memory while we're trying to read from it.
            if !self.freelist_head.compare_exchange_strong(
                current_freelist_head.p(),
                Self::RETRY_MARKER,
                MEMORY_ORDER_SEQ_CST,
            ) {
                continue;
            }
            let next_freelist_entry = self.at_mut(current_freelist_head.next()).get_next_freelist_entry_index();
            let new_freelist_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::with_next(
                next_freelist_entry,
                current_freelist_head.length().wrapping_sub(1),
            );
            // We are allowed to overwrite the freelist_head since we stored the
            // RETRY_MARKER in there.
            self.freelist_head.store(new_freelist_head, MEMORY_ORDER_RELAXED);
            *index.m() = current_freelist_head.next();
            return true;
        }
    }

    /// Not atomic and should only be used if you have exclusive access to the
    /// freelist.
    #[inline(always)]
    pub unsafe fn allocate_entry_from_freelist_non_atomic(
        &self,
        freelist_head: Ptr<FreelistHead<WasmCodePointerTableEntry, 134217728>>,
    ) -> u32 {
        // DCHECK(!freelist_head->is_empty());
        let index = freelist_head.next();
        let next_next = self.at_mut(freelist_head.next()).get_next_freelist_entry_index();
        *freelist_head.m() = FreelistHead::with_next(next_next, freelist_head.length().wrapping_sub(1));
        index
    }

    /// Free an entry, which will add it to the free list.
    #[inline]
    pub unsafe fn free_entry(&self, entry: WasmCodePointer) {
        // TODO(sroettger): adding to the inline freelist requires a WriteScope. We
        // could keep a second fixed size out-of-line freelist to avoid frequent
        // permission changes here.
        self.link_freelist(FreelistHead::with_next(entry.value(), 1), entry.value());
    }

    /// Atomically link a freelist into the current freelist head.
    #[inline(always)]
    pub unsafe fn link_freelist(
        &self,
        freelist_to_link: FreelistHead<WasmCodePointerTableEntry, 134217728>,
        last_element: u32,
    ) -> FreelistHead<WasmCodePointerTableEntry, 134217728> {
        // DCHECK(!freelist_to_link.is_empty());
        let mut current_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        let mut new_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        loop {
            {
                current_head = self.read_freelist_head();
                new_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::with_next(
                    freelist_to_link.next(),
                    freelist_to_link.length().wrapping_add(current_head.length()),
                );
                let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"write free list entry".p()));
                self.at_mut(last_element).make_freelist_entry(current_head.next());
                // This must be a release store since we previously wrote the freelist
                // entries in AllocateTableSegment() and we need to prevent the writes from
                // being reordered past this store. See AllocateEntry() for more details.
            }
            if self.freelist_head.compare_exchange_strong(current_head.p(), new_head, MEMORY_ORDER_RELEASE) {
                break;
            }
        }
        new_head
    }

    /// The table should be initialized exactly once before use.
    pub unsafe fn initialize(&self) {
        // no read only size
        SegmentedTableBase::initialize(
            self,
            WASM_CODE_POINTER_TABLE_RESERVATION_SIZE,
            0,
            WasmCodePointerTableEntry::IS_WRITE_PROTECTED,
        );
    }

    /// Free any resources used by the table.
    pub unsafe fn tear_down(&self) {
        self.free_native_function_handles();
        self.sweep_segments(0);
        // DCHECK(freelist_head.load().is_empty());
        SegmentedTableBase::tear_down(self);
    }
}

pub unsafe fn get_process_wide_wasm_code_pointer_table() -> Ptr<WasmCodePointerTable> {
    if GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT_GUARD.begin() {
        GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT.p().construct_wasm_code_pointer_table();
        GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT_GUARD.end();
    }
    GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT.p().get()
}

pub static GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT: rt::Global<LeakyObject<WasmCodePointerTable>> =
    rt::Global::zeroed();

pub static GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl WasmCodePointerTable {
    /// Helper functions for converting a freelist to a vector and back.
    /// Freelist access is not atomic.
    pub unsafe fn freelist_to_vector(
        &self,
        ret: Ptr<vector<u32, allocator<u32>>>,
        freelist: FreelistHead<WasmCodePointerTableEntry, 134217728>,
    ) {
        // DCHECK(!freelist.is_empty());
        *ret.m() = vector::<u32, allocator<u32>>::with_n(freelist.length() as usize);
        let _entries = rt::guard(ret);
        let mut entry = freelist.next();
        for i in 0..freelist.length() {
            *ret.index_mut(i as usize).m() = entry;
            entry = self.at_mut(entry).get_next_freelist_entry_index();
        }
        core::mem::forget(_entries);
    }

    pub unsafe fn vector_to_freelist(
        &self,
        entries: Ptr<vector<u32, allocator<u32>>>,
    ) -> FreelistHead<WasmCodePointerTableEntry, 134217728> {
        if entries.empty() {
            return FreelistHead::new();
        }
        let new_freelist = FreelistHead::<WasmCodePointerTableEntry, 134217728>::with_next(
            *entries.index_mut(0),
            entries.size() as u32,
        );
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Freelist write".p()));
        let mut i: usize = 0;
        while i < entries.size().wrapping_sub(1) {
            let entry = *entries.index_mut(i);
            let next_entry = *entries.index_mut(i + 1);
            self.at_mut(entry).make_freelist_entry(next_entry);
            i += 1;
        }
        new_freelist
    }

    /// Iterate through the freelist to find and unmap empty segments. Will return
    /// early if there's less than `threshold` many elements in the freelist.
    pub unsafe fn sweep_segments(&self, mut threshold: usize) {
        if threshold < SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT {
            // We need at least a whole empty segment if we want to sweep anything.
            threshold = SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT;
        }
        let mut initial_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        let empty_freelist = FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        loop {
            initial_head = self.read_freelist_head();
            if (initial_head.length() as usize) < threshold {
                return;
            }
            // Try to unlink the freelist. If it fails, try again.
            if self.freelist_head.compare_exchange_strong(initial_head.p(), empty_freelist, MEMORY_ORDER_SEQ_CST) {
                break;
            }
        }
        // We unlinked the whole free list, so we have exclusive access to it at
        // this point.

        // Now search for empty segments (== all entries are freelist entries) and
        // unlink them.

        rt::object!(vector<u32, allocator<u32>>, freelist_entries = self.freelist_to_vector(initial_head));
        sort_wrap_iter(freelist_entries.begin_mut(), freelist_entries.end_mut());
        // The minimum threshold is ENTRIES_PER_SEGMENT.
        // DCHECK_GE(freelist_entries.size(), ENTRIES_PER_SEGMENT);
        // We iterate over all freelist entries and copy them over to a new vector,
        // while skipping and unmapping empty segments.
        rt::scoped!(vector<u32, allocator<u32>>, new_freelist_entries = vector::<u32, allocator<u32>>::new());
        let mut i: usize = 0;
        while i < freelist_entries.size() {
            'next: {
                let entry = *freelist_entries.index_mut(i);
                let segment = SegmentedTableSegment::<WasmCodePointerTableEntry, 134217728>::containing::<
                    { SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT },
                >(entry);
                if segment
                    .first_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT }>()
                    == entry
                    && i.wrapping_add(SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT)
                        .wrapping_sub(1)
                        < freelist_entries.size()
                {
                    let last_entry = *freelist_entries.index_mut(
                        i.wrapping_add(SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT)
                            .wrapping_sub(1),
                    );
                    if segment
                        .last_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT }>()
                        == last_entry
                    {
                        // The whole segment is empty. Delete the segment and skip all
                        // entries;
                        self.free_table_segment(segment.base);
                        i = i.wrapping_add(
                            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT - 1,
                        );
                        break 'next;
                    }
                }
                new_freelist_entries.push_back_copy(entry);
            }
            i = i.wrapping_add(1);
        }
        // DCHECK_LE(new_freelist_entries.size(), freelist_entries.size());
        // DCHECK(is_aligned(freelist_entries.size() - new_freelist_entries.size(), ENTRIES_PER_SEGMENT));
        if new_freelist_entries.empty() {
            return;
        }
        // Finally, add the new freelist back.

        let last_element = *new_freelist_entries.back_mut();
        let new_freelist =
            self.vector_to_freelist(Ptr::to(&mut rt::scoped(vector::new_copy(new_freelist_entries.p())).0));
        self.link_freelist(new_freelist, last_element);
    }

    /// Add an entry for a native function address, used by the C API.
    pub unsafe fn get_or_create_handle_for_native_function(&self, addr: usize) -> WasmCodePointer {
        let _guard = rt::scoped(MutexGuard::new(self.native_function_map_mutex.p()));
        let it = self.native_function_map.find_mut(addr.p());
        if ne(it, self.native_function_map.end_mut()) {
            return it.arrow().second;
        }
        let handle = self.allocate_and_initialize_entry(addr, usize::MAX);
        self.native_function_map.insert_pair_move::<TreeNodeWasmCodePointer, allocator<TreeNodeWasmCodePointer>>(
            Ptr::to(&mut pair::with_u1(addr, handle)),
        );
        handle
    }

    /// Compare the address of the entry.
    pub unsafe fn entrypoint_equal_to(&self, index: WasmCodePointer, address: usize) -> bool {
        self.at_mut(index.value()).get_entrypoint_without_signature_check() == address
    }

    /// Free all handles in the `native_function_map`.
    pub unsafe fn free_native_function_handles(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.native_function_map_mutex.p()));
        let begin = self.native_function_map.begin_mut();
        let end = self.native_function_map.end_mut();
        while ne(begin, end) {
            let parts = begin.deref();
            let handle = parts.second.p();
            self.free_entry(*handle);
            begin.inc();
        }
        self.native_function_map.clear_2();
    }
}
