// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/prototype-info-inl.h, src/objects/prototype-info.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, allocation_type, kAcquireLoad, kReleaseStore};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Map, DirectHandle_PrototypeInfo, handle_WeakArrayList};
use crate::src::heap::factory::Factory;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_1020e;
use crate::src::objects::casting::{Cast_Map_Map_Tagged, Cast_WeakArrayList_7436};
use crate::src::objects::fixed_array::{TaggedArrayBase_WeakArrayList_c721, WeakArrayList};
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::kClearedWeakValue;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    MakeWeak_Map, Tagged_0862, Tagged_Context, Tagged_HeapObject, Tagged_Map, Tagged_MaybeObject, Tagged_Smi,
    Tagged_Union_Smi_FixedArray_Undefined, Tagged_Union_Smi_LoadHandler, Tagged_Union_Smi_WeakArrayList,
    Tagged_Union_WeakArrayList_Undefined, Tagged_WeakArrayList, Tagged_faf3,
};
use crate::src::objects::tagged_field::{
    TaggedMember_3116, TaggedMember_3610, TaggedMember_Smi, TaggedMember_Union_Smi_FixedArray_Undefined,
    TaggedMember_Union_Smi_LoadHandler, TaggedMember_Union_Smi_WeakArrayList,
    TaggedMember_Union_WeakArrayList_Undefined, internal_SmiBitFieldMember_Flags_4070a,
};

impl PrototypeInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).prototype_info_map());
        TaggedMember_3610::ctor_Undefined(
            &raw mut (*this).module_namespace_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Smi_WeakArrayList::ctor(&raw mut (*this).prototype_users_, Smi::zero());
        TaggedMember_Union_Smi_FixedArray_Undefined::ctor_Undefined(
            &raw mut (*this).prototype_chain_enum_cache_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Smi::ctor(&raw mut (*this).registry_slot_, Smi::FromInt(Self::UNREGISTERED));
        internal_SmiBitFieldMember_Flags_4070a::ctor(&raw mut (*this).bit_field_, PrototypeInfo_Flags::new());
        TaggedMember_Union_WeakArrayList_Undefined::ctor_Undefined(
            &raw mut (*this).derived_maps_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_3116::ctor_Undefined(
            &raw mut (*this).prototype_shared_closure_info_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        rt::construct_array(
            &raw mut (*this).cached_handler_ as *mut TaggedMember_Union_Smi_LoadHandler,
            2usize,
            |e_1| *e_1 = TaggedMember_Union_Smi_LoadHandler::new(),
        );
        for i in 0..Self::kCachedHandlerCount as i32 {
            TaggedMember_Union_Smi_LoadHandler::store_no_write_barrier(
                (&raw mut (*this).cached_handler_ as *mut TaggedMember_Union_Smi_LoadHandler).offset(i as isize),
                Tagged_Union_Smi_LoadHandler::new_Smi(Smi::zero()),
            );
        }
    }

    #[inline]
    pub unsafe fn module_namespace(this: *const Self) -> Tagged_0862 { (*this).module_namespace_.load() }

    #[inline]
    pub unsafe fn set_module_namespace(this: *mut Self, value: Tagged_0862, mode: WriteBarrierMode) {
        TaggedMember_3610::store(&raw mut (*this).module_namespace_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn prototype_users(this: *const Self) -> Tagged_Union_Smi_WeakArrayList {
        (*this).prototype_users_.load()
    }

    #[inline]
    pub unsafe fn set_prototype_users(this: *mut Self, value: Tagged_Union_Smi_WeakArrayList, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_WeakArrayList::store(
            &raw mut (*this).prototype_users_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_chain_enum_cache(this: *const Self) -> Tagged_Union_Smi_FixedArray_Undefined {
        (*this).prototype_chain_enum_cache_.load()
    }

    #[inline]
    pub unsafe fn set_prototype_chain_enum_cache(
        this: *mut Self,
        value: Tagged_Union_Smi_FixedArray_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_FixedArray_Undefined::store(
            &raw mut (*this).prototype_chain_enum_cache_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn registry_slot(this: *const Self) -> i32 { (*this).registry_slot_.load().value() }

    #[inline]
    pub unsafe fn set_registry_slot(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).registry_slot_,
            &raw mut (*this).base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> PrototypeInfo_Flags { (*this).bit_field_.load() }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: PrototypeInfo_Flags) {
        internal_SmiBitFieldMember_Flags_4070a::store(&raw mut (*this).bit_field_, value);
    }

    #[inline]
    pub unsafe fn derived_maps(this: *const Self) -> Tagged_Union_WeakArrayList_Undefined {
        (*this).derived_maps_.load()
    }

    #[inline]
    pub unsafe fn derived_maps_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged_Union_WeakArrayList_Undefined {
        TaggedMember_Union_WeakArrayList_Undefined::Acquire_Load(&raw const (*this).derived_maps_)
    }

    #[inline]
    pub unsafe fn set_derived_maps(
        this: *mut Self,
        value: Tagged_Union_WeakArrayList_Undefined,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_WeakArrayList_Undefined::Release_Store(
            &raw mut (*this).derived_maps_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info(this: *const Self) -> Tagged_faf3 {
        (*this).prototype_shared_closure_info_.load()
    }

    #[inline]
    pub unsafe fn set_prototype_shared_closure_info(this: *mut Self, value: Tagged_faf3, mode: WriteBarrierMode) {
        TaggedMember_3116::store(
            &raw mut (*this).prototype_shared_closure_info_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cached_handler(this: *const Self, index: i32) -> Tagged_Union_Smi_LoadHandler {
        (*(&raw const (*this).cached_handler_ as *const TaggedMember_Union_Smi_LoadHandler).offset(index as isize))
            .load()
    }

    #[inline]
    pub unsafe fn set_cached_handler(
        this: *mut Self,
        index: i32,
        value: Tagged_Union_Smi_LoadHandler,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_LoadHandler::store(
            (&raw mut (*this).cached_handler_ as *mut TaggedMember_Union_Smi_LoadHandler).offset(index as isize),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ObjectCreateMap_Tagged_Context(
        this: *mut Self,
        accessing_context: Tagged_Context,
    ) -> Tagged_MaybeObject {
        let derived = Self::derived_maps(this);
        if IsUndefined_Tagged_HeapObject(derived.base) {
            return Tagged_MaybeObject::new();
        }
        // Index 0 is the map for object create
        let derived_list = Cast_WeakArrayList_7436(derived, SourceLocation::CurrentIfDebug());
        let el = WeakArrayList::Get(derived_list.op_arrow(), 0);
        el
    }

    #[inline]
    pub unsafe fn ObjectCreateMap(this: *mut Self, tag: AcquireLoadTag) -> Tagged_MaybeObject {
        let derived = Self::derived_maps_AcquireLoadTag(this, tag);
        if IsUndefined_Tagged_HeapObject(derived.base) {
            return Tagged_MaybeObject::new();
        }
        // Index 0 is the map for object create. Note: concurrent callers must check
        // that the returned map belongs to the accessing native context.
        let derived_list = Cast_WeakArrayList_7436(derived, SourceLocation::CurrentIfDebug());
        let el = TaggedArrayBase_WeakArrayList_c721::get_AcquireLoadTag(
            derived_list.op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
            0,
            kAcquireLoad,
        );
        el
    }

    #[inline]
    pub unsafe fn ClearObjectCreateMap(this: *mut Self) {
        let derived = Self::derived_maps(this);
        if IsUndefined_Tagged_HeapObject(derived.base) {
            return;
        }
        let derived_list = Cast_WeakArrayList_7436(derived, SourceLocation::CurrentIfDebug());
        TaggedArrayBase_WeakArrayList_c721::set_ReleaseStoreTag(
            derived_list.op_arrow() as *mut TaggedArrayBase_WeakArrayList_c721,
            0,
            Tagged_MaybeObject::new_ClearedWeakValue(kClearedWeakValue),
            kReleaseStore,
            TaggedArrayBase_WeakArrayList_c721::kDefaultMode,
        );
    }

    // static
    #[inline]
    pub unsafe fn SetObjectCreateMap(info: DirectHandle_PrototypeInfo, map: DirectHandle_Map, isolate: *mut Isolate) {
        if IsUndefined_Tagged_HeapObject(Self::derived_maps(info.op_arrow().op_arrow().op_arrow()).base) {
            let derived: Tagged_WeakArrayList =
                Factory::NewWeakArrayList(Isolate::factory(isolate), 1, allocation_type::kYoung).op_deref();
            WeakArrayList::Set_Tagged_MaybeObject(
                derived.op_arrow(),
                0,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(map.op_deref())),
                UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_length(derived.op_arrow(), 1);
            Self::set_derived_maps(
                info.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_WeakArrayList_Undefined::new_WeakArrayList(derived),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            let derived = Cast_WeakArrayList_7436(
                Self::derived_maps(info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            TaggedArrayBase_WeakArrayList_c721::set_ReleaseStoreTag(
                derived.op_arrow() as *mut TaggedArrayBase_WeakArrayList_c721,
                0,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(map.op_deref())),
                kReleaseStore,
                TaggedArrayBase_WeakArrayList_c721::kDefaultMode,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDerivedMap(this: *mut Self, from: DirectHandle_Map) -> Tagged_MaybeObject {
        if IsUndefined_Tagged_HeapObject(Self::derived_maps(this).base) {
            return Tagged_MaybeObject::new();
        }
        let derived = Cast_WeakArrayList_7436(Self::derived_maps(this), SourceLocation::CurrentIfDebug());
        let derived_length = *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(derived.op_arrow()));
        // Index 0 is the map for object create
        for i in 1..derived_length {
            let el = WeakArrayList::Get(derived.op_arrow(), i);
            let mut map_obj = Tagged_Map::new();
            if el.base.GetHeapObjectIfWeak(&raw mut map_obj as *mut Tagged_HeapObject) {
                let to = Cast_Map_Map_Tagged(map_obj, SourceLocation::CurrentIfDebug());
                if Map::GetConstructor(to.op_arrow())
                    .base
                    .op_eq_1_usize(Map::GetConstructor(from.op_arrow().op_arrow().op_arrow()).base)
                    && Map::instance_type(to.op_arrow()) == Map::instance_type(from.op_arrow().op_arrow().op_arrow())
                {
                    return el;
                }
            }
        }
        Tagged_MaybeObject::new()
    }

    // static
    #[inline]
    pub unsafe fn AddDerivedMap(info: DirectHandle_PrototypeInfo, to: DirectHandle_Map, isolate: *mut Isolate) {
        if IsUndefined_Tagged_HeapObject(Self::derived_maps(info.op_arrow().op_arrow().op_arrow()).base) {
            // Index 0 is the map for object create
            let derived: Tagged_WeakArrayList =
                Factory::NewWeakArrayList(Isolate::factory(isolate), 2, allocation_type::kYoung).op_deref();
            // GetConstructMap assumes a weak pointer.
            WeakArrayList::Set_Tagged_MaybeObject(
                derived.op_arrow(),
                0,
                Tagged_MaybeObject::new_ClearedWeakValue(kClearedWeakValue),
                UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::Set_Tagged_MaybeObject(
                derived.op_arrow(),
                1,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(to.op_deref())),
                UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_length(derived.op_arrow(), 2);
            Self::set_derived_maps(
                info.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_WeakArrayList_Undefined::new_WeakArrayList(derived),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let derived = handle_WeakArrayList(
            Cast_WeakArrayList_7436(
                Self::derived_maps(info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let derived_length =
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(derived.op_arrow().op_arrow()));
        // Index 0 is the map for object create
        let mut i: u32 = 1;
        while i < derived_length {
            let el = WeakArrayList::Get(derived.op_arrow().op_arrow(), i);
            if el.base.IsCleared() {
                WeakArrayList::Set_Tagged_MaybeObject(
                    derived.op_arrow().op_arrow(),
                    i,
                    Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(to.op_deref())),
                    UPDATE_WRITE_BARRIER,
                );
                return;
            }
            i = i.wrapping_add(1);
        }
        let bigger = WeakArrayList::EnsureSpace(isolate, derived, i.wrapping_add(1), allocation_type::kYoung);
        WeakArrayList::Set_Tagged_MaybeObject(
            bigger.op_arrow().op_arrow(),
            i,
            Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(to.op_deref())),
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(bigger.op_arrow().op_arrow(), i.wrapping_add(1));
        if bigger.op_deref().base.base.op_ne_1_usize(derived.op_deref().base.base) {
            Self::set_derived_maps(
                info.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_WeakArrayList_Undefined::new_WeakArrayList(bigger.op_deref()),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn set_should_be_fast_map(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_0_1(value));
    }

    #[inline]
    pub unsafe fn should_be_fast_map(this: *const Self) -> bool { Self::bit_field(this).base.get_BitField_bool_0_1() }
}

impl PrototypeUsers {
    // TODO(375937549): Convert index to uint32_t.
    #[inline]
    pub unsafe fn MarkSlotEmpty(array: Tagged_WeakArrayList, index: i32) {
        // Chain the empty slots into a linked list (each empty slot contains the
        // index of the next empty slot).
        WeakArrayList::Set(array.op_arrow(), index as u32, Self::empty_slot_index(array));
        Self::set_empty_slot_index(array, index);
    }

    #[inline]
    pub unsafe fn empty_slot_index(array: Tagged_WeakArrayList) -> Tagged_Smi {
        WeakArrayList::Get(array.op_arrow(), Self::kEmptySlotIndex as u32).base.ToSmi()
    }

    #[inline]
    pub unsafe fn set_empty_slot_index(array: Tagged_WeakArrayList, index: i32) {
        WeakArrayList::Set(array.op_arrow(), Self::kEmptySlotIndex as u32, Smi::FromInt(index));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfo {
    pub base: Struct,
    pub module_namespace_: TaggedMember_3610,
    pub prototype_users_: TaggedMember_Union_Smi_WeakArrayList,
    pub prototype_chain_enum_cache_: TaggedMember_Union_Smi_FixedArray_Undefined,
    pub registry_slot_: TaggedMember_Smi,
    pub bit_field_: internal_SmiBitFieldMember_Flags_4070a,
    pub derived_maps_: TaggedMember_Union_WeakArrayList_Undefined,
    pub prototype_shared_closure_info_: TaggedMember_3116,
    pub cached_handler_: [TaggedMember_Union_Smi_LoadHandler; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_1020e,
}

impl PrototypeInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_1020e::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_1020e::new() } }
}

// Cached most commonly used load-non-existent handlers.
pub type PrototypeInfo_CachedHandlerIndex = u32;
impl PrototypeInfo {
    pub const kLoadNonExistentHandlerDefault: PrototypeInfo_CachedHandlerIndex = 0;
    pub const kLoadNonExistentHandlerWithLookupOnReceiver: PrototypeInfo_CachedHandlerIndex = 1;
    pub const kCachedHandlerCount: PrototypeInfo_CachedHandlerIndex = 2;

    pub const UNREGISTERED: i32 = -1;
}

// A growing array with an additional API for marking slots "empty". When adding
// new elements, we reuse the empty slots instead of growing the array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeUsers {
    pub base: WeakArrayList,
}

impl PrototypeUsers {
    pub const kEmptySlotIndex: i32 = 0;

    pub const kFirstIndex: i32 = 1;

    pub const kNoEmptySlotsMarker: i32 = 0;
}
