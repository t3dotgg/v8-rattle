// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-pointer-table-inl.h, src/wasm/wasm-code-pointer-table.cc, src/wasm/wasm-code-pointer-table.h

use crate::include::v8_internal::kWasmCodePointerTableReservationSize;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, atomic_usize};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{WasmCodePointer, kInvalidWasmSignatureHash};
use crate::src::copies::base::lazy_instance::LeakyObject_WasmCodePointerTable;
use crate::src::copies::lib::__atomic::atomic::{__Cr___atomic_base_FreelistHead_0_031f4, __Cr_atomic_FreelistHead_69598};
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::copies::lib::__utility::pair::{
    __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_fa75c,
    __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_702b7, get_0_const_usize_WasmCodePointer,
    get_1_const_usize_WasmCodePointer, pair_const_usize_WasmCodePointer,
};
use crate::src::copies::lib::__vector::vector::vector_u32;
use crate::src::copies::lib::map::{__map_iterator_61ad, map_usize_WasmCodePointer, op_ne___map_iterator_61ad_ref};
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::segmented_table::{
    SegmentedTableBase, SegmentedTable_b8f1, SegmentedTable_b8f1_FreelistHead, SegmentedTable_b8f1_Segment,
};
use std::mem::offset_of;

impl WasmCodePointerTableEntry {
    #[inline]
    pub unsafe fn MakeCodePointerEntry(this: *mut Self, entrypoint: usize, signature_hash: usize) {
        __atomic_base_usize_0::store(&raw mut (*this).entrypoint_.base.base, entrypoint, memory_order_relaxed);
        (*this).signature_hash_ = signature_hash;
    }

    #[inline]
    pub unsafe fn UpdateCodePointerEntry(this: *mut Self, entrypoint: usize, signature_hash: usize) {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_usize_usize((*this).signature_hash_, signature_hash);
        rt::check!(_cmp, V8_Fatal, c"signature_hash_ == signature_hash");
        __atomic_base_usize_0::store(&raw mut (*this).entrypoint_.base.base, entrypoint, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn GetEntrypointWithoutSignatureCheck(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).entrypoint_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        __atomic_base_usize_0::store(
            &raw mut (*this).entrypoint_.base.base,
            next_entry_index as usize,
            memory_order_relaxed,
        );
        (*this).signature_hash_ = kInvalidWasmSignatureHash;
    }

    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> u32 {
        __atomic_base_usize_0::load(&raw const (*this).entrypoint_.base.base, memory_order_relaxed) as u32
    }
}

impl WasmCodePointerTable {
    #[inline]
    pub unsafe fn GetEntrypointWithoutSignatureCheck(this: *const Self, index: WasmCodePointer) -> usize {
        WasmCodePointerTableEntry::GetEntrypointWithoutSignatureCheck(SegmentedTable_b8f1::at_const(
            this as *const SegmentedTable_b8f1,
            index.value(),
        ))
    }

    #[inline]
    pub unsafe fn UpdateEntrypointUnlocked(
        this: *mut Self,
        index: WasmCodePointer,
        value: usize,
        signature_hash: usize,
    ) {
        WasmCodePointerTableEntry::UpdateCodePointerEntry(
            SegmentedTable_b8f1::at(this as *mut SegmentedTable_b8f1, index.value()),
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
            SegmentedTable_b8f1::at(this as *mut SegmentedTable_b8f1, index.value()),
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
            SegmentedTable_b8f1::at(this as *mut SegmentedTable_b8f1, index.value()),
            value,
            signature_hash,
        );
    }

    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        entrypoint: usize,
        signature_hash: usize,
    ) -> WasmCodePointer {
        let index = Self::AllocateUninitializedEntry(this);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"WasmCodePointerTable write".as_ptr()));
        WasmCodePointerTableEntry::MakeCodePointerEntry(
            SegmentedTable_b8f1::at(this as *mut SegmentedTable_b8f1, index.value()),
            entrypoint,
            signature_hash,
        );
        index
    }

    #[inline(always)]
    pub unsafe fn ReadFreelistHead(this: *mut Self) -> SegmentedTable_b8f1_FreelistHead {
        loop {
            let freelist = __Cr___atomic_base_FreelistHead_0_031f4::load(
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
            // The freelist is empty. We take a lock to avoid another thread from
            // allocating a new segment in the meantime. However, the freelist can
            // still grow if another thread frees an entry, so we'll merge the
            // freelists atomically in the end.
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).segment_allocation_mutex_));
            // Reload freelist head in case another thread already grew the table.
            if !__Cr___atomic_base_FreelistHead_0_031f4::load(
                &raw const (*this).freelist_head_.base,
                memory_order_relaxed,
            )
            .is_empty()
            {
                // Something changed, retry.
                continue;
            }
            // Freelist is (still) empty so extend this space by another segment.
            let mut parts = SegmentedTable_b8f1::AllocateAndInitializeSegment(this as *mut SegmentedTable_b8f1);
            let segment: *mut SegmentedTable_b8f1_Segment =
                __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_fa75c(&raw mut parts);
            let freelist: *mut SegmentedTable_b8f1_FreelistHead =
                __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_702b7(&raw mut parts);
            // Do not allocate the last segment, as `kInvalidWasmCodePointer` (-1) masks
            // to its last entry (`kIndexSpaceSize - 1`) and must remain unmapped so
            // calls to invalid code pointers reliably crash.
            if (*segment).last_entry() == WasmCodePointer::kIndexSpaceSize - 1 {
                V8::FatalProcessOutOfMemory(
                    std::ptr::null_mut::<Isolate>(),
                    c"WasmCodePointerTable::AllocateUninitializedEntry".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            // Take out the first entry before we link it to the freelist_head.
            allocated_entry = Self::AllocateEntryFromFreelistNonAtomic(this, freelist);
            // Merge the new freelist entries into our freelist.
            Self::LinkFreelist(this, *freelist, (*segment).last_entry());
            return WasmCodePointer::new_u32(allocated_entry);
        }
    }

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
            if !__Cr___atomic_base_FreelistHead_0_031f4::compare_exchange_strong(
                &raw mut (*this).freelist_head_.base,
                &raw mut current_freelist_head,
                Self::kRetryMarker,
                memory_order_seq_cst,
            ) {
                continue;
            }
            let next_freelist_entry = WasmCodePointerTableEntry::GetNextFreelistEntryIndex(SegmentedTable_b8f1::at(
                this as *mut SegmentedTable_b8f1,
                current_freelist_head.next(),
            ));
            let new_freelist_head = SegmentedTable_b8f1_FreelistHead::new_u32(
                next_freelist_entry,
                current_freelist_head.length().wrapping_sub(1),
            );
            // We are allowed to overwrite the freelist_head_ since we stored the
            // kRetryMarker in there.
            __Cr___atomic_base_FreelistHead_0_031f4::store(
                &raw mut (*this).freelist_head_.base,
                new_freelist_head,
                memory_order_relaxed,
            );
            *index = current_freelist_head.next();
            return true;
        }
    }

    #[inline(always)]
    pub unsafe fn AllocateEntryFromFreelistNonAtomic(
        this: *mut Self,
        freelist_head: *mut SegmentedTable_b8f1_FreelistHead,
    ) -> u32 {
        let index: u32 = (*freelist_head).next();
        let next_next = WasmCodePointerTableEntry::GetNextFreelistEntryIndex(SegmentedTable_b8f1::at(
            this as *mut SegmentedTable_b8f1,
            (*freelist_head).next(),
        ));
        *freelist_head =
            SegmentedTable_b8f1_FreelistHead::new_u32(next_next, (*freelist_head).length().wrapping_sub(1));
        index
    }

    #[inline]
    pub unsafe fn FreeEntry(this: *mut Self, entry: WasmCodePointer) {
        // TODO(sroettger): adding to the inline freelist requires a WriteScope. We
        // could keep a second fixed size out-of-line freelist to avoid frequent
        // permission changes here.
        Self::LinkFreelist(this, SegmentedTable_b8f1_FreelistHead::new_u32(entry.value(), 1), entry.value());
    }

    #[inline(always)]
    pub unsafe fn LinkFreelist(
        this: *mut Self,
        freelist_to_link: SegmentedTable_b8f1_FreelistHead,
        last_element: u32,
    ) -> SegmentedTable_b8f1_FreelistHead {
        let mut current_head = SegmentedTable_b8f1_FreelistHead::new();
        let mut new_head = SegmentedTable_b8f1_FreelistHead::new();
        loop {
            {
                current_head = Self::ReadFreelistHead(this);
                new_head = SegmentedTable_b8f1_FreelistHead::new_u32(
                    freelist_to_link.next(),
                    freelist_to_link.length().wrapping_add(current_head.length()),
                );
                let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"write free list entry".as_ptr()));
                WasmCodePointerTableEntry::MakeFreelistEntry(
                    SegmentedTable_b8f1::at(this as *mut SegmentedTable_b8f1, last_element),
                    current_head.next(),
                );
            }
            if __Cr___atomic_base_FreelistHead_0_031f4::compare_exchange_strong(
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

    pub unsafe fn Initialize(this: *mut Self) {
        SegmentedTableBase::Initialize(
            this as *mut SegmentedTableBase,
            kWasmCodePointerTableReservationSize,
            0,
            WasmCodePointerTableEntry::IsWriteProtected,
        );
    }

    pub unsafe fn TearDown(this: *mut Self) {
        Self::FreeNativeFunctionHandles(this);
        Self::SweepSegments(this, 0);
        SegmentedTableBase::TearDown(this as *mut SegmentedTableBase);
    }
}

pub static GetProcessWideWasmCodePointerTable_object: rt::Global<LeakyObject_WasmCodePointerTable> =
    rt::Global::zeroed();

pub static GetProcessWideWasmCodePointerTable_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetProcessWideWasmCodePointerTable() -> *mut WasmCodePointerTable {
    if GetProcessWideWasmCodePointerTable_object_guard.begin() {
        LeakyObject_WasmCodePointerTable::ctor(GetProcessWideWasmCodePointerTable_object.p());
        GetProcessWideWasmCodePointerTable_object_guard.end();
    }
    LeakyObject_WasmCodePointerTable::get(GetProcessWideWasmCodePointerTable_object.p())
}

impl WasmCodePointerTable {
    pub unsafe fn FreelistToVector(ret: *mut vector_u32, this: *mut Self, freelist: SegmentedTable_b8f1_FreelistHead) {
        vector_u32::ctor(ret, freelist.length() as usize);
        let _entries = rt::guard(ret);
        let mut entry: u32 = freelist.next();
        for i in 0..freelist.length() {
            *vector_u32::op_index(ret, i as usize) = entry;
            entry = WasmCodePointerTableEntry::GetNextFreelistEntryIndex(SegmentedTable_b8f1::at(
                this as *mut SegmentedTable_b8f1,
                entry,
            ));
        }
        _entries.forget();
    }

    pub unsafe fn VectorToFreelist(this: *mut Self, entries: *mut vector_u32) -> SegmentedTable_b8f1_FreelistHead {
        if vector_u32::empty(entries) {
            return SegmentedTable_b8f1_FreelistHead::new();
        }
        let new_freelist = SegmentedTable_b8f1_FreelistHead::new_u32(
            *vector_u32::op_index(entries, 0),
            vector_u32::size(entries) as u32,
        );
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Freelist write".as_ptr()));
        let mut i: usize = 0;
        while i < vector_u32::size(entries).wrapping_sub(1) {
            let entry = *vector_u32::op_index(entries, i);
            let next_entry = *vector_u32::op_index(entries, i.wrapping_add(1));
            WasmCodePointerTableEntry::MakeFreelistEntry(
                SegmentedTable_b8f1::at(this as *mut SegmentedTable_b8f1, entry),
                next_entry,
            );
            i = i.wrapping_add(1);
        }
        new_freelist
    }

    pub unsafe fn SweepSegments(this: *mut Self, mut threshold: usize) {
        if threshold < SegmentedTable_b8f1::kEntriesPerSegment {
            // We need at least a whole empty segment if we want to sweep anything.
            threshold = SegmentedTable_b8f1::kEntriesPerSegment;
        }
        let mut initial_head = SegmentedTable_b8f1_FreelistHead::new();
        let empty_freelist = SegmentedTable_b8f1_FreelistHead::new();
        loop {
            initial_head = Self::ReadFreelistHead(this);
            if (initial_head.length() as usize) < threshold {
                return;
            }
            if __Cr___atomic_base_FreelistHead_0_031f4::compare_exchange_strong(
                &raw mut (*this).freelist_head_.base,
                &raw mut initial_head,
                empty_freelist,
                memory_order_seq_cst,
            ) {
                break;
            }
        }
        let mut freelist_entries = rt::room!(vector_u32);
        Self::FreelistToVector(&raw mut freelist_entries, this, initial_head);
        let _freelist_entries = rt::guard(&raw mut freelist_entries);
        sort___wrap_iter_u32_ptr(
            vector_u32::begin(&raw mut freelist_entries),
            vector_u32::end(&raw mut freelist_entries),
        );
        // We iterate over all freelist entries and copy them over to a new vector,
        // while skipping and unmapping empty segments.
        let mut new_freelist_entries = vector_u32::new();
        let _new_freelist_entries = rt::guard(&raw mut new_freelist_entries);
        let mut i: usize = 0;
        while i < vector_u32::size(&raw const freelist_entries) {
            'next: {
                let entry = *vector_u32::op_index(&raw mut freelist_entries, i);
                let segment = SegmentedTable_b8f1_Segment::Containing(entry);
                if segment.first_entry() == entry
                    && i.wrapping_add(SegmentedTable_b8f1::kEntriesPerSegment).wrapping_sub(1)
                        < vector_u32::size(&raw const freelist_entries)
                {
                    let last_entry = *vector_u32::op_index(
                        &raw mut freelist_entries,
                        i.wrapping_add(SegmentedTable_b8f1::kEntriesPerSegment).wrapping_sub(1),
                    );
                    if segment.last_entry() == last_entry {
                        // The whole segment is empty. Delete the segment and skip all
                        // entries;
                        SegmentedTableBase::FreeTableSegment(this as *mut SegmentedTableBase, segment.base);
                        i = i.wrapping_add(SegmentedTable_b8f1::kEntriesPerSegment - 1);
                        break 'next;
                    }
                }
                vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut new_freelist_entries, &raw const entry);
            }
            i = i.wrapping_add(1);
        }
        if vector_u32::empty(&raw const new_freelist_entries) {
            return;
        }
        let last_element = *vector_u32::back(&raw mut new_freelist_entries);
        let new_freelist: SegmentedTable_b8f1_FreelistHead = {
            rt::temp!(t_1, vector_u32);
            vector_u32::ctor_vector_u32_ref(t_1.p(), &raw const new_freelist_entries);
            Self::VectorToFreelist(this, t_1.live())
        };
        Self::LinkFreelist(this, new_freelist, last_element);
    }

    pub unsafe fn GetOrCreateHandleForNativeFunction(this: *mut Self, addr: usize) -> WasmCodePointer {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).native_function_map_mutex_));
        let it = map_usize_WasmCodePointer::find(&raw mut (*this).native_function_map_, &raw const addr);
        if op_ne___map_iterator_61ad_ref(it, map_usize_WasmCodePointer::end(&raw mut (*this).native_function_map_)) {
            return (*__map_iterator_61ad::op_arrow(&raw const it)).second;
        }
        let handle = Self::AllocateAndInitializeEntry(this, addr, usize::MAX);
        map_usize_WasmCodePointer::insert(
            &raw mut (*this).native_function_map_,
            &mut pair_const_usize_WasmCodePointer::new_usize_ref_WasmCodePointer_ref_0(addr, handle),
        );
        handle
    }

    pub unsafe fn EntrypointEqualTo(this: *mut Self, index: WasmCodePointer, address: usize) -> bool {
        WasmCodePointerTableEntry::GetEntrypointWithoutSignatureCheck(SegmentedTable_b8f1::at(
            this as *mut SegmentedTable_b8f1,
            index.value(),
        )) == address
    }

    pub unsafe fn FreeNativeFunctionHandles(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).native_function_map_mutex_));
        let mut begin_1 = map_usize_WasmCodePointer::begin(&raw mut (*this).native_function_map_);
        let end_1 = map_usize_WasmCodePointer::end(&raw mut (*this).native_function_map_);
        while op_ne___map_iterator_61ad_ref(begin_1, end_1) {
            let parts: *const pair_const_usize_WasmCodePointer = __map_iterator_61ad::op_deref(&raw const begin_1);
            let address: *const usize = get_0_const_usize_WasmCodePointer(parts);
            let handle: *const WasmCodePointer = get_1_const_usize_WasmCodePointer(parts);
            Self::FreeEntry(this, *handle);
            __map_iterator_61ad::op_inc(&raw mut begin_1);
        }
        map_usize_WasmCodePointer::clear(&raw mut (*this).native_function_map_);
    }
}

// Defines the entries in the WasmCodePointerTable and specifies the encoding.
// When entries are in use, they contain the address of a valid Wasm code entry,
// while free entries contain an index to the next element in the freelist.
//
// All reads and writes use relaxed memory ordering and need to be synchronized
// by the caller.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableEntry {
    pub entrypoint_: atomic_usize,
    pub signature_hash_: usize,
}

impl WasmCodePointerTableEntry {
    // We write-protect the WasmCodePointerTable on platforms that support it for
    // forward-edge CFI.
    pub const IsWriteProtected: bool = true;
}

// A table for storing valid Wasm code entrypoints. This table allows enforcing
// forward-edge CFI for Wasm calls:
// * The table gets write-protected (e.g. with pkeys) to prevent corruption of
//   entries.
// * At write time, we will check that the value is a valid entrypoint as
//   tracked in our CFI metadata.
// * Wasm calls can then be replaced with a bounds-checked table lookup + call
//   to enforce that only valid entrypoints can be called.
//
// All methods are thread-safe if not specified otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTable {
    pub base: SegmentedTable_b8f1,
    pub freelist_head_: __Cr_atomic_FreelistHead_69598,
    // The mutex is used to avoid two threads from concurrently allocating
    // segments and using more memory than needed.
    pub segment_allocation_mutex_: Mutex,
    pub native_function_map_mutex_: Mutex,
    pub native_function_map_: map_usize_WasmCodePointer,
}

impl WasmCodePointerTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut SegmentedTable_b8f1) = SegmentedTable_b8f1::new();
        (*this).freelist_head_ = __Cr_atomic_FreelistHead_69598::new(SegmentedTable_b8f1_FreelistHead::new());
        Mutex::ctor(&raw mut (*this).segment_allocation_mutex_);
        Mutex::ctor(&raw mut (*this).native_function_map_mutex_);
        map_usize_WasmCodePointer::ctor(&raw mut (*this).native_function_map_);
    }

    pub const kOffsetOfSignatureHash: i32 = offset_of!(WasmCodePointerTableEntry, signature_hash_) as i32;

    // This marker is used to temporarily unlink the freelist to get exclusive
    // access.
    pub const kRetryMarker: SegmentedTable_b8f1_FreelistHead =
        SegmentedTable_b8f1_FreelistHead { next_: u32::MAX, length_: 0 };

    #[inline]
    pub unsafe fn IsRetryMarker(freelist: SegmentedTable_b8f1_FreelistHead) -> bool {
        freelist.length() == Self::kRetryMarker.length() && freelist.next() == Self::kRetryMarker.next()
    }
}
