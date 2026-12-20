// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-pointer-table-inl.h, src/wasm/wasm-code-pointer-table.cc, src/wasm/wasm-code-pointer-table.h

use crate::include::v8_internal::WASM_CODE_POINTER_TABLE_RESERVATION_SIZE;
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::atomic::{
    AtomicBaseFreelistHead_5, AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
    MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::map::{MapIteratorWasmCodePointer, MapWasmCodePointer, ne};
use crate::lib::memory::allocator;
use crate::lib::tree::TreeNodeWasmCodePointer;
use crate::lib::utility::{PairSegmentedTableSegment_5, pair};
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::{Construct_2, LeakyObject};
use crate::src::base::logging::{cmp_eq_impl_usize, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, WasmCodePointer};
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::segmented_table::{
    FreelistHead, MakeFreelistEntry_2, SegmentedTable, SegmentedTableBase, SegmentedTableSegment,
};
use rt::offset_of;

/// Defines the entries in the WasmCodePointerTable and specifies the encoding.
/// When entries are in use, they contain the address of a valid Wasm code entry,
/// while free entries contain an index to the next element in the freelist.
///
/// All reads and writes use relaxed memory ordering and need to be synchronized
/// by the caller.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableEntry {
    pub entrypoint: atomic<usize, AtomicBaseTrue<usize>>,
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
const _: () =
    assert!(WasmCodePointer::WASM_CODE_POINTER_TABLE_ENTRY_SIZE as usize == size_of::<WasmCodePointerTableEntry>());

impl WasmCodePointerTable {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>) =
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::new();
        (*this).freelist_head =
            atomic::<FreelistHead<WasmCodePointerTableEntry, 134217728>, AtomicBaseFreelistHead_5>::from_d(
                FreelistHead::<WasmCodePointerTableEntry, 134217728>::new(),
            );
        Mutex::construct(&raw mut (*this).segment_allocation_mutex);
        Mutex::construct(&raw mut (*this).native_function_map_mutex);
        MapWasmCodePointer::construct(&raw mut (*this).native_function_map);
    }

    pub const OFFSET_OF_SIGNATURE_HASH: i32 = offset_of!(WasmCodePointerTableEntry, signature_hash) as i32;

    /// This marker is used to temporarily unlink the freelist to get exclusive
    /// access.
    pub const RETRY_MARKER: FreelistHead<WasmCodePointerTableEntry, 134217728> =
        FreelistHead::<WasmCodePointerTableEntry, 134217728> {
            next: 0xffffffff,
            length: 0,
            _of: std::marker::PhantomData,
        };

    #[inline]
    pub unsafe fn is_retry_marker(freelist: FreelistHead<WasmCodePointerTableEntry, 134217728>) -> bool {
        freelist.length() == Self::RETRY_MARKER.length() && freelist.next() == Self::RETRY_MARKER.next()
    }
}

rt::forward!(WasmCodePointerTable as Construct_2: construct(this: *mut Self) = Self::construct);

impl WasmCodePointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Set the entry to point to a given entrypoint.
    #[inline]
    pub unsafe fn make_code_pointer_entry(this: *mut Self, entrypoint: usize, signature_hash: usize) {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
            &raw mut (*this).entrypoint.base.base,
            entrypoint,
            MEMORY_ORDER_RELAXED,
        );
        (*this).signature_hash = signature_hash;
    }

    #[inline]
    pub unsafe fn update_code_pointer_entry(this: *mut Self, entrypoint: usize, signature_hash: usize) {
        let _cmp = cmp_eq_impl_usize((*this).signature_hash, signature_hash);
        rt::check!(_cmp, v8_fatal, c"signature_hash_ == signature_hash");
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
            &raw mut (*this).entrypoint.base.base,
            entrypoint,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Load code entrypoint pointer stored in this entry.
    #[inline]
    pub unsafe fn get_entrypoint_without_signature_check(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).entrypoint.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32) {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
            &raw mut (*this).entrypoint.base.base,
            next_entry_index as usize,
            MEMORY_ORDER_RELAXED,
        );
        (*this).signature_hash = INVALID_WASM_SIGNATURE_HASH;
    }
}

rt::forward!(WasmCodePointerTableEntry as MakeFreelistEntry_2: make_freelist_entry(this: *mut Self, next_entry_index: u32) = Self::make_freelist_entry);

impl WasmCodePointerTableEntry {
    /// Get the index of the next entry on the freelist.
    #[inline]
    pub unsafe fn get_next_freelist_entry_index(this: *const Self) -> u32 {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).entrypoint.base.base,
            MEMORY_ORDER_RELAXED,
        ) as u32
    }
}

impl WasmCodePointerTable {
    /// Read the entrypoint at a given index.
    #[inline]
    pub unsafe fn get_entrypoint_without_signature_check(this: *const Self, index: WasmCodePointer) -> usize {
        WasmCodePointerTableEntry::get_entrypoint_without_signature_check(SegmentedTable::<
            WasmCodePointerTableEntry,
            134217728,
        >::at(
            this as *const SegmentedTable<WasmCodePointerTableEntry, 134217728>,
            index.value(),
        ))
    }

    /// Sets the entrypoint of the entry referenced by the given index.
    /// You need to hold a `WriteScope` while calling it.
    #[inline]
    pub unsafe fn update_entrypoint_unlocked(
        this: *mut Self,
        index: WasmCodePointer,
        value: usize,
        signature_hash: usize,
    ) {
        WasmCodePointerTableEntry::update_code_pointer_entry(
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at_mut(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                index.value(),
            ),
            value,
            signature_hash,
        );
    }

    #[inline]
    pub unsafe fn set_entrypoint_and_signature(
        this: *mut Self,
        index: WasmCodePointer,
        value: usize,
        signature_hash: usize,
    ) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"WasmCodePointerTable write".as_ptr()));
        WasmCodePointerTableEntry::make_code_pointer_entry(
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at_mut(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                index.value(),
            ),
            value,
            signature_hash,
        );
    }

    #[inline]
    pub unsafe fn set_entrypoint_with_write_scope(
        this: *mut Self,
        index: WasmCodePointer,
        value: usize,
        signature_hash: usize,
        write_scope: *mut RwxMemoryWriteScope,
    ) {
        WasmCodePointerTableEntry::make_code_pointer_entry(
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at_mut(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                index.value(),
            ),
            value,
            signature_hash,
        );
    }

    /// Allocates a new entry in the table and optionally initialize it.
    #[inline]
    pub unsafe fn allocate_and_initialize_entry(
        this: *mut Self,
        entrypoint: usize,
        signature_hash: usize,
    ) -> WasmCodePointer {
        let index = Self::allocate_uninitialized_entry(this);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"WasmCodePointerTable write".as_ptr()));
        WasmCodePointerTableEntry::make_code_pointer_entry(
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at_mut(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                index.value(),
            ),
            entrypoint,
            signature_hash,
        );
        index
    }

    /// Access the Freelist head, retrying if the retry marker is seen.
    #[inline(always)]
    pub unsafe fn read_freelist_head(this: *mut Self) -> FreelistHead<WasmCodePointerTableEntry, 134217728> {
        loop {
            let freelist = AtomicBaseFreelistHead_5::load(&raw const (*this).freelist_head.base, MEMORY_ORDER_ACQUIRE);
            if Self::is_retry_marker(freelist) {
                // The retry marker will only be stored for a short amount of time. We can
                // check for it in a busy loop.
                continue;
            }
            return freelist;
        }
    }

    #[inline]
    pub unsafe fn allocate_uninitialized_entry(this: *mut Self) -> WasmCodePointer {
        loop {
            // Fast path, try to take an entry from the freelist.
            let mut allocated_entry: u32 = 0;
            if Self::try_allocate_from_freelist(this, &raw mut allocated_entry) {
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
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).segment_allocation_mutex));
            // Reload freelist head in case another thread already grew the table.
            if !AtomicBaseFreelistHead_5::load(&raw const (*this).freelist_head.base, MEMORY_ORDER_RELAXED).is_empty() {
                // Something changed, retry.
                continue;
            }
            // Freelist is (still) empty so extend this space by another segment.
            let PairSegmentedTableSegment_5 { first: segment, second: mut freelist } =
                SegmentedTable::<WasmCodePointerTableEntry, 134217728>::allocate_and_initialize_segment(
                    this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                );
            // Do not allocate the last segment, as `INVALID_WASM_CODE_POINTER` (-1) masks
            // to its last entry (`INDEX_SPACE_SIZE - 1`) and must remain unmapped so
            // calls to invalid code pointers reliably crash.
            if segment.last_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT }>()
                == WasmCodePointer::INDEX_SPACE_SIZE - 1
            {
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"WasmCodePointerTable::AllocateUninitializedEntry".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            // Take out the first entry before we link it to the freelist_head.
            allocated_entry = Self::allocate_entry_from_freelist_non_atomic(this, &raw mut freelist);
            // Merge the new freelist entries into our freelist.
            Self::link_freelist(
                this,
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
    pub unsafe fn try_allocate_from_freelist(this: *mut Self, index: *mut u32) -> bool {
        loop {
            let mut current_freelist_head = Self::read_freelist_head(this);
            if current_freelist_head.is_empty() {
                return false;
            }
            // Temporarily replace the freelist head with a marker to gain exclusive
            // access to it. This avoids a race condition where another thread could
            // unmap the memory while we're trying to read from it.
            if !AtomicBaseFreelistHead_5::compare_exchange_strong(
                &raw mut (*this).freelist_head.base,
                &raw mut current_freelist_head,
                Self::RETRY_MARKER,
                MEMORY_ORDER_SEQ_CST,
            ) {
                continue;
            }
            let next_freelist_entry = WasmCodePointerTableEntry::get_next_freelist_entry_index(SegmentedTable::<
                WasmCodePointerTableEntry,
                134217728,
            >::at_mut(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                current_freelist_head.next(),
            ));
            let new_freelist_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::with_next(
                next_freelist_entry,
                current_freelist_head.length().wrapping_sub(1),
            );
            // We are allowed to overwrite the freelist_head since we stored the
            // RETRY_MARKER in there.
            AtomicBaseFreelistHead_5::store(
                &raw mut (*this).freelist_head.base,
                new_freelist_head,
                MEMORY_ORDER_RELAXED,
            );
            *index = current_freelist_head.next();
            return true;
        }
    }

    /// Not atomic and should only be used if you have exclusive access to the
    /// freelist.
    #[inline(always)]
    pub unsafe fn allocate_entry_from_freelist_non_atomic(
        this: *mut Self,
        freelist_head: *mut FreelistHead<WasmCodePointerTableEntry, 134217728>,
    ) -> u32 {
        let index = (*freelist_head).next();
        let next_next = WasmCodePointerTableEntry::get_next_freelist_entry_index(SegmentedTable::<
            WasmCodePointerTableEntry,
            134217728,
        >::at_mut(
            this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
            (*freelist_head).next(),
        ));
        *freelist_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::with_next(
            next_next,
            (*freelist_head).length().wrapping_sub(1),
        );
        index
    }

    /// Free an entry, which will add it to the free list.
    #[inline]
    pub unsafe fn free_entry(this: *mut Self, entry: WasmCodePointer) {
        // TODO(sroettger): adding to the inline freelist requires a WriteScope. We
        // could keep a second fixed size out-of-line freelist to avoid frequent
        // permission changes here.
        Self::link_freelist(
            this,
            FreelistHead::<WasmCodePointerTableEntry, 134217728>::with_next(entry.value(), 1),
            entry.value(),
        );
    }

    /// Atomically link a freelist into the current freelist head.
    #[inline(always)]
    pub unsafe fn link_freelist(
        this: *mut Self,
        freelist_to_link: FreelistHead<WasmCodePointerTableEntry, 134217728>,
        last_element: u32,
    ) -> FreelistHead<WasmCodePointerTableEntry, 134217728> {
        let mut current_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        let mut new_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        loop {
            {
                current_head = Self::read_freelist_head(this);
                new_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::with_next(
                    freelist_to_link.next(),
                    freelist_to_link.length().wrapping_add(current_head.length()),
                );
                let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"write free list entry".as_ptr()));
                WasmCodePointerTableEntry::make_freelist_entry(
                    SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at_mut(
                        this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                        last_element,
                    ),
                    current_head.next(),
                );
                // This must be a release store since we previously wrote the freelist
                // entries in AllocateTableSegment() and we need to prevent the writes from
                // being reordered past this store. See allocate_entry() for more details.
            }
            if AtomicBaseFreelistHead_5::compare_exchange_strong(
                &raw mut (*this).freelist_head.base,
                &raw mut current_head,
                new_head,
                MEMORY_ORDER_RELEASE,
            ) {
                break;
            }
        }
        new_head
    }

    /// The table should be initialized exactly once before use.
    pub unsafe fn initialize(this: *mut Self) {
        // no read only size
        SegmentedTableBase::initialize(
            this as *mut SegmentedTableBase,
            WASM_CODE_POINTER_TABLE_RESERVATION_SIZE,
            0,
            WasmCodePointerTableEntry::IS_WRITE_PROTECTED,
        );
    }

    /// Free any resources used by the table.
    pub unsafe fn tear_down(this: *mut Self) {
        Self::free_native_function_handles(this);
        Self::sweep_segments(this, 0);
        SegmentedTableBase::tear_down(this as *mut SegmentedTableBase);
    }
}

pub unsafe fn get_process_wide_wasm_code_pointer_table() -> *mut WasmCodePointerTable {
    if GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT_GUARD.begin() {
        LeakyObject::<WasmCodePointerTable>::construct(GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT.p());
        GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT_GUARD.end();
    }
    LeakyObject::<WasmCodePointerTable>::get(GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT.p())
}

pub static GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT: rt::Global<LeakyObject<WasmCodePointerTable>> =
    rt::Global::zeroed();

pub static GET_PROCESS_WIDE_WASM_CODE_POINTER_TABLE_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl WasmCodePointerTable {
    /// Helper functions for converting a freelist to a vector and back.
    /// Freelist access is not atomic.
    pub unsafe fn freelist_to_vector(
        ret: *mut vector<u32, allocator<u32>>,
        this: *mut Self,
        freelist: FreelistHead<WasmCodePointerTableEntry, 134217728>,
    ) {
        *ret = vector::<u32, allocator<u32>>::with_n(freelist.length() as usize);
        let _entries = rt::guard(ret);
        let mut entry = freelist.next();
        for i in 0..freelist.length() {
            *vector::<u32, allocator<u32>>::index_mut(ret, i as usize) = entry;
            entry = WasmCodePointerTableEntry::get_next_freelist_entry_index(SegmentedTable::<
                WasmCodePointerTableEntry,
                134217728,
            >::at_mut(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                entry,
            ));
        }
        core::mem::forget(_entries);
    }

    pub unsafe fn vector_to_freelist(
        this: *mut Self,
        entries: *mut vector<u32, allocator<u32>>,
    ) -> FreelistHead<WasmCodePointerTableEntry, 134217728> {
        if vector::<u32, allocator<u32>>::empty(entries) {
            return FreelistHead::new();
        }
        let new_freelist = FreelistHead::<WasmCodePointerTableEntry, 134217728>::with_next(
            *vector::<u32, allocator<u32>>::index_mut(entries, 0),
            vector::<u32, allocator<u32>>::size(entries) as u32,
        );
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Freelist write".as_ptr()));
        let mut i: usize = 0;
        while i < vector::<u32, allocator<u32>>::size(entries).wrapping_sub(1) {
            let entry = *vector::<u32, allocator<u32>>::index_mut(entries, i);
            let next_entry = *vector::<u32, allocator<u32>>::index_mut(entries, i + 1);
            WasmCodePointerTableEntry::make_freelist_entry(
                SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at_mut(
                    this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                    entry,
                ),
                next_entry,
            );
            i += 1;
        }
        new_freelist
    }

    /// Iterate through the freelist to find and unmap empty segments. Will return
    /// early if there's less than `threshold` many elements in the freelist.
    pub unsafe fn sweep_segments(this: *mut Self, mut threshold: usize) {
        if threshold < SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT {
            // We need at least a whole empty segment if we want to sweep anything.
            threshold = SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT;
        }
        let mut initial_head = FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        let empty_freelist = FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        loop {
            initial_head = Self::read_freelist_head(this);
            if (initial_head.length() as usize) < threshold {
                return;
            }
            // Try to unlink the freelist. If it fails, try again.
            if AtomicBaseFreelistHead_5::compare_exchange_strong(
                &raw mut (*this).freelist_head.base,
                &raw mut initial_head,
                empty_freelist,
                MEMORY_ORDER_SEQ_CST,
            ) {
                break;
            }
        }
        // We unlinked the whole free list, so we have exclusive access to it at
        // this point.

        // Now search for empty segments (== all entries are freelist entries) and
        // unlink them.

        rt::object!(vector<u32, allocator<u32>>, freelist_entries = Self::freelist_to_vector(this, initial_head));
        sort_wrap_iter::<u32>(
            vector::<u32, allocator<u32>>::begin_mut(freelist_entries),
            vector::<u32, allocator<u32>>::end_mut(freelist_entries),
        );
        // The minimum threshold is ENTRIES_PER_SEGMENT.
        // We iterate over all freelist entries and copy them over to a new vector,
        // while skipping and unmapping empty segments.
        rt::scoped!(vector<u32, allocator<u32>>, new_freelist_entries = vector::<u32, allocator<u32>>::new());
        let mut i: usize = 0;
        while i < vector::<u32, allocator<u32>>::size(freelist_entries) {
            'next: {
                let entry = *vector::<u32, allocator<u32>>::index_mut(freelist_entries, i);
                let segment = SegmentedTableSegment::<WasmCodePointerTableEntry, 134217728>::containing::<
                    { SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT },
                >(entry);
                if segment
                    .first_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT }>()
                    == entry
                    && i.wrapping_add(SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT)
                        .wrapping_sub(1)
                        < vector::<u32, allocator<u32>>::size(freelist_entries)
                {
                    let last_entry = *vector::<u32, allocator<u32>>::index_mut(
                        freelist_entries,
                        i.wrapping_add(SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT)
                            .wrapping_sub(1),
                    );
                    if segment
                        .last_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT }>()
                        == last_entry
                    {
                        // The whole segment is empty. Delete the segment and skip all
                        // entries;
                        SegmentedTableBase::free_table_segment(this as *mut SegmentedTableBase, segment.base);
                        i = i.wrapping_add(
                            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT - 1,
                        );
                        break 'next;
                    }
                }
                vector::<u32, allocator<u32>>::push_back_copy(&raw mut new_freelist_entries, entry);
            }
            i = i.wrapping_add(1);
        }
        if vector::<u32, allocator<u32>>::empty(&raw const new_freelist_entries) {
            return;
        }
        // Finally, add the new freelist back.

        let last_element = *vector::<u32, allocator<u32>>::back_mut(&raw mut new_freelist_entries);
        let new_freelist = Self::vector_to_freelist(
            this,
            &mut rt::scoped(vector::<u32, allocator<u32>>::new_copy(&raw const new_freelist_entries)).0,
        );
        Self::link_freelist(this, new_freelist, last_element);
    }

    /// Add an entry for a native function address, used by the C API.
    pub unsafe fn get_or_create_handle_for_native_function(this: *mut Self, addr: usize) -> WasmCodePointer {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).native_function_map_mutex));
        let it = MapWasmCodePointer::find_mut_4(&raw mut (*this).native_function_map, &raw const addr);
        if ne::<usize, WasmCodePointer, TreeNodeWasmCodePointer>(
            it,
            MapWasmCodePointer::end_mut(&raw mut (*this).native_function_map),
        ) {
            return (*MapIteratorWasmCodePointer::arrow(&raw const it)).second;
        }
        let handle = Self::allocate_and_initialize_entry(this, addr, usize::MAX);
        MapWasmCodePointer::insert(
            &raw mut (*this).native_function_map,
            &mut pair::<usize, WasmCodePointer>::with_u1(addr, handle),
        );
        handle
    }

    /// Compare the address of the entry.
    pub unsafe fn entrypoint_equal_to(this: *mut Self, index: WasmCodePointer, address: usize) -> bool {
        WasmCodePointerTableEntry::get_entrypoint_without_signature_check(SegmentedTable::<
            WasmCodePointerTableEntry,
            134217728,
        >::at_mut(
            this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
            index.value(),
        )) == address
    }

    /// Free all handles in the `native_function_map`.
    pub unsafe fn free_native_function_handles(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).native_function_map_mutex));
        let mut begin = MapWasmCodePointer::begin_mut(&raw mut (*this).native_function_map);
        let end = MapWasmCodePointer::end_mut(&raw mut (*this).native_function_map);
        while ne::<usize, WasmCodePointer, TreeNodeWasmCodePointer>(begin, end) {
            let parts = MapIteratorWasmCodePointer::deref(&raw const begin) as *const pair<usize, WasmCodePointer>;
            let handle = &raw const (*parts).second;
            Self::free_entry(this, *handle);
            MapIteratorWasmCodePointer::inc(&raw mut begin);
        }
        MapWasmCodePointer::clear_2(&raw mut (*this).native_function_map);
    }
}
