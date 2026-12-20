// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-export-wrapper-cache.cc, src/wasm/wasm-export-wrapper-cache.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::hashing::kCollidingHash;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_Code, DirectHandle_ProtectedWeakFixedArray};
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::TrustedCast_Code_HeapObject_Tagged;
use crate::src::objects::fixed_array::{ProtectedWeakFixedArray, TaggedArrayBase_0a70};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{MakeWeak_Code, Tagged_8d14, Tagged_Code, Tagged_ProtectedWeakFixedArray};
use crate::src::wasm::value_type::CanonicalTypeIndex;

impl WasmExportWrapperCache {
    // static
    pub unsafe fn New(isolate: *mut Isolate, mut capacity: u32) -> DirectHandle_ProtectedWeakFixedArray {
        capacity = capacity.wrapping_mul(Self::kSlotsPerEntry as u32).wrapping_add(Self::kReservedSlots as u32);
        let cache = DirectHandle_ProtectedWeakFixedArray::new_ProtectedWeakFixedArray(
            ProtectedWeakFixedArray::New_Isolate(isolate, capacity),
        );
        TaggedArrayBase_0a70::set_536f(
            cache.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_0a70,
            Self::kNumUsedElementsIndex as u32,
            Smi::zero(),
        );
        let unused = Smi::FromInt(Self::kUnused);
        for i in Self::kReservedSlots as u32..capacity {
            TaggedArrayBase_0a70::set_536f(
                cache.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_0a70,
                i,
                unused,
            );
        }
        cache
    }

    // static
    pub unsafe fn Put(isolate: *mut Isolate, sig_index: CanonicalTypeIndex, code: DirectHandle_Code) {
        let hash = Self::Hash(sig_index);
        let cache = Self::EnsureCapacity(isolate);
        Self::PutInternal_1(cache, hash, Tagged_8d14::new_Weak_Code(MakeWeak_Code(code.op_deref())));
    }

    // static
    pub unsafe fn Get(isolate: *mut Isolate, sig_index: CanonicalTypeIndex) -> Tagged_Code {
        let cache = Heap::js_to_wasm_wrappers(Isolate::heap(isolate));
        let hash = Self::Hash(sig_index);
        let capacity = Self::Capacity(cache);
        if capacity == 0 {
            return Tagged_Code::new();
        }
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, capacity);
        loop {
            'next: {
                let index = Self::ToArraySlot(entry);
                let raw_key = TaggedArrayBase_0a70::get(cache.op_arrow() as *const TaggedArrayBase_0a70, index as u32);
                let key: i32 = raw_key.base.ToSmi().value();
                if key == Self::kUnused {
                    return Tagged_Code::new();
                }
                if key as u32 != hash {
                    break 'next;
                }
                let value = TaggedArrayBase_0a70::get(
                    cache.op_arrow() as *const TaggedArrayBase_0a70,
                    index.wrapping_add(1) as u32,
                );
                if value.base.IsCleared() {
                    return Tagged_Code::new();
                }
                return TrustedCast_Code_HeapObject_Tagged(
                    value.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
            }
            entry = Self::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    // static
    pub unsafe fn Capacity(cache: Tagged_ProtectedWeakFixedArray) -> u32 {
        // If we ever add more reserved slots, we'll have to subtract them properly
        // rather than just shifting them out implicitly.
        *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*cache.op_arrow()).base.base,
        )) >> 1
    }

    // static
    pub unsafe fn EnsureCapacity(isolate: *mut Isolate) -> Tagged_ProtectedWeakFixedArray {
        let mut cache = Heap::js_to_wasm_wrappers(Isolate::heap(isolate));
        let cache_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*cache.op_arrow()).base.base,
        ));
        if cache_len == 0 {
            // Lazy initialization.
            let new_cache = Self::New(isolate, WasmExportWrapperCache_EnsureCapacity_kInitialCapacity);
            Heap::SetJSToWasmWrappers(Isolate::heap(isolate), new_cache.op_deref());
            return new_cache.op_deref();
        }
        let capacity = Self::Capacity(cache);
        let used = TaggedArrayBase_0a70::get(
            cache.op_arrow() as *const TaggedArrayBase_0a70,
            Self::kNumUsedElementsIndex as u32,
        )
        .base
        .ToSmi()
        .value() as u32;
        // We allow a maximum usage of 50% plus one entry, otherwise grow.
        // It can happen that we find many cleared entries during growing, so the
        // returned grown cache may be nearly empty. That's unlikely to happen
        // often, and if it happens a few times that's not a problem.
        if used < capacity / 2 {
            return cache;
        }
        let old_cache = DirectHandle_ProtectedWeakFixedArray::new(cache, isolate);
        let grown: Tagged_ProtectedWeakFixedArray = Self::New(isolate, capacity.wrapping_mul(2)).op_deref();
        cache = old_cache.op_deref();
        let mut num_used_entries: u32 = 0;
        let mut i = Self::kReservedSlots as u32;
        while i < cache_len {
            'next: {
                let raw_key = TaggedArrayBase_0a70::get(cache.op_arrow() as *const TaggedArrayBase_0a70, i);
                let key: i32 = raw_key.base.ToSmi().value();
                if key == Self::kUnused {
                    break 'next;
                }
                let value =
                    TaggedArrayBase_0a70::get(cache.op_arrow() as *const TaggedArrayBase_0a70, i.wrapping_add(1));
                if value.base.IsCleared() {
                    break 'next;
                }
                num_used_entries = num_used_entries.wrapping_add(1);
                Self::PutInternal_0(grown, key as u32, value);
            }
            i = i.wrapping_add(Self::kSlotsPerEntry as u32);
        }
        TaggedArrayBase_0a70::set_536f(
            grown.op_arrow() as *mut TaggedArrayBase_0a70,
            Self::kNumUsedElementsIndex as u32,
            Smi::FromUInt(num_used_entries),
        );
        Heap::SetJSToWasmWrappers(Isolate::heap(isolate), grown);
        grown
    }
}

// Lazy initialization.
pub const WasmExportWrapperCache_EnsureCapacity_kInitialCapacity: u32 = 16;

impl WasmExportWrapperCache {
    // static
    pub unsafe fn PutInternal_0(cache: Tagged_ProtectedWeakFixedArray, hash: u32, value: Tagged_8d14) {
        let capacity = Self::Capacity(cache);
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, capacity);
        loop {
            'next: {
                let index = Self::ToArraySlot(entry);
                let raw_key = TaggedArrayBase_0a70::get(cache.op_arrow() as *const TaggedArrayBase_0a70, index as u32);
                let current_key: i32 = raw_key.base.ToSmi().value();
                if current_key == Self::kUnused {
                    TaggedArrayBase_0a70::set_536f(
                        cache.op_arrow() as *mut TaggedArrayBase_0a70,
                        index as u32,
                        Smi::FromInt(hash as i32),
                    );
                    let used_elements: i32 = TaggedArrayBase_0a70::get(
                        cache.op_arrow() as *const TaggedArrayBase_0a70,
                        Self::kNumUsedElementsIndex as u32,
                    )
                    .base
                    .ToSmi()
                    .value();
                    TaggedArrayBase_0a70::set_536f(
                        cache.op_arrow() as *mut TaggedArrayBase_0a70,
                        Self::kNumUsedElementsIndex as u32,
                        Smi::FromInt(used_elements.wrapping_add(1)),
                    );
                } else {
                    break 'next;
                }
                // We get here when we've found the right entry (unused or cleared).
                TaggedArrayBase_0a70::set(
                    cache.op_arrow() as *mut TaggedArrayBase_0a70,
                    index.wrapping_add(1) as u32,
                    value,
                    TaggedArrayBase_0a70::kDefaultMode,
                );
                return;
            }
            entry = Self::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn PutInternal_1(cache: Tagged_ProtectedWeakFixedArray, hash: u32, value: Tagged_8d14) {
        let capacity = Self::Capacity(cache);
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, capacity);
        loop {
            'next: {
                let index = Self::ToArraySlot(entry);
                let raw_key = TaggedArrayBase_0a70::get(cache.op_arrow() as *const TaggedArrayBase_0a70, index as u32);
                let current_key: i32 = raw_key.base.ToSmi().value();
                if current_key == Self::kUnused {
                    TaggedArrayBase_0a70::set_536f(
                        cache.op_arrow() as *mut TaggedArrayBase_0a70,
                        index as u32,
                        Smi::FromInt(hash as i32),
                    );
                    let used_elements: i32 = TaggedArrayBase_0a70::get(
                        cache.op_arrow() as *const TaggedArrayBase_0a70,
                        Self::kNumUsedElementsIndex as u32,
                    )
                    .base
                    .ToSmi()
                    .value();
                    TaggedArrayBase_0a70::set_536f(
                        cache.op_arrow() as *mut TaggedArrayBase_0a70,
                        Self::kNumUsedElementsIndex as u32,
                        Smi::FromInt(used_elements.wrapping_add(1)),
                    );
                } else if current_key as u32 != hash {
                    break 'next;
                }
                // We get here when we've found the right entry (unused or cleared).
                TaggedArrayBase_0a70::set(
                    cache.op_arrow() as *mut TaggedArrayBase_0a70,
                    index.wrapping_add(1) as u32,
                    value,
                    TaggedArrayBase_0a70::kDefaultMode,
                );
                return;
            }
            entry = Self::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }
}

// Provides functionality for caching JS-to-Wasm wrappers in an {Isolate}.
// Since these wrappers are JS-compatible {Code} objects living in managed
// code space, the cache is also Isolate-specific. It uses a
// {ProtectedWeakFixedArray} in trusted space as backing store in order to not
// leak unused wrappers and to protect cached entries from in-sandbox
// corruption, and a HashTable-inspired indexing scheme rather than a dense
// array layout because we expect only a minority of canonical type indices to
// have a corresponding wrapper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportWrapperCache {
    pub _empty: u8,
}

impl WasmExportWrapperCache {
    pub const kUnused: i32 = -1;

    pub const kNumUsedElementsIndex: i32 = 0;

    pub const kReservedSlots: i32 = 1;

    // Key (Smi), value (Weak<Code>).
    pub const kSlotsPerEntry: i32 = 2;

    #[inline]
    pub unsafe fn Hash(sig_index: CanonicalTypeIndex) -> u32 {
        // Note: "hash" is a bit of a misnomer here; we require this value to
        // fully represent the identity of the cached value. See {FirstProbe} for
        // the step where collisions can and do happen.
        sig_index.base.index
    }

    // Maps the n-th entry to an index in the underlying ProtectedWeakFixedArray.
    #[inline]
    pub unsafe fn ToArraySlot(entry: InternalIndex) -> i32 {
        Self::kReservedSlots.wrapping_add(entry.as_int().wrapping_mul(Self::kSlotsPerEntry))
    }

    #[inline]
    pub unsafe fn FirstProbe(mut hash: u32, capacity: u32) -> InternalIndex {
        if (*v8_flags.p()).hashes_collide.to_bool() {
            hash = kCollidingHash as u32;
        }
        // {New()} ensures that {capacity} is always a power of two.
        InternalIndex::new((hash & capacity.wrapping_sub(1)) as usize)
    }

    #[inline]
    pub unsafe fn NextProbe(last: InternalIndex, number: u32, capacity: u32) -> InternalIndex {
        // {New()} ensures that {capacity} is always a power of two.
        InternalIndex::new((last.as_uint32().wrapping_add(number) & capacity.wrapping_sub(1)) as usize)
    }
}
