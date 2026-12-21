// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-weak-refs-inl.h, src/objects/js-weak-refs.cc, src/objects/js-weak-refs.h

use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::logging::check;
use crate::src::base::vector::vector_of_2;
use crate::src::common::globals::{AllocationType, MinimumCapacity};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::heap::mark_compact::ProcessJSWeakRefsClosure;
use crate::src::heap::scavenger::ProcessWeakCellsClosure;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::dictionary::{
    Dictionary, NumberDictionaryBaseShape, SimpleNumberDictionary, SimpleNumberDictionaryShape,
};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{HeapObject, eq_tagged_impl, is_weak_cell};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{JSAny, JSCallable, Union, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap_layout::HeapLayout};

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

rt::derives!(JSFinalizationRegistry, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistryFlags {
    pub base: BitFieldGroup<JSFinalizationRegistryFlags, u32>,
}

rt::derives!(JSFinalizationRegistryFlags, base: BitFieldGroup<JSFinalizationRegistryFlags, u32>);

/// remove_unregister_token is called from both Unregister and during GC. Since
/// it modifies slots in key_map and WeakCells and the normal write barrier is
/// disabled during GC, we need to tell the GC about the modified slots via the
/// gc_notify_updated_slot function.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RemoveUnregisterTokenMode {
    RemoveMatchedCellsFromRegistry,
    KeepMatchedCellsInRegistry,
}

impl JSFinalizationRegistryFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSFinalizationRegistryFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSFinalizationRegistry {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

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

rt::derives!(WeakCell, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRef {
    pub base: JSObject,
    pub target: TaggedMember<Union3<Symbol, JSReceiver, Undefined>>,
}

rt::derives!(JSWeakRef, base: JSObject);

impl JSFinalizationRegistry {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn native_context(&self) -> Tagged<NativeContext> { self.native_context.load() }

    #[inline]
    pub unsafe fn set_native_context(&self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        self.native_context.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn cleanup(&self) -> TaggedUnion<JSCallable> { self.cleanup.load_2() }

    #[inline]
    pub unsafe fn set_cleanup(&self, value: TaggedUnion<JSCallable>, mode: WriteBarrierMode) {
        self.cleanup.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn active_cells(&self) -> TaggedUnion<Union<WeakCell, Undefined>> { self.active_cells.load_2() }

    #[inline]
    pub unsafe fn set_active_cells(&self, value: TaggedUnion<Union<WeakCell, Undefined>>, mode: WriteBarrierMode) {
        self.active_cells.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn cleared_cells(&self) -> TaggedUnion<Union<WeakCell, Undefined>> { self.cleared_cells.load_2() }

    #[inline]
    pub unsafe fn set_cleared_cells(&self, value: TaggedUnion<Union<WeakCell, Undefined>>, mode: WriteBarrierMode) {
        self.cleared_cells.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn key_map(&self) -> TaggedObject { self.key_map.load_object() }

    #[inline]
    pub unsafe fn set_key_map(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.key_map.store_object(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn next_dirty(&self) -> TaggedUnion<Union<Self, Undefined>> { self.next_dirty.load_2() }

    #[inline]
    pub unsafe fn set_next_dirty(&self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        self.next_dirty.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> JSFinalizationRegistryFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSFinalizationRegistryFlags) { self.flags.store(value); }

    #[inline]
    pub unsafe fn scheduled_for_cleanup(&self) -> bool {
        self.flags().get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_scheduled_for_cleanup(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }
}

impl JSWeakRef {
    #[inline]
    pub unsafe fn target(&self) -> TaggedUnion<Union3<Symbol, JSReceiver, Undefined>> { self.target.load_2() }

    #[inline]
    pub unsafe fn set_target(&self, value: TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>, mode: WriteBarrierMode) {
        self.target.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }
}

impl JSFinalizationRegistry {
    #[inline]
    pub unsafe fn register_weak_cell_with_unregister_token(
        finalization_registry: DirectHandle<Self>,
        weak_cell: DirectHandle<WeakCell>,
        isolate: Ptr<Isolate>,
    ) {
        let mut key_map: Handle_2<SimpleNumberDictionary> = if is_undefined_object(finalization_registry.key_map()) {
            HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::make(
                isolate,
                1,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            )
        } else {
            handle::<_, Handle_2<SimpleNumberDictionary>>(
                cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(
                    finalization_registry.key_map(),
                ),
                isolate,
            )
        };
        // Unregister tokens are held weakly as objects are often their own
        // unregister token. To avoid using an ephemeron map, the map for token
        // lookup is keyed on the token's identity hash instead of the token itself.
        let key =
            Object::get_or_create_hash(TaggedObject::from_tagged_impl(weak_cell.unregister_token().base.base), isolate)
                .value() as u32;
        let entry = key_map.find_entry::<Isolate, u32, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
        if entry.is_found() {
            let value = key_map.value_at(entry);
            let existing_weak_cell = cast::<WeakCell, Object, _, Tagged<WeakCell>>(value);
            existing_weak_cell
                .set_key_list_prev(TaggedUnion::from_tagged(weak_cell.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            weak_cell.set_key_list_next(
                TaggedUnion::from_tagged(existing_weak_cell),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        key_map = SimpleNumberDictionary::set(
            isolate,
            key_map,
            key,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_weak_cell(weak_cell),
        );
        finalization_registry.set_key_map(
            TaggedObject::from_tagged_impl(key_map.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn unregister(
        finalization_registry: DirectHandle<Self>,
        unregister_token: DirectHandle<HeapObject>,
        isolate: Ptr<Isolate>,
    ) -> bool {
        // Iterate through the doubly linked list of WeakCells associated with the
        // key. Each WeakCell will be in the "active_cells" or "cleared_cells" list of
        // its FinalizationRegistry; remove it from there.
        finalization_registry.remove_unregister_token(
            unregister_token.deref_heap_object(),
            isolate,
            RemoveUnregisterTokenMode::RemoveMatchedCellsFromRegistry,
            |_: TaggedHeapObject, _: CompressedObjectSlot, _: TaggedObject| {},
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    #[inline]
    pub unsafe fn remove_unregister_token_process_js_weak_refs_closure(
        &self,
        unregister_token: TaggedHeapObject,
        isolate: Ptr<Isolate>,
        removal_mode: RemoveUnregisterTokenMode,
        gc_notify_updated_slot: ProcessJSWeakRefsClosure,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if is_undefined_object(self.key_map()) {
            return false;
        }
        let key_map = cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(self.key_map());
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::get_hash(TaggedObject::from_tagged_impl(unregister_token.base));
        if is_undefined_object(hash) {
            return false;
        }
        let key = Smi::to_int(hash) as u32;
        let entry = key_map.find_entry::<Isolate, u32, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let value = key_map.value_at(entry);
        let mut was_present = false;
        let undefined = Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        let new_key_list_head = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged(undefined);
        let new_key_list_prev = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !is_undefined_object(value) {
            let weak_cell = cast::<WeakCell, Object, _, Tagged<WeakCell>>(value);
            value.assign(weak_cell.key_list_next().base.base);
            if weak_cell.unregister_token().base.base.eq(unregister_token.base) {
                // weak_cell has the same unregister token; remove it from the key list.
                match removal_mode {
                    RemoveUnregisterTokenMode::RemoveMatchedCellsFromRegistry => {
                        weak_cell.remove_from_finalization_registry_cells(isolate);
                    }
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry => {
                        // Do nothing.
                    }
                }
                // Clear unregister token-related fields.
                weak_cell
                    .set_unregister_token(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                weak_cell.set_key_list_prev(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                weak_cell.set_key_list_next(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                weak_cell.set_key_list_prev(TaggedUnion::from_tagged_union(new_key_list_prev), write_barrier_mode);
                gc_notify_updated_slot.call(
                    weak_cell.base,
                    CompressedObjectSlot::from_tagged_impl(weak_cell.key_list_prev.p().cast()),
                    new_key_list_prev.base,
                );
                weak_cell.set_key_list_next(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                if is_undefined(new_key_list_prev.base) {
                    new_key_list_head.assign::<WeakCell, _>(weak_cell);
                } else {
                    let prev_cell =
                        cast::<WeakCell, Union<Undefined, WeakCell>, _, Tagged<WeakCell>>(new_key_list_prev);
                    prev_cell.set_key_list_next(TaggedUnion::from_tagged(weak_cell), write_barrier_mode);
                    gc_notify_updated_slot.call(
                        prev_cell.base,
                        CompressedObjectSlot::from_tagged_impl(prev_cell.key_list_next.p().cast()),
                        weak_cell.base,
                    );
                }
                new_key_list_prev.assign::<WeakCell, _>(weak_cell);
            }
        }
        if is_undefined(new_key_list_head.base) {
            // DCHECK(was_present);
            key_map.clear_entry::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }, { SimpleNumberDictionaryShape::HAS_DETAILS }, SimpleNumberDictionaryShape, (), 0, 0, 0>(entry);
            key_map.element_removed();
        } else {
            key_map.value_at_put::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(new_key_list_head.base.base), write_barrier_mode);
            gc_notify_updated_slot.call(key_map.base, key_map.raw_field_of_value_at::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }>(entry), new_key_list_head.base);
        }
        was_present
    }

    #[inline]
    pub unsafe fn remove_unregister_token_process_weak_cells_closure(
        &self,
        unregister_token: TaggedHeapObject,
        isolate: Ptr<Isolate>,
        removal_mode: RemoveUnregisterTokenMode,
        gc_notify_updated_slot: ProcessWeakCellsClosure,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if is_undefined_object(self.key_map()) {
            return false;
        }
        let key_map = cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(self.key_map());
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::get_hash(TaggedObject::from_tagged_impl(unregister_token.base));
        if is_undefined_object(hash) {
            return false;
        }
        let key = Smi::to_int(hash) as u32;
        let entry = key_map.find_entry::<Isolate, u32, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let value = key_map.value_at(entry);
        let mut was_present = false;
        let undefined = Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        let new_key_list_head = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged(undefined);
        let new_key_list_prev = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !is_undefined_object(value) {
            let weak_cell = cast::<WeakCell, Object, _, Tagged<WeakCell>>(value);
            value.assign(weak_cell.key_list_next().base.base);
            if weak_cell.unregister_token().base.base.eq(unregister_token.base) {
                // weak_cell has the same unregister token; remove it from the key list.
                match removal_mode {
                    RemoveUnregisterTokenMode::RemoveMatchedCellsFromRegistry => {
                        weak_cell.remove_from_finalization_registry_cells(isolate);
                    }
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry => {
                        // Do nothing.
                    }
                }
                // Clear unregister token-related fields.
                weak_cell
                    .set_unregister_token(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                weak_cell.set_key_list_prev(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                weak_cell.set_key_list_next(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                weak_cell.set_key_list_prev(TaggedUnion::from_tagged_union(new_key_list_prev), write_barrier_mode);
                gc_notify_updated_slot.call(
                    weak_cell.base,
                    CompressedObjectSlot::from_tagged_impl(weak_cell.key_list_prev.p().cast()),
                    new_key_list_prev.base,
                );
                weak_cell.set_key_list_next(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                if is_undefined(new_key_list_prev.base) {
                    new_key_list_head.assign::<WeakCell, _>(weak_cell);
                } else {
                    let prev_cell =
                        cast::<WeakCell, Union<Undefined, WeakCell>, _, Tagged<WeakCell>>(new_key_list_prev);
                    prev_cell.set_key_list_next(TaggedUnion::from_tagged(weak_cell), write_barrier_mode);
                    gc_notify_updated_slot.call(
                        prev_cell.base,
                        CompressedObjectSlot::from_tagged_impl(prev_cell.key_list_next.p().cast()),
                        weak_cell.base,
                    );
                }
                new_key_list_prev.assign::<WeakCell, _>(weak_cell);
            }
        }
        if is_undefined(new_key_list_head.base) {
            // DCHECK(was_present);
            key_map.clear_entry::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }, { SimpleNumberDictionaryShape::HAS_DETAILS }, SimpleNumberDictionaryShape, (), 0, 0, 0>(entry);
            key_map.element_removed();
        } else {
            key_map.value_at_put::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(new_key_list_head.base.base), write_barrier_mode);
            gc_notify_updated_slot.call(key_map.base, key_map.raw_field_of_value_at::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }>(entry), new_key_list_head.base);
        }
        was_present
    }

    #[inline]
    pub unsafe fn remove_unregister_token(
        &self,
        unregister_token: TaggedHeapObject,
        isolate: Ptr<Isolate>,
        removal_mode: RemoveUnregisterTokenMode,
        gc_notify_updated_slot: impl Fn(TaggedHeapObject, CompressedObjectSlot, TaggedObject) + Copy,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if is_undefined_object(self.key_map()) {
            return false;
        }
        let key_map = cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(self.key_map());
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::get_hash(TaggedObject::from_tagged_impl(unregister_token.base));
        if is_undefined_object(hash) {
            return false;
        }
        let key = Smi::to_int(hash) as u32;
        let entry = key_map.find_entry::<Isolate, u32, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let value = key_map.value_at(entry);
        let mut was_present = false;
        let undefined = Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        let new_key_list_head = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged(undefined);
        let new_key_list_prev = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !is_undefined_object(value) {
            let weak_cell = cast::<WeakCell, Object, _, Tagged<WeakCell>>(value);
            value.assign(weak_cell.key_list_next().base.base);
            if weak_cell.unregister_token().base.base.eq(unregister_token.base) {
                // weak_cell has the same unregister token; remove it from the key list.
                match removal_mode {
                    RemoveUnregisterTokenMode::RemoveMatchedCellsFromRegistry => {
                        weak_cell.remove_from_finalization_registry_cells(isolate);
                    }
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry => {
                        // Do nothing.
                    }
                }
                // Clear unregister token-related fields.
                weak_cell
                    .set_unregister_token(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                weak_cell.set_key_list_prev(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                weak_cell.set_key_list_next(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                weak_cell.set_key_list_prev(TaggedUnion::from_tagged_union(new_key_list_prev), write_barrier_mode);
                weak_cell.set_key_list_next(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                if is_undefined(new_key_list_prev.base) {
                    new_key_list_head.assign::<WeakCell, _>(weak_cell);
                } else {
                    let prev_cell =
                        cast::<WeakCell, Union<Undefined, WeakCell>, _, Tagged<WeakCell>>(new_key_list_prev);
                    prev_cell.set_key_list_next(TaggedUnion::from_tagged(weak_cell), write_barrier_mode);
                }
                new_key_list_prev.assign::<WeakCell, _>(weak_cell);
            }
        }
        if is_undefined(new_key_list_head.base) {
            // DCHECK(was_present);
            key_map.clear_entry::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }, { SimpleNumberDictionaryShape::HAS_DETAILS }, SimpleNumberDictionaryShape, (), 0, 0, 0>(entry);
            key_map.element_removed();
        } else {
            key_map.value_at_put::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(new_key_list_head.base.base), write_barrier_mode);
        }
        was_present
    }

    /// Returns true if the cleared_cells list is non-empty.
    #[inline]
    pub unsafe fn needs_cleanup(&self) -> bool { is_weak_cell(self.cleared_cells().base) }
}

impl WeakCell {
    #[inline]
    pub unsafe fn finalization_registry(&self) -> Tagged<JSFinalizationRegistry> { self.finalization_registry.load() }

    #[inline]
    pub unsafe fn holdings(&self) -> TaggedUnion<JSAny, TaggedObject> { self.holdings.load_3() }

    #[inline]
    pub unsafe fn target(&self) -> TaggedUnion<Union3<Symbol, JSReceiver, Undefined>> { self.target.load_2() }

    #[inline]
    pub unsafe fn set_target(&self, value: TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>, mode: WriteBarrierMode) {
        // `target` is set once during initialization to a non-undefined object.
        // After that, it can only be set to Undefined or for updating pointers to a
        // forwarding address.
        rt::dcheck!(!!is_undefined(value.base) || HeapLayout::is_forwarded_pointer_to(self.target().base, value.base));
        self.target.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn unregister_token(&self) -> TaggedUnion<Union3<Symbol, JSReceiver, Undefined>> {
        self.unregister_token.load_2()
    }

    #[inline]
    pub unsafe fn set_unregister_token(
        &self,
        value: TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        // `unregister_token` is set once during initialization to a non-undefined
        // object. After that, it can only be set to Undefined or for updating
        // pointers to a forwarding address.
        rt::dcheck!(
            !!is_undefined(value.base) || HeapLayout::is_forwarded_pointer_to(self.unregister_token().base, value.base)
        );
        self.unregister_token.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn prev(&self) -> TaggedUnion<Union<Self, Undefined>> { self.prev.load_2() }

    #[inline]
    pub unsafe fn set_prev(&self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        self.prev.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn next(&self) -> TaggedUnion<Union<Self, Undefined>> { self.next.load_2() }

    #[inline]
    pub unsafe fn set_next(&self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        self.next.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn key_list_prev(&self) -> TaggedUnion<Union<Self, Undefined>> { self.key_list_prev.load_2() }

    #[inline]
    pub unsafe fn set_key_list_prev(&self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        self.key_list_prev.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn key_list_next(&self) -> TaggedUnion<Union<Self, Undefined>> { self.key_list_next.load_2() }

    #[inline]
    pub unsafe fn set_key_list_next(&self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        self.key_list_next.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    /// Provide relaxed load access to target field.
    #[inline]
    pub unsafe fn relaxed_target(&self) -> TaggedHeapObject {
        self.target.relaxed_load::<TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>().base
    }

    /// Provide relaxed load access to the unregister token field.
    #[inline]
    pub unsafe fn relaxed_unregister_token(&self) -> TaggedHeapObject {
        self.unregister_token.relaxed_load::<TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>().base
    }

    /// Nullify is called during GC and it modifies the pointers in WeakCell and
    /// JSFinalizationRegistry. Thus we need to tell the GC about the modified
    /// slots via the gc_notify_updated_slot function. The normal write barrier is
    /// not enough, since it's disabled before GC.
    #[inline]
    pub unsafe fn nullify_process_js_weak_refs_closure(
        &self,
        isolate: Ptr<Isolate>,
        gc_notify_updated_slot: ProcessJSWeakRefsClosure,
    ) {
        // This method is only ever called during GC atomic pause. It is safe to use
        // `SKIP_WRITE_BARRIER_FOR_GC` since any needed barriers will be handled by
        // `gc_notify_updated_slot`.
        // DCHECK(isolate->heap()->is_in_gc());
        // DCHECK(isolate->heap()->tracer()->is_in_atomic_pause());
        // Remove from the WeakCell from the "active_cells" list of its
        // JSFinalizationRegistry and insert it into the "cleared_cells" list. This is
        // only called for WeakCells which haven't been unregistered yet, so they will
        // be in the active_cells list. (The caller must guard against calling this
        // for unregistered WeakCells by checking that the target is not undefined.)
        // DCHECK(Object::can_be_held_weakly(target()));
        self.set_target(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let fr = cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
            self.finalization_registry(),
        );
        if is_weak_cell(self.prev().base) {
            // DCHECK_NE(fr->active_cells(), this);
            let prev_cell = cast::<Self, Union<Self, Undefined>, _, Tagged<Self>>(self.prev());
            prev_cell.set_next(self.next(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot.call(
                prev_cell.base,
                CompressedObjectSlot::from_tagged_impl(prev_cell.next.p().cast()),
                self.next().base,
            );
        } else {
            // DCHECK_EQ(fr->active_cells(), this);
            fr.set_active_cells(self.next(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot.call(
                fr.base,
                fr.raw_field(offset_of!(JSFinalizationRegistry, active_cells) as i32),
                self.next().base,
            );
        }
        if is_weak_cell(self.next().base) {
            let next_cell = cast::<Self, Union<Self, Undefined>, _, Tagged<Self>>(self.next());
            next_cell.set_prev(self.prev(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot.call(
                next_cell.base,
                CompressedObjectSlot::from_tagged_impl(next_cell.prev.p().cast()),
                self.prev().base,
            );
        }
        self.set_prev(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let cleared_head = <TaggedUnion<Union<Undefined, Self>>>::from_tagged_union(fr.cleared_cells());
        if is_weak_cell(cleared_head.base) {
            let cleared_head_cell = cast::<Self, Union<Undefined, Self>, _, Tagged<Self>>(cleared_head);
            cleared_head_cell.set_prev(
                TaggedUnion::from_tagged(Tagged::from_ptr(self.p())),
                WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
            );
            gc_notify_updated_slot.call(
                cleared_head_cell.base,
                CompressedObjectSlot::from_tagged_impl(cleared_head_cell.prev.p().cast()),
                TaggedHeapObject::from_heap_object(self.p().cast()),
            );
        }
        self.set_next(TaggedUnion::from_tagged_union(cleared_head), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
        gc_notify_updated_slot.call(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            CompressedObjectSlot::from_tagged_impl(self.next.p().cast()),
            self.next().base,
        );
        fr.set_cleared_cells(
            TaggedUnion::from_tagged(Tagged::from_ptr(self.p())),
            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
        );
        gc_notify_updated_slot.call(
            fr.base,
            fr.raw_field(offset_of!(JSFinalizationRegistry, cleared_cells) as i32),
            TaggedHeapObject::from_heap_object(self.p().cast()),
        );
    }

    #[inline]
    pub unsafe fn nullify_process_weak_cells_closure(
        &self,
        isolate: Ptr<Isolate>,
        gc_notify_updated_slot: ProcessWeakCellsClosure,
    ) {
        // This method is only ever called during GC atomic pause. It is safe to use
        // `SKIP_WRITE_BARRIER_FOR_GC` since any needed barriers will be handled by
        // `gc_notify_updated_slot`.
        // DCHECK(isolate->heap()->is_in_gc());
        // DCHECK(isolate->heap()->tracer()->is_in_atomic_pause());
        // Remove from the WeakCell from the "active_cells" list of its
        // JSFinalizationRegistry and insert it into the "cleared_cells" list. This is
        // only called for WeakCells which haven't been unregistered yet, so they will
        // be in the active_cells list. (The caller must guard against calling this
        // for unregistered WeakCells by checking that the target is not undefined.)
        // DCHECK(Object::can_be_held_weakly(target()));
        self.set_target(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let fr = cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
            self.finalization_registry(),
        );
        if is_weak_cell(self.prev().base) {
            // DCHECK_NE(fr->active_cells(), this);
            let prev_cell = cast::<Self, Union<Self, Undefined>, _, Tagged<Self>>(self.prev());
            prev_cell.set_next(self.next(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot.call(
                prev_cell.base,
                CompressedObjectSlot::from_tagged_impl(prev_cell.next.p().cast()),
                self.next().base,
            );
        } else {
            // DCHECK_EQ(fr->active_cells(), this);
            fr.set_active_cells(self.next(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot.call(
                fr.base,
                fr.raw_field(offset_of!(JSFinalizationRegistry, active_cells) as i32),
                self.next().base,
            );
        }
        if is_weak_cell(self.next().base) {
            let next_cell = cast::<Self, Union<Self, Undefined>, _, Tagged<Self>>(self.next());
            next_cell.set_prev(self.prev(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot.call(
                next_cell.base,
                CompressedObjectSlot::from_tagged_impl(next_cell.prev.p().cast()),
                self.prev().base,
            );
        }
        self.set_prev(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let cleared_head = <TaggedUnion<Union<Undefined, Self>>>::from_tagged_union(fr.cleared_cells());
        if is_weak_cell(cleared_head.base) {
            let cleared_head_cell = cast::<Self, Union<Undefined, Self>, _, Tagged<Self>>(cleared_head);
            cleared_head_cell.set_prev(
                TaggedUnion::from_tagged(Tagged::from_ptr(self.p())),
                WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
            );
            gc_notify_updated_slot.call(
                cleared_head_cell.base,
                CompressedObjectSlot::from_tagged_impl(cleared_head_cell.prev.p().cast()),
                TaggedHeapObject::from_heap_object(self.p().cast()),
            );
        }
        self.set_next(TaggedUnion::from_tagged_union(cleared_head), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
        gc_notify_updated_slot.call(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            CompressedObjectSlot::from_tagged_impl(self.next.p().cast()),
            self.next().base,
        );
        fr.set_cleared_cells(
            TaggedUnion::from_tagged(Tagged::from_ptr(self.p())),
            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
        );
        gc_notify_updated_slot.call(
            fr.base,
            fr.raw_field(offset_of!(JSFinalizationRegistry, cleared_cells) as i32),
            TaggedHeapObject::from_heap_object(self.p().cast()),
        );
    }

    #[inline]
    pub unsafe fn remove_from_finalization_registry_cells(&self, isolate: Ptr<Isolate>) {
        // Remove the WeakCell from the list it's in (either "active_cells" or
        // "cleared_cells" of its JSFinalizationRegistry).

        // It's important to set_target to undefined here. This guards that we won't
        // call Nullify (which assumes that the WeakCell is in active_cells).
        rt::dcheck!(
            is_undefined(self.target().base)
                || Object::can_be_held_weakly(TaggedObject::from_tagged_impl(self.target().base.base))
        );
        self.set_target(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let fr = cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
            self.finalization_registry(),
        );
        if eq_tagged_impl(fr.active_cells().base.base, self.p().cast()) {
            rt::dcheck!(is_undefined(self.prev().base));
            fr.set_active_cells(self.next(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if eq_tagged_impl(fr.cleared_cells().base.base, self.p().cast()) {
            rt::dcheck!(!is_weak_cell(self.prev().base));
            fr.set_cleared_cells(self.next(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            rt::dcheck!(is_weak_cell(self.prev().base));
            let prev_cell = cast::<Self, Union<Self, Undefined>, _, Tagged<Self>>(self.prev());
            prev_cell.set_next(self.next(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        if is_weak_cell(self.next().base) {
            let next_cell = cast::<Self, Union<Self, Undefined>, _, Tagged<Self>>(self.next());
            next_cell.set_prev(self.prev(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        self.set_prev(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.set_next(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSFinalizationRegistry {
    pub unsafe fn pop_cleared_cell(
        &self,
        isolate: Ptr<Isolate>,
        key_map_may_need_shrink: Ptr<bool>,
    ) -> Tagged<WeakCell> {
        let undefined = Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        let head = cast::<WeakCell, Union<WeakCell, Undefined>, _, Tagged<WeakCell>>(self.cleared_cells());
        // DCHECK(IsUndefined(head->prev()));
        let tail = <TaggedUnion<Union<Undefined, WeakCell>>>::from_tagged_union(head.next());
        head.set_next(TaggedUnion::from_tagged(undefined), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if is_weak_cell(tail.base) {
            cast::<WeakCell, Union<Undefined, WeakCell>, _, Tagged<WeakCell>>(tail)
                .set_prev(TaggedUnion::from_tagged(undefined), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        self.set_cleared_cells(TaggedUnion::from_tagged_union(tail), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // If the WeakCell has an unregister token, remove the cell from the
        // unregister token linked lists and and the unregister token from key_map.
        // This doesn't shrink key_map, which is done manually after the cleanup loop.
        if !is_undefined(head.unregister_token().base) {
            self.remove_cell_from_unregister_token_map(isolate, head);
            *key_map_may_need_shrink.m() = true;
        }
        head
    }

    pub unsafe fn shrink_key_map(isolate: Ptr<Isolate>, finalization_registry: DirectHandle<Self>) {
        if !is_undefined_object(finalization_registry.key_map()) {
            let mut key_map = handle::<_, Handle_2<SimpleNumberDictionary>>(
                cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(
                    finalization_registry.key_map(),
                ),
                isolate,
            );
            key_map = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::shrink(isolate, key_map);
            finalization_registry.set_key_map(
                TaggedObject::from_tagged_impl(key_map.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    /// Pop cleared cells and call their finalizers.
    /// https://tc39.es/ecma262/#sec-cleanup-finalization-registry
    pub unsafe fn cleanup_with_isolate(
        isolate: Ptr<Isolate>,
        finalization_registry: DirectHandle<Self>,
    ) -> Maybe<bool> {
        // 1. Assert: finalizationRegistry has [[Cells]] and [[CleanupCallback]]
        //    internal slots.
        // (By construction.)

        // 2. Let callback be finalizationRegistry.[[CleanupCallback]].
        let callback = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(finalization_registry.cleanup().base.base),
            isolate,
        );
        // 3. While finalizationRegistry.[[Cells]] contains a Record cell such that
        //    cell.[[WeakRefTarget]] is empty, an implementation may perform the
        //    following steps:
        let mut key_map_may_need_shrink = false;
        while finalization_registry.needs_cleanup() {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // a. Choose any such cell.
            // b. Remove cell from finalizationRegistry.[[Cells]].
            let weak_cell = <DirectHandle<WeakCell>>::with_object(
                finalization_registry.pop_cleared_cell(isolate, key_map_may_need_shrink.p()),
                isolate,
            );
            // c. Perform ? HostCallJobCallback(callback, undefined,
            //    « cell.[[HeldValue]] »).
            let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
                [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
                    weak_cell.holdings(),
                    isolate,
                ))];
            if Execution::call(
                isolate,
                callback,
                DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
                vector_of_2(args.p()).to_vector(),
            )
            .is_null()
            {
                if key_map_may_need_shrink {
                    Self::shrink_key_map(isolate, finalization_registry);
                }
                return nothing::<bool>();
            }
        }
        if key_map_may_need_shrink {
            Self::shrink_key_map(isolate, finalization_registry);
        }
        just(true)
    }

    pub unsafe fn remove_cell_from_unregister_token_map(&self, isolate: Ptr<Isolate>, weak_cell: Tagged<WeakCell>) {
        // DCHECK(!IsUndefined(weak_cell->unregister_token()));
        let undefined = Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value());
        // Remove weak_cell from the linked list of other WeakCells with the same
        // unregister token and remove its unregister token from key_map if necessary
        // without shrinking it. Since shrinking may allocate, it is performed by the
        // caller after looping, or on exception.
        if is_undefined(weak_cell.key_list_prev().base) {
            let key_map = cast::<SimpleNumberDictionary, Object, _, Tagged<SimpleNumberDictionary>>(self.key_map());
            let unregister_token = weak_cell.unregister_token().base;
            let key = Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(unregister_token.base))) as u32;
            let entry = key_map.find_entry::<Isolate, u32, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
            check!(entry.is_found(), c"entry.is_found()");
            if is_undefined(weak_cell.key_list_next().base) {
                // weak_cell is the only one associated with its key; remove the key
                // from the hash table.
                key_map.clear_entry::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }, { SimpleNumberDictionaryShape::HAS_DETAILS }, SimpleNumberDictionaryShape, (), 0, 0, 0>(entry);
                key_map.element_removed();
            } else {
                // weak_cell is the list head for its key; we need to change the value
                // of the key in the hash table.
                let next = cast::<WeakCell, Union<WeakCell, Undefined>, _, Tagged<WeakCell>>(weak_cell.key_list_next());
                // DCHECK_EQ(next->key_list_prev(), weak_cell);
                next.set_key_list_prev(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
                key_map.value_at_put::<{ HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(next.base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
        } else {
            // weak_cell is somewhere in the middle of its key list.
            let prev = cast::<WeakCell, Union<WeakCell, Undefined>, _, Tagged<WeakCell>>(weak_cell.key_list_prev());
            prev.set_key_list_next(weak_cell.key_list_next(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            if !is_undefined(weak_cell.key_list_next().base) {
                let next = cast::<WeakCell, Union<WeakCell, Undefined>, _, Tagged<WeakCell>>(weak_cell.key_list_next());
                next.set_key_list_prev(weak_cell.key_list_prev(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
        }
        // weak_cell is now removed from the unregister token map, so clear its
        // unregister token-related fields.
        weak_cell.set_unregister_token(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
        weak_cell.set_key_list_prev(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
        weak_cell.set_key_list_next(TaggedUnion::from_tagged(undefined), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }
}
