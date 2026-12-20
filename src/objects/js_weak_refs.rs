// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-weak-refs-inl.h, src/objects/js-weak-refs.cc, src/objects/js-weak-refs.h

use crate::include::v8_maybe::{Maybe, just};
use crate::src::base::logging::check;
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, MinimumCapacity};
use crate::src::handles::handles::{DirectHandle, Handle};
#[cfg(feature = "v8")]
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
#[cfg(feature = "v8")]
use crate::src::base::vector::vector_of_array_ref;
#[cfg(feature = "v8")]
use crate::src::copies::include::v8_maybe::nothing_bool;
#[cfg(feature = "v8")]
use crate::src::execution::execution::Execution;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{HandleScope, direct_handle_tagged, handle};
#[cfg(feature = "v8")]
use crate::src::heap::factory::Factory;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::FactoryBase;
#[cfg(feature = "v8")]
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
#[cfg(feature = "v8")]
use crate::src::objects::casting::cast;
#[cfg(feature = "v8")]
use crate::src::objects::compressed_slots::CompressedObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::dictionary::{
    Dictionary, NumberDictionaryBaseShape, SimpleNumberDictionary, SimpleNumberDictionaryShape,
};
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::{HashTable, HashTableBase};
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::{HeapObject, eq_tagged_impl, is_weak_cell};
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSObject, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::name::Symbol;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, WriteBarrierMode};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, JSCallable, Union, Union3};
#[cfg(feature = "v8")]
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistry {
    pub base: JSObject,
    pub native_context: TaggedMember<NativeContext>,
    pub cleanup: TaggedMember<JSCallable>,
    pub active_cells: TaggedMember<Union<WeakCell, Undefined>>,
    pub cleared_cells: TaggedMember<Union<WeakCell, Undefined>>,
    pub key_map: TaggedMember<Object>,
    pub next_dirty: TaggedMember<Union<JSFinalizationRegistry, Undefined>>,
    pub flags: SmiBitFieldMember<JSFinalizationRegistryFlags>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistryFlags {
    pub base: BitFieldGroup<JSFinalizationRegistryFlags, u32>,
}

/// remove_unregister_token is called from both Unregister and during GC. Since
/// it modifies slots in key_map and WeakCells and the normal write barrier is
/// disabled during GC, we need to tell the GC about the modified slots via the
/// gc_notify_updated_slot function.
#[cfg(feature = "v8")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RemoveUnregisterTokenMode {
    RemoveMatchedCellsFromRegistry,
    KeepMatchedCellsInRegistry,
}

#[cfg(feature = "v8")]
impl JSFinalizationRegistryFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

#[cfg(feature = "v8")]
rt::forward!(JSFinalizationRegistryFlags as New<u32>: new(p1: u32) -> Self = Self::new);

#[cfg(feature = "v8")]
impl JSFinalizationRegistry {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCell {
    pub base: HeapObject,
    pub finalization_registry: TaggedMember<JSFinalizationRegistry>,
    pub holdings: TaggedMember<JSAny>,
    pub target: TaggedMember<Union3<Symbol, JSReceiver, Undefined>>,
    pub unregister_token: TaggedMember<Union3<Symbol, JSReceiver, Undefined>>,
    pub prev: TaggedMember<Union<WeakCell, Undefined>>,
    pub next: TaggedMember<Union<WeakCell, Undefined>>,
    pub key_list_prev: TaggedMember<Union<WeakCell, Undefined>>,
    pub key_list_next: TaggedMember<Union<WeakCell, Undefined>>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRef {
    pub base: JSObject,
    pub target: TaggedMember<Union3<Symbol, JSReceiver, Undefined>>,
}

#[cfg(feature = "v8")]
impl JSFinalizationRegistry {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> Tagged<NativeContext> { (*this).native_context.load() }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        <TaggedMember<NativeContext>>::store(
            &raw mut (*this).native_context,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cleanup(this: *const Self) -> TaggedUnion<JSCallable> { (*this).cleanup.load_2() }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_cleanup(this: *mut Self, value: TaggedUnion<JSCallable>, mode: WriteBarrierMode) {
        <TaggedMember<JSCallable>>::store_heap_object_ptr(
            &raw mut (*this).cleanup,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn active_cells(this: *const Self) -> TaggedUnion<Union<WeakCell, Undefined>> {
        (*this).active_cells.load_2()
    }

    #[inline]
    pub unsafe fn set_active_cells(
        this: *mut Self,
        value: TaggedUnion<Union<WeakCell, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<WeakCell, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).active_cells,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cleared_cells(this: *const Self) -> TaggedUnion<Union<WeakCell, Undefined>> {
        (*this).cleared_cells.load_2()
    }

    #[inline]
    pub unsafe fn set_cleared_cells(
        this: *mut Self,
        value: TaggedUnion<Union<WeakCell, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<WeakCell, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).cleared_cells,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn key_map(this: *const Self) -> TaggedObject { (*this).key_map.load_object() }

    #[inline]
    pub unsafe fn set_key_map(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).key_map, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn next_dirty(this: *const Self) -> TaggedUnion<Union<Self, Undefined>> { (*this).next_dirty.load_2() }

    #[inline]
    pub unsafe fn set_next_dirty(this: *mut Self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        <TaggedMember<Union<Self, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).next_dirty,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSFinalizationRegistryFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSFinalizationRegistryFlags) {
        SmiBitFieldMember::<JSFinalizationRegistryFlags>::store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn scheduled_for_cleanup(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_scheduled_for_cleanup(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }
}

#[cfg(feature = "v8")]
impl JSWeakRef {
    #[inline]
    pub unsafe fn target(this: *const Self) -> TaggedUnion<Union3<Symbol, JSReceiver, Undefined>> {
        (*this).target.load_2()
    }

    #[inline]
    pub unsafe fn set_target(
        this: *mut Self,
        value: TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<Symbol, JSReceiver, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).target,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

#[cfg(feature = "v8")]
impl JSFinalizationRegistry {
    #[inline]
    pub unsafe fn register_weak_cell_with_unregister_token(
        finalization_registry: DirectHandle<Self>,
        weak_cell: DirectHandle<WeakCell>,
        isolate: *mut Isolate,
    ) {
        let mut key_map: Handle<SimpleNumberDictionary> =
            if is_undefined_object(Self::key_map(finalization_registry.arrow().arrow().arrow())) {
                HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::make(
                    isolate,
                    1,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                )
            } else {
                handle::<Tagged<SimpleNumberDictionary>, SimpleNumberDictionary>(
                    cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
                        Self::key_map(finalization_registry.arrow().arrow().arrow()),
                    ),
                    isolate,
                )
            };
        // Unregister tokens are held weakly as objects are often their own
        // unregister token. To avoid using an ephemeron map, the map for token
        // lookup is keyed on the token's identity hash instead of the token itself.
        let key = Object::get_or_create_hash(
            TaggedObject::from_tagged_impl(WeakCell::unregister_token(weak_cell.arrow().arrow().arrow()).base.base),
            isolate,
        )
        .value() as u32;
        let entry = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::find_entry::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            NumberDictionaryBaseShape,
        >(
            key_map.arrow().arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            isolate,
            key,
        );
        if entry.is_found() {
            let value = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::value_at::<
                { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
            >(
                key_map.arrow().arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
            );
            let existing_weak_cell = cast::<TaggedObject, Tagged<WeakCell>, WeakCell, Object>(value);
            WeakCell::set_key_list_prev(
                existing_weak_cell.arrow(),
                <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<WeakCell>(weak_cell.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WeakCell::set_key_list_next(
                weak_cell.arrow().arrow().arrow(),
                <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<WeakCell>(existing_weak_cell),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        key_map = SimpleNumberDictionary::set(
            isolate,
            key_map,
            key,
            DirectHandle::<Object>::from_direct_handle_weak_cell(weak_cell),
        );
        Self::set_key_map(
            finalization_registry.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(key_map.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn unregister(
        finalization_registry: DirectHandle<Self>,
        unregister_token: DirectHandle<HeapObject>,
        isolate: *mut Isolate,
    ) -> bool {
        // Iterate through the doubly linked list of WeakCells associated with the
        // key. Each WeakCell will be in the "active_cells" or "cleared_cells" list of
        // its FinalizationRegistry; remove it from there.
        Self::remove_unregister_token_heap_object(
            finalization_registry.arrow().arrow().arrow(),
            unregister_token.deref_heap_object(),
            isolate,
            RemoveUnregisterTokenMode::RemoveMatchedCellsFromRegistry,
            |_: TaggedHeapObject, _: CompressedObjectSlot, _: TaggedObject| {},
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }
}

pub trait Call<T, U, V>: Sized {
    unsafe fn call(this: *const Self, out: T, idx: U, element: V);
}

#[cfg(feature = "v8")]
impl JSFinalizationRegistry {
    #[inline]
    pub unsafe fn remove_unregister_token<GCNotifyUpdatedSlotCallback: Copy>(
        this: *mut Self,
        unregister_token: TaggedHeapObject,
        isolate: *mut Isolate,
        removal_mode: RemoveUnregisterTokenMode,
        gc_notify_updated_slot: GCNotifyUpdatedSlotCallback,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool
    where
        GCNotifyUpdatedSlotCallback: Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>,
    {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if is_undefined_object(Self::key_map(this)) {
            return false;
        }
        let key_map =
            cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(Self::key_map(this));
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::get_hash(TaggedObject::from_tagged_impl(unregister_token.base));
        if is_undefined_object(hash) {
            return false;
        }
        let key = Smi::to_int(hash) as u32;
        let entry =
            HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::find_entry::<
                u32,
                { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
                NumberDictionaryBaseShape,
                NumberDictionaryBaseShape,
            >(
                key_map.arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>, isolate, key
            );
        if entry.is_not_found() {
            return false;
        }
        let mut value = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::value_at::<
            { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
        >(
            key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            entry,
        );
        let mut was_present = false;
        let undefined =
            <Tagged<Undefined>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        let mut new_key_list_head = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged::<Undefined>(undefined);
        let mut new_key_list_prev = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged::<Undefined>(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !is_undefined_object(value) {
            let weak_cell = cast::<TaggedObject, Tagged<WeakCell>, WeakCell, Object>(value);
            TaggedObject::assign(&raw mut value, WeakCell::key_list_next(weak_cell.arrow()).base.base);
            if WeakCell::unregister_token(weak_cell.arrow()).base.base.eq(unregister_token.base) {
                // weak_cell has the same unregister token; remove it from the key list.
                match removal_mode {
                    RemoveUnregisterTokenMode::RemoveMatchedCellsFromRegistry => {
                        WeakCell::remove_from_finalization_registry_cells(weak_cell.arrow(), isolate);
                    }
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry => {
                        // Do nothing.
                    }
                }
                // Clear unregister token-related fields.
                WeakCell::set_unregister_token(
                    weak_cell.arrow(),
                    <TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_prev(
                    weak_cell.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_next(
                    weak_cell.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                WeakCell::set_key_list_prev(
                    weak_cell.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged_union_2::<Union<Undefined, WeakCell>>(
                        new_key_list_prev,
                    ),
                    write_barrier_mode,
                );
                <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(
                    &raw const gc_notify_updated_slot,
                    weak_cell.base,
                    CompressedObjectSlot::from_tagged_impl(
                        &raw mut (*weak_cell.arrow()).key_list_prev
                            as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                    ),
                    new_key_list_prev.base,
                );
                WeakCell::set_key_list_next(
                    weak_cell.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                if is_undefined(new_key_list_prev.base) {
                    <TaggedUnion<Union<Undefined, WeakCell>>>::assign::<Tagged<WeakCell>, WeakCell>(
                        &raw mut new_key_list_head,
                        weak_cell,
                    );
                } else {
                    let prev_cell = cast::<
                        TaggedUnion<Union<Undefined, WeakCell>>,
                        Tagged<WeakCell>,
                        WeakCell,
                        Union<Undefined, WeakCell>,
                    >(new_key_list_prev);
                    WeakCell::set_key_list_next(
                        prev_cell.arrow(),
                        <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<WeakCell>(weak_cell),
                        write_barrier_mode,
                    );
                    <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(&raw const gc_notify_updated_slot, prev_cell.base, CompressedObjectSlot::from_tagged_impl(&raw mut (*prev_cell.arrow()).key_list_next as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>), weak_cell.base);
                }
                <TaggedUnion<Union<Undefined, WeakCell>>>::assign::<Tagged<WeakCell>, WeakCell>(
                    &raw mut new_key_list_prev,
                    weak_cell,
                );
            }
        }
        if is_undefined(new_key_list_head.base) {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::clear_entry::<
                { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
                { SimpleNumberDictionaryShape::HAS_DETAILS },
                SimpleNumberDictionaryShape,
                (),
                0,
                0,
                0,
            >(
                key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, entry
            );
            HashTableBase::element_removed(key_map.arrow() as *mut HashTableBase);
        } else {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::value_at_put::<
                { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
            >(
                key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
                TaggedObject::from_tagged_impl(new_key_list_head.base.base),
                write_barrier_mode,
            );
            <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(
                &raw const gc_notify_updated_slot,
                key_map.base,
                Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::raw_field_of_value_at::<
                    { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
                >(
                    key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, entry
                ),
                new_key_list_head.base,
            );
        }
        was_present
    }

    #[inline]
    pub unsafe fn remove_unregister_token_heap_object(
        this: *mut Self,
        unregister_token: TaggedHeapObject,
        isolate: *mut Isolate,
        removal_mode: RemoveUnregisterTokenMode,
        gc_notify_updated_slot: impl Fn(TaggedHeapObject, CompressedObjectSlot, TaggedObject) + Copy,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if is_undefined_object(Self::key_map(this)) {
            return false;
        }
        let key_map =
            cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(Self::key_map(this));
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::get_hash(TaggedObject::from_tagged_impl(unregister_token.base));
        if is_undefined_object(hash) {
            return false;
        }
        let key = Smi::to_int(hash) as u32;
        let entry =
            HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::find_entry::<
                u32,
                { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
                NumberDictionaryBaseShape,
                NumberDictionaryBaseShape,
            >(
                key_map.arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>, isolate, key
            );
        if entry.is_not_found() {
            return false;
        }
        let mut value = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::value_at::<
            { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
        >(
            key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            entry,
        );
        let mut was_present = false;
        let undefined =
            <Tagged<Undefined>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        let mut new_key_list_head = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged::<Undefined>(undefined);
        let mut new_key_list_prev = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged::<Undefined>(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !is_undefined_object(value) {
            let weak_cell = cast::<TaggedObject, Tagged<WeakCell>, WeakCell, Object>(value);
            TaggedObject::assign(&raw mut value, WeakCell::key_list_next(weak_cell.arrow()).base.base);
            if WeakCell::unregister_token(weak_cell.arrow()).base.base.eq(unregister_token.base) {
                // weak_cell has the same unregister token; remove it from the key list.
                match removal_mode {
                    RemoveUnregisterTokenMode::RemoveMatchedCellsFromRegistry => {
                        WeakCell::remove_from_finalization_registry_cells(weak_cell.arrow(), isolate);
                    }
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry => {
                        // Do nothing.
                    }
                }
                // Clear unregister token-related fields.
                WeakCell::set_unregister_token(
                    weak_cell.arrow(),
                    <TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_prev(
                    weak_cell.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_next(
                    weak_cell.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                WeakCell::set_key_list_prev(
                    weak_cell.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged_union_2::<Union<Undefined, WeakCell>>(
                        new_key_list_prev,
                    ),
                    write_barrier_mode,
                );
                WeakCell::set_key_list_next(
                    weak_cell.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                if is_undefined(new_key_list_prev.base) {
                    <TaggedUnion<Union<Undefined, WeakCell>>>::assign::<Tagged<WeakCell>, WeakCell>(
                        &raw mut new_key_list_head,
                        weak_cell,
                    );
                } else {
                    let prev_cell = cast::<
                        TaggedUnion<Union<Undefined, WeakCell>>,
                        Tagged<WeakCell>,
                        WeakCell,
                        Union<Undefined, WeakCell>,
                    >(new_key_list_prev);
                    WeakCell::set_key_list_next(
                        prev_cell.arrow(),
                        <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<WeakCell>(weak_cell),
                        write_barrier_mode,
                    );
                }
                <TaggedUnion<Union<Undefined, WeakCell>>>::assign::<Tagged<WeakCell>, WeakCell>(
                    &raw mut new_key_list_prev,
                    weak_cell,
                );
            }
        }
        if is_undefined(new_key_list_head.base) {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::clear_entry::<
                { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
                { SimpleNumberDictionaryShape::HAS_DETAILS },
                SimpleNumberDictionaryShape,
                (),
                0,
                0,
                0,
            >(
                key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, entry
            );
            HashTableBase::element_removed(key_map.arrow() as *mut HashTableBase);
        } else {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::value_at_put::<
                { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
            >(
                key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
                TaggedObject::from_tagged_impl(new_key_list_head.base.base),
                write_barrier_mode,
            );
        }
        was_present
    }

    /// Returns true if the cleared_cells list is non-empty.
    #[inline]
    pub unsafe fn needs_cleanup(this: *const Self) -> bool { is_weak_cell(Self::cleared_cells(this).base) }
}

#[cfg(feature = "v8")]
impl WeakCell {
    #[inline]
    pub unsafe fn finalization_registry(this: *const Self) -> Tagged<JSFinalizationRegistry> {
        (*this).finalization_registry.load()
    }

    #[inline]
    pub unsafe fn holdings(this: *const Self) -> TaggedUnion<JSAny, TaggedObject> { (*this).holdings.load_3() }

    #[inline]
    pub unsafe fn target(this: *const Self) -> TaggedUnion<Union3<Symbol, JSReceiver, Undefined>> {
        (*this).target.load_2()
    }

    #[inline]
    pub unsafe fn set_target(
        this: *mut Self,
        value: TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        // `target` is set once during initialization to a non-undefined object.
        // After that, it can only be set to Undefined or for updating pointers to a
        // forwarding address.
        <TaggedMember<Union3<Symbol, JSReceiver, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).target,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn unregister_token(this: *const Self) -> TaggedUnion<Union3<Symbol, JSReceiver, Undefined>> {
        (*this).unregister_token.load_2()
    }

    #[inline]
    pub unsafe fn set_unregister_token(
        this: *mut Self,
        value: TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        // `unregister_token` is set once during initialization to a non-undefined
        // object. After that, it can only be set to Undefined or for updating
        // pointers to a forwarding address.
        <TaggedMember<Union3<Symbol, JSReceiver, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).unregister_token,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prev(this: *const Self) -> TaggedUnion<Union<Self, Undefined>> { (*this).prev.load_2() }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        <TaggedMember<Union<Self, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).prev,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> TaggedUnion<Union<Self, Undefined>> { (*this).next.load_2() }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        <TaggedMember<Union<Self, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).next,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn key_list_prev(this: *const Self) -> TaggedUnion<Union<Self, Undefined>> {
        (*this).key_list_prev.load_2()
    }

    #[inline]
    pub unsafe fn set_key_list_prev(
        this: *mut Self,
        value: TaggedUnion<Union<Self, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Self, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).key_list_prev,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn key_list_next(this: *const Self) -> TaggedUnion<Union<Self, Undefined>> {
        (*this).key_list_next.load_2()
    }

    #[inline]
    pub unsafe fn set_key_list_next(
        this: *mut Self,
        value: TaggedUnion<Union<Self, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Self, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).key_list_next,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Provide relaxed load access to target field.
    #[inline]
    pub unsafe fn relaxed_target(this: *const Self) -> TaggedHeapObject {
        <TaggedMember<Union3<Symbol, JSReceiver, Undefined>>>::relaxed_load::<
            TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>,
        >(&raw const (*this).target)
        .base
    }

    /// Provide relaxed load access to the unregister token field.
    #[inline]
    pub unsafe fn relaxed_unregister_token(this: *const Self) -> TaggedHeapObject {
        <TaggedMember<Union3<Symbol, JSReceiver, Undefined>>>::relaxed_load::<
            TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>,
        >(&raw const (*this).unregister_token)
        .base
    }

    /// Nullify is called during GC and it modifies the pointers in WeakCell and
    /// JSFinalizationRegistry. Thus we need to tell the GC about the modified
    /// slots via the gc_notify_updated_slot function. The normal write barrier is
    /// not enough, since it's disabled before GC.
    #[inline]
    pub unsafe fn nullify<GCNotifyUpdatedSlotCallback: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: GCNotifyUpdatedSlotCallback,
    ) where
        GCNotifyUpdatedSlotCallback: Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>,
    {
        // This method is only ever called during GC atomic pause. It is safe to use
        // `SKIP_WRITE_BARRIER_FOR_GC` since any needed barriers will be handled by
        // `gc_notify_updated_slot`.
        // Remove from the WeakCell from the "active_cells" list of its
        // JSFinalizationRegistry and insert it into the "cleared_cells" list. This is
        // only called for WeakCells which haven't been unregistered yet, so they will
        // be in the active_cells list. (The caller must guard against calling this
        // for unregistered WeakCells by checking that the target is not undefined.)
        Self::set_target(
            this,
            <TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let fr = cast::<
            Tagged<JSFinalizationRegistry>,
            Tagged<JSFinalizationRegistry>,
            JSFinalizationRegistry,
            JSFinalizationRegistry,
        >(Self::finalization_registry(this));
        if is_weak_cell(Self::prev(this).base) {
            let prev_cell = cast::<TaggedUnion<Union<Self, Undefined>>, Tagged<Self>, Self, Union<Self, Undefined>>(
                Self::prev(this),
            );
            Self::set_next(prev_cell.arrow(), Self::next(this), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(
                &raw const gc_notify_updated_slot,
                prev_cell.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*prev_cell.arrow()).next
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                Self::next(this).base,
            );
        } else {
            JSFinalizationRegistry::set_active_cells(
                fr.arrow(),
                Self::next(this),
                WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
            );
            <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(
                &raw const gc_notify_updated_slot,
                fr.base,
                HeapObject::raw_field(
                    fr.arrow() as *const HeapObject,
                    offset_of!(JSFinalizationRegistry, active_cells) as i32,
                ),
                Self::next(this).base,
            );
        }
        if is_weak_cell(Self::next(this).base) {
            let next_cell = cast::<TaggedUnion<Union<Self, Undefined>>, Tagged<Self>, Self, Union<Self, Undefined>>(
                Self::next(this),
            );
            Self::set_prev(next_cell.arrow(), Self::prev(this), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(
                &raw const gc_notify_updated_slot,
                next_cell.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*next_cell.arrow()).prev
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                Self::prev(this).base,
            );
        }
        Self::set_prev(
            this,
            <TaggedUnion<Union<Self, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let cleared_head = <TaggedUnion<Union<Undefined, Self>>>::from_tagged_union_2::<Union<Self, Undefined>>(
            JSFinalizationRegistry::cleared_cells(fr.arrow()),
        );
        if is_weak_cell(cleared_head.base) {
            let cleared_head_cell =
                cast::<TaggedUnion<Union<Undefined, Self>>, Tagged<Self>, Self, Union<Undefined, Self>>(cleared_head);
            Self::set_prev(
                cleared_head_cell.arrow(),
                <TaggedUnion<Union<Self, Undefined>>>::from_tagged::<Self>(<Tagged<Self>>::from_ptr(this)),
                WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
            );
            <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(
                &raw const gc_notify_updated_slot,
                cleared_head_cell.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*cleared_head_cell.arrow()).prev
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                TaggedHeapObject::from_heap_object(this as *const HeapObject),
            );
        }
        Self::set_next(
            this,
            <TaggedUnion<Union<Self, Undefined>>>::from_tagged_union_2::<Union<Undefined, Self>>(cleared_head),
            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
        );
        <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(
            &raw const gc_notify_updated_slot,
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            CompressedObjectSlot::from_tagged_impl(
                &raw mut (*this).next as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::next(this).base,
        );
        JSFinalizationRegistry::set_cleared_cells(
            fr.arrow(),
            <TaggedUnion<Union<Self, Undefined>>>::from_tagged::<Self>(<Tagged<Self>>::from_ptr(this)),
            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
        );
        <GCNotifyUpdatedSlotCallback as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>>::call(
            &raw const gc_notify_updated_slot,
            fr.base,
            HeapObject::raw_field(
                fr.arrow() as *const HeapObject,
                offset_of!(JSFinalizationRegistry, cleared_cells) as i32,
            ),
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
        );
    }

    #[inline]
    pub unsafe fn remove_from_finalization_registry_cells(this: *mut Self, isolate: *mut Isolate) {
        // Remove the WeakCell from the list it's in (either "active_cells" or
        // "cleared_cells" of its JSFinalizationRegistry).

        // It's important to set_target to undefined here. This guards that we won't
        // call Nullify (which assumes that the WeakCell is in active_cells).
        Self::set_target(
            this,
            <TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let fr = cast::<
            Tagged<JSFinalizationRegistry>,
            Tagged<JSFinalizationRegistry>,
            JSFinalizationRegistry,
            JSFinalizationRegistry,
        >(Self::finalization_registry(this));
        if eq_tagged_impl(JSFinalizationRegistry::active_cells(fr.arrow()).base.base, this as *const HeapObject) {
            JSFinalizationRegistry::set_active_cells(
                fr.arrow(),
                Self::next(this),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if eq_tagged_impl(JSFinalizationRegistry::cleared_cells(fr.arrow()).base.base, this as *const HeapObject)
        {
            JSFinalizationRegistry::set_cleared_cells(
                fr.arrow(),
                Self::next(this),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            let prev_cell = cast::<TaggedUnion<Union<Self, Undefined>>, Tagged<Self>, Self, Union<Self, Undefined>>(
                Self::prev(this),
            );
            Self::set_next(prev_cell.arrow(), Self::next(this), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        if is_weak_cell(Self::next(this).base) {
            let next_cell = cast::<TaggedUnion<Union<Self, Undefined>>, Tagged<Self>, Self, Union<Self, Undefined>>(
                Self::next(this),
            );
            Self::set_prev(next_cell.arrow(), Self::prev(this), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        Self::set_prev(
            this,
            <TaggedUnion<Union<Self, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_next(
            this,
            <TaggedUnion<Union<Self, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

#[cfg(feature = "v8")]
impl JSFinalizationRegistry {
    pub unsafe fn pop_cleared_cell(
        this: *mut Self,
        isolate: *mut Isolate,
        key_map_may_need_shrink: *mut bool,
    ) -> Tagged<WeakCell> {
        let undefined =
            <Tagged<Undefined>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        let head =
            cast::<TaggedUnion<Union<WeakCell, Undefined>>, Tagged<WeakCell>, WeakCell, Union<WeakCell, Undefined>>(
                Self::cleared_cells(this),
            );
        let tail = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged_union_2::<Union<WeakCell, Undefined>>(
            WeakCell::next(head.arrow()),
        );
        WeakCell::set_next(
            head.arrow(),
            <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if is_weak_cell(tail.base) {
            WeakCell::set_prev(cast::<TaggedUnion<Union<Undefined, WeakCell>>, Tagged<WeakCell>, WeakCell, Union<Undefined, WeakCell>>(tail).arrow(), <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        Self::set_cleared_cells(
            this,
            <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged_union_2::<Union<Undefined, WeakCell>>(tail),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // If the WeakCell has an unregister token, remove the cell from the
        // unregister token linked lists and and the unregister token from key_map.
        // This doesn't shrink key_map, which is done manually after the cleanup loop.
        if !is_undefined(WeakCell::unregister_token(head.arrow()).base) {
            Self::remove_cell_from_unregister_token_map(this, isolate, head);
            *key_map_may_need_shrink = true;
        }
        head
    }

    pub unsafe fn shrink_key_map(isolate: *mut Isolate, finalization_registry: DirectHandle<Self>) {
        if !is_undefined_object(Self::key_map(finalization_registry.arrow().arrow().arrow())) {
            let mut key_map = handle::<Tagged<SimpleNumberDictionary>, SimpleNumberDictionary>(
                cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(Self::key_map(
                    finalization_registry.arrow().arrow().arrow(),
                )),
                isolate,
            );
            key_map = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::shrink::<
                Handle<SimpleNumberDictionary>,
            >(isolate, key_map);
            Self::set_key_map(
                finalization_registry.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(key_map.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    /// Pop cleared cells and call their finalizers.
    /// https://tc39.es/ecma262/#sec-cleanup-finalization-registry
    pub unsafe fn cleanup_with_isolate(
        isolate: *mut Isolate,
        finalization_registry: DirectHandle<Self>,
    ) -> Maybe<bool> {
        // 1. Assert: finalizationRegistry has [[Cells]] and [[CleanupCallback]]
        //    internal slots.
        // (By construction.)

        // 2. Let callback be finalizationRegistry.[[CleanupCallback]].
        let callback = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Self::cleanup(finalization_registry.arrow().arrow().arrow()).base.base),
            isolate,
        );
        // 3. While finalizationRegistry.[[Cells]] contains a Record cell such that
        //    cell.[[WeakRefTarget]] is empty, an implementation may perform the
        //    following steps:
        let mut key_map_may_need_shrink = false;
        while Self::needs_cleanup(finalization_registry.arrow().arrow().arrow()) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // a. Choose any such cell.
            // b. Remove cell from finalizationRegistry.[[Cells]].
            let weak_cell = DirectHandle::<WeakCell>::with_object(
                Self::pop_cleared_cell(
                    finalization_registry.arrow().arrow().arrow(),
                    isolate,
                    &raw mut key_map_may_need_shrink,
                ),
                isolate,
            );
            // c. Perform ? HostCallJobCallback(callback, undefined,
            //    « cell.[[HeldValue]] »).
            let mut args: [DirectHandle<Object>; 1] =
                [DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                    TaggedUnion<JSAny, TaggedObject>,
                    JSAny,
                >(
                    WeakCell::holdings(weak_cell.arrow().arrow().arrow()),
                    isolate,
                ))];
            if Execution::call(
                isolate,
                callback,
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
            )
            .base
            .is_null()
            {
                if key_map_may_need_shrink {
                    Self::shrink_key_map(isolate, finalization_registry);
                }
                return nothing_bool();
            }
        }
        if key_map_may_need_shrink {
            Self::shrink_key_map(isolate, finalization_registry);
        }
        just::<bool>(true)
    }

    pub unsafe fn remove_cell_from_unregister_token_map(
        this: *mut Self,
        isolate: *mut Isolate,
        weak_cell: Tagged<WeakCell>,
    ) {
        let undefined =
            <Tagged<Undefined>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        // Remove weak_cell from the linked list of other WeakCells with the same
        // unregister token and remove its unregister token from key_map if necessary
        // without shrinking it. Since shrinking may allocate, it is performed by the
        // caller after looping, or on exception.
        if is_undefined(WeakCell::key_list_prev(weak_cell.arrow()).base) {
            let key_map = cast::<TaggedObject, Tagged<SimpleNumberDictionary>, SimpleNumberDictionary, Object>(
                Self::key_map(this),
            );
            let unregister_token = WeakCell::unregister_token(weak_cell.arrow()).base;
            let key = Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(unregister_token.base))) as u32;
            let entry =
                HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::find_entry::<
                    u32,
                    { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
                    NumberDictionaryBaseShape,
                    NumberDictionaryBaseShape,
                >(
                    key_map.arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>, isolate, key
                );
            check!(entry.is_found(), c"entry.is_found()");
            if is_undefined(WeakCell::key_list_next(weak_cell.arrow()).base) {
                // weak_cell is the only one associated with its key; remove the key
                // from the hash table.
                Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::clear_entry::<
                    { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
                    { SimpleNumberDictionaryShape::HAS_DETAILS },
                    SimpleNumberDictionaryShape,
                    (),
                    0,
                    0,
                    0,
                >(
                    key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, entry
                );
                HashTableBase::element_removed(key_map.arrow() as *mut HashTableBase);
            } else {
                // weak_cell is the list head for its key; we need to change the value
                // of the key in the hash table.
                let next = cast::<
                    TaggedUnion<Union<WeakCell, Undefined>>,
                    Tagged<WeakCell>,
                    WeakCell,
                    Union<WeakCell, Undefined>,
                >(WeakCell::key_list_next(weak_cell.arrow()));
                WeakCell::set_key_list_prev(
                    next.arrow(),
                    <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::value_at_put::<
                    { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
                >(
                    key_map.arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                    entry,
                    TaggedObject::from_tagged_impl(next.base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        } else {
            // weak_cell is somewhere in the middle of its key list.
            let prev = cast::<
                TaggedUnion<Union<WeakCell, Undefined>>,
                Tagged<WeakCell>,
                WeakCell,
                Union<WeakCell, Undefined>,
            >(WeakCell::key_list_prev(weak_cell.arrow()));
            WeakCell::set_key_list_next(
                prev.arrow(),
                WeakCell::key_list_next(weak_cell.arrow()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if !is_undefined(WeakCell::key_list_next(weak_cell.arrow()).base) {
                let next = cast::<
                    TaggedUnion<Union<WeakCell, Undefined>>,
                    Tagged<WeakCell>,
                    WeakCell,
                    Union<WeakCell, Undefined>,
                >(WeakCell::key_list_next(weak_cell.arrow()));
                WeakCell::set_key_list_prev(
                    next.arrow(),
                    WeakCell::key_list_prev(weak_cell.arrow()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        // weak_cell is now removed from the unregister token map, so clear its
        // unregister token-related fields.
        WeakCell::set_unregister_token(
            weak_cell.arrow(),
            <TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>::from_tagged::<Undefined>(undefined),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        WeakCell::set_key_list_prev(
            weak_cell.arrow(),
            <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        WeakCell::set_key_list_next(
            weak_cell.arrow(),
            <TaggedUnion<Union<WeakCell, Undefined>>>::from_tagged::<Undefined>(undefined),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }
}
