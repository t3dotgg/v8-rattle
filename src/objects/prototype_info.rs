// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/prototype-info-inl.h, src/objects/prototype-info.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationType, HeapObjectReferenceType, RELEASE_STORE, ReleaseStoreTag,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle};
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
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionFixedArray, make_weak};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union, Union3};
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(PrototypeInfo, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfoFlags {
    pub base: BitFieldGroup<PrototypeInfoFlags, u32>,
}

rt::derives!(PrototypeInfoFlags, base: BitFieldGroup<PrototypeInfoFlags, u32>);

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
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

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

rt::derives!(PrototypeUsers, base: WeakArrayList);

impl PrototypeUsers {
    pub const EMPTY_SLOT_INDEX: i32 = 0;

    pub const FIRST_INDEX: i32 = 1;

    pub const NO_EMPTY_SLOTS_MARKER: i32 = 0;
}

impl PrototypeInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        Struct::construct(self, witness.roots().prototype_info_map());
        self.module_namespace.construct_from_read_only::<_, TaggedUnion<Union<JSModuleNamespace, Undefined>>>(
            witness.roots().undefined_value(),
        );
        self.prototype_users.construct::<TaggedObject>(Smi::zero());
        self.prototype_chain_enum_cache
            .construct_from_read_only::<_, TaggedUnionFixedArray>(witness.roots().undefined_value());
        self.registry_slot.construct_from_smi(Smi::from_int(Self::UNREGISTERED));
        self.bit_field.construct(PrototypeInfoFlags::new());
        self.derived_maps.construct_from_read_only::<_, TaggedUnion<Union<WeakArrayList, Undefined>>>(
            witness.roots().undefined_value(),
        );
        self.prototype_shared_closure_info
            .construct_from_read_only::<_, TaggedUnion<Union<PrototypeSharedClosureInfo, Undefined>>>(
                witness.roots().undefined_value(),
            );
        rt::construct_array(
            self.cached_handler.p().cast::<TaggedMember<Union<Smi, LoadHandler>>>(),
            rt::len(self.cached_handler.p()),
            |e_1| *e_1.m() = <TaggedMember<Union<Smi, LoadHandler>>>::new(),
        );
        for i in 0..CachedHandlerIndex::CachedHandlerCount as i32 {
            self.cached_handler
                .p()
                .cast::<TaggedMember<Union<Smi, LoadHandler>>>()
                .offset(i as isize)
                .store_no_write_barrier(TaggedUnion::<Union<Smi, LoadHandler>, TaggedObject>::from_tagged_smi(
                    Smi::zero(),
                ));
        }
    }

    /// Accessors
    #[inline]
    pub unsafe fn module_namespace(&self) -> TaggedUnion<Union<JSModuleNamespace, Undefined>> {
        self.module_namespace.load_2()
    }

    #[inline]
    pub unsafe fn set_module_namespace(
        &self,
        value: TaggedUnion<Union<JSModuleNamespace, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.module_namespace.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn prototype_users(&self) -> TaggedUnion<Union<Smi, WeakArrayList>, TaggedObject> {
        self.prototype_users.load_3()
    }

    #[inline]
    pub unsafe fn set_prototype_users(
        &self,
        value: TaggedUnion<Union<Smi, WeakArrayList>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        self.prototype_users.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn prototype_chain_enum_cache(&self) -> TaggedUnionFixedArray {
        self.prototype_chain_enum_cache.load_3()
    }

    #[inline]
    pub unsafe fn set_prototype_chain_enum_cache(&self, value: TaggedUnionFixedArray, mode: WriteBarrierMode) {
        self.prototype_chain_enum_cache.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn registry_slot(&self) -> i32 { self.registry_slot.load_smi().value() }

    #[inline]
    pub unsafe fn set_registry_slot(&self, value: i32) {
        self.registry_slot.store_smi(self.base.base.p(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn bit_field(&self) -> PrototypeInfoFlags { self.bit_field.load() }

    #[inline]
    pub unsafe fn set_bit_field(&self, value: PrototypeInfoFlags) { self.bit_field.store(value); }

    /// For caching derived maps for Object.create, Reflect.construct and proxies.
    #[inline]
    pub unsafe fn derived_maps(&self) -> TaggedUnion<Union<WeakArrayList, Undefined>> { self.derived_maps.load_2() }

    #[inline]
    pub unsafe fn derived_maps_with_acquire_load_tag(
        &self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<Union<WeakArrayList, Undefined>> {
        self.derived_maps.acquire_load::<TaggedUnion<Union<WeakArrayList, Undefined>>>()
    }

    #[inline]
    pub unsafe fn set_derived_maps(
        &self,
        value: TaggedUnion<Union<WeakArrayList, Undefined>>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.derived_maps.release_store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info(&self) -> TaggedUnion<Union<PrototypeSharedClosureInfo, Undefined>> {
        self.prototype_shared_closure_info.load_2()
    }

    #[inline]
    pub unsafe fn set_prototype_shared_closure_info(
        &self,
        value: TaggedUnion<Union<PrototypeSharedClosureInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.prototype_shared_closure_info.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, CachedHandlerCount);
    pub unsafe fn cached_handler(&self, index: i32) -> TaggedUnion<Union<Smi, LoadHandler>, TaggedObject> {
        self.cached_handler.p().cast::<TaggedMember<Union<Smi, LoadHandler>>>().offset(index as isize).load_3()
    }

    #[inline]
    pub unsafe fn set_cached_handler(
        &self,
        index: i32,
        value: TaggedUnion<Union<Smi, LoadHandler>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index < CachedHandlerIndex::CachedHandlerCount as i32);
        self.cached_handler
            .p()
            .cast::<TaggedMember<Union<Smi, LoadHandler>>>()
            .offset(index as isize)
            .store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn object_create_map(
        &self,
        accessing_context: Tagged<Context>,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let derived = self.derived_maps();
        if is_undefined(derived.base) {
            return TaggedUnion::new();
        }
        // Index 0 is the map for object create
        let derived_list = cast::<WeakArrayList, Union<WeakArrayList, Undefined>, _, Tagged<WeakArrayList>>(derived);
        // DCHECK_GT(derived_list->length().value(), 0);
        let el = derived_list.get(0);
        rt::dcheck!(el.base.is_weak_or_cleared_weak());
        // DCHECK_IMPLIES(!el.IsCleared(), Cast<Map>(el.GetHeapObjectAssumeWeak())
        //     ->belongs_to_same_native_context_as(accessing_context));
        el
    }

    /// Concurrent reader for background compilation. Because a JSGlobalProxy may
    /// navigate concurrently on the main thread and reuse this PrototypeInfo in a
    /// new native context, the caller must verify that the returned map belongs to
    /// the expected native context.
    #[inline]
    pub unsafe fn object_create_map_acquire_load_tag(
        &self,
        tag: AcquireLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        let derived = self.derived_maps_with_acquire_load_tag(tag);
        if is_undefined(derived.base) {
            return TaggedUnion::new();
        }
        // Index 0 is the map for object create. Note: concurrent callers must check
        // that the returned map belongs to the accessing native context.
        let derived_list = cast::<WeakArrayList, Union<WeakArrayList, Undefined>, _, Tagged<WeakArrayList>>(derived);
        // DCHECK_GT(derived_list->length().value(), 0);
        let el = TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get_with_acquire_load_tag(
            &derived_list,
            0,
            ACQUIRE_LOAD,
        );
        rt::dcheck!(el.base.is_weak_or_cleared_weak());
        el
    }

    #[inline]
    pub unsafe fn clear_object_create_map(&self) {
        let derived = self.derived_maps();
        if is_undefined(derived.base) {
            return;
        }
        let derived_list = cast::<WeakArrayList, Union<WeakArrayList, Undefined>, _, Tagged<WeakArrayList>>(derived);
        // DCHECK_GT(derived_list->length().value(), 0);
        TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::set_value_release_store_tag(
            &derived_list,
            0,
            TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
            RELEASE_STORE,
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn set_object_create_map(info: DirectHandle<Self>, map: DirectHandle<Map>, isolate: Ptr<Isolate>) {
        // DCHECK(map->belongs_to_same_native_context_as(isolate->raw_native_context()));
        // DCHECK(map->belongs_to_same_native_context_as(map->prototype()->map()));
        if is_undefined(info.derived_maps().base) {
            let derived = isolate.factory().new_weak_array_list(1, AllocationType::Young).deref();
            derived.set_maybe_object(
                0,
                TaggedUnion::from_tagged_weak(make_weak(map.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            derived.set_length(1);
            info.set_derived_maps(
                TaggedUnion::from_tagged(derived),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            let derived =
                cast::<WeakArrayList, Union<WeakArrayList, Undefined>, _, Tagged<WeakArrayList>>(info.derived_maps());
            // DCHECK(derived->Get(0).IsCleared());
            // DCHECK_GT(derived->length().value(), 0);
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::set_value_release_store_tag(
                &derived,
                0,
                TaggedUnion::from_tagged_weak(make_weak(map.deref())),
                RELEASE_STORE,
                DEFAULT_MODE,
            );
        }
    }

    #[inline]
    pub unsafe fn get_derived_map(
        &self,
        from: DirectHandle<Map>,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        if is_undefined(self.derived_maps().base) {
            return TaggedUnion::new();
        }
        let derived =
            cast::<WeakArrayList, Union<WeakArrayList, Undefined>, _, Tagged<WeakArrayList>>(self.derived_maps());
        let derived_length = *Ptr::to(&mut derived.length()).value_move();
        // Index 0 is the map for object create
        for i in 1..derived_length {
            let el = derived.get(i);
            let mut map_obj = <Tagged<Map>>::new();
            if el.get_heap_object_if_weak_weak(map_obj.p().cast()) {
                let to = cast::<Map, Map, _, Tagged<Map>>(map_obj);
                if to.get_constructor().eq(from.get_constructor().base) && to.instance_type() == from.instance_type() {
                    return el;
                }
            }
        }
        TaggedUnion::new()
    }

    #[inline]
    pub unsafe fn add_derived_map(info: DirectHandle<Self>, to: DirectHandle<Map>, isolate: Ptr<Isolate>) {
        if is_undefined(info.derived_maps().base) {
            // Index 0 is the map for object create
            let derived = isolate.factory().new_weak_array_list(2, AllocationType::Young).deref();
            // GetConstructMap assumes a weak pointer.
            derived.set_maybe_object(
                0,
                TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            derived.set_maybe_object(
                1,
                TaggedUnion::from_tagged_weak(make_weak(to.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            derived.set_length(2);
            info.set_derived_maps(
                TaggedUnion::from_tagged(derived),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let derived = handle::<_, Handle_2<WeakArrayList>>(
            cast::<WeakArrayList, Union<WeakArrayList, Undefined>, _, Tagged<WeakArrayList>>(info.derived_maps()),
            isolate,
        );
        let derived_length = *Ptr::to(&mut derived.length()).value_move();
        // Index 0 is the map for object create
        let mut i: u32 = 1;
        while i < derived_length {
            let el = derived.get(i);
            if el.is_cleared_weak() {
                derived.set_maybe_object(
                    i,
                    TaggedUnion::from_tagged_weak(make_weak(to.deref())),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                return;
            }
            i += 1;
        }
        let bigger = WeakArrayList::ensure_space(isolate, derived, i.wrapping_add(1), AllocationType::Young);
        bigger.set_maybe_object(
            i,
            TaggedUnion::from_tagged_weak(make_weak(to.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        bigger.set_length(i.wrapping_add(1));
        if bigger.deref().base.base.ne(derived.deref().base.base) {
            info.set_derived_maps(
                TaggedUnion::from_tagged(bigger.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn set_should_be_fast_map(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn should_be_fast_map(&self) -> bool {
        self.bit_field().get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }
}

impl PrototypeUsers {
    /// TODO(375937549): Convert index to uint32_t.
    #[inline]
    pub unsafe fn mark_slot_empty(array: Tagged<WeakArrayList>, index: i32) {
        rt::dcheck!(index > 0);
        // DCHECK_LT(static_cast<uint32_t>(index), array->length().value());
        // Chain the empty slots into a linked list (each empty slot contains the
        // index of the next empty slot).
        array.set(index as u32, Self::empty_slot_index(array));
        Self::set_empty_slot_index(array, index);
    }

    #[inline]
    pub unsafe fn empty_slot_index(array: Tagged<WeakArrayList>) -> TaggedSmi {
        array.get(Self::EMPTY_SLOT_INDEX as u32).to_smi()
    }

    #[inline]
    pub unsafe fn set_empty_slot_index(array: Tagged<WeakArrayList>, index: i32) {
        array.set(Self::EMPTY_SLOT_INDEX as u32, Smi::from_int(index));
    }
}
