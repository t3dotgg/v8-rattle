// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-weak-refs-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::{
    Cast_0ecc, Cast_WeakCell_38d4, Cast_WeakCell_Object_Tagged, Cast_WeakCell_a225, Cast_ecb3,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::dictionary::Dictionary_ffec;
use crate::src::objects::hash_table::{HashTableBase, HashTable_ae69};
use crate::src::objects::heap_object::{HeapObject, IsWeakCell};
use crate::src::objects::js_weak_refs::{
    JSFinalizationRegistry, JSFinalizationRegistry_RemoveUnregisterTokenMode, WeakCell,
};
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Undefined, Tagged_Union_Undefined_WeakCell,
    Tagged_Union_WeakCell_Undefined, Tagged_WeakCell, Tagged_af7b,
};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::objects::js_weak_refs_unittest::{
    JSWeakRefsTest_TestRemoveUnregisterToken_Test_TestBody_Lambda, NullifyWeakCell_Lambda,
};
use std::mem::offset_of;

impl JSFinalizationRegistry {
    #[inline]
    pub unsafe fn internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_a25ab(
        this: *mut Self,
        unregister_token: Tagged_HeapObject,
        isolate: *mut Isolate,
        removal_mode: JSFinalizationRegistry_RemoveUnregisterTokenMode,
        gc_notify_updated_slot: JSWeakRefsTest_TestRemoveUnregisterToken_Test_TestBody_Lambda,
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
}

impl WeakCell {
    #[inline]
    pub unsafe fn internal_Nullify_Lambda_Isolate_ptr_Lambda_306_76f06(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: NullifyWeakCell_Lambda,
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
            NullifyWeakCell_Lambda::call(
                &raw const gc_notify_updated_slot,
                prev_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*prev_cell.op_arrow()).next_ as *const TaggedImpl_0_u32,
                ),
                Tagged_Object::new_TaggedImpl_1_usize(Self::next(this).base.base),
            );
        } else {
            JSFinalizationRegistry::set_active_cells(fr.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            NullifyWeakCell_Lambda::call(
                &raw const gc_notify_updated_slot,
                fr.base,
                HeapObject::RawField(
                    &raw const (*fr.op_arrow()).base.base.base,
                    offset_of!(JSFinalizationRegistry, active_cells_) as i32,
                ),
                Tagged_Object::new_TaggedImpl_1_usize(Self::next(this).base.base),
            );
        }
        if IsWeakCell(Self::next(this).base) {
            let next_cell = Cast_WeakCell_38d4(Self::next(this), SourceLocation::CurrentIfDebug());
            Self::set_prev(next_cell.op_arrow(), Self::prev(this), SKIP_WRITE_BARRIER_FOR_GC);
            NullifyWeakCell_Lambda::call(
                &raw const gc_notify_updated_slot,
                next_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*next_cell.op_arrow()).prev_ as *const TaggedImpl_0_u32,
                ),
                Tagged_Object::new_TaggedImpl_1_usize(Self::prev(this).base.base),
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
        }
        Self::set_next(
            this,
            Tagged_Union_WeakCell_Undefined::new_Union_Undefined_WeakCell(cleared_head),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        NullifyWeakCell_Lambda::call(
            &raw const gc_notify_updated_slot,
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(&raw mut (*this).next_ as *const TaggedImpl_0_u32),
            Tagged_Object::new_TaggedImpl_1_usize(Self::next(this).base.base),
        );
        JSFinalizationRegistry::set_cleared_cells(
            fr.op_arrow(),
            Tagged_Union_WeakCell_Undefined::new_WeakCell(Tagged_WeakCell::new_WeakCell_ptr(this)),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
    }
}
