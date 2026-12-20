// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-weak-refs-inl.h, src/objects/js-weak-refs.cc, src/objects/js-weak-refs.h

use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::BitField_bool_0_1;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_T_256_260ef;
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_5390d,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::mark_compact::MarkCompactCollector_ProcessJSWeakRefs_Lambda;
use crate::src::heap::scavenger::ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::dictionary::{Dictionary, SimpleNumberDictionary, SimpleNumberDictionaryShape};
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_object::{HeapObject, IsWeakCell, op_eq_TaggedImpl_1_usize};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC, UPDATE_WRITE_BARRIER, WriteBarrierMode,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_142c, Tagged_HeapObject, Tagged_Object, Tagged_Union_Undefined_WeakCell, Tagged_Union_WeakCell_Undefined,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember_6f09, TaggedMember_JSAny, TaggedMember_JSCallable,
    TaggedMember_JSFinalizationRegistry, TaggedMember_NativeContext, TaggedMember_Object,
    TaggedMember_Union_WeakCell_Undefined, TaggedMember_fc43,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{JSAny, JSCallable, Union_Symbol_JSReceiver_Undefined, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

impl JSFinalizationRegistry {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
        (*this).native_context_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_native_context(
        this: *mut Self,
        value: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_NativeContext::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).native_context_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cleanup(this: *const Self) -> internal_Tagged_351e1<JSCallable, Tagged_HeapObject> {
        (*this).cleanup_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_cleanup(
        this: *mut Self,
        value: internal_Tagged_351e1<JSCallable, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSCallable::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).cleanup_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn active_cells(this: *const Self) -> Tagged_Union_WeakCell_Undefined {
        (*this).active_cells_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_active_cells(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).active_cells_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cleared_cells(this: *const Self) -> Tagged_Union_WeakCell_Undefined {
        (*this).cleared_cells_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_cleared_cells(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).cleared_cells_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn key_map(this: *const Self) -> Tagged_Object { (*this).key_map_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_key_map(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(
            &raw mut (*this).key_map_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn next_dirty(this: *const Self) -> Tagged_142c { (*this).next_dirty_.internal_load_const_f543d() }

    #[inline]
    pub unsafe fn set_next_dirty(this: *mut Self, value: Tagged_142c, mode: WriteBarrierMode) {
        TaggedMember_fc43::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).next_dirty_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSFinalizationRegistry_Flags {
        (*this).flags_.internal_load_const_0b24f()
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSFinalizationRegistry_Flags) {
        SmiBitFieldMember::<JSFinalizationRegistry_Flags>::internal_store_Flags_22792(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn scheduled_for_cleanup(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn set_scheduled_for_cleanup(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.internal_with_BitField_bool_0_1_bool_const_70_d5675(value));
    }
}

impl JSWeakRef {
    #[inline]
    pub unsafe fn target(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject> {
        (*this).target_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_target(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_6f09::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).target_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSFinalizationRegistry {
    #[inline]
    pub unsafe fn RegisterWeakCellWithUnregisterToken(
        finalization_registry: DirectHandle<Self>,
        weak_cell: DirectHandle<WeakCell>,
        isolate: *mut Isolate,
    ) {
        let mut key_map: Handle<SimpleNumberDictionary> = if IsUndefined(Self::key_map(
            finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__8284c(isolate, 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY)
        } else {
            internal_handle_T_Isolate_ptr_72_3c72b::<SimpleNumberDictionary>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
                    Self::key_map(finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
                WeakCell::unregister_token(weak_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            ),
            isolate,
        )
        .value() as u32;
        let entry = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::FindEntry::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            isolate,
            key,
        );
        if entry.is_found() {
            let value = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAt::<
                { SimpleNumberDictionary::kEntryValueIndex },
                { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                {
                    HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                },
            >(
                key_map.internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
            );
            let existing_weak_cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakCell>(
                value,
                SourceLocation::CurrentIfDebug(),
            );
            WeakCell::set_key_list_prev(
                existing_weak_cell.op_arrow(),
                Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<WeakCell>(
                    weak_cell.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            WeakCell::set_key_list_next(
                weak_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<WeakCell>(existing_weak_cell),
                UPDATE_WRITE_BARRIER,
            );
        }
        key_map = SimpleNumberDictionary::Set(
            isolate,
            key_map,
            key,
            DirectHandle::<Object>::new_T_669::<WeakCell>(weak_cell),
        );
        Self::set_key_map(
            finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(key_map.internal_op_deref_const_a21ff().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn Unregister(
        finalization_registry: DirectHandle<Self>,
        unregister_token: DirectHandle<HeapObject>,
        isolate: *mut Isolate,
    ) -> bool {
        // Iterate through the doubly linked list of WeakCells associated with the
        // key. Each WeakCell will be in the "active_cells" or "cleared_cells" list of
        // its FinalizationRegistry; remove it from there.
        Self::RemoveUnregisterToken::<JSFinalizationRegistry_Unregister_Lambda>(
            finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            unregister_token.internal_op_deref_const_e170f(),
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
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            Self::key_map(this),
            SourceLocation::CurrentIfDebug(),
        );
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(unregister_token.base));
        if IsUndefined(hash) {
            return false;
        }
        let key = Smi::ToInt(hash) as u32;
        let entry = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::FindEntry::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.op_arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            isolate,
            key,
        );
        if entry.is_not_found() {
            return false;
        }
        let mut value = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAt::<
            { SimpleNumberDictionary::kEntryValueIndex },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            entry,
        );
        let mut was_present = false;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
        );
        let mut new_key_list_head = Tagged_Union_Undefined_WeakCell::internal_new_T_674_418ab::<Undefined>(undefined);
        let mut new_key_list_prev = Tagged_Union_Undefined_WeakCell::internal_new_T_674_418ab::<Undefined>(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !IsUndefined(value) {
            let weak_cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakCell>(
                value,
                SourceLocation::CurrentIfDebug(),
            );
            Tagged_Object::op_assign(&raw mut value, WeakCell::key_list_next(weak_cell.op_arrow()).base.base);
            if WeakCell::unregister_token(weak_cell.op_arrow()).base.base.op_eq::<1>(unregister_token.base) {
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
                WeakCell::set_unregister_token(weak_cell.op_arrow(), internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_418ab::<Undefined>(undefined), SKIP_WRITE_BARRIER);
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_03053::<
                        internal_Union_e13b5<Undefined, WeakCell>,
                    >(new_key_list_prev),
                    write_barrier_mode,
                );
                MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                    &raw const gc_notify_updated_slot,
                    weak_cell.base,
                    CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                        &raw mut (*weak_cell.op_arrow()).key_list_prev_ as *const TaggedImpl<0, u32>,
                    ),
                    new_key_list_prev.base,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                if IsUndefined_Tagged_HeapObject(new_key_list_prev.base) {
                    Tagged_Union_Undefined_WeakCell::internal_op_assign_T_664_43cd3::<WeakCell>(
                        &raw mut new_key_list_head,
                        weak_cell,
                    );
                } else {
                    let prev_cell = internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<Undefined, WeakCell>,
                        WeakCell,
                    >(new_key_list_prev, SourceLocation::CurrentIfDebug());
                    WeakCell::set_key_list_next(
                        prev_cell.op_arrow(),
                        Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<WeakCell>(weak_cell),
                        write_barrier_mode,
                    );
                    MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                        &raw const gc_notify_updated_slot,
                        prev_cell.base,
                        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                            &raw mut (*prev_cell.op_arrow()).key_list_next_ as *const TaggedImpl<0, u32>,
                        ),
                        weak_cell.base,
                    );
                }
                Tagged_Union_Undefined_WeakCell::internal_op_assign_T_664_43cd3::<WeakCell>(
                    &raw mut new_key_list_prev,
                    weak_cell,
                );
            }
        }
        if IsUndefined_Tagged_HeapObject(new_key_list_head.base) {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_ClearEntry_InternalIndex_9d655(
                key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
            );
            HashTableBase::ElementRemoved(key_map.op_arrow() as *mut HashTableBase);
        } else {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAtPut::<
                { SimpleNumberDictionary::kEntryValueIndex },
                { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                {
                    HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                },
            >(
                key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(new_key_list_head.base.base),
                write_barrier_mode,
            );
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                key_map.base,
                Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::RawFieldOfValueAt::<
                    { SimpleNumberDictionary::kEntryValueIndex },
                    { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                    {
                        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                    },
                >(
                    key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, entry
                ),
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
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            Self::key_map(this),
            SourceLocation::CurrentIfDebug(),
        );
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(unregister_token.base));
        if IsUndefined(hash) {
            return false;
        }
        let key = Smi::ToInt(hash) as u32;
        let entry = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::FindEntry::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.op_arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            isolate,
            key,
        );
        if entry.is_not_found() {
            return false;
        }
        let mut value = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAt::<
            { SimpleNumberDictionary::kEntryValueIndex },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            entry,
        );
        let mut was_present = false;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
        );
        let mut new_key_list_head = Tagged_Union_Undefined_WeakCell::internal_new_T_674_418ab::<Undefined>(undefined);
        let mut new_key_list_prev = Tagged_Union_Undefined_WeakCell::internal_new_T_674_418ab::<Undefined>(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !IsUndefined(value) {
            let weak_cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakCell>(
                value,
                SourceLocation::CurrentIfDebug(),
            );
            Tagged_Object::op_assign(&raw mut value, WeakCell::key_list_next(weak_cell.op_arrow()).base.base);
            if WeakCell::unregister_token(weak_cell.op_arrow()).base.base.op_eq::<1>(unregister_token.base) {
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
                WeakCell::set_unregister_token(weak_cell.op_arrow(), internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_418ab::<Undefined>(undefined), SKIP_WRITE_BARRIER);
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_03053::<
                        internal_Union_e13b5<Undefined, WeakCell>,
                    >(new_key_list_prev),
                    write_barrier_mode,
                );
                ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                    &raw const gc_notify_updated_slot,
                    weak_cell.base,
                    CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                        &raw mut (*weak_cell.op_arrow()).key_list_prev_ as *const TaggedImpl<0, u32>,
                    ),
                    new_key_list_prev.base,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                if IsUndefined_Tagged_HeapObject(new_key_list_prev.base) {
                    Tagged_Union_Undefined_WeakCell::internal_op_assign_T_664_43cd3::<WeakCell>(
                        &raw mut new_key_list_head,
                        weak_cell,
                    );
                } else {
                    let prev_cell = internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<Undefined, WeakCell>,
                        WeakCell,
                    >(new_key_list_prev, SourceLocation::CurrentIfDebug());
                    WeakCell::set_key_list_next(
                        prev_cell.op_arrow(),
                        Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<WeakCell>(weak_cell),
                        write_barrier_mode,
                    );
                    ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                        &raw const gc_notify_updated_slot,
                        prev_cell.base,
                        CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                            &raw mut (*prev_cell.op_arrow()).key_list_next_ as *const TaggedImpl<0, u32>,
                        ),
                        weak_cell.base,
                    );
                }
                Tagged_Union_Undefined_WeakCell::internal_op_assign_T_664_43cd3::<WeakCell>(
                    &raw mut new_key_list_prev,
                    weak_cell,
                );
            }
        }
        if IsUndefined_Tagged_HeapObject(new_key_list_head.base) {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_ClearEntry_InternalIndex_9d655(
                key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
            );
            HashTableBase::ElementRemoved(key_map.op_arrow() as *mut HashTableBase);
        } else {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAtPut::<
                { SimpleNumberDictionary::kEntryValueIndex },
                { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                {
                    HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                },
            >(
                key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(new_key_list_head.base.base),
                write_barrier_mode,
            );
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                key_map.base,
                Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::RawFieldOfValueAt::<
                    { SimpleNumberDictionary::kEntryValueIndex },
                    { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                    {
                        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                    },
                >(
                    key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, entry
                ),
                new_key_list_head.base,
            );
        }
        was_present
    }

    #[inline]
    pub unsafe fn RemoveUnregisterToken<GCNotifyUpdatedSlotCallback: Copy>(
        this: *mut Self,
        unregister_token: Tagged_HeapObject,
        isolate: *mut Isolate,
        removal_mode: JSFinalizationRegistry_RemoveUnregisterTokenMode,
        gc_notify_updated_slot: GCNotifyUpdatedSlotCallback,
        write_barrier_mode: WriteBarrierMode,
    ) -> bool {
        // This method is called from both FinalizationRegistry#unregister and for
        // removing weakly-held dead unregister tokens. The latter is during GC so
        // this function cannot GC.
        if IsUndefined(Self::key_map(this)) {
            return false;
        }
        let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
            Self::key_map(this),
            SourceLocation::CurrentIfDebug(),
        );
        // If the token doesn't have a hash, it was not used as a key inside any hash
        // tables.
        let hash = Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(unregister_token.base));
        if IsUndefined(hash) {
            return false;
        }
        let key = Smi::ToInt(hash) as u32;
        let entry = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::FindEntry::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.op_arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            isolate,
            key,
        );
        if entry.is_not_found() {
            return false;
        }
        let mut value = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAt::<
            { SimpleNumberDictionary::kEntryValueIndex },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            entry,
        );
        let mut was_present = false;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
        );
        let mut new_key_list_head = Tagged_Union_Undefined_WeakCell::internal_new_T_674_418ab::<Undefined>(undefined);
        let mut new_key_list_prev = Tagged_Union_Undefined_WeakCell::internal_new_T_674_418ab::<Undefined>(undefined);
        // Compute a new key list that doesn't have unregister_token. Because
        // unregister tokens are held weakly, key_map is keyed using the tokens'
        // identity hashes, and identity hashes may collide.
        while !IsUndefined(value) {
            let weak_cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakCell>(
                value,
                SourceLocation::CurrentIfDebug(),
            );
            Tagged_Object::op_assign(&raw mut value, WeakCell::key_list_next(weak_cell.op_arrow()).base.base);
            if WeakCell::unregister_token(weak_cell.op_arrow()).base.base.op_eq::<1>(unregister_token.base) {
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
                WeakCell::set_unregister_token(weak_cell.op_arrow(), internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_418ab::<Undefined>(undefined), SKIP_WRITE_BARRIER);
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                was_present = true;
            } else {
                // weak_cell has a different unregister token with the same key (hash
                // collision); fix up the list.
                WeakCell::set_key_list_prev(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_03053::<
                        internal_Union_e13b5<Undefined, WeakCell>,
                    >(new_key_list_prev),
                    write_barrier_mode,
                );
                WeakCell::set_key_list_next(
                    weak_cell.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                if IsUndefined_Tagged_HeapObject(new_key_list_prev.base) {
                    Tagged_Union_Undefined_WeakCell::internal_op_assign_T_664_43cd3::<WeakCell>(
                        &raw mut new_key_list_head,
                        weak_cell,
                    );
                } else {
                    let prev_cell = internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<Undefined, WeakCell>,
                        WeakCell,
                    >(new_key_list_prev, SourceLocation::CurrentIfDebug());
                    WeakCell::set_key_list_next(
                        prev_cell.op_arrow(),
                        Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<WeakCell>(weak_cell),
                        write_barrier_mode,
                    );
                }
                Tagged_Union_Undefined_WeakCell::internal_op_assign_T_664_43cd3::<WeakCell>(
                    &raw mut new_key_list_prev,
                    weak_cell,
                );
            }
        }
        if IsUndefined_Tagged_HeapObject(new_key_list_head.base) {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_ClearEntry_InternalIndex_9d655(
                key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
            );
            HashTableBase::ElementRemoved(key_map.op_arrow() as *mut HashTableBase);
        } else {
            Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAtPut::<
                { SimpleNumberDictionary::kEntryValueIndex },
                { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                {
                    HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                },
            >(
                key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(new_key_list_head.base.base),
                write_barrier_mode,
            );
        }
        was_present
    }

    /// Returns true if the cleared_cells list is non-empty.
    #[inline]
    pub unsafe fn NeedsCleanup(this: *const Self) -> bool { IsWeakCell(Self::cleared_cells(this).base) }
}

impl WeakCell {
    #[inline]
    pub unsafe fn finalization_registry(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFinalizationRegistry, Tagged_HeapObject> {
        (*this).finalization_registry_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn holdings(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        (*this).holdings_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn target(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject> {
        (*this).target_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_target(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        // `target_` is set once during initialization to a non-undefined object.
        // After that, it can only be set to Undefined or for updating pointers to a
        // forwarding address.
        TaggedMember_6f09::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).target_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn unregister_token(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject> {
        (*this).unregister_token_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_unregister_token(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        // `unregister_token_` is set once during initialization to a non-undefined
        // object. After that, it can only be set to Undefined or for updating
        // pointers to a forwarding address.
        TaggedMember_6f09::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).unregister_token_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prev(this: *const Self) -> Tagged_Union_WeakCell_Undefined {
        (*this).prev_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).prev_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> Tagged_Union_WeakCell_Undefined {
        (*this).next_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).next_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn key_list_prev(this: *const Self) -> Tagged_Union_WeakCell_Undefined {
        (*this).key_list_prev_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_key_list_prev(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).key_list_prev_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn key_list_next(this: *const Self) -> Tagged_Union_WeakCell_Undefined {
        (*this).key_list_next_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_key_list_next(this: *mut Self, value: Tagged_Union_WeakCell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_WeakCell_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).key_list_next_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Provide relaxed load access to target field.
    #[inline]
    pub unsafe fn relaxed_target(this: *const Self) -> Tagged_HeapObject {
        TaggedMember_6f09::internal_Relaxed_Load_const_b762b(&raw const (*this).target_).base
    }

    /// Provide relaxed load access to the unregister token field.
    #[inline]
    pub unsafe fn relaxed_unregister_token(this: *const Self) -> Tagged_HeapObject {
        TaggedMember_6f09::internal_Relaxed_Load_const_b762b(&raw const (*this).unregister_token_).base
    }

    /// Nullify is called during GC and it modifies the pointers in WeakCell and
    /// JSFinalizationRegistry. Thus we need to tell the GC about the modified
    /// slots via the gc_notify_updated_slot function. The normal write barrier is
    /// not enough, since it's disabled before GC.
    #[inline]
    pub unsafe fn internal_Nullify_Lambda_Isolate_ptr_Lambda_306_ee3e3(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: MarkCompactCollector_ProcessJSWeakRefs_Lambda,
    ) {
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
            internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_75701::<
                Undefined,
            >(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        let fr = internal_Cast_T_SourceLocation_520_d1ea1::<JSFinalizationRegistry, JSFinalizationRegistry>(
            Self::finalization_registry(this),
            SourceLocation::CurrentIfDebug(),
        );
        if IsWeakCell(Self::prev(this).base) {
            let prev_cell = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Undefined>, Self>(
                Self::prev(this),
                SourceLocation::CurrentIfDebug(),
            );
            Self::set_next(prev_cell.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                prev_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*prev_cell.op_arrow()).next_ as *const TaggedImpl<0, u32>,
                ),
                Self::next(this).base,
            );
        } else {
            JSFinalizationRegistry::set_active_cells(fr.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                fr.base,
                HeapObject::RawField(
                    fr.op_arrow() as *const HeapObject,
                    offset_of!(JSFinalizationRegistry, active_cells_) as i32,
                ),
                Self::next(this).base,
            );
        }
        if IsWeakCell(Self::next(this).base) {
            let next_cell = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Undefined>, Self>(
                Self::next(this),
                SourceLocation::CurrentIfDebug(),
            );
            Self::set_prev(next_cell.op_arrow(), Self::prev(this), SKIP_WRITE_BARRIER_FOR_GC);
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                next_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*next_cell.op_arrow()).prev_ as *const TaggedImpl<0, u32>,
                ),
                Self::prev(this).base,
            );
        }
        Self::set_prev(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_75701::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            SKIP_WRITE_BARRIER,
        );
        let cleared_head = Tagged_Union_Undefined_WeakCell::internal_new_T_674_03053::<
            internal_Union_e13b5<Self, Undefined>,
        >(JSFinalizationRegistry::cleared_cells(fr.op_arrow()));
        if IsWeakCell(cleared_head.base) {
            let cleared_head_cell = internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<Undefined, Self>,
                Self,
            >(cleared_head, SourceLocation::CurrentIfDebug());
            Self::set_prev(
                cleared_head_cell.op_arrow(),
                Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Self>(internal_Tagged_c3d49::<
                    Self,
                    Tagged_HeapObject,
                >::new_T(this)),
                SKIP_WRITE_BARRIER_FOR_GC,
            );
            MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
                &raw const gc_notify_updated_slot,
                cleared_head_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*cleared_head_cell.op_arrow()).prev_ as *const TaggedImpl<0, u32>,
                ),
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            );
        }
        Self::set_next(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_03053::<internal_Union_e13b5<Undefined, Self>>(
                cleared_head,
            ),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
            &raw const gc_notify_updated_slot,
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(&raw mut (*this).next_ as *const TaggedImpl<0, u32>),
            Self::next(this).base,
        );
        JSFinalizationRegistry::set_cleared_cells(
            fr.op_arrow(),
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Self>(internal_Tagged_c3d49::<
                Self,
                Tagged_HeapObject,
            >::new_T(this)),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(
            &raw const gc_notify_updated_slot,
            fr.base,
            HeapObject::RawField(
                fr.op_arrow() as *const HeapObject,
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
            internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_75701::<
                Undefined,
            >(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        let fr = internal_Cast_T_SourceLocation_520_d1ea1::<JSFinalizationRegistry, JSFinalizationRegistry>(
            Self::finalization_registry(this),
            SourceLocation::CurrentIfDebug(),
        );
        if IsWeakCell(Self::prev(this).base) {
            let prev_cell = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Undefined>, Self>(
                Self::prev(this),
                SourceLocation::CurrentIfDebug(),
            );
            Self::set_next(prev_cell.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                prev_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*prev_cell.op_arrow()).next_ as *const TaggedImpl<0, u32>,
                ),
                Self::next(this).base,
            );
        } else {
            JSFinalizationRegistry::set_active_cells(fr.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                fr.base,
                HeapObject::RawField(
                    fr.op_arrow() as *const HeapObject,
                    offset_of!(JSFinalizationRegistry, active_cells_) as i32,
                ),
                Self::next(this).base,
            );
        }
        if IsWeakCell(Self::next(this).base) {
            let next_cell = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Undefined>, Self>(
                Self::next(this),
                SourceLocation::CurrentIfDebug(),
            );
            Self::set_prev(next_cell.op_arrow(), Self::prev(this), SKIP_WRITE_BARRIER_FOR_GC);
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                next_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*next_cell.op_arrow()).prev_ as *const TaggedImpl<0, u32>,
                ),
                Self::prev(this).base,
            );
        }
        Self::set_prev(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_75701::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            SKIP_WRITE_BARRIER,
        );
        let cleared_head = Tagged_Union_Undefined_WeakCell::internal_new_T_674_03053::<
            internal_Union_e13b5<Self, Undefined>,
        >(JSFinalizationRegistry::cleared_cells(fr.op_arrow()));
        if IsWeakCell(cleared_head.base) {
            let cleared_head_cell = internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<Undefined, Self>,
                Self,
            >(cleared_head, SourceLocation::CurrentIfDebug());
            Self::set_prev(
                cleared_head_cell.op_arrow(),
                Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Self>(internal_Tagged_c3d49::<
                    Self,
                    Tagged_HeapObject,
                >::new_T(this)),
                SKIP_WRITE_BARRIER_FOR_GC,
            );
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
                &raw const gc_notify_updated_slot,
                cleared_head_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*cleared_head_cell.op_arrow()).prev_ as *const TaggedImpl<0, u32>,
                ),
                Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            );
        }
        Self::set_next(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_03053::<internal_Union_e13b5<Undefined, Self>>(
                cleared_head,
            ),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
            &raw const gc_notify_updated_slot,
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(&raw mut (*this).next_ as *const TaggedImpl<0, u32>),
            Self::next(this).base,
        );
        JSFinalizationRegistry::set_cleared_cells(
            fr.op_arrow(),
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Self>(internal_Tagged_c3d49::<
                Self,
                Tagged_HeapObject,
            >::new_T(this)),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(
            &raw const gc_notify_updated_slot,
            fr.base,
            HeapObject::RawField(
                fr.op_arrow() as *const HeapObject,
                offset_of!(JSFinalizationRegistry, cleared_cells_) as i32,
            ),
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
        );
    }

    #[inline]
    pub unsafe fn RemoveFromFinalizationRegistryCells(this: *mut Self, isolate: *mut Isolate) {
        // Remove the WeakCell from the list it's in (either "active_cells" or
        // "cleared_cells" of its JSFinalizationRegistry).

        // It's important to set_target to undefined here. This guards that we won't
        // call Nullify (which assumes that the WeakCell is in active_cells).
        Self::set_target(
            this,
            internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_75701::<
                Undefined,
            >(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        let fr = internal_Cast_T_SourceLocation_520_d1ea1::<JSFinalizationRegistry, JSFinalizationRegistry>(
            Self::finalization_registry(this),
            SourceLocation::CurrentIfDebug(),
        );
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
            let prev_cell = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Undefined>, Self>(
                Self::prev(this),
                SourceLocation::CurrentIfDebug(),
            );
            Self::set_next(prev_cell.op_arrow(), Self::next(this), UPDATE_WRITE_BARRIER);
        }
        if IsWeakCell(Self::next(this).base) {
            let next_cell = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Undefined>, Self>(
                Self::next(this),
                SourceLocation::CurrentIfDebug(),
            );
            Self::set_prev(next_cell.op_arrow(), Self::prev(this), UPDATE_WRITE_BARRIER);
        }
        Self::set_prev(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_75701::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_next(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_75701::<Undefined>(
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
    ) -> internal_Tagged_c3d49<WeakCell, Tagged_HeapObject> {
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
        );
        let head = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
            Self::cleared_cells(this),
            SourceLocation::CurrentIfDebug(),
        );
        let tail = Tagged_Union_Undefined_WeakCell::internal_new_T_674_03053::<internal_Union_e13b5<WeakCell, Undefined>>(
            WeakCell::next(head.op_arrow()),
        );
        WeakCell::set_next(
            head.op_arrow(),
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
            UPDATE_WRITE_BARRIER,
        );
        if IsWeakCell(tail.base) {
            WeakCell::set_prev(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Undefined, WeakCell>, WeakCell>(
                    tail,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_cleared_cells(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_03053::<internal_Union_e13b5<Undefined, WeakCell>>(
                tail,
            ),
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

    pub unsafe fn ShrinkKeyMap(isolate: *mut Isolate, finalization_registry: DirectHandle<Self>) {
        if !IsUndefined(Self::key_map(finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
            let mut key_map = internal_handle_T_Isolate_ptr_72_3c72b::<SimpleNumberDictionary>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
                    Self::key_map(finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            key_map = Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::Shrink_Handle_Handle_SimpleNumberDictionary(isolate, key_map);
            Self::set_key_map(
                finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(key_map.internal_op_deref_const_a21ff().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    /// Pop cleared cells and call their finalizers.
    /// https://tc39.es/ecma262/#sec-cleanup-finalization-registry
    /// static
    pub unsafe fn Cleanup(isolate: *mut Isolate, finalization_registry: DirectHandle<Self>) -> Maybe<bool> {
        // 1. Assert: finalizationRegistry has [[Cells]] and [[CleanupCallback]]
        //    internal slots.
        // (By construction.)

        // 2. Let callback be finalizationRegistry.[[CleanupCallback]].
        let callback = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                Self::cleanup(finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            ),
            isolate,
        );
        // 3. While finalizationRegistry.[[Cells]] contains a Record cell such that
        //    cell.[[WeakRefTarget]] is empty, an implementation may perform the
        //    following steps:
        let mut key_map_may_need_shrink = false;
        while Self::NeedsCleanup(finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            // a. Choose any such cell.
            // b. Remove cell from finalizationRegistry.[[Cells]].
            let weak_cell = DirectHandle::<WeakCell>::internal_new_T_Isolate_ptr_439a9(
                Self::PopClearedCell(
                    finalization_registry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    &raw mut key_map_may_need_shrink,
                ),
                isolate,
            );
            // c. Perform ? HostCallJobCallback(callback, undefined,
            //    « cell.[[HeldValue]] »).
            let mut args: [DirectHandle<Object>; 1] =
                [DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                    WeakCell::holdings(weak_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ))];
            if Execution::Call(
                isolate,
                callback,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .base
            .is_null()
            {
                if key_map_may_need_shrink {
                    Self::ShrinkKeyMap(isolate, finalization_registry);
                }
                return v8_Nothing_135_9b137();
            }
        }
        if key_map_may_need_shrink {
            Self::ShrinkKeyMap(isolate, finalization_registry);
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn RemoveCellFromUnregisterTokenMap(
        this: *mut Self,
        isolate: *mut Isolate,
        weak_cell: internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>,
    ) {
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
        );
        // Remove weak_cell from the linked list of other WeakCells with the same
        // unregister token and remove its unregister token from key_map if necessary
        // without shrinking it. Since shrinking may allocate, it is performed by the
        // caller after looping, or on exception.
        if IsUndefined_Tagged_HeapObject(WeakCell::key_list_prev(weak_cell.op_arrow()).base) {
            let key_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SimpleNumberDictionary>(
                Self::key_map(this),
                SourceLocation::CurrentIfDebug(),
            );
            let unregister_token = WeakCell::unregister_token(weak_cell.op_arrow()).base;
            let key = Smi::ToInt(Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(unregister_token.base))) as u32;
            let entry = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::FindEntry::<
                { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                {
                    HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                },
            >(
                key_map.op_arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                isolate,
                key,
            );
            rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
            if IsUndefined_Tagged_HeapObject(WeakCell::key_list_next(weak_cell.op_arrow()).base) {
                // weak_cell is the only one associated with its key; remove the key
                // from the hash table.
                Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_ClearEntry_InternalIndex_9d655(key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, entry);
                HashTableBase::ElementRemoved(key_map.op_arrow() as *mut HashTableBase);
            } else {
                // weak_cell is the list head for its key; we need to change the value
                // of the key in the hash table.
                let next =
                    internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
                        WeakCell::key_list_next(weak_cell.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                WeakCell::set_key_list_prev(
                    next.op_arrow(),
                    Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
                    SKIP_WRITE_BARRIER,
                );
                Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAtPut::<
                    { SimpleNumberDictionary::kEntryValueIndex },
                    { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                    {
                        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                    },
                >(
                    key_map.op_arrow() as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(next.base.base),
                    UPDATE_WRITE_BARRIER,
                );
            }
        } else {
            // weak_cell is somewhere in the middle of its key list.
            let prev = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
                WeakCell::key_list_prev(weak_cell.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            WeakCell::set_key_list_next(
                prev.op_arrow(),
                WeakCell::key_list_next(weak_cell.op_arrow()),
                UPDATE_WRITE_BARRIER,
            );
            if !IsUndefined_Tagged_HeapObject(WeakCell::key_list_next(weak_cell.op_arrow()).base) {
                let next =
                    internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<WeakCell, Undefined>, WeakCell>(
                        WeakCell::key_list_next(weak_cell.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                WeakCell::set_key_list_prev(
                    next.op_arrow(),
                    WeakCell::key_list_prev(weak_cell.op_arrow()),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        // weak_cell is now removed from the unregister token map, so clear its
        // unregister token-related fields.
        WeakCell::set_unregister_token(
            weak_cell.op_arrow(),
            internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_418ab::<
                Undefined,
            >(undefined),
            SKIP_WRITE_BARRIER,
        );
        WeakCell::set_key_list_prev(
            weak_cell.op_arrow(),
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
            SKIP_WRITE_BARRIER,
        );
        WeakCell::set_key_list_next(
            weak_cell.op_arrow(),
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Undefined>(undefined),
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
    pub flags_: SmiBitFieldMember<JSFinalizationRegistry_Flags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistry_Flags {
    pub base: BitFieldGroup<JSFinalizationRegistry_Flags, u32>,
}

impl JSFinalizationRegistry_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

/// RemoveUnregisterToken is called from both Unregister and during GC. Since
/// it modifies slots in key_map and WeakCells and the normal write barrier is
/// disabled during GC, we need to tell the GC about the modified slots via the
/// gc_notify_updated_slot function.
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
