// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-weak-refs-inl.h, src/objects/js-weak-refs.cc, src/objects/js-weak-refs.h

use crate::include::v8_maybe::{Just_bool_148, Maybe_bool, Nothing_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69;
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_HeapObject, DirectHandle_JSFinalizationRegistry, DirectHandle_Object, DirectHandle_WeakCell,
    HandleScope, Handle_SimpleNumberDictionary, direct_handle_JSAny, handle_SimpleNumberDictionary,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::mark_compact::MarkCompactCollector_ProcessJSWeakRefs_Lambda;
use crate::src::heap::scavenger::ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_dd812;
use crate::src::objects::casting::{
    Cast_0ecc, Cast_WeakCell_38d4, Cast_WeakCell_Object_Tagged, Cast_WeakCell_a225, Cast_ecb3,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::dictionary::{Dictionary_ffec, SimpleNumberDictionary};
use crate::src::objects::hash_table::{HashTableBase, HashTable_ae69};
use crate::src::objects::heap_object::{HeapObject, IsWeakCell, op_eq_TaggedImpl_1_usize};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC, UPDATE_WRITE_BARRIER, WriteBarrierMode,
};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_142c, Tagged_HeapObject, Tagged_JSAny, Tagged_JSCallable, Tagged_JSFinalizationRegistry,
    Tagged_NativeContext, Tagged_Object, Tagged_Undefined, Tagged_Union_Undefined_WeakCell,
    Tagged_Union_WeakCell_Undefined, Tagged_WeakCell, Tagged_af7b,
};
use crate::src::objects::tagged_field::{
    TaggedMember_6f09, TaggedMember_JSAny, TaggedMember_JSCallable, TaggedMember_JSFinalizationRegistry,
    TaggedMember_NativeContext, TaggedMember_Object, TaggedMember_Union_WeakCell_Undefined, TaggedMember_fc43,
    internal_SmiBitFieldMember_Flags_1f3af,
};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

impl JSFinalizationRegistry {
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> Tagged_NativeContext { (*this).native_context_.load() }

    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged_NativeContext, mode: WriteBarrierMode) {
        TaggedMember_NativeContext::store(
            &raw mut (*this).native_context_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cleanup(this: *const Self) -> Tagged_JSCallable { (*this).cleanup_.load() }

    #[inline]
    pub unsafe fn set_cleanup(this: *mut Self, value: Tagged_JSCallable, mode: WriteBarrierMode) {
        TaggedMember_JSCallable::store(&raw mut (*this).cleanup_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn active_cells(this: *const Self) -> Tagged_Union_WeakCell_Undefined { (*this).active_cells_.load() }

    #[inline]
    pub unsafe fn set_active_cells(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::store(
            &raw mut (*this).active_cells_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cleared_cells(this: *const Self) -> Tagged_Union_WeakCell_Undefined { (*this).cleared_cells_.load() }

    #[inline]
    pub unsafe fn set_cleared_cells(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::store(
            &raw mut (*this).cleared_cells_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn key_map(this: *const Self) -> Tagged_Object { (*this).key_map_.load() }

    #[inline]
    pub unsafe fn set_key_map(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).key_map_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn next_dirty(this: *const Self) -> Tagged_142c { (*this).next_dirty_.load() }

    #[inline]
    pub unsafe fn set_next_dirty(this: *mut Self, value: Tagged_142c, mode: WriteBarrierMode) {
        TaggedMember_fc43::store(&raw mut (*this).next_dirty_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSFinalizationRegistry_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSFinalizationRegistry_Flags) {
        internal_SmiBitFieldMember_Flags_1f3af::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn scheduled_for_cleanup(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn set_scheduled_for_cleanup(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_0_1(value));
    }
}

impl JSWeakRef {
    #[inline]
    pub unsafe fn target(this: *const Self) -> Tagged_af7b { (*this).target_.load() }

    #[inline]
    pub unsafe fn set_target(this: *mut Self, value: Tagged_af7b, mode: WriteBarrierMode) {
        TaggedMember_6f09::store(&raw mut (*this).target_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl JSFinalizationRegistry {
    #[inline]
    pub unsafe fn RegisterWeakCellWithUnregisterToken(
        finalization_registry: DirectHandle_JSFinalizationRegistry,
        weak_cell: DirectHandle_WeakCell,
        isolate: *mut Isolate,
    ) {
        let mut key_map: Handle_SimpleNumberDictionary =
            if IsUndefined(Self::key_map(finalization_registry.op_arrow().op_arrow().op_arrow())) {
                HashTable_ae69::New_Isolate(isolate, 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY)
            } else {
                handle_SimpleNumberDictionary(
                    Cast_0ecc(
                        Self::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            };
        // Unregister tokens are held weakly as objects are often their own
        // unregister token. To avoid using an ephemeron map, the map for token
        // lookup is keyed on the token's identity hash instead of the token itself.
        let key = Object::GetOrCreateHash(
            Tagged_Object::new_TaggedImpl_1_usize(
                WeakCell::unregister_token(weak_cell.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            isolate,
        )
        .value() as u32;
        let entry =
            HashTable_ae69::FindEntry_Isolate(&raw mut (*key_map.op_arrow().op_arrow()).base.base, isolate, key);
        if entry.is_found() {
            let value = Dictionary_ffec::ValueAt(key_map.op_arrow().op_arrow() as *mut Dictionary_ffec, entry);
            let existing_weak_cell = Cast_WeakCell_Object_Tagged(value, SourceLocation::CurrentIfDebug());
            WeakCell::set_key_list_prev(
                existing_weak_cell.op_arrow(),
                Tagged_Union_WeakCell_Undefined::new_WeakCell(weak_cell.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            WeakCell::set_key_list_next(
                weak_cell.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_WeakCell_Undefined::new_WeakCell(existing_weak_cell),
                UPDATE_WRITE_BARRIER,
            );
        }
        key_map = SimpleNumberDictionary::Set(isolate, key_map, key, DirectHandle_Object::new_WeakCell(weak_cell));
        Self::set_key_map(
            finalization_registry.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(key_map.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn Unregister(
        finalization_registry: DirectHandle_JSFinalizationRegistry,
        unregister_token: DirectHandle_HeapObject,
        isolate: *mut Isolate,
    ) -> bool {
        // Iterate through the doubly linked list of WeakCells associated with the
        // key. Each WeakCell will be in the "active_cells" or "cleared_cells" list of
        // its FinalizationRegistry; remove it from there.
        Self::internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_92d9d(
            finalization_registry.op_arrow().op_arrow().op_arrow(),
            unregister_token.op_deref(),
            isolate,
            Self::kRemoveMatchedCellsFromRegistry,
            JSFinalizationRegistry_Unregister_Lambda { _empty: 0 },
            UPDATE_WRITE_BARRIER,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistry_Unregister_Lambda {
    pub _empty: u8,
}

impl JSFinalizationRegistry {
    #[inline]
    pub unsafe fn internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_17b02(
        this: *mut Self,
        unregister_token: Tagged_HeapObject,
        isolate: *mut Isolate,
        removal_mode: JSFinalizationRegistry_RemoveUnregisterTokenMode,
        gc_notify_updated_slot: MarkCompactCollector_ProcessJSWeakRefs_Lambda,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if IsUndefined(Self::key_map(this)) {
            return false;
        }
        let key_map = Cast_0ecc(Self::key_map(this), SourceLocation::CurrentIfDebug());
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(unregister_token.base));
        if IsUndefined(hash) {
            return false;
        }
        let key = Smi::ToInt(hash) as u32;
        let entry = HashTable_ae69::FindEntry_Isolate(&raw mut (*key_map.op_arrow()).base.base, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let mut value = Dictionary_ffec::ValueAt(key_map.op_arrow() as *mut Dictionary_ffec, entry);
        let mut was_present: bool = false;
        let undefined =
            Tagged_Undefined::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value());
        let mut new_key_list_head = Tagged_Union_Undefined_WeakCell::new_Undefined(undefined);
        let mut new_key_list_prev = Tagged_Union_Undefined_WeakCell::new_Undefined(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !IsUndefined(value) {
            let weak_cell = Cast_WeakCell_Object_Tagged(value, SourceLocation::CurrentIfDebug());
            Tagged_Object::op_assign(&raw mut value, WeakCell::key_list_next(weak_cell.op_arrow()).base.base);
            if WeakCell::unregister_token(weak_cell.op_arrow()).base.base.op_eq_1_usize(unregister_token.base) {
                // weak_cell has the same unregister token; remove it from the key list.
                match removal_mode {
                    Self::kRemoveMatchedCellsFromRegistry => {
                        WeakCell::RemoveFromFinalizationRegistryCells(weak_cell.op_arrow(), isolate);
                    }
                    Self::kKeepMatchedCellsInRegistry => {
                        // Do nothing.
                    }
                    _ => {}
                }
                // Clear unregister token-related fields.
                WeakCell::set_unregister_token(
                    weak_cell.op_arrow(),
                    Tagged_af7b::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Union_Undefined_WeakCell(new_key_list_prev),
                    write_barrier_mode,
                );
                MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                    &raw const gc_notify_updated_slot,
                    weak_cell.base,
                    CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                        &raw mut (*weak_cell.op_arrow()).key_list_prev_ as *const TaggedImpl_0_u32,
                    ),
                    new_key_list_prev.base,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                if IsUndefined_Tagged_HeapObject(new_key_list_prev.base) {
                    Tagged_Union_Undefined_WeakCell::op_assign_WeakCell(&raw mut new_key_list_head, weak_cell);
                } else {
                    let prev_cell = Cast_WeakCell_a225(new_key_list_prev, SourceLocation::CurrentIfDebug());
                    WeakCell::set_key_list_next(
                        prev_cell.op_arrow(),
                        Tagged_Union_WeakCell_Undefined::new_WeakCell(weak_cell),
                        write_barrier_mode,
                    );
                    MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                        &raw const gc_notify_updated_slot,
                        prev_cell.base,
                        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                            &raw mut (*prev_cell.op_arrow()).key_list_next_ as *const TaggedImpl_0_u32,
                        ),
                        weak_cell.base,
                    );
                }
                Tagged_Union_Undefined_WeakCell::op_assign_WeakCell(&raw mut new_key_list_prev, weak_cell);
            }
        }
        if IsUndefined_Tagged_HeapObject(new_key_list_head.base) {
            Dictionary_ffec::ClearEntry(key_map.op_arrow() as *mut Dictionary_ffec, entry);
            HashTableBase::ElementRemoved(&raw mut (*key_map.op_arrow()).base.base.base);
        } else {
            Dictionary_ffec::ValueAtPut(
                key_map.op_arrow() as *mut Dictionary_ffec,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(new_key_list_head.base.base),
                write_barrier_mode,
            );
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                key_map.base,
                Dictionary_ffec::RawFieldOfValueAt(key_map.op_arrow() as *mut Dictionary_ffec, entry),
                new_key_list_head.base,
            );
        }
        was_present
    }

    #[inline]
    pub unsafe fn internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_5c5b1(
        this: *mut Self,
        unregister_token: Tagged_HeapObject,
        isolate: *mut Isolate,
        removal_mode: JSFinalizationRegistry_RemoveUnregisterTokenMode,
        gc_notify_updated_slot: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if IsUndefined(Self::key_map(this)) {
            return false;
        }
        let key_map = Cast_0ecc(Self::key_map(this), SourceLocation::CurrentIfDebug());
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(unregister_token.base));
        if IsUndefined(hash) {
            return false;
        }
        let key = Smi::ToInt(hash) as u32;
        let entry = HashTable_ae69::FindEntry_Isolate(&raw mut (*key_map.op_arrow()).base.base, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let mut value = Dictionary_ffec::ValueAt(key_map.op_arrow() as *mut Dictionary_ffec, entry);
        let mut was_present: bool = false;
        let undefined =
            Tagged_Undefined::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value());
        let mut new_key_list_head = Tagged_Union_Undefined_WeakCell::new_Undefined(undefined);
        let mut new_key_list_prev = Tagged_Union_Undefined_WeakCell::new_Undefined(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !IsUndefined(value) {
            let weak_cell = Cast_WeakCell_Object_Tagged(value, SourceLocation::CurrentIfDebug());
            Tagged_Object::op_assign(&raw mut value, WeakCell::key_list_next(weak_cell.op_arrow()).base.base);
            if WeakCell::unregister_token(weak_cell.op_arrow()).base.base.op_eq_1_usize(unregister_token.base) {
                // weak_cell has the same unregister token; remove it from the key list.
                match removal_mode {
                    Self::kRemoveMatchedCellsFromRegistry => {
                        WeakCell::RemoveFromFinalizationRegistryCells(weak_cell.op_arrow(), isolate);
                    }
                    Self::kKeepMatchedCellsInRegistry => {
                        // Do nothing.
                    }
                    _ => {}
                }
                // Clear unregister token-related fields.
                WeakCell::set_unregister_token(
                    weak_cell.op_arrow(),
                    Tagged_af7b::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Union_Undefined_WeakCell(new_key_list_prev),
                    write_barrier_mode,
                );
                ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                    &raw const gc_notify_updated_slot,
                    weak_cell.base,
                    CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                        &raw mut (*weak_cell.op_arrow()).key_list_prev_ as *const TaggedImpl_0_u32,
                    ),
                    new_key_list_prev.base,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                if IsUndefined_Tagged_HeapObject(new_key_list_prev.base) {
                    Tagged_Union_Undefined_WeakCell::op_assign_WeakCell(&raw mut new_key_list_head, weak_cell);
                } else {
                    let prev_cell = Cast_WeakCell_a225(new_key_list_prev, SourceLocation::CurrentIfDebug());
                    WeakCell::set_key_list_next(
                        prev_cell.op_arrow(),
                        Tagged_Union_WeakCell_Undefined::new_WeakCell(weak_cell),
                        write_barrier_mode,
                    );
                    ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                        &raw const gc_notify_updated_slot,
                        prev_cell.base,
                        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                            &raw mut (*prev_cell.op_arrow()).key_list_next_ as *const TaggedImpl_0_u32,
                        ),
                        weak_cell.base,
                    );
                }
                Tagged_Union_Undefined_WeakCell::op_assign_WeakCell(&raw mut new_key_list_prev, weak_cell);
            }
        }
        if IsUndefined_Tagged_HeapObject(new_key_list_head.base) {
            Dictionary_ffec::ClearEntry(key_map.op_arrow() as *mut Dictionary_ffec, entry);
            HashTableBase::ElementRemoved(&raw mut (*key_map.op_arrow()).base.base.base);
        } else {
            Dictionary_ffec::ValueAtPut(
                key_map.op_arrow() as *mut Dictionary_ffec,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(new_key_list_head.base.base),
                write_barrier_mode,
            );
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                key_map.base,
                Dictionary_ffec::RawFieldOfValueAt(key_map.op_arrow() as *mut Dictionary_ffec, entry),
                new_key_list_head.base,
            );
        }
        was_present
    }

    #[inline]
    pub unsafe fn internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_92d9d(
        this: *mut Self,
        unregister_token: Tagged_HeapObject,
        isolate: *mut Isolate,
        removal_mode: JSFinalizationRegistry_RemoveUnregisterTokenMode,
        gc_notify_updated_slot: JSFinalizationRegistry_Unregister_Lambda,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if IsUndefined(Self::key_map(this)) {
            return false;
        }
        let key_map = Cast_0ecc(Self::key_map(this), SourceLocation::CurrentIfDebug());
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(unregister_token.base));
        if IsUndefined(hash) {
            return false;
        }
        let key = Smi::ToInt(hash) as u32;
        let entry = HashTable_ae69::FindEntry_Isolate(&raw mut (*key_map.op_arrow()).base.base, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let mut value = Dictionary_ffec::ValueAt(key_map.op_arrow() as *mut Dictionary_ffec, entry);
        let mut was_present: bool = false;
        let undefined =
            Tagged_Undefined::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value());
        let mut new_key_list_head = Tagged_Union_Undefined_WeakCell::new_Undefined(undefined);
        let mut new_key_list_prev = Tagged_Union_Undefined_WeakCell::new_Undefined(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !IsUndefined(value) {
            let weak_cell = Cast_WeakCell_Object_Tagged(value, SourceLocation::CurrentIfDebug());
            Tagged_Object::op_assign(&raw mut value, WeakCell::key_list_next(weak_cell.op_arrow()).base.base);
            if WeakCell::unregister_token(weak_cell.op_arrow()).base.base.op_eq_1_usize(unregister_token.base) {
                // weak_cell has the same unregister token; remove it from the key list.
                match removal_mode {
                    Self::kRemoveMatchedCellsFromRegistry => {
                        WeakCell::RemoveFromFinalizationRegistryCells(weak_cell.op_arrow(), isolate);
                    }
                    Self::kKeepMatchedCellsInRegistry => {
                        // Do nothing.
                    }
                    _ => {}
                }
                // Clear unregister token-related fields.
                WeakCell::set_unregister_token(
                    weak_cell.op_arrow(),
                    Tagged_af7b::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Union_Undefined_WeakCell(new_key_list_prev),
                    write_barrier_mode,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                if IsUndefined_Tagged_HeapObject(new_key_list_prev.base) {
                    Tagged_Union_Undefined_WeakCell::op_assign_WeakCell(&raw mut new_key_list_head, weak_cell);
                } else {
                    let prev_cell = Cast_WeakCell_a225(new_key_list_prev, SourceLocation::CurrentIfDebug());
                    WeakCell::set_key_list_next(
                        prev_cell.op_arrow(),
                        Tagged_Union_WeakCell_Undefined::new_WeakCell(weak_cell),
                        write_barrier_mode,
                    );
                }
                Tagged_Union_Undefined_WeakCell::op_assign_WeakCell(&raw mut new_key_list_prev, weak_cell);
            }
        }
        if IsUndefined_Tagged_HeapObject(new_key_list_head.base) {
            Dictionary_ffec::ClearEntry(key_map.op_arrow() as *mut Dictionary_ffec, entry);
            HashTableBase::ElementRemoved(&raw mut (*key_map.op_arrow()).base.base.base);
        } else {
            Dictionary_ffec::ValueAtPut(
                key_map.op_arrow() as *mut Dictionary_ffec,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(new_key_list_head.base.base),
                write_barrier_mode,
            );
        }
        was_present
    }

    #[inline]
    pub unsafe fn NeedsCleanup(this: *const Self) -> bool { IsWeakCell(Self::cleared_cells(this).base) }
}

impl WeakCell {
    #[inline]
    pub unsafe fn finalization_registry(this: *const Self) -> Tagged_JSFinalizationRegistry {
        (*this).finalization_registry_.load()
    }

    #[inline]
    pub unsafe fn holdings(this: *const Self) -> Tagged_JSAny { (*this).holdings_.load() }

    #[inline]
    pub unsafe fn target(this: *const Self) -> Tagged_af7b { (*this).target_.load() }

    #[inline]
    pub unsafe fn set_target(this: *mut Self, value: Tagged_af7b, mode: WriteBarrierMode) {
        TaggedMember_6f09::store(&raw mut (*this).target_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn unregister_token(this: *const Self) -> Tagged_af7b { (*this).unregister_token_.load() }

    #[inline]
    pub unsafe fn set_unregister_token(this: *mut Self, value: Tagged_af7b, mode: WriteBarrierMode) {
        TaggedMember_6f09::store(&raw mut (*this).unregister_token_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn prev(this: *const Self) -> Tagged_Union_WeakCell_Undefined { (*this).prev_.load() }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::store(&raw mut (*this).prev_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> Tagged_Union_WeakCell_Undefined { (*this).next_.load() }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::store(&raw mut (*this).next_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn key_list_prev(this: *const Self) -> Tagged_Union_WeakCell_Undefined { (*this).key_list_prev_.load() }

    #[inline]
    pub unsafe fn set_key_list_prev(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::store(
            &raw mut (*this).key_list_prev_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn key_list_next(this: *const Self) -> Tagged_Union_WeakCell_Undefined { (*this).key_list_next_.load() }

    #[inline]
    pub unsafe fn set_key_list_next(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::store(
            &raw mut (*this).key_list_next_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn relaxed_target(this: *const Self) -> Tagged_HeapObject {
        TaggedMember_6f09::Relaxed_Load(&raw const (*this).target_).base
    }

    #[inline]
    pub unsafe fn relaxed_unregister_token(this: *const Self) -> Tagged_HeapObject {
        TaggedMember_6f09::Relaxed_Load(&raw const (*this).unregister_token_).base
    }

    #[inline]
    pub unsafe fn internal_Nullify_Lambda_Isolate_ptr_Lambda_306_ee3e3(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: MarkCompactCollector_ProcessJSWeakRefs_Lambda,
    ) {
        Self::set_target(
            this,
            Tagged_af7b::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        let fr = Cast_ecb3(Self::finalization_registry(this), SourceLocation::CurrentIfDebug());
        if IsWeakCell(Self::prev(this).base) {
            let prev_cell = Cast_WeakCell_38d4(Self::prev(this), SourceLocation::CurrentIfDebug());
            Self::set_next(prev_cell.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                prev_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*prev_cell.op_arrow()).next_ as *const TaggedImpl_0_u32,
                ),
                Self::next(this).base,
            );
        } else {
            JSFinalizationRegistry::set_active_cells(fr.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                fr.base,
                HeapObject::RawField(
                    &raw const (*fr.op_arrow()).base.base.base,
                    offset_of!(JSFinalizationRegistry, active_cells_) as i32,
                ),
                Self::next(this).base,
            );
        }
        if IsWeakCell(Self::next(this).base) {
            let next_cell = Cast_WeakCell_38d4(Self::next(this), SourceLocation::CurrentIfDebug());
            Self::set_prev(next_cell.op_arrow(), Self::prev(this), SKIP_WRITE_BARRIER_FOR_GC);
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                next_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*next_cell.op_arrow()).prev_ as *const TaggedImpl_0_u32,
                ),
                Self::prev(this).base,
            );
        }
        Self::set_prev(
            this,
            Tagged_Union_WeakCell_Undefined::new_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            SKIP_WRITE_BARRIER,
        );
        let cleared_head = Tagged_Union_Undefined_WeakCell::new_Union_WeakCell_Undefined(
            JSFinalizationRegistry::cleared_cells(fr.op_arrow()),
        );
        if IsWeakCell(cleared_head.base) {
            let cleared_head_cell = Cast_WeakCell_a225(cleared_head, SourceLocation::CurrentIfDebug());
            Self::set_prev(
                cleared_head_cell.op_arrow(),
                Tagged_Union_WeakCell_Undefined::new_WeakCell(Tagged_WeakCell::new_WeakCell_ptr(this)),
                SKIP_WRITE_BARRIER_FOR_GC,
            );
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                cleared_head_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*cleared_head_cell.op_arrow()).prev_ as *const TaggedImpl_0_u32,
                ),
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            );
        }
        Self::set_next(
            this,
            Tagged_Union_WeakCell_Undefined::new_Union_Undefined_WeakCell(cleared_head),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
            &raw const gc_notify_updated_slot,
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(&raw mut (*this).next_ as *const TaggedImpl_0_u32),
            Self::next(this).base,
        );
        JSFinalizationRegistry::set_cleared_cells(
            fr.op_arrow(),
            Tagged_Union_WeakCell_Undefined::new_WeakCell(Tagged_WeakCell::new_WeakCell_ptr(this)),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
            &raw const gc_notify_updated_slot,
            fr.base,
            HeapObject::RawField(
                &raw const (*fr.op_arrow()).base.base.base,
                offset_of!(JSFinalizationRegistry, cleared_cells_) as i32,
            ),
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
        );
    }

    #[inline]
    pub unsafe fn internal_Nullify_Lambda_Isolate_ptr_Lambda_306_ac363(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
    ) {
        Self::set_target(
            this,
            Tagged_af7b::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        let fr = Cast_ecb3(Self::finalization_registry(this), SourceLocation::CurrentIfDebug());
        if IsWeakCell(Self::prev(this).base) {
            let prev_cell = Cast_WeakCell_38d4(Self::prev(this), SourceLocation::CurrentIfDebug());
            Self::set_next(prev_cell.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                prev_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*prev_cell.op_arrow()).next_ as *const TaggedImpl_0_u32,
                ),
                Self::next(this).base,
            );
        } else {
            JSFinalizationRegistry::set_active_cells(fr.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                fr.base,
                HeapObject::RawField(
                    &raw const (*fr.op_arrow()).base.base.base,
                    offset_of!(JSFinalizationRegistry, active_cells_) as i32,
                ),
                Self::next(this).base,
            );
        }
        if IsWeakCell(Self::next(this).base) {
            let next_cell = Cast_WeakCell_38d4(Self::next(this), SourceLocation::CurrentIfDebug());
            Self::set_prev(next_cell.op_arrow(), Self::prev(this), SKIP_WRITE_BARRIER_FOR_GC);
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                next_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*next_cell.op_arrow()).prev_ as *const TaggedImpl_0_u32,
                ),
                Self::prev(this).base,
            );
        }
        Self::set_prev(
            this,
            Tagged_Union_WeakCell_Undefined::new_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            SKIP_WRITE_BARRIER,
        );
        let cleared_head = Tagged_Union_Undefined_WeakCell::new_Union_WeakCell_Undefined(
            JSFinalizationRegistry::cleared_cells(fr.op_arrow()),
        );
        if IsWeakCell(cleared_head.base) {
            let cleared_head_cell = Cast_WeakCell_a225(cleared_head, SourceLocation::CurrentIfDebug());
            Self::set_prev(
                cleared_head_cell.op_arrow(),
                Tagged_Union_WeakCell_Undefined::new_WeakCell(Tagged_WeakCell::new_WeakCell_ptr(this)),
                SKIP_WRITE_BARRIER_FOR_GC,
            );
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                cleared_head_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*cleared_head_cell.op_arrow()).prev_ as *const TaggedImpl_0_u32,
                ),
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            );
        }
        Self::set_next(
            this,
            Tagged_Union_WeakCell_Undefined::new_Union_Undefined_WeakCell(cleared_head),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
            &raw const gc_notify_updated_slot,
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(&raw mut (*this).next_ as *const TaggedImpl_0_u32),
            Self::next(this).base,
        );
        JSFinalizationRegistry::set_cleared_cells(
            fr.op_arrow(),
            Tagged_Union_WeakCell_Undefined::new_WeakCell(Tagged_WeakCell::new_WeakCell_ptr(this)),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
            &raw const gc_notify_updated_slot,
            fr.base,
            HeapObject::RawField(
                &raw const (*fr.op_arrow()).base.base.base,
                offset_of!(JSFinalizationRegistry, cleared_cells_) as i32,
            ),
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
        );
    }

    #[inline]
    pub unsafe fn RemoveFromFinalizationRegistryCells(this: *mut Self, isolate: *mut Isolate) {
        Self::set_target(
            this,
            Tagged_af7b::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        let fr = Cast_ecb3(Self::finalization_registry(this), SourceLocation::CurrentIfDebug());
        if op_eq_TaggedImpl_1_usize(
            JSFinalizationRegistry::active_cells(fr.op_arrow()).base.base,
            this as *const HeapObject,
        ) {
            JSFinalizationRegistry::set_active_cells(fr.op_arrow(), Self::next(this), UPDATE_WRITE_BARRIER);
        } else if op_eq_TaggedImpl_1_usize(
            JSFinalizationRegistry::cleared_cells(fr.op_arrow()).base.base,
            this as *const HeapObject,
        ) {
            JSFinalizationRegistry::set_cleared_cells(fr.op_arrow(), Self::next(this), UPDATE_WRITE_BARRIER);
        } else {
            let prev_cell = Cast_WeakCell_38d4(Self::prev(this), SourceLocation::CurrentIfDebug());
            Self::set_next(prev_cell.op_arrow(), Self::next(this), UPDATE_WRITE_BARRIER);
        }
        if IsWeakCell(Self::next(this).base) {
            let next_cell = Cast_WeakCell_38d4(Self::next(this), SourceLocation::CurrentIfDebug());
            Self::set_prev(next_cell.op_arrow(), Self::prev(this), UPDATE_WRITE_BARRIER);
        }
        Self::set_prev(
            this,
            Tagged_Union_WeakCell_Undefined::new_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_next(
            this,
            Tagged_Union_WeakCell_Undefined::new_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSFinalizationRegistry {
    pub unsafe fn PopClearedCell(
        this: *mut Self,
        isolate: *mut Isolate,
        key_map_may_need_shrink: *mut bool,
    ) -> Tagged_WeakCell {
        let undefined =
            Tagged_Undefined::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value());
        let head = Cast_WeakCell_38d4(Self::cleared_cells(this), SourceLocation::CurrentIfDebug());
        let tail = Tagged_Union_Undefined_WeakCell::new_Union_WeakCell_Undefined(WeakCell::next(head.op_arrow()));
        WeakCell::set_next(
            head.op_arrow(),
            Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
            UPDATE_WRITE_BARRIER,
        );
        if IsWeakCell(tail.base) {
            WeakCell::set_prev(
                Cast_WeakCell_a225(tail, SourceLocation::CurrentIfDebug()).op_arrow(),
                Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_cleared_cells(
            this,
            Tagged_Union_WeakCell_Undefined::new_Union_Undefined_WeakCell(tail),
            UPDATE_WRITE_BARRIER,
        );
        // If the WeakCell has an unregister token, remove the cell from the
        // unregister token linked lists and and the unregister token from key_map.
        // This doesn't shrink key_map, which is done manually after the cleanup loop.
        if !IsUndefined_Tagged_HeapObject(WeakCell::unregister_token(head.op_arrow()).base) {
            Self::RemoveCellFromUnregisterTokenMap(this, isolate, head);
            *key_map_may_need_shrink = true;
        }
        head
    }

    pub unsafe fn ShrinkKeyMap(isolate: *mut Isolate, finalization_registry: DirectHandle_JSFinalizationRegistry) {
        if !IsUndefined(Self::key_map(finalization_registry.op_arrow().op_arrow().op_arrow())) {
            let mut key_map = handle_SimpleNumberDictionary(
                Cast_0ecc(
                    Self::key_map(finalization_registry.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            key_map = Dictionary_ffec::Shrink_Handle(isolate, key_map);
            Self::set_key_map(
                finalization_registry.op_arrow().op_arrow().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(key_map.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    // https://tc39.es/ecma262/#sec-cleanup-finalization-registry
    // static
    pub unsafe fn Cleanup(
        isolate: *mut Isolate,
        finalization_registry: DirectHandle_JSFinalizationRegistry,
    ) -> Maybe_bool {
        // 2. Let callback be finalizationRegistry.[[CleanupCallback]].
        let callback = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                Self::cleanup(finalization_registry.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            isolate,
        );
        // 3. While finalizationRegistry.[[Cells]] contains a Record cell such that
        //    cell.[[WeakRefTarget]] is empty, an implementation may perform the
        //    following steps:
        let mut key_map_may_need_shrink: bool = false;
        while Self::NeedsCleanup(finalization_registry.op_arrow().op_arrow().op_arrow()) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // a. Choose any such cell.
            // b. Remove cell from finalizationRegistry.[[Cells]].
            let weak_cell = DirectHandle_WeakCell::new(
                Self::PopClearedCell(
                    finalization_registry.op_arrow().op_arrow().op_arrow(),
                    isolate,
                    &raw mut key_map_may_need_shrink,
                ),
                isolate,
            );
            // c. Perform ? HostCallJobCallback(callback, undefined,
            //    « cell.[[HeldValue]] »).
            let mut args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_JSAny_DirectHandle_JSAny(
                direct_handle_JSAny(WeakCell::holdings(weak_cell.op_arrow().op_arrow().op_arrow()), isolate),
            )];
            if Execution::Call(
                isolate,
                callback,
                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .base
            .is_null()
            {
                if key_map_may_need_shrink {
                    Self::ShrinkKeyMap(isolate, finalization_registry);
                }
                return Nothing_bool();
            }
        }
        if key_map_may_need_shrink {
            Self::ShrinkKeyMap(isolate, finalization_registry);
        }
        Just_bool_148(true)
    }

    pub unsafe fn RemoveCellFromUnregisterTokenMap(this: *mut Self, isolate: *mut Isolate, weak_cell: Tagged_WeakCell) {
        let undefined =
            Tagged_Undefined::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value());
        // Remove weak_cell from the linked list of other WeakCells with the same
        // unregister token and remove its unregister token from key_map if necessary
        // without shrinking it. Since shrinking may allocate, it is performed by the
        // caller after looping, or on exception.
        if IsUndefined_Tagged_HeapObject(WeakCell::key_list_prev(weak_cell.op_arrow()).base) {
            let key_map = Cast_0ecc(Self::key_map(this), SourceLocation::CurrentIfDebug());
            let unregister_token = WeakCell::unregister_token(weak_cell.op_arrow()).base;
            let key = Smi::ToInt(Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(unregister_token.base))) as u32;
            let entry = HashTable_ae69::FindEntry_Isolate(&raw mut (*key_map.op_arrow()).base.base, isolate, key);
            rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
            if IsUndefined_Tagged_HeapObject(WeakCell::key_list_next(weak_cell.op_arrow()).base) {
                // weak_cell is the only one associated with its key; remove the key
                // from the hash table.
                Dictionary_ffec::ClearEntry(key_map.op_arrow() as *mut Dictionary_ffec, entry);
                HashTableBase::ElementRemoved(&raw mut (*key_map.op_arrow()).base.base.base);
            } else {
                // weak_cell is the list head for its key; we need to change the value
                // of the key in the hash table.
                let next =
                    Cast_WeakCell_38d4(WeakCell::key_list_next(weak_cell.op_arrow()), SourceLocation::CurrentIfDebug());
                WeakCell::set_key_list_prev(
                    next.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
                    SKIP_WRITE_BARRIER,
                );
                Dictionary_ffec::ValueAtPut(
                    key_map.op_arrow() as *mut Dictionary_ffec,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(next.base.base),
                    UPDATE_WRITE_BARRIER,
                );
            }
        } else {
            // weak_cell is somewhere in the middle of its key list.
            let prev =
                Cast_WeakCell_38d4(WeakCell::key_list_prev(weak_cell.op_arrow()), SourceLocation::CurrentIfDebug());
            WeakCell::set_key_list_next(
                prev.op_arrow(),
                WeakCell::key_list_next(weak_cell.op_arrow()),
                UPDATE_WRITE_BARRIER,
            );
            if !IsUndefined_Tagged_HeapObject(WeakCell::key_list_next(weak_cell.op_arrow()).base) {
                let next =
                    Cast_WeakCell_38d4(WeakCell::key_list_next(weak_cell.op_arrow()), SourceLocation::CurrentIfDebug());
                WeakCell::set_key_list_prev(
                    next.op_arrow(),
                    WeakCell::key_list_prev(weak_cell.op_arrow()),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        // weak_cell is now removed from the unregister token map, so clear its
        // unregister token-related fields.
        WeakCell::set_unregister_token(weak_cell.op_arrow(), Tagged_af7b::new_Undefined(undefined), SKIP_WRITE_BARRIER);
        WeakCell::set_key_list_prev(
            weak_cell.op_arrow(),
            Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
            SKIP_WRITE_BARRIER,
        );
        WeakCell::set_key_list_next(
            weak_cell.op_arrow(),
            Tagged_Union_WeakCell_Undefined::new_Undefined(undefined),
            SKIP_WRITE_BARRIER,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistry {
    pub base: JSObject,
    pub native_context_: TaggedMember_NativeContext,
    pub cleanup_: TaggedMember_JSCallable,
    pub active_cells_: TaggedMember_Union_WeakCell_Undefined,
    pub cleared_cells_: TaggedMember_Union_WeakCell_Undefined,
    pub key_map_: TaggedMember_Object,
    pub next_dirty_: TaggedMember_fc43,
    pub flags_: internal_SmiBitFieldMember_Flags_1f3af,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistry_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_dd812,
}

impl JSFinalizationRegistry_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_dd812::new(p1) } }
}

// RemoveUnregisterToken is called from both Unregister and during GC. Since
// it modifies slots in key_map and WeakCells and the normal write barrier is
// disabled during GC, we need to tell the GC about the modified slots via the
// gc_notify_updated_slot function.
pub type JSFinalizationRegistry_RemoveUnregisterTokenMode = u32;
impl JSFinalizationRegistry {
    pub const kRemoveMatchedCellsFromRegistry: JSFinalizationRegistry_RemoveUnregisterTokenMode = 0;
    pub const kKeepMatchedCellsInRegistry: JSFinalizationRegistry_RemoveUnregisterTokenMode = 1;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCell {
    pub base: HeapObject,
    pub finalization_registry_: TaggedMember_JSFinalizationRegistry,
    pub holdings_: TaggedMember_JSAny,
    pub target_: TaggedMember_6f09,
    pub unregister_token_: TaggedMember_6f09,
    pub prev_: TaggedMember_Union_WeakCell_Undefined,
    pub next_: TaggedMember_Union_WeakCell_Undefined,
    pub key_list_prev_: TaggedMember_Union_WeakCell_Undefined,
    pub key_list_next_: TaggedMember_Union_WeakCell_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRef {
    pub base: JSObject,
    pub target_: TaggedMember_6f09,
}
