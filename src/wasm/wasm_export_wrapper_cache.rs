// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-export-wrapper-cache.cc, src/wasm/wasm-export-wrapper-cache.h

use crate::src::base::hashing::COLLIDING_HASH;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::trusted_cast;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{DEFAULT_MODE, ProtectedWeakFixedArray, TaggedArrayBaseProtectedWeakFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedUnionTrustedObject, make_weak};
use crate::src::wasm::value_type::CanonicalTypeIndex;
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::bits::is_power_of_two_u32};

/// Provides functionality for caching JS-to-Wasm wrappers in an {Isolate}.
/// Since these wrappers are JS-compatible {Code} objects living in managed
/// code space, the cache is also Isolate-specific. It uses a
/// {ProtectedWeakFixedArray} in trusted space as backing store in order to not
/// leak unused wrappers and to protect cached entries from in-sandbox
/// corruption, and a HashTable-inspired indexing scheme rather than a dense
/// array layout because we expect only a minority of canonical type indices to
/// have a corresponding wrapper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportWrapperCache {
    pub _empty: u8,
}

impl WasmExportWrapperCache {
    pub const UNUSED: i32 = -1;

    pub const NUM_USED_ELEMENTS_INDEX: i32 = 0;

    pub const RESERVED_SLOTS: i32 = 1;

    /// Key (Smi), value (Weak<Code>).
    pub const SLOTS_PER_ENTRY: i32 = 2;

    #[inline]
    pub unsafe fn hash(sig_index: CanonicalTypeIndex) -> u32 {
        // Note: "hash" is a bit of a misnomer here; we require this value to
        // fully represent the identity of the cached value. See {FirstProbe} for
        // the step where collisions can and do happen.
        sig_index.base.index
    }

    /// Maps the n-th entry to an index in the underlying ProtectedWeakFixedArray.
    #[inline]
    pub unsafe fn to_array_slot(entry: InternalIndex) -> i32 {
        Self::RESERVED_SLOTS.wrapping_add(entry.as_int().wrapping_mul(Self::SLOTS_PER_ENTRY))
    }

    #[inline]
    pub unsafe fn first_probe(mut hash: u32, capacity: u32) -> InternalIndex {
        if V8_FLAGS.hashes_collide.to_value() {
            hash = COLLIDING_HASH as u32;
        }
        // {New()} ensures that {capacity} is always a power of two.
        InternalIndex::new((hash & capacity.wrapping_sub(1)) as usize)
    }

    #[inline]
    pub unsafe fn next_probe(last: InternalIndex, number: u32, capacity: u32) -> InternalIndex {
        // {New()} ensures that {capacity} is always a power of two.
        InternalIndex::new((last.as_uint32().wrapping_add(number) & capacity.wrapping_sub(1)) as usize)
    }

    pub unsafe fn make(isolate: *mut Isolate, mut capacity: u32) -> DirectHandle<ProtectedWeakFixedArray> {
        // Probing depends on bit-masking the hashes, so the capacity needs to be
        // a power of two.
        rt::dcheck!(is_power_of_two_u32(capacity));
        capacity = capacity.wrapping_mul(Self::SLOTS_PER_ENTRY as u32).wrapping_add(Self::RESERVED_SLOTS as u32);
        let cache = DirectHandle::from_handle(ProtectedWeakFixedArray::make(isolate, capacity));
        TaggedArrayBaseProtectedWeakFixedArray::set(
            cache.arrow().arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
            Self::NUM_USED_ELEMENTS_INDEX as u32,
            Smi::zero(),
        );
        let unused = Smi::from_int(Self::UNUSED);
        for i in Self::RESERVED_SLOTS as u32..capacity {
            TaggedArrayBaseProtectedWeakFixedArray::set(
                cache.arrow().arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                i,
                unused,
            );
        }
        cache
    }

    /// DCHECK-fails if a caller attempts to overwrite an existing wrapper.
    pub unsafe fn put(isolate: *mut Isolate, sig_index: CanonicalTypeIndex, code: DirectHandle<Code>) {
        // DCHECK_EQ(code->kind(), CodeKind::JS_TO_WASM_FUNCTION);
        let hash = Self::hash(sig_index);
        let cache = Self::ensure_capacity(isolate);
        Self::put_internal_entry_may_exist(
            cache,
            hash,
            TaggedUnionTrustedObject::from_tagged_weak(make_weak(code.deref())),
        );
    }

    /// Returns an empty Tagged if no cache entry was found.
    pub unsafe fn get(isolate: *mut Isolate, sig_index: CanonicalTypeIndex) -> Tagged<Code> {
        let cache = Heap::js_to_wasm_wrappers(Isolate::heap_mut(isolate));
        let hash = Self::hash(sig_index);
        let capacity = Self::capacity(cache);
        if capacity == 0 {
            // Not found (cache is uninitialized).
            return Tagged::new();
        }
        let mut count: u32 = 1;
        let mut entry = Self::first_probe(hash, capacity);
        loop {
            'next: {
                rt::dcheck!(count < capacity);
                let index = Self::to_array_slot(entry);
                let raw_key = TaggedArrayBaseProtectedWeakFixedArray::get(
                    cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    index as u32,
                );
                // DCHECK(raw_key.is_smi());
                let key = raw_key.base.to_smi().value();
                if key == Self::UNUSED {
                    // Not found.
                    return Tagged::new();
                }
                rt::dcheck!(key >= 0);
                if key as u32 != hash {
                    break 'next;
                }
                let value = TaggedArrayBaseProtectedWeakFixedArray::get(
                    cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    index.wrapping_add(1) as u32,
                );
                if value.base.is_cleared_weak() {
                    // Not found.
                    return Tagged::new();
                }
                return trusted_cast::<Code, HeapObject, _, _>(value.base.get_heap_object_assume_weak_weak());
            }
            entry = Self::next_probe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn capacity(cache: Tagged<ProtectedWeakFixedArray>) -> u32 {
        // If we ever add more reserved slots, we'll have to subtract them properly
        // rather than just shifting them out implicitly.
        const { assert!(Self::RESERVED_SLOTS >> 1 == 0) };
        *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            cache.arrow() as *const TrustedFixedArrayBase
        )) >> 1
    }

    pub unsafe fn ensure_capacity(isolate: *mut Isolate) -> Tagged<ProtectedWeakFixedArray> {
        let mut cache = Heap::js_to_wasm_wrappers(Isolate::heap_mut(isolate));
        let cache_len = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            cache.arrow() as *const TrustedFixedArrayBase
        ));
        if cache_len == 0 {
            // Lazy initialization.
            let new_cache = Self::make(isolate, INITIAL_CAPACITY);
            Heap::set_js_to_wasm_wrappers_2(Isolate::heap_mut(isolate), new_cache.deref());
            return new_cache.deref();
        }
        let capacity = Self::capacity(cache);
        let used = TaggedArrayBaseProtectedWeakFixedArray::get(
            cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
            Self::NUM_USED_ELEMENTS_INDEX as u32,
        )
        .base
        .to_smi()
        .value() as u32;
        // We allow a maximum usage of 50% plus one entry, otherwise grow.
        // It can happen that we find many cleared entries during growing, so the
        // returned grown cache may be nearly empty. That's unlikely to happen
        // often, and if it happens a few times that's not a problem.
        if used < capacity / 2 {
            return cache;
        }
        let old_cache = DirectHandle::with_object(cache, isolate);
        let grown = Self::make(isolate, capacity.wrapping_mul(2)).deref();
        cache = old_cache.deref();
        let mut num_used_entries: u32 = 0;
        let mut i = Self::RESERVED_SLOTS as u32;
        while i < cache_len {
            'next: {
                let raw_key = TaggedArrayBaseProtectedWeakFixedArray::get(
                    cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    i,
                );
                // DCHECK(raw_key.is_smi());
                let key = raw_key.base.to_smi().value();
                if key == Self::UNUSED {
                    break 'next;
                }
                let value = TaggedArrayBaseProtectedWeakFixedArray::get(
                    cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    i + 1,
                );
                if value.base.is_cleared_weak() {
                    break 'next;
                }
                num_used_entries = num_used_entries.wrapping_add(1);
                Self::put_internal_no_entry_may_exist(grown, key as u32, value);
            }
            i = i.wrapping_add(Self::SLOTS_PER_ENTRY as u32);
        }
        TaggedArrayBaseProtectedWeakFixedArray::set(
            grown.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
            Self::NUM_USED_ELEMENTS_INDEX as u32,
            Smi::from_uint(num_used_entries),
        );
        Heap::set_js_to_wasm_wrappers_2(Isolate::heap_mut(isolate), grown);
        grown
    }
}

/// Lazy initialization.
pub const INITIAL_CAPACITY: u32 = 16;

impl WasmExportWrapperCache {
    pub unsafe fn put_internal_no_entry_may_exist(
        cache: Tagged<ProtectedWeakFixedArray>,
        hash: u32,
        value: TaggedUnionTrustedObject,
    ) {
        // DCHECK(value.IsWeak());
        let capacity = Self::capacity(cache);
        let mut count: u32 = 1;
        let mut entry = Self::first_probe(hash, capacity);
        loop {
            'next: {
                // DCHECK(count < capacity);
                let index = Self::to_array_slot(entry);
                let raw_key = TaggedArrayBaseProtectedWeakFixedArray::get(
                    cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    index as u32,
                );
                // DCHECK(raw_key.is_smi());
                let current_key = raw_key.base.to_smi().value();
                if current_key == Self::UNUSED {
                    TaggedArrayBaseProtectedWeakFixedArray::set(
                        cache.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                        index as u32,
                        Smi::from_int(hash as i32),
                    );
                    let used_elements = TaggedArrayBaseProtectedWeakFixedArray::get(
                        cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                        Self::NUM_USED_ELEMENTS_INDEX as u32,
                    )
                    .base
                    .to_smi()
                    .value();
                    TaggedArrayBaseProtectedWeakFixedArray::set(
                        cache.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                        Self::NUM_USED_ELEMENTS_INDEX as u32,
                        Smi::from_int(used_elements.wrapping_add(1)),
                    );
                } else {
                    // DCHECK_NE(static_cast<uint32_t>(current_key), hash);
                    break 'next;
                }
                // We get here when we've found the right entry (unused or cleared).
                TaggedArrayBaseProtectedWeakFixedArray::set_value(
                    cache.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                    index.wrapping_add(1) as u32,
                    value,
                    DEFAULT_MODE,
                );
                return;
            }
            entry = Self::next_probe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn put_internal_entry_may_exist(
        cache: Tagged<ProtectedWeakFixedArray>,
        hash: u32,
        value: TaggedUnionTrustedObject,
    ) {
        // DCHECK(value.IsWeak());
        let capacity = Self::capacity(cache);
        let mut count: u32 = 1;
        let mut entry = Self::first_probe(hash, capacity);
        loop {
            'next: {
                // DCHECK(count < capacity);
                let index = Self::to_array_slot(entry);
                let raw_key = TaggedArrayBaseProtectedWeakFixedArray::get(
                    cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    index as u32,
                );
                // DCHECK(raw_key.is_smi());
                let current_key = raw_key.base.to_smi().value();
                if current_key == Self::UNUSED {
                    TaggedArrayBaseProtectedWeakFixedArray::set(
                        cache.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                        index as u32,
                        Smi::from_int(hash as i32),
                    );
                    let used_elements = TaggedArrayBaseProtectedWeakFixedArray::get(
                        cache.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                        Self::NUM_USED_ELEMENTS_INDEX as u32,
                    )
                    .base
                    .to_smi()
                    .value();
                    TaggedArrayBaseProtectedWeakFixedArray::set(
                        cache.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                        Self::NUM_USED_ELEMENTS_INDEX as u32,
                        Smi::from_int(used_elements.wrapping_add(1)),
                    );
                } else {
                    if current_key as u32 != hash {
                        break 'next;
                    }
                    // Key exists; value must be cleared, otherwise we shouldn't be
                    // trying to put a new value.
                    // DCHECK(cache->get(index + 1).IsCleared());
                }
                // We get here when we've found the right entry (unused or cleared).
                TaggedArrayBaseProtectedWeakFixedArray::set_value(
                    cache.arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                    index.wrapping_add(1) as u32,
                    value,
                    DEFAULT_MODE,
                );
                return;
            }
            entry = Self::next_probe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }
}
