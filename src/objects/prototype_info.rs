// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/prototype-info-inl.h, src/objects/prototype-info.h

use crate::include::v8_source_location::SourceLocation;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::BitField_bool_0_1;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, allocation_type, kAcquireLoad, kReleaseStore};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{TaggedArrayBase_WeakArrayList_c721, WeakArrayList, kDefaultMode};
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::kClearedWeakValue;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    MakeWeak, Tagged_0862, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
    Tagged_Union_Smi_LoadHandler, Tagged_Union_Smi_WeakArrayList, Tagged_Union_WeakArrayList_Undefined, Tagged_faf3,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember_3116, TaggedMember_3610, TaggedMember_Smi,
    TaggedMember_Union_Smi_FixedArray_Undefined, TaggedMember_Union_Smi_LoadHandler,
    TaggedMember_Union_Smi_WeakArrayList, TaggedMember_Union_WeakArrayList_Undefined,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{Union_Smi_FixedArray_Undefined, internal_Union_e13b5};

impl PrototypeInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).prototype_info_map());
        TaggedMember_3610::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).module_namespace_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Smi_WeakArrayList::internal_ctor_Tagged_Smi_111e7(
            &raw mut (*this).prototype_users_,
            Smi::zero(),
        );
        TaggedMember_Union_Smi_FixedArray_Undefined::internal_ctor_T_77_4f343::<Undefined>(
            &raw mut (*this).prototype_chain_enum_cache_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).registry_slot_,
            Smi::FromInt(Self::UNREGISTERED),
        );
        SmiBitFieldMember::<PrototypeInfo_Flags>::internal_ctor_Flags_ea355(
            &raw mut (*this).bit_field_,
            PrototypeInfo_Flags::new(),
        );
        TaggedMember_Union_WeakArrayList_Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).derived_maps_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_3116::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).prototype_shared_closure_info_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        rt::construct_array(
            &raw mut (*this).cached_handler_ as *mut TaggedMember_Union_Smi_LoadHandler,
            rt::len(&raw const (*this).cached_handler_),
            |e_1| *e_1 = TaggedMember_Union_Smi_LoadHandler::new(),
        );
        for i in 0..Self::kCachedHandlerCount as i32 {
            TaggedMember_Union_Smi_LoadHandler::internal_store_no_write_barrier_T_9cb09(
                (&raw mut (*this).cached_handler_ as *mut TaggedMember_Union_Smi_LoadHandler).offset(i as isize),
                Tagged_Union_Smi_LoadHandler::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            );
        }
    }

    /// Accessors
    #[inline]
    pub unsafe fn module_namespace(this: *const Self) -> Tagged_0862 {
        (*this).module_namespace_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_module_namespace(this: *mut Self, value: Tagged_0862, mode: WriteBarrierMode) {
        TaggedMember_3610::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).module_namespace_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_users(this: *const Self) -> Tagged_Union_Smi_WeakArrayList {
        (*this).prototype_users_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_prototype_users(this: *mut Self, value: Tagged_Union_Smi_WeakArrayList, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_WeakArrayList::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).prototype_users_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_chain_enum_cache(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_Smi_FixedArray_Undefined, Tagged_Object> {
        (*this).prototype_chain_enum_cache_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_prototype_chain_enum_cache(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_FixedArray_Undefined, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_FixedArray_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).prototype_chain_enum_cache_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn registry_slot(this: *const Self) -> i32 { (*this).registry_slot_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_registry_slot(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).registry_slot_,
            &raw mut (*this).base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> PrototypeInfo_Flags { (*this).bit_field_.internal_load_const_13465() }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: PrototypeInfo_Flags) {
        SmiBitFieldMember::<PrototypeInfo_Flags>::internal_store_Flags_9887d(&raw mut (*this).bit_field_, value);
    }

    /// For caching derived maps for Object.create, Reflect.construct and proxies.
    #[inline]
    pub unsafe fn derived_maps(this: *const Self) -> Tagged_Union_WeakArrayList_Undefined {
        (*this).derived_maps_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn derived_maps_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged_Union_WeakArrayList_Undefined {
        TaggedMember_Union_WeakArrayList_Undefined::internal_Acquire_Load_const_f16c1(&raw const (*this).derived_maps_)
    }

    #[inline]
    pub unsafe fn set_derived_maps(
        this: *mut Self,
        value: Tagged_Union_WeakArrayList_Undefined,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_WeakArrayList_Undefined::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_3a5b3(
            &raw mut (*this).derived_maps_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info(this: *const Self) -> Tagged_faf3 {
        (*this).prototype_shared_closure_info_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_prototype_shared_closure_info(this: *mut Self, value: Tagged_faf3, mode: WriteBarrierMode) {
        TaggedMember_3116::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).prototype_shared_closure_info_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cached_handler(this: *const Self, index: i32) -> Tagged_Union_Smi_LoadHandler {
        (*(&raw const (*this).cached_handler_ as *const TaggedMember_Union_Smi_LoadHandler).offset(index as isize))
            .internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_cached_handler(
        this: *mut Self,
        index: i32,
        value: Tagged_Union_Smi_LoadHandler,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_LoadHandler::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            (&raw mut (*this).cached_handler_ as *mut TaggedMember_Union_Smi_LoadHandler).offset(index as isize),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ObjectCreateMap_Tagged_Context(
        this: *mut Self,
        accessing_context: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    ) -> Tagged_MaybeObject {
        let derived = Self::derived_maps(this);
        if IsUndefined_Tagged_HeapObject(derived.base) {
            return Tagged_MaybeObject::internal_new_50c0a();
        }
        // Index 0 is the map for object create
        let derived_list = internal_Cast_T_SourceLocation_520_31341::<
            internal_Union_e13b5<WeakArrayList, Undefined>,
            WeakArrayList,
        >(derived, SourceLocation::CurrentIfDebug());
        let el = WeakArrayList::Get(derived_list.op_arrow(), 0);
        el
    }

    /// Concurrent reader for background compilation. Because a JSGlobalProxy may
    /// navigate concurrently on the main thread and reuse this PrototypeInfo in a
    /// new native context, the caller must verify that the returned map belongs to
    /// the expected native context.
    #[inline]
    pub unsafe fn ObjectCreateMap(this: *mut Self, tag: AcquireLoadTag) -> Tagged_MaybeObject {
        let derived = Self::derived_maps_AcquireLoadTag(this, tag);
        if IsUndefined_Tagged_HeapObject(derived.base) {
            return Tagged_MaybeObject::internal_new_50c0a();
        }
        // Index 0 is the map for object create. Note: concurrent callers must check
        // that the returned map belongs to the accessing native context.
        let derived_list = internal_Cast_T_SourceLocation_520_31341::<
            internal_Union_e13b5<WeakArrayList, Undefined>,
            WeakArrayList,
        >(derived, SourceLocation::CurrentIfDebug());
        let el = TaggedArrayBase_WeakArrayList_c721::internal_get_u32_AcquireLoadTag_const_aef16(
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
        let derived_list = internal_Cast_T_SourceLocation_520_31341::<
            internal_Union_e13b5<WeakArrayList, Undefined>,
            WeakArrayList,
        >(derived, SourceLocation::CurrentIfDebug());
        TaggedArrayBase_WeakArrayList_c721::internal_set_u32_Tagged_MaybeObject_ReleaseStoreTag_WriteBar_2cc52(
            derived_list.op_arrow() as *mut TaggedArrayBase_WeakArrayList_c721,
            0,
            Tagged_MaybeObject::new_Tagged_ClearedWeakValue(kClearedWeakValue),
            kReleaseStore,
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn SetObjectCreateMap(info: DirectHandle<Self>, map: DirectHandle<Map>, isolate: *mut Isolate) {
        if IsUndefined_Tagged_HeapObject(
            Self::derived_maps(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let derived = Factory::NewWeakArrayList(Isolate::factory(isolate), 1, allocation_type::kYoung)
                .internal_op_deref_const_6bcd5();
            WeakArrayList::Set_Tagged_MaybeObject(
                derived.op_arrow(),
                0,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    map.internal_op_deref_const_6bcd5(),
                )),
                UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_length(derived.op_arrow(), 1);
            Self::set_derived_maps(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_WeakArrayList_Undefined::internal_new_T_674_418ab::<WeakArrayList>(derived),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            let derived = internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<WeakArrayList, Undefined>,
                WeakArrayList,
            >(
                Self::derived_maps(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            TaggedArrayBase_WeakArrayList_c721::internal_set_u32_Tagged_MaybeObject_ReleaseStoreTag_WriteBar_2cc52(
                derived.op_arrow() as *mut TaggedArrayBase_WeakArrayList_c721,
                0,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    map.internal_op_deref_const_6bcd5(),
                )),
                kReleaseStore,
                kDefaultMode,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDerivedMap(this: *mut Self, from: DirectHandle<Map>) -> Tagged_MaybeObject {
        if IsUndefined_Tagged_HeapObject(Self::derived_maps(this).base) {
            return Tagged_MaybeObject::internal_new_50c0a();
        }
        let derived = internal_Cast_T_SourceLocation_520_31341::<
            internal_Union_e13b5<WeakArrayList, Undefined>,
            WeakArrayList,
        >(Self::derived_maps(this), SourceLocation::CurrentIfDebug());
        let derived_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(derived.op_arrow()));
        // Index 0 is the map for object create
        for i in 1..derived_length {
            let el = WeakArrayList::Get(derived.op_arrow(), i);
            let mut map_obj = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
            if el.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut map_obj as *mut Tagged_HeapObject,
            ) {
                let to =
                    internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(map_obj, SourceLocation::CurrentIfDebug());
                if Map::GetConstructor(to.op_arrow())
                    .base
                    .op_eq::<1>(Map::GetConstructor(from.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base)
                    && Map::instance_type(to.op_arrow())
                        == Map::instance_type(from.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                {
                    return el;
                }
            }
        }
        Tagged_MaybeObject::internal_new_50c0a()
    }

    #[inline]
    pub unsafe fn AddDerivedMap(info: DirectHandle<Self>, to: DirectHandle<Map>, isolate: *mut Isolate) {
        if IsUndefined_Tagged_HeapObject(
            Self::derived_maps(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            // Index 0 is the map for object create
            let derived = Factory::NewWeakArrayList(Isolate::factory(isolate), 2, allocation_type::kYoung)
                .internal_op_deref_const_6bcd5();
            // GetConstructMap assumes a weak pointer.
            WeakArrayList::Set_Tagged_MaybeObject(
                derived.op_arrow(),
                0,
                Tagged_MaybeObject::new_Tagged_ClearedWeakValue(kClearedWeakValue),
                UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::Set_Tagged_MaybeObject(
                derived.op_arrow(),
                1,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    to.internal_op_deref_const_6bcd5(),
                )),
                UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_length(derived.op_arrow(), 2);
            Self::set_derived_maps(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_WeakArrayList_Undefined::internal_new_T_674_418ab::<WeakArrayList>(derived),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let derived = internal_handle_T_Isolate_ptr_72_3c72b::<WeakArrayList>(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<WeakArrayList, Undefined>, WeakArrayList>(
                Self::derived_maps(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let derived_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            derived.internal_op_arrow_const_e867b().op_arrow(),
        ));
        // Index 0 is the map for object create
        let mut i: u32 = 1;
        while i < derived_length {
            let el = WeakArrayList::Get(derived.internal_op_arrow_const_e867b().op_arrow(), i);
            if el.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                WeakArrayList::Set_Tagged_MaybeObject(
                    derived.internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                        to.internal_op_deref_const_6bcd5(),
                    )),
                    UPDATE_WRITE_BARRIER,
                );
                return;
            }
            i = i.wrapping_add(1);
        }
        let bigger = WeakArrayList::EnsureSpace(isolate, derived, i.wrapping_add(1), allocation_type::kYoung);
        WeakArrayList::Set_Tagged_MaybeObject(
            bigger.internal_op_arrow_const_e867b().op_arrow(),
            i,
            Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(to.internal_op_deref_const_6bcd5())),
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(bigger.internal_op_arrow_const_e867b().op_arrow(), i.wrapping_add(1));
        if bigger
            .internal_op_deref_const_a21ff()
            .base
            .base
            .op_ne::<1>(derived.internal_op_deref_const_a21ff().base.base)
        {
            Self::set_derived_maps(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_WeakArrayList_Undefined::internal_new_T_674_418ab::<WeakArrayList>(
                    bigger.internal_op_deref_const_a21ff(),
                ),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn set_should_be_fast_map(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this).base.internal_with_BitField_bool_0_1_bool_const_70_29dce(value),
        );
    }

    #[inline]
    pub unsafe fn should_be_fast_map(this: *const Self) -> bool {
        Self::bit_field(this).base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }
}

impl PrototypeUsers {
    /// TODO(375937549): Convert index to uint32_t.
    #[inline]
    pub unsafe fn MarkSlotEmpty(array: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>, index: i32) {
        // Chain the empty slots into a linked list (each empty slot contains the
        // index of the next empty slot).
        WeakArrayList::Set(array.op_arrow(), index as u32, Self::empty_slot_index(array));
        Self::set_empty_slot_index(array, index);
    }

    #[inline]
    pub unsafe fn empty_slot_index(array: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>) -> Tagged_Smi {
        WeakArrayList::Get(array.op_arrow(), Self::kEmptySlotIndex as u32).base.ToSmi()
    }

    #[inline]
    pub unsafe fn set_empty_slot_index(array: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>, index: i32) {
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
    pub bit_field_: SmiBitFieldMember<PrototypeInfo_Flags>,
    pub derived_maps_: TaggedMember_Union_WeakArrayList_Undefined,
    pub prototype_shared_closure_info_: TaggedMember_3116,
    pub cached_handler_: [TaggedMember_Union_Smi_LoadHandler; PrototypeInfo::kCachedHandlerCount as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfo_Flags {
    pub base: BitFieldGroup<PrototypeInfo_Flags, u32>,
}

impl PrototypeInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }
}

/// Cached most commonly used load-non-existent handlers.
pub type PrototypeInfo_CachedHandlerIndex = u32;
impl PrototypeInfo {
    /// No access check, no lookup on receiver.
    pub const kLoadNonExistentHandlerDefault: PrototypeInfo_CachedHandlerIndex = 0;
    pub const kLoadNonExistentHandlerWithLookupOnReceiver: PrototypeInfo_CachedHandlerIndex = 1;
    pub const kCachedHandlerCount: PrototypeInfo_CachedHandlerIndex = 2;

    pub const UNREGISTERED: i32 = -1;
}

/// A growing array with an additional API for marking slots "empty". When adding
/// new elements, we reuse the empty slots instead of growing the array.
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
