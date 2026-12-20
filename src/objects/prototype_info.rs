// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/prototype-info-inl.h, src/objects/prototype-info.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationType, HeapObjectReferenceType, RELEASE_STORE, ReleaseStoreTag,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::Construct;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakArrayList};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionFixedArray, make_weak,
};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union, Union3};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfo {
    pub base: Struct,
    pub module_namespace: TaggedMember<Union<JSModuleNamespace, Undefined>>,
    pub prototype_users: TaggedMember<Union<Smi, WeakArrayList>>,
    pub prototype_chain_enum_cache: TaggedMember<Union3<Smi, FixedArray, Undefined>>,
    pub registry_slot: TaggedMember<Smi>,
    pub bit_field: SmiBitFieldMember<PrototypeInfoFlags>,
    pub derived_maps: TaggedMember<Union<WeakArrayList, Undefined>>,
    pub prototype_shared_closure_info: TaggedMember<Union<PrototypeSharedClosureInfo, Undefined>>,
    pub cached_handler: [TaggedMember<Union<Smi, LoadHandler>>; CachedHandlerIndex::CachedHandlerCount as usize],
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

rt::forward!(PrototypeInfoFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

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
        <TaggedMember<Union<JSModuleNamespace, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<JSModuleNamespace, Undefined>>,
        >(&raw mut (*this).module_namespace, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<Smi, WeakArrayList>>>::construct::<TaggedObject>(
            &raw mut (*this).prototype_users,
            Smi::zero(),
        );
        <TaggedMember<Union3<Smi, FixedArray, Undefined>>>::construct_from_read_only::<Undefined, TaggedUnionFixedArray>(
            &raw mut (*this).prototype_chain_enum_cache,
            AllocationWitness::roots(witness).undefined_value(),
        );
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).registry_slot, Smi::from_int(Self::UNREGISTERED));
        SmiBitFieldMember::<PrototypeInfoFlags>::construct(&raw mut (*this).bit_field, PrototypeInfoFlags::new());
        <TaggedMember<Union<WeakArrayList, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<WeakArrayList, Undefined>>,
        >(&raw mut (*this).derived_maps, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<PrototypeSharedClosureInfo, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<PrototypeSharedClosureInfo, Undefined>>,
        >(&raw mut (*this).prototype_shared_closure_info, AllocationWitness::roots(witness).undefined_value());
        rt::construct_array(
            &raw mut (*this).cached_handler as *mut TaggedMember<Union<Smi, LoadHandler>>,
            rt::len(&raw const (*this).cached_handler),
            |e_1| *e_1 = <TaggedMember<Union<Smi, LoadHandler>>>::new(),
        );
        for i in 0..CachedHandlerIndex::CachedHandlerCount as i32 {
            <TaggedMember<Union<Smi, LoadHandler>>>::store_no_write_barrier::<
                TaggedUnion<Union<Smi, LoadHandler>, TaggedObject>,
            >(
                (&raw mut (*this).cached_handler as *mut TaggedMember<Union<Smi, LoadHandler>>).offset(i as isize),
                TaggedUnion::<Union<Smi, LoadHandler>, TaggedObject>::from_tagged_smi(Smi::zero()),
            );
        }
    }
}

rt::forward!(PrototypeInfo as Construct: construct(this: *mut Self, witness: *const AllocationWitness) = Self::construct);

impl PrototypeInfo {
    /// Accessors
    #[inline]
    pub unsafe fn module_namespace(this: *const Self) -> TaggedUnion<Union<JSModuleNamespace, Undefined>> {
        (*this).module_namespace.load_2()
    }

    #[inline]
    pub unsafe fn set_module_namespace(
        this: *mut Self,
        value: TaggedUnion<Union<JSModuleNamespace, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<JSModuleNamespace, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).module_namespace,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_users(this: *const Self) -> TaggedUnion<Union<Smi, WeakArrayList>, TaggedObject> {
        (*this).prototype_users.load_3()
    }

    #[inline]
    pub unsafe fn set_prototype_users(
        this: *mut Self,
        value: TaggedUnion<Union<Smi, WeakArrayList>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Smi, WeakArrayList>>>::store_heap_object_ptr_2(
            &raw mut (*this).prototype_users,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_chain_enum_cache(this: *const Self) -> TaggedUnionFixedArray {
        (*this).prototype_chain_enum_cache.load_3()
    }

    #[inline]
    pub unsafe fn set_prototype_chain_enum_cache(
        this: *mut Self,
        value: TaggedUnionFixedArray,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<Smi, FixedArray, Undefined>>>::store_heap_object_ptr_2(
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
    pub unsafe fn derived_maps(this: *const Self) -> TaggedUnion<Union<WeakArrayList, Undefined>> {
        (*this).derived_maps.load_2()
    }

    #[inline]
    pub unsafe fn derived_maps_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union<WeakArrayList, Undefined>> {
        <TaggedMember<Union<WeakArrayList, Undefined>>>::acquire_load::<TaggedUnion<Union<WeakArrayList, Undefined>>>(
            &raw const (*this).derived_maps,
        )
    }

    #[inline]
    pub unsafe fn set_derived_maps(
        this: *mut Self,
        value: TaggedUnion<Union<WeakArrayList, Undefined>>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<WeakArrayList, Undefined>>>::release_store::<TaggedUnion<Union<WeakArrayList, Undefined>>>(
            &raw mut (*this).derived_maps,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info(
        this: *const Self,
    ) -> TaggedUnion<Union<PrototypeSharedClosureInfo, Undefined>> {
        (*this).prototype_shared_closure_info.load_2()
    }

    #[inline]
    pub unsafe fn set_prototype_shared_closure_info(
        this: *mut Self,
        value: TaggedUnion<Union<PrototypeSharedClosureInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<PrototypeSharedClosureInfo, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).prototype_shared_closure_info,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cached_handler(this: *const Self, index: i32) -> TaggedUnion<Union<Smi, LoadHandler>, TaggedObject> {
        (*(&raw const (*this).cached_handler as *const TaggedMember<Union<Smi, LoadHandler>>).offset(index as isize))
            .load_3()
    }

    #[inline]
    pub unsafe fn set_cached_handler(
        this: *mut Self,
        index: i32,
        value: TaggedUnion<Union<Smi, LoadHandler>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Smi, LoadHandler>>>::store_heap_object_ptr_2(
            (&raw mut (*this).cached_handler as *mut TaggedMember<Union<Smi, LoadHandler>>).offset(index as isize),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn object_create_map(
        this: *mut Self,
        accessing_context: Tagged<Context>,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let derived = Self::derived_maps(this);
        if is_undefined(derived.base) {
            return TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new();
        }
        // Index 0 is the map for object create
        let derived_list = cast::<
            TaggedUnion<Union<WeakArrayList, Undefined>>,
            Tagged<WeakArrayList>,
            WeakArrayList,
            Union<WeakArrayList, Undefined>,
        >(derived);
        let el = WeakArrayList::get(derived_list.arrow(), 0);
        el
    }

    /// Concurrent reader for background compilation. Because a JSGlobalProxy may
    /// navigate concurrently on the main thread and reuse this PrototypeInfo in a
    /// new native context, the caller must verify that the returned map belongs to
    /// the expected native context.
    #[inline]
    pub unsafe fn object_create_map_acquire_load_tag(
        this: *mut Self,
        tag: AcquireLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let derived = Self::derived_maps_with_acquire_load_tag(this, tag);
        if is_undefined(derived.base) {
            return TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new();
        }
        // Index 0 is the map for object create. Note: concurrent callers must check
        // that the returned map belongs to the accessing native context.
        let derived_list = cast::<
            TaggedUnion<Union<WeakArrayList, Undefined>>,
            Tagged<WeakArrayList>,
            WeakArrayList,
            Union<WeakArrayList, Undefined>,
        >(derived);
        let el =
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get_with_acquire_load_tag::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(
                derived_list.arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>, 0, ACQUIRE_LOAD
            );
        el
    }

    #[inline]
    pub unsafe fn clear_object_create_map(this: *mut Self) {
        let derived = Self::derived_maps(this);
        if is_undefined(derived.base) {
            return;
        }
        let derived_list = cast::<
            TaggedUnion<Union<WeakArrayList, Undefined>>,
            Tagged<WeakArrayList>,
            WeakArrayList,
            Union<WeakArrayList, Undefined>,
        >(derived);
        TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::set_value_release_store_tag::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(derived_list.arrow() as *mut TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>, 0, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), RELEASE_STORE, DEFAULT_MODE);
    }

    #[inline]
    pub unsafe fn set_object_create_map(info: DirectHandle<Self>, map: DirectHandle<Map>, isolate: *mut Isolate) {
        if is_undefined(Self::derived_maps(info.arrow().arrow().arrow()).base) {
            let derived = Factory::new_weak_array_list(Isolate::factory(isolate), 1, AllocationType::Young).deref();
            WeakArrayList::set_maybe_object(derived.arrow(), 0, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            WeakArrayList::set_length(derived.arrow(), 1);
            Self::set_derived_maps(
                info.arrow().arrow().arrow(),
                <TaggedUnion<Union<WeakArrayList, Undefined>>>::from_tagged::<WeakArrayList>(derived),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            let derived = cast::<
                TaggedUnion<Union<WeakArrayList, Undefined>>,
                Tagged<WeakArrayList>,
                WeakArrayList,
                Union<WeakArrayList, Undefined>,
            >(Self::derived_maps(info.arrow().arrow().arrow()));
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::set_value_release_store_tag::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(derived.arrow() as *mut TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>, 0, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())), RELEASE_STORE, DEFAULT_MODE);
        }
    }

    #[inline]
    pub unsafe fn get_derived_map(
        this: *mut Self,
        from: DirectHandle<Map>,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        if is_undefined(Self::derived_maps(this).base) {
            return TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new();
        }
        let derived = cast::<
            TaggedUnion<Union<WeakArrayList, Undefined>>,
            Tagged<WeakArrayList>,
            WeakArrayList,
            Union<WeakArrayList, Undefined>,
        >(Self::derived_maps(this));
        let derived_length = *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(derived.arrow()));
        // Index 0 is the map for object create
        for i in 1..derived_length {
            let el = WeakArrayList::get(derived.arrow(), i);
            let mut map_obj = <Tagged<Map>>::new();
            if el.base.get_heap_object_if_weak_weak(&raw mut map_obj as *mut TaggedHeapObject) {
                let to = cast::<Tagged<Map>, Tagged<Map>, Map, Map>(map_obj);
                if Map::get_constructor(to.arrow()).base.eq(Map::get_constructor(from.arrow().arrow().arrow()).base)
                    && Map::instance_type(to.arrow()) == Map::instance_type(from.arrow().arrow().arrow())
                {
                    return el;
                }
            }
        }
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new()
    }

    #[inline]
    pub unsafe fn add_derived_map(info: DirectHandle<Self>, to: DirectHandle<Map>, isolate: *mut Isolate) {
        if is_undefined(Self::derived_maps(info.arrow().arrow().arrow()).base) {
            // Index 0 is the map for object create
            let derived = Factory::new_weak_array_list(Isolate::factory(isolate), 2, AllocationType::Young).deref();
            // GetConstructMap assumes a weak pointer.
            WeakArrayList::set_maybe_object(derived.arrow(), 0, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            WeakArrayList::set_maybe_object(derived.arrow(), 1, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(to.deref())), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            WeakArrayList::set_length(derived.arrow(), 2);
            Self::set_derived_maps(
                info.arrow().arrow().arrow(),
                <TaggedUnion<Union<WeakArrayList, Undefined>>>::from_tagged::<WeakArrayList>(derived),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let derived = handle::<Tagged<WeakArrayList>, WeakArrayList>(
            cast::<
                TaggedUnion<Union<WeakArrayList, Undefined>>,
                Tagged<WeakArrayList>,
                WeakArrayList,
                Union<WeakArrayList, Undefined>,
            >(Self::derived_maps(info.arrow().arrow().arrow())),
            isolate,
        );
        let derived_length = *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(derived.arrow().arrow()));
        // Index 0 is the map for object create
        let mut i: u32 = 1;
        while i < derived_length {
            let el = WeakArrayList::get(derived.arrow().arrow(), i);
            if el.base.is_cleared_weak() {
                WeakArrayList::set_maybe_object(derived.arrow().arrow(), i, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(to.deref())), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                return;
            }
            i += 1;
        }
        let bigger = WeakArrayList::ensure_space(isolate, derived, i.wrapping_add(1), AllocationType::Young);
        WeakArrayList::set_maybe_object(
            bigger.arrow().arrow(),
            i,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                Map,
            >(make_weak::<Map>(to.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(bigger.arrow().arrow(), i.wrapping_add(1));
        if bigger.deref().base.base.ne(derived.deref().base.base) {
            Self::set_derived_maps(
                info.arrow().arrow().arrow(),
                <TaggedUnion<Union<WeakArrayList, Undefined>>>::from_tagged::<WeakArrayList>(bigger.deref()),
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
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn should_be_fast_map(this: *const Self) -> bool {
        Self::bit_field(this).base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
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
