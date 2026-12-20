// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-pointer-table-inl.h, src/wasm/wasm-code-pointer-table.cc, src/wasm/wasm-code-pointer-table.h

use crate::include::v8_internal::kWasmCodePointerTableReservationSize;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_FreelistHead_0_031f4, __Cr_atomic_FreelistHead_69598, atomic_usize,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__tree::{__tree_iterator_21be, __tree_node_c255};
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::lib::__vector::vector::vector_BigO;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_usize_WasmCodePointer};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{WasmCodePointer, kInvalidWasmSignatureHash};
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::segmented_table::{
    SegmentedTable, SegmentedTableBase, SegmentedTable_FreelistHead, SegmentedTable_Segment,
};
use rt::offset_of;

impl WasmCodePointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Set the entry to point to a given entrypoint.
    #[inline]
    pub unsafe fn MakeCodePointerEntry(this: *mut Self, entrypoint: usize, signature_hash: usize) {
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).entrypoint_.base.base,
            entrypoint,
            memory_order_relaxed,
        );
        (*this).signature_hash_ = signature_hash;
    }

    #[inline]
    pub unsafe fn UpdateCodePointerEntry(this: *mut Self, entrypoint: usize, signature_hash: usize) {
        let _cmp = CmpEQImpl_usize_usize((*this).signature_hash_, signature_hash);
        rt::check!(_cmp, V8_Fatal, c"signature_hash_ == signature_hash");
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).entrypoint_.base.base,
            entrypoint,
            memory_order_relaxed,
        );
    }

    /// Load code entrypoint pointer stored in this entry.
    #[inline]
    pub unsafe fn GetEntrypointWithoutSignatureCheck(this: *const Self) -> usize {
        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_relaxed,
        )
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).entrypoint_.base.base,
            next_entry_index as usize,
            memory_order_relaxed,
        );
        (*this).signature_hash_ = kInvalidWasmSignatureHash;
    }

    /// Get the index of the next entry on the freelist.
    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> u32 {
        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_relaxed,
        ) as u32
    }
}

impl WasmCodePointerTable {
    /// Read the entrypoint at a given index.
    #[inline]
    pub unsafe fn GetEntrypointWithoutSignatureCheck(this: *const Self, index: WasmCodePointer) -> usize {
        WasmCodePointerTableEntry::GetEntrypointWithoutSignatureCheck(SegmentedTable::<
            WasmCodePointerTableEntry,
            134217728,
        >::at_const(
            this as *const SegmentedTable<WasmCodePointerTableEntry, 134217728>,
            index.value(),
        ))
    }

    /// Sets the entrypoint of the entry referenced by the given index.
    /// You need to hold a `WriteScope` while calling it.
    #[inline]
    pub unsafe fn UpdateEntrypointUnlocked(
        this: *mut Self,
        index: WasmCodePointer,
        value: usize,
        signature_hash: usize,
    ) {
        WasmCodePointerTableEntry::UpdateCodePointerEntry(
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                index.value(),
            ),
            value,
            signature_hash,
        );
    }

    #[inline]
    pub unsafe fn SetEntrypointAndSignature(
        this: *mut Self,
        index: WasmCodePointer,
        value: usize,
        signature_hash: usize,
    ) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"WasmCodePointerTable write".as_ptr()));
        WasmCodePointerTableEntry::MakeCodePointerEntry(
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                index.value(),
            ),
            value,
            signature_hash,
        );
    }

    #[inline]
    pub unsafe fn SetEntrypointWithWriteScope(
        this: *mut Self,
        index: WasmCodePointer,
        value: usize,
        signature_hash: usize,
        write_scope: *mut RwxMemoryWriteScope,
    ) {
        WasmCodePointerTableEntry::MakeCodePointerEntry(
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                index.value(),
            ),
            value,
            signature_hash,
        );
    }

    /// Allocates a new entry in the table and optionally initialize it.
    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        entrypoint: usize,
        signature_hash: usize,
    ) -> WasmCodePointer {
        let index = Self::AllocateUninitializedEntry(this);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"WasmCodePointerTable write".as_ptr()));
        WasmCodePointerTableEntry::MakeCodePointerEntry(
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at(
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
    pub unsafe fn ReadFreelistHead(
        this: *mut Self,
    ) -> SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728> {
        loop {
            let freelist = __Cr___atomic_base_FreelistHead_0_031f4::__Cr_load_memory_order_const_e55e1(
                &raw const (*this).freelist_head_.base,
                memory_order_acquire,
            );
            if Self::IsRetryMarker(freelist) {
                // The retry marker will only be stored for a short amount of time. We can
                // check for it in a busy loop.
                continue;
            }
            return freelist;
        }
    }

    #[inline]
    pub unsafe fn AllocateUninitializedEntry(this: *mut Self) -> WasmCodePointer {
        loop {
            // Fast path, try to take an entry from the freelist.
            let mut allocated_entry: u32 = 0;
            if Self::TryAllocateFromFreelist(this, &raw mut allocated_entry) {
                return WasmCodePointer::new_u32(allocated_entry);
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
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).segment_allocation_mutex_));
            // Reload freelist head in case another thread already grew the table.
            if !__Cr___atomic_base_FreelistHead_0_031f4::__Cr_load_memory_order_const_e55e1(
                &raw const (*this).freelist_head_.base,
                memory_order_relaxed,
            )
            .is_empty()
            {
                // Something changed, retry.
                continue;
            }
            // Freelist is (still) empty so extend this space by another segment.
            let mut parts = SegmentedTable::<WasmCodePointerTableEntry, 134217728>::AllocateAndInitializeSegment(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
            );
            let segment = __Cr_get_T_610_8d36b::<
                SegmentedTable_Segment<WasmCodePointerTableEntry, 134217728>,
                SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
            >(&raw mut parts);
            let freelist = __Cr_get_T_610_04e97::<
                SegmentedTable_Segment<WasmCodePointerTableEntry, 134217728>,
                SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
            >(&raw mut parts);
            // Do not allocate the last segment, as `kInvalidWasmCodePointer` (-1) masks
            // to its last entry (`kIndexSpaceSize - 1`) and must remain unmapped so
            // calls to invalid code pointers reliably crash.
            if (*segment).last_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b }>() == WasmCodePointer::kIndexSpaceSize - 1 {
                V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"WasmCodePointerTable::AllocateUninitializedEntry".as_ptr(), V8_kNoOOMDetails.p());
            }
            // Take out the first entry before we link it to the freelist_head.
            allocated_entry = Self::AllocateEntryFromFreelistNonAtomic(this, freelist);
            // Merge the new freelist entries into our freelist.
            Self::LinkFreelist(this, *freelist, (*segment).last_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b }>());
            return WasmCodePointer::new_u32(allocated_entry);
        }
    }

    /// Try to allocate the first entry of the freelist.
    ///
    /// This method is mostly a wrapper around an atomic compare-and-swap which
    /// replaces the current freelist head with the next entry in the freelist,
    /// thereby allocating the entry at the start of the freelist.
    #[inline(always)]
    pub unsafe fn TryAllocateFromFreelist(this: *mut Self, index: *mut u32) -> bool {
        loop {
            let mut current_freelist_head = Self::ReadFreelistHead(this);
            if current_freelist_head.is_empty() {
                return false;
            }
            // Temporarily replace the freelist head with a marker to gain exclusive
            // access to it. This avoids a race condition where another thread could
            // unmap the memory while we're trying to read from it.
            if !__Cr___atomic_base_FreelistHead_0_031f4::compare_exchange_strong_FreelistHead_ref(
                &raw mut (*this).freelist_head_.base,
                &raw mut current_freelist_head,
                Self::kRetryMarker,
                memory_order_seq_cst,
            ) {
                continue;
            }
            let next_freelist_entry = WasmCodePointerTableEntry::GetNextFreelistEntryIndex(SegmentedTable::<
                WasmCodePointerTableEntry,
                134217728,
            >::at(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                current_freelist_head.next(),
            ));
            let new_freelist_head = SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new_u32(
                next_freelist_entry,
                current_freelist_head.length().wrapping_sub(1),
            );
            // We are allowed to overwrite the freelist_head_ since we stored the
            // kRetryMarker in there.
            __Cr___atomic_base_FreelistHead_0_031f4::store_FreelistHead(
                &raw mut (*this).freelist_head_.base,
                new_freelist_head,
                memory_order_relaxed,
            );
            *index = current_freelist_head.next();
            return true;
        }
    }

    /// Not atomic and should only be used if you have exclusive access to the
    /// freelist.
    #[inline(always)]
    pub unsafe fn AllocateEntryFromFreelistNonAtomic(
        this: *mut Self,
        freelist_head: *mut SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
    ) -> u32 {
        let index = (*freelist_head).next();
        let next_next = WasmCodePointerTableEntry::GetNextFreelistEntryIndex(SegmentedTable::<
            WasmCodePointerTableEntry,
            134217728,
        >::at(
            this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
            (*freelist_head).next(),
        ));
        *freelist_head = SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new_u32(
            next_next,
            (*freelist_head).length().wrapping_sub(1),
        );
        index
    }

    /// Free an entry, which will add it to the free list.
    #[inline]
    pub unsafe fn FreeEntry(this: *mut Self, entry: WasmCodePointer) {
        // TODO(sroettger): adding to the inline freelist requires a WriteScope. We
        // could keep a second fixed size out-of-line freelist to avoid frequent
        // permission changes here.
        Self::LinkFreelist(
            this,
            SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new_u32(entry.value(), 1),
            entry.value(),
        );
    }

    /// Atomically link a freelist into the current freelist head.
    #[inline(always)]
    pub unsafe fn LinkFreelist(
        this: *mut Self,
        freelist_to_link: SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
        last_element: u32,
    ) -> SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728> {
        let mut current_head = SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        let mut new_head = SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        loop {
            {
                current_head = Self::ReadFreelistHead(this);
                new_head = SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new_u32(
                    freelist_to_link.next(),
                    freelist_to_link.length().wrapping_add(current_head.length()),
                );
                let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"write free list entry".as_ptr()));
                WasmCodePointerTableEntry::MakeFreelistEntry(
                    SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at(
                        this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                        last_element,
                    ),
                    current_head.next(),
                );
                // This must be a release store since we previously wrote the freelist
                // entries in AllocateTableSegment() and we need to prevent the writes from
                // being reordered past this store. See AllocateEntry() for more details.
            }
            if __Cr___atomic_base_FreelistHead_0_031f4::compare_exchange_strong_FreelistHead_ref(
                &raw mut (*this).freelist_head_.base,
                &raw mut current_head,
                new_head,
                memory_order_release,
            ) {
                break;
            }
        }
        new_head
    }

    /// The table should be initialized exactly once before use.
    pub unsafe fn Initialize(this: *mut Self) {
        // no read only size
        SegmentedTableBase::Initialize(
            this as *mut SegmentedTableBase,
            kWasmCodePointerTableReservationSize,
            0,
            WasmCodePointerTableEntry::IsWriteProtected,
        );
    }

    /// Free any resources used by the table.
    pub unsafe fn TearDown(this: *mut Self) {
        Self::FreeNativeFunctionHandles(this);
        Self::SweepSegments(this, 0);
        SegmentedTableBase::TearDown(this as *mut SegmentedTableBase);
    }
}

pub static GetProcessWideWasmCodePointerTable_object: rt::Global<LeakyObject<WasmCodePointerTable, 80>> =
    rt::Global::zeroed();

pub static GetProcessWideWasmCodePointerTable_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetProcessWideWasmCodePointerTable() -> *mut WasmCodePointerTable {
    if GetProcessWideWasmCodePointerTable_object_guard.begin() {
        LeakyObject::<WasmCodePointerTable, 80>::base_ctor_233_97e87(GetProcessWideWasmCodePointerTable_object.p());
        GetProcessWideWasmCodePointerTable_object_guard.end();
    }
    LeakyObject::<WasmCodePointerTable, 80>::base_get_79fc9(GetProcessWideWasmCodePointerTable_object.p())
}

impl WasmCodePointerTable {
    /// Helper functions for converting a freelist to a vector and back.
    /// Freelist access is not atomic.
    pub unsafe fn FreelistToVector(
        ret: *mut vector_BigO,
        this: *mut Self,
        freelist: SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
    ) {
        vector_BigO::__Cr_ctor_usize_44d9b(ret, freelist.length() as usize);
        let _entries = rt::guard(ret);
        let mut entry = freelist.next();
        for i in 0..freelist.length() {
            *vector_BigO::op_index(ret, i as usize) = entry;
            entry = WasmCodePointerTableEntry::GetNextFreelistEntryIndex(SegmentedTable::<
                WasmCodePointerTableEntry,
                134217728,
            >::at(
                this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                entry,
            ));
        }
        core::mem::forget(_entries);
    }

    pub unsafe fn VectorToFreelist(
        this: *mut Self,
        entries: *mut vector_BigO,
    ) -> SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728> {
        if vector_BigO::empty(entries) {
            return SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        }
        let new_freelist = SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new_u32(
            *vector_BigO::op_index(entries, 0),
            vector_BigO::size(entries) as u32,
        );
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Freelist write".as_ptr()));
        let mut i: usize = 0;
        while i < vector_BigO::size(entries).wrapping_sub(1) {
            let entry = *vector_BigO::op_index(entries, i);
            let next_entry = *vector_BigO::op_index(entries, i.wrapping_add(1));
            WasmCodePointerTableEntry::MakeFreelistEntry(
                SegmentedTable::<WasmCodePointerTableEntry, 134217728>::at(
                    this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
                    entry,
                ),
                next_entry,
            );
            i = i.wrapping_add(1);
        }
        new_freelist
    }

    /// Iterate through the freelist to find and unmap empty segments. Will return
    /// early if there's less than `threshold` many elements in the freelist.
    pub unsafe fn SweepSegments(this: *mut Self, mut threshold: usize) {
        if threshold < SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b {
            // We need at least a whole empty segment if we want to sweep anything.
            threshold = SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b;
        }
        let mut initial_head = SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        let empty_freelist = SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new();
        loop {
            initial_head = Self::ReadFreelistHead(this);
            if (initial_head.length() as usize) < threshold {
                return;
            }
            // Try to unlink the freelist. If it fails, try again.
            if __Cr___atomic_base_FreelistHead_0_031f4::compare_exchange_strong_FreelistHead_ref(
                &raw mut (*this).freelist_head_.base,
                &raw mut initial_head,
                empty_freelist,
                memory_order_seq_cst,
            ) {
                break;
            }
        }
        // We unlinked the whole free list, so we have exclusive access to it at
        // this point.

        // Now search for empty segments (== all entries are freelist entries) and
        // unlink them.

        rt::local!(freelist_entries, vector_BigO);
        Self::FreelistToVector(freelist_entries, this, initial_head);
        let _freelist_entries = rt::guard(freelist_entries);
        sort___wrap_iter_u32_ptr(vector_BigO::begin(freelist_entries), vector_BigO::end(freelist_entries));
        // The minimum threshold is kEntriesPerSegment.
        // We iterate over all freelist entries and copy them over to a new vector,
        // while skipping and unmapping empty segments.
        let mut new_freelist_entries = vector_BigO::new();
        let _new_freelist_entries = rt::guard(&raw mut new_freelist_entries);
        let mut i: usize = 0;
        while i < vector_BigO::size(freelist_entries) {
            'next: {
                let entry = *vector_BigO::op_index(freelist_entries, i);
                let segment = SegmentedTable_Segment::<WasmCodePointerTableEntry, 134217728>::Containing::<
                    { SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b },
                >(entry);
                if segment.first_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b }>() == entry && i.wrapping_add(SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b).wrapping_sub(1) < vector_BigO::size(freelist_entries) {
                    let last_entry = *vector_BigO::op_index(freelist_entries, i.wrapping_add(SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b).wrapping_sub(1));
                    if segment.last_entry::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b }>() == last_entry {
                        // The whole segment is empty. Delete the segment and skip all
                        // entries;
                        SegmentedTableBase::FreeTableSegment(this as *mut SegmentedTableBase, segment.base);
                        i = i.wrapping_add(SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b - 1);
                        break 'next;
                    }
                }
                vector_BigO::__Cr_push_back_T_7444b(&raw mut new_freelist_entries, entry);
            }
            i = i.wrapping_add(1);
        }
        if vector_BigO::empty(&raw const new_freelist_entries) {
            return;
        }
        // Finally, add the new freelist back.

        let last_element = *vector_BigO::back(&raw mut new_freelist_entries);
        let new_freelist: SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728> = {
            rt::temp!(t_1, vector_BigO);
            vector_BigO::__Cr_ctor_T_b7b0f(t_1.p(), &raw const new_freelist_entries);
            Self::VectorToFreelist(this, t_1.live())
        };
        Self::LinkFreelist(this, new_freelist, last_element);
    }

    /// Add an entry for a native function address, used by the C API.
    pub unsafe fn GetOrCreateHandleForNativeFunction(this: *mut Self, addr: usize) -> WasmCodePointer {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).native_function_map_mutex_));
        let it = map_usize_WasmCodePointer::__Cr_find_usize_ref_61bb7(
            &raw mut (*this).native_function_map_,
            &raw const addr,
        );
        if __Cr_op_ne_T_T_c0603::<usize, WasmCodePointer, __tree_node_c255>(
            it,
            map_usize_WasmCodePointer::end::<__tree_node_c255>(&raw mut (*this).native_function_map_),
        ) {
            return (*__map_iterator::<__tree_iterator_21be>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        }
        let handle = Self::AllocateAndInitializeEntry(this, addr, usize::MAX);
        map_usize_WasmCodePointer::insert_pair_const_usize_WasmCodePointer_ref(
            &raw mut (*this).native_function_map_,
            &mut pair::<usize, WasmCodePointer>::__Cr_new_T_T_155_a811d(addr, handle),
        );
        handle
    }

    /// Compare the address of the entry.
    pub unsafe fn EntrypointEqualTo(this: *mut Self, index: WasmCodePointer, address: usize) -> bool {
        WasmCodePointerTableEntry::GetEntrypointWithoutSignatureCheck(SegmentedTable::<
            WasmCodePointerTableEntry,
            134217728,
        >::at(
            this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>,
            index.value(),
        )) == address
    }

    /// Free all handles in the `native_function_map_`.
    pub unsafe fn FreeNativeFunctionHandles(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).native_function_map_mutex_));
        let mut begin_1 = map_usize_WasmCodePointer::begin::<__tree_node_c255>(&raw mut (*this).native_function_map_);
        let end_1 = map_usize_WasmCodePointer::end::<__tree_node_c255>(&raw mut (*this).native_function_map_);
        while __Cr_op_ne_T_T_c0603::<usize, WasmCodePointer, __tree_node_c255>(begin_1, end_1) {
            let parts = __map_iterator::<__tree_iterator_21be>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                as *const pair<usize, WasmCodePointer>;
            let handle = __Cr_get_T_604_94f2d::<usize, WasmCodePointer>(parts);
            Self::FreeEntry(this, *handle);
            __map_iterator::<__tree_iterator_21be>::op_inc(&raw mut begin_1);
        }
        map_usize_WasmCodePointer::__Cr_clear_c66c5(&raw mut (*this).native_function_map_);
    }
}

/// Defines the entries in the WasmCodePointerTable and specifies the encoding.
/// When entries are in use, they contain the address of a valid Wasm code entry,
/// while free entries contain an index to the next element in the freelist.
///
/// All reads and writes use relaxed memory ordering and need to be synchronized
/// by the caller.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableEntry {
    pub entrypoint_: atomic_usize,
    pub signature_hash_: usize,
}

impl WasmCodePointerTableEntry {
    /// We write-protect the WasmCodePointerTable on platforms that support it for
    /// forward-edge CFI.
    pub const IsWriteProtected: bool = true;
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
    pub freelist_head_: __Cr_atomic_FreelistHead_69598,
    /// The mutex is used to avoid two threads from concurrently allocating
    /// segments and using more memory than needed.
    pub segment_allocation_mutex_: Mutex,
    pub native_function_map_mutex_: Mutex,
    pub native_function_map_: map_usize_WasmCodePointer,
}
const _: () =
    assert!(WasmCodePointer::kWasmCodePointerTableEntrySize as usize == size_of::<WasmCodePointerTableEntry>());

impl WasmCodePointerTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut SegmentedTable<WasmCodePointerTableEntry, 134217728>) =
            SegmentedTable::<WasmCodePointerTableEntry, 134217728>::new();
        (*this).freelist_head_ = __Cr_atomic_FreelistHead_69598::new_FreelistHead(SegmentedTable_FreelistHead::<
            WasmCodePointerTableEntry,
            134217728,
        >::new());
        Mutex::ctor(&raw mut (*this).segment_allocation_mutex_);
        Mutex::ctor(&raw mut (*this).native_function_map_mutex_);
        map_usize_WasmCodePointer::ctor(&raw mut (*this).native_function_map_);
    }

    pub const kOffsetOfSignatureHash: i32 = offset_of!(WasmCodePointerTableEntry, signature_hash_) as i32;

    /// This marker is used to temporarily unlink the freelist to get exclusive
    /// access.
    pub const kRetryMarker: SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728> =
        SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728> {
            next_: 0xffffffff,
            length_: 0,
            _of: std::marker::PhantomData,
        };

    #[inline]
    pub unsafe fn IsRetryMarker(freelist: SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>) -> bool {
        freelist.length() == Self::kRetryMarker.length() && freelist.next() == Self::kRetryMarker.next()
    }
}
