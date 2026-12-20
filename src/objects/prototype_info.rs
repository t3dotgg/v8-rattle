// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/prototype-info-inl.h, src/objects/prototype-info.h

use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitFieldBool0U32};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{ACQUIRE_LOAD, AcquireLoadTag, AllocationType, RELEASE_STORE, ReleaseStoreTag};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, handle};
use crate::src::heap::factory::Factory;
use crate::src::objects::api_callbacks::{Construct, New};
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{DEFAULT_MODE, TaggedArrayBaseWeakArrayList, WeakArrayList};
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedJSModuleNamespace, TaggedMaybeObject, TaggedObject,
    TaggedPrototypeSharedClosureInfo, TaggedSmi, TaggedSmiUnionLoadHandler, TaggedSmiUnionWeakArrayList, TaggedUnion,
    TaggedWeakArrayListUnion, make_weak,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember, TaggedMemberJSModuleNamespace, TaggedMemberPrototypeSharedClosureInfo,
    TaggedMemberSmiLoadHandler, TaggedMemberSmiWeakArrayList, TaggedMemberWeakArrayList,
};
use crate::src::objects::union::{Union, UnionFixedArraySmiUndefined};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfo {
    pub base: Struct,
    pub module_namespace: TaggedMemberJSModuleNamespace,
    pub prototype_users: TaggedMemberSmiWeakArrayList,
    pub prototype_chain_enum_cache: TaggedMember<UnionFixedArraySmiUndefined>,
    pub registry_slot: TaggedMember<Smi>,
    pub bit_field: SmiBitFieldMember<PrototypeInfoFlags>,
    pub derived_maps: TaggedMemberWeakArrayList,
    pub prototype_shared_closure_info: TaggedMemberPrototypeSharedClosureInfo,
    pub cached_handler: [TaggedMemberSmiLoadHandler; CachedHandlerIndex::CachedHandlerCount as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfoFlags {
    pub base: BitFieldGroup<PrototypeInfoFlags, u32>,
}

/// Cached most commonly used load-non-existent handlers.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CachedHandlerIndex {
    /// No access check, no lookup on receiver.
    LoadNonExistentHandlerDefault = 0,
    LoadNonExistentHandlerWithLookupOnReceiver,
    CachedHandlerCount,
}

impl PrototypeInfoFlags {
    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl PrototypeInfo {
    pub const UNREGISTERED: i32 = -1;
}

impl New<u32> for PrototypeInfoFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { PrototypeInfoFlags::from_u32(p1) }
}

/// A growing array with an additional API for marking slots "empty". When adding
/// new elements, we reuse the empty slots instead of growing the array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeUsers {
    pub base: WeakArrayList,
}

impl PrototypeUsers {
    pub const EMPTY_SLOT_INDEX: i32 = 0;

    pub const FIRST_INDEX: i32 = 1;

    pub const NO_EMPTY_SLOTS_MARKER: i32 = 0;
}

impl PrototypeInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).prototype_info_map());
        TaggedMemberJSModuleNamespace::construct_from_read_only::<Undefined, TaggedJSModuleNamespace>(
            &raw mut (*this).module_namespace,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMemberSmiWeakArrayList::construct::<TaggedObject>(&raw mut (*this).prototype_users, Smi::zero());
        <TaggedMember<UnionFixedArraySmiUndefined>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<UnionFixedArraySmiUndefined, TaggedObject>,
        >(&raw mut (*this).prototype_chain_enum_cache, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).registry_slot, Smi::from_int(Self::UNREGISTERED));
        SmiBitFieldMember::<PrototypeInfoFlags>::construct(&raw mut (*this).bit_field, PrototypeInfoFlags::new());
        TaggedMemberWeakArrayList::construct_from_read_only::<Undefined, TaggedWeakArrayListUnion>(
            &raw mut (*this).derived_maps,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMemberPrototypeSharedClosureInfo::construct_from_read_only::<Undefined, TaggedPrototypeSharedClosureInfo>(
            &raw mut (*this).prototype_shared_closure_info,
            AllocationWitness::roots(witness).undefined_value(),
        );
        rt::construct_array(
            &raw mut (*this).cached_handler as *mut TaggedMemberSmiLoadHandler,
            rt::len(&raw const (*this).cached_handler),
            |e_1| *e_1 = TaggedMemberSmiLoadHandler::new(),
        );
        for i in 0..CachedHandlerIndex::CachedHandlerCount as i32 {
            TaggedMemberSmiLoadHandler::store_no_write_barrier::<TaggedSmiUnionLoadHandler>(
                (&raw mut (*this).cached_handler as *mut TaggedMemberSmiLoadHandler).offset(i as isize),
                TaggedSmiUnionLoadHandler::from_tagged_smi(Smi::zero()),
            );
        }
    }
}

impl Construct for PrototypeInfo {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) { PrototypeInfo::construct(this, witness) }
}

impl PrototypeInfo {
    /// Accessors
    #[inline]
    pub unsafe fn module_namespace(this: *const Self) -> TaggedJSModuleNamespace { (*this).module_namespace.load_2() }

    #[inline]
    pub unsafe fn set_module_namespace(this: *mut Self, value: TaggedJSModuleNamespace, mode: WriteBarrierMode) {
        TaggedMemberJSModuleNamespace::store_heap_object_ptr(
            &raw mut (*this).module_namespace,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_users(this: *const Self) -> TaggedSmiUnionWeakArrayList { (*this).prototype_users.load_3() }

    #[inline]
    pub unsafe fn set_prototype_users(this: *mut Self, value: TaggedSmiUnionWeakArrayList, mode: WriteBarrierMode) {
        TaggedMemberSmiWeakArrayList::store_heap_object_ptr_2(
            &raw mut (*this).prototype_users,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_chain_enum_cache(
        this: *const Self,
    ) -> TaggedUnion<UnionFixedArraySmiUndefined, TaggedObject> {
        (*this).prototype_chain_enum_cache.load_3()
    }

    #[inline]
    pub unsafe fn set_prototype_chain_enum_cache(
        this: *mut Self,
        value: TaggedUnion<UnionFixedArraySmiUndefined, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionFixedArraySmiUndefined>>::store_heap_object_ptr_2(
            &raw mut (*this).prototype_chain_enum_cache,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn registry_slot(this: *const Self) -> i32 { (*this).registry_slot.load_smi().value() }

    #[inline]
    pub unsafe fn set_registry_slot(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).registry_slot,
            &raw mut (*this).base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> PrototypeInfoFlags { (*this).bit_field.load() }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: PrototypeInfoFlags) {
        SmiBitFieldMember::<PrototypeInfoFlags>::store(&raw mut (*this).bit_field, value);
    }

    /// For caching derived maps for Object.create, Reflect.construct and proxies.
    #[inline]
    pub unsafe fn derived_maps(this: *const Self) -> TaggedWeakArrayListUnion { (*this).derived_maps.load_2() }

    #[inline]
    pub unsafe fn derived_maps_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedWeakArrayListUnion {
        TaggedMemberWeakArrayList::acquire_load::<TaggedWeakArrayListUnion>(&raw const (*this).derived_maps)
    }

    #[inline]
    pub unsafe fn set_derived_maps(
        this: *mut Self,
        value: TaggedWeakArrayListUnion,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMemberWeakArrayList::release_store::<TaggedWeakArrayListUnion>(
            &raw mut (*this).derived_maps,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info(this: *const Self) -> TaggedPrototypeSharedClosureInfo {
        (*this).prototype_shared_closure_info.load_2()
    }

    #[inline]
    pub unsafe fn set_prototype_shared_closure_info(
        this: *mut Self,
        value: TaggedPrototypeSharedClosureInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMemberPrototypeSharedClosureInfo::store_heap_object_ptr(
            &raw mut (*this).prototype_shared_closure_info,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cached_handler(this: *const Self, index: i32) -> TaggedSmiUnionLoadHandler {
        (*(&raw const (*this).cached_handler as *const TaggedMemberSmiLoadHandler).offset(index as isize)).load_3()
    }

    #[inline]
    pub unsafe fn set_cached_handler(
        this: *mut Self,
        index: i32,
        value: TaggedSmiUnionLoadHandler,
        mode: WriteBarrierMode,
    ) {
        TaggedMemberSmiLoadHandler::store_heap_object_ptr_2(
            (&raw mut (*this).cached_handler as *mut TaggedMemberSmiLoadHandler).offset(index as isize),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn object_create_map(this: *mut Self, accessing_context: Tagged<Context>) -> TaggedMaybeObject {
        let derived = Self::derived_maps(this);
        if is_undefined(derived.base) {
            return TaggedMaybeObject::new();
        }
        // Index 0 is the map for object create
        let derived_list =
            cast::<TaggedWeakArrayListUnion, Tagged<WeakArrayList>, WeakArrayList, Union<WeakArrayList, Undefined>>(
                derived,
            );
        let el = WeakArrayList::get(derived_list.arrow(), 0);
        el
    }

    /// Concurrent reader for background compilation. Because a JSGlobalProxy may
    /// navigate concurrently on the main thread and reuse this PrototypeInfo in a
    /// new native context, the caller must verify that the returned map belongs to
    /// the expected native context.
    #[inline]
    pub unsafe fn object_create_map_acquire_load_tag(this: *mut Self, tag: AcquireLoadTag) -> TaggedMaybeObject {
        let derived = Self::derived_maps_with_acquire_load_tag(this, tag);
        if is_undefined(derived.base) {
            return TaggedMaybeObject::new();
        }
        // Index 0 is the map for object create. Note: concurrent callers must check
        // that the returned map belongs to the accessing native context.
        let derived_list =
            cast::<TaggedWeakArrayListUnion, Tagged<WeakArrayList>, WeakArrayList, Union<WeakArrayList, Undefined>>(
                derived,
            );
        let el = TaggedArrayBaseWeakArrayList::get_with_acquire_load_tag::<TaggedMaybeObject>(
            derived_list.arrow() as *const TaggedArrayBaseWeakArrayList,
            0,
            ACQUIRE_LOAD,
        );
        el
    }

    #[inline]
    pub unsafe fn clear_object_create_map(this: *mut Self) {
        let derived = Self::derived_maps(this);
        if is_undefined(derived.base) {
            return;
        }
        let derived_list =
            cast::<TaggedWeakArrayListUnion, Tagged<WeakArrayList>, WeakArrayList, Union<WeakArrayList, Undefined>>(
                derived,
            );
        TaggedArrayBaseWeakArrayList::set_value_release_store_tag::<TaggedMaybeObject>(
            derived_list.arrow() as *mut TaggedArrayBaseWeakArrayList,
            0,
            TaggedMaybeObject::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
            RELEASE_STORE,
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn set_object_create_map(info: DirectHandle<Self>, map: DirectHandle<Map>, isolate: *mut Isolate) {
        if is_undefined(Self::derived_maps(info.arrow().arrow().arrow()).base) {
            let derived = Factory::new_weak_array_list(Isolate::factory(isolate), 1, AllocationType::Young).deref();
            WeakArrayList::set_maybe_object(
                derived.arrow(),
                0,
                TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_length(derived.arrow(), 1);
            Self::set_derived_maps(
                info.arrow().arrow().arrow(),
                TaggedWeakArrayListUnion::from_tagged::<WeakArrayList>(derived),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            let derived = cast::<
                TaggedWeakArrayListUnion,
                Tagged<WeakArrayList>,
                WeakArrayList,
                Union<WeakArrayList, Undefined>,
            >(Self::derived_maps(info.arrow().arrow().arrow()));
            TaggedArrayBaseWeakArrayList::set_value_release_store_tag::<TaggedMaybeObject>(
                derived.arrow() as *mut TaggedArrayBaseWeakArrayList,
                0,
                TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())),
                RELEASE_STORE,
                DEFAULT_MODE,
            );
        }
    }

    #[inline]
    pub unsafe fn get_derived_map(this: *mut Self, from: DirectHandle<Map>) -> TaggedMaybeObject {
        if is_undefined(Self::derived_maps(this).base) {
            return TaggedMaybeObject::new();
        }
        let derived =
            cast::<TaggedWeakArrayListUnion, Tagged<WeakArrayList>, WeakArrayList, Union<WeakArrayList, Undefined>>(
                Self::derived_maps(this),
            );
        let derived_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(derived.arrow()));
        // Index 0 is the map for object create
        for i in 1..derived_length {
            let el = WeakArrayList::get(derived.arrow(), i);
            let mut map_obj = <Tagged<Map>>::new();
            if el.base.get_heap_object_if_weak(&raw mut map_obj as *mut TaggedHeapObject) {
                let to = cast::<Tagged<Map>, Tagged<Map>, Map, Map>(map_obj);
                if Map::get_constructor(to.arrow()).base.eq(Map::get_constructor(from.arrow().arrow().arrow()).base)
                    && Map::instance_type(to.arrow()) == Map::instance_type(from.arrow().arrow().arrow())
                {
                    return el;
                }
            }
        }
        TaggedMaybeObject::new()
    }

    #[inline]
    pub unsafe fn add_derived_map(info: DirectHandle<Self>, to: DirectHandle<Map>, isolate: *mut Isolate) {
        if is_undefined(Self::derived_maps(info.arrow().arrow().arrow()).base) {
            // Index 0 is the map for object create
            let derived = Factory::new_weak_array_list(Isolate::factory(isolate), 2, AllocationType::Young).deref();
            // GetConstructMap assumes a weak pointer.
            WeakArrayList::set_maybe_object(
                derived.arrow(),
                0,
                TaggedMaybeObject::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_maybe_object(
                derived.arrow(),
                1,
                TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(to.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_length(derived.arrow(), 2);
            Self::set_derived_maps(
                info.arrow().arrow().arrow(),
                TaggedWeakArrayListUnion::from_tagged::<WeakArrayList>(derived),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let derived = handle::<Tagged<WeakArrayList>, WeakArrayList>(
            cast::<TaggedWeakArrayListUnion, Tagged<WeakArrayList>, WeakArrayList, Union<WeakArrayList, Undefined>>(
                Self::derived_maps(info.arrow().arrow().arrow()),
            ),
            isolate,
        );
        let derived_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(derived.arrow().arrow()));
        // Index 0 is the map for object create
        let mut i: u32 = 1;
        while i < derived_length {
            let el = WeakArrayList::get(derived.arrow().arrow(), i);
            if el.base.is_cleared() {
                WeakArrayList::set_maybe_object(
                    derived.arrow().arrow(),
                    i,
                    TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(to.deref())),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                return;
            }
            i += 1;
        }
        let bigger = WeakArrayList::ensure_space(isolate, derived, i.wrapping_add(1), AllocationType::Young);
        WeakArrayList::set_maybe_object(
            bigger.arrow().arrow(),
            i,
            TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(to.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(bigger.arrow().arrow(), i.wrapping_add(1));
        if bigger.deref().base.base.ne(derived.deref().base.base) {
            Self::set_derived_maps(
                info.arrow().arrow().arrow(),
                TaggedWeakArrayListUnion::from_tagged::<WeakArrayList>(bigger.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn set_should_be_fast_map(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<bool, 0, 1, { BitFieldBool0U32::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn should_be_fast_map(this: *const Self) -> bool {
        Self::bit_field(this).base.get::<bool, 0, 1, { BitFieldBool0U32::MASK_BOOL }, 0, 0, 0>()
    }
}

impl PrototypeUsers {
    /// TODO(375937549): Convert index to uint32_t.
    #[inline]
    pub unsafe fn mark_slot_empty(array: Tagged<WeakArrayList>, index: i32) {
        // Chain the empty slots into a linked list (each empty slot contains the
        // index of the next empty slot).
        WeakArrayList::set(array.arrow(), index as u32, Self::empty_slot_index(array));
        Self::set_empty_slot_index(array, index);
    }

    #[inline]
    pub unsafe fn empty_slot_index(array: Tagged<WeakArrayList>) -> TaggedSmi {
        WeakArrayList::get(array.arrow(), Self::EMPTY_SLOT_INDEX as u32).base.to_smi()
    }

    #[inline]
    pub unsafe fn set_empty_slot_index(array: Tagged<WeakArrayList>, index: i32) {
        WeakArrayList::set(array.arrow(), Self::EMPTY_SLOT_INDEX as u32, Smi::from_int(index));
    }
}
