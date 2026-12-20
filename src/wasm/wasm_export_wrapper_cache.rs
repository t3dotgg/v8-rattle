// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-export-wrapper-cache.cc, src/wasm/wasm-export-wrapper-cache.h

use crate::include::v8_source_location::SourceLocation;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::hashing::kCollidingHash;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::TrustedCast_Tagged_HeapObject;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{ProtectedWeakFixedArray, TaggedArrayBase_0a70, kDefaultMode};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{MakeWeak, Tagged_8d14, Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::wasm::value_type::CanonicalTypeIndex;

impl WasmExportWrapperCache {
    pub unsafe fn New(isolate: *mut Isolate, mut capacity: u32) -> DirectHandle<ProtectedWeakFixedArray> {
        // Probing depends on bit-masking the hashes, so the capacity needs to be
        // a power of two.
        capacity = capacity.wrapping_mul(Self::kSlotsPerEntry as u32).wrapping_add(Self::kReservedSlots as u32);
        let cache = DirectHandle::<ProtectedWeakFixedArray>::internal_new_T_674_f08ef(
            ProtectedWeakFixedArray::New_Isolate(isolate, capacity),
        );
        TaggedArrayBase_0a70::set_536f(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_0a70,
            Self::kNumUsedElementsIndex as u32,
            Smi::zero(),
        );
        let unused = Smi::FromInt(Self::kUnused);
        for i in Self::kReservedSlots as u32..capacity {
            TaggedArrayBase_0a70::set_536f(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_0a70,
                i,
                unused,
            );
        }
        cache
    }

    /// DCHECK-fails if a caller attempts to overwrite an existing wrapper.
    pub unsafe fn Put(isolate: *mut Isolate, sig_index: CanonicalTypeIndex, code: DirectHandle<Code>) {
        let hash = Self::Hash(sig_index);
        let cache = Self::EnsureCapacity(isolate);
        Self::PutInternal_1(
            cache,
            hash,
            Tagged_8d14::internal_new_T_674_249b7::<Code>(MakeWeak::<Code>(code.internal_op_deref_const_6bcd5())),
        );
    }

    /// Returns an empty Tagged if no cache entry was found.
    pub unsafe fn Get(
        isolate: *mut Isolate,
        sig_index: CanonicalTypeIndex,
    ) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        let cache = Heap::js_to_wasm_wrappers(Isolate::heap(isolate));
        let hash = Self::Hash(sig_index);
        let capacity = Self::Capacity(cache);
        if capacity == 0 {
            // Not found (cache is uninitialized).
            return internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        }
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, capacity);
        loop {
            'next: {
                let index = Self::ToArraySlot(entry);
                let raw_key = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
                    cache.op_arrow() as *const TaggedArrayBase_0a70,
                    index as u32,
                );
                let key = raw_key.base.ToSmi().value();
                if key == Self::kUnused {
                    // Not found.
                    return internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
                }
                if key as u32 != hash {
                    break 'next;
                }
                let value = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
                    cache.op_arrow() as *const TaggedArrayBase_0a70,
                    index.wrapping_add(1) as u32,
                );
                if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                    // Not found.
                    return internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
                }
                return TrustedCast_Tagged_HeapObject::<Code>(
                    value.base.GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                );
            }
            entry = Self::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn Capacity(cache: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>) -> u32 {
        // If we ever add more reserved slots, we'll have to subtract them properly
        // rather than just shifting them out implicitly.
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            cache.op_arrow() as *const TrustedFixedArrayBase
        )) >> 1
    }

    pub unsafe fn EnsureCapacity(
        isolate: *mut Isolate,
    ) -> internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject> {
        let mut cache = Heap::js_to_wasm_wrappers(Isolate::heap(isolate));
        let cache_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            cache.op_arrow() as *const TrustedFixedArrayBase,
        ));
        if cache_len == 0 {
            // Lazy initialization.
            let new_cache = Self::New(isolate, WasmExportWrapperCache_EnsureCapacity_kInitialCapacity);
            Heap::SetJSToWasmWrappers(Isolate::heap(isolate), new_cache.internal_op_deref_const_6bcd5());
            return new_cache.internal_op_deref_const_6bcd5();
        }
        let capacity = Self::Capacity(cache);
        let used = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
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
        let old_cache = DirectHandle::<ProtectedWeakFixedArray>::internal_new_T_Isolate_ptr_439a9(cache, isolate);
        let grown = Self::New(isolate, capacity.wrapping_mul(2)).internal_op_deref_const_6bcd5();
        cache = old_cache.internal_op_deref_const_6bcd5();
        let mut num_used_entries: u32 = 0;
        let mut i = Self::kReservedSlots as u32;
        while i < cache_len {
            'next: {
                let raw_key = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
                    cache.op_arrow() as *const TaggedArrayBase_0a70,
                    i,
                );
                let key = raw_key.base.ToSmi().value();
                if key == Self::kUnused {
                    break 'next;
                }
                let value = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
                    cache.op_arrow() as *const TaggedArrayBase_0a70,
                    i.wrapping_add(1),
                );
                if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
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

/// Lazy initialization.
pub const WasmExportWrapperCache_EnsureCapacity_kInitialCapacity: u32 = 16;

impl WasmExportWrapperCache {
    pub unsafe fn PutInternal_0(
        cache: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
        hash: u32,
        value: Tagged_8d14,
    ) {
        let capacity = Self::Capacity(cache);
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, capacity);
        loop {
            'next: {
                let index = Self::ToArraySlot(entry);
                let raw_key = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
                    cache.op_arrow() as *const TaggedArrayBase_0a70,
                    index as u32,
                );
                let current_key = raw_key.base.ToSmi().value();
                if current_key == Self::kUnused {
                    TaggedArrayBase_0a70::set_536f(
                        cache.op_arrow() as *mut TaggedArrayBase_0a70,
                        index as u32,
                        Smi::FromInt(hash as i32),
                    );
                    let used_elements = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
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
                TaggedArrayBase_0a70::set_Tagged_8d14(
                    cache.op_arrow() as *mut TaggedArrayBase_0a70,
                    index.wrapping_add(1) as u32,
                    value,
                    kDefaultMode,
                );
                return;
            }
            entry = Self::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn PutInternal_1(
        cache: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
        hash: u32,
        value: Tagged_8d14,
    ) {
        let capacity = Self::Capacity(cache);
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, capacity);
        loop {
            'next: {
                let index = Self::ToArraySlot(entry);
                let raw_key = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
                    cache.op_arrow() as *const TaggedArrayBase_0a70,
                    index as u32,
                );
                let current_key = raw_key.base.ToSmi().value();
                if current_key == Self::kUnused {
                    TaggedArrayBase_0a70::set_536f(
                        cache.op_arrow() as *mut TaggedArrayBase_0a70,
                        index as u32,
                        Smi::FromInt(hash as i32),
                    );
                    let used_elements = TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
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
                    if current_key as u32 != hash {
                        break 'next;
                    }
                    // Key exists; value must be cleared, otherwise we shouldn't be
                    // trying to put a new value.
                }
                // We get here when we've found the right entry (unused or cleared).
                TaggedArrayBase_0a70::set_Tagged_8d14(
                    cache.op_arrow() as *mut TaggedArrayBase_0a70,
                    index.wrapping_add(1) as u32,
                    value,
                    kDefaultMode,
                );
                return;
            }
            entry = Self::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }
}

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
    pub const kUnused: i32 = -1;

    pub const kNumUsedElementsIndex: i32 = 0;

    pub const kReservedSlots: i32 = 1;

    /// Key (Smi), value (Weak<Code>).
    pub const kSlotsPerEntry: i32 = 2;

    #[inline]
    pub unsafe fn Hash(sig_index: CanonicalTypeIndex) -> u32 {
        // Note: "hash" is a bit of a misnomer here; we require this value to
        // fully represent the identity of the cached value. See {FirstProbe} for
        // the step where collisions can and do happen.
        sig_index.base.index
    }

    /// Maps the n-th entry to an index in the underlying ProtectedWeakFixedArray.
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
