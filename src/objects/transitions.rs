// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/transitions-inl.h, src/objects/transitions.cc, src/objects/transitions.h

use std::ptr;
use crate::lib::algorithm::LOWER_BOUND;
use crate::lib::functional::{LessVoid, __policy_storage, function};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::ranges::IOTA;
use crate::lib::utility::pair;
use crate::src::base::logging::{check, cmp_le_impl_i32, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{MutexGuard, MutexGuardIf};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::code_stub_assembler::ToKeyIndex;
use crate::src::common::assert_scope::{AllowJSObjectModification, DisallowGarbageCollection};
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, HeapObjectReferenceType, NOT_FOUND, RELEASE_STORE};
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::base::logging::cmp_eq_impl_i32;
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array::{DEFAULT_MODE, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, is_prototype_info_heap_object, is_prototype_shared_closure_info_heap_object, is_string_heap_object,
    is_symbol_heap_object, is_transition_array,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, TransitionKindFlag, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::property_details::{
    FROZEN, NONE, PropertyAttributes, PropertyCellType, PropertyDetails, PropertyKind, PropertyLocation, SEALED,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{CompareCharsEqual, EqualityType, String};
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionMapTransitionArray, Weak,
    make_weak, make_weak_or_smi,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union3, UnionTransitionArray};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::thread_id::ThreadId, src::objects::heap_object::is_cell, src::objects::heap_object::is_map_heap_object,
    src::objects::heap_object::is_weak_fixed_array_heap_object, src::objects::name::is_unique_name_name,
};

/// Descriptor for the contents of special side-step transition arrays.
/// Side-step transitions are accessed through the TransitionsAccessor which
/// enforces adherence to this format. The entries are either weak, Empty, or
/// Unreachable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SideStepTransition {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SideStepTransitionKind {
    CloneObject,
    ObjectAssign,
    ObjectAssignValidityCell,
}

impl SideStepTransitionKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ObjectAssignValidityCell as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl SideStepTransition {
    pub const SIZE: u32 = SideStepTransitionKind::ObjectAssignValidityCell as u32 + 1;

    pub const EMPTY: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 0 } };

    pub const UNREACHABLE: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 2 } };

    #[inline]
    pub unsafe fn index_of(kind: SideStepTransitionKind) -> i32 { kind as i32 }

    pub const FIRST_MAP_IDX: u32 = SideStepTransitionKind::CloneObject as u32;

    pub const LAST_MAP_IDX: u32 = SideStepTransitionKind::ObjectAssign as u32;
}

/// TransitionsAccessor is a helper class to encapsulate access to the various
/// ways a Map can store transitions to other maps in its respective field at
/// Map::kTransitionsOrPrototypeInfo.
/// It caches state information internally, which becomes stale when a Map's
/// transitions storage changes or when a GC cycle clears dead transitions;
/// so while a TransitionsAccessor instance can be used for several read-only
/// operations in a row (provided no GC happens between them), it must be
/// discarded and recreated after "Insert" and "UpdateHandler" operations.
///
/// Internal details: a Map's field either holds an in-place weak reference to a
/// transition target, or a StoreIC handler for a transitioning store (which in
/// turn points to its target map), or a TransitionArray for several target maps
/// and/or handlers as well as prototype and ElementsKind transitions.  Property
/// details (and in case of inline target storage, the key) are retrieved from
/// the target map's descriptor array.  Stored transitions are weak in the GC
/// sense: both single transitions stored inline and TransitionArray fields are
/// cleared when the map they refer to is not otherwise reachable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsAccessor {
    pub isolate: *mut Isolate,
    pub map: Tagged<Map>,
    pub raw_transitions: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    pub encoding: TransitionsAccessorEncoding,
    pub concurrent_access: bool,
}

/// Allow tests to use inheritance to access internals.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TransitionsAccessorEncoding {
    PrototypeInfo,
    Uninitialized,
    MigrationTarget,
    WeakRef,
    FullTransitionArray,
    PrototypeSharedClosureInfo,
}

impl TransitionsAccessor {
    /// Insert a new transition into |map|'s transition array, extending it
    /// as necessary. This can trigger GC.
    #[inline]
    pub unsafe fn insert(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        target: DirectHandle<Map>,
        flag: TransitionKindFlag,
    ) {
        Self::insert_helper(isolate, map, name, target, flag);
    }

    #[inline]
    pub unsafe fn for_each_transition_disallow_garbage_collection(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        callback: impl Fn(Tagged<Map>) + Copy,
        side_step_transition_callback: impl Fn(TaggedObject) + Copy,
    ) {
        Self::for_each_transition_with_key_no_with_key(this, no_gc, callback, callback, side_step_transition_callback);
    }

    #[inline]
    pub unsafe fn for_each_transition_mutrtcvoid(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        callback: impl Fn(Tagged<Map>) + Copy,
        side_step_transition_callback: *mut rt::c_void,
    ) {
        Self::for_each_transition_with_key_mutrtcvoid(this, no_gc, callback, callback, ptr::null_mut());
    }

    /// The size of transition arrays are limited so they do not end up in large
    /// object space. Otherwise clear_non_live_references would leak memory while
    /// applying in-place right trimming.
    pub const MAX_NUMBER_OF_TRANSITIONS: i32 = 1024 + 512;

    #[cfg(not(feature = "libv8.so"))]
    /// Traverse the transition tree in preorder.
    #[inline]
    pub unsafe fn traverse_transition_tree(
        this: *mut Self,
        callback: *const function<*const __policy_storage, *mut Tagged<Map>>,
    ) {
        // Make sure that we do not allocate in the callback.
        let mut no_gc = DisallowGarbageCollection::new();
        rt::object!(
            mutex_guard = MutexGuardIf::construct(
                Isolate::full_transition_array_access((*this).isolate),
                (*this).concurrent_access
            )
        );
        Self::traverse_transition_tree_internal(this, callback, &raw mut no_gc);
    }

    #[inline]
    pub unsafe fn encoding(this: *mut Self) -> TransitionsAccessorEncoding { (*this).encoding }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionArray {
    pub base: WeakFixedArray,
}
const _: () = assert!(TransitionArray::PROTO_TRANSITION_HEADER_SIZE == 1);

impl TransitionArray {
    /// Do linear search for small arrays, and for searches in the background
    /// thread.
    pub const MAX_ELEMENTS_FOR_LINEAR_SEARCH: i32 = 32;

    pub const NOT_FOUND: i32 = -1;

    /// Layout for full transition arrays.
    pub const PROTOTYPE_TRANSITIONS_INDEX: i32 = 0;

    pub const SIDE_STEP_TRANSITIONS_INDEX: i32 = 1;

    pub const TRANSITION_LENGTH_INDEX: i32 = 2;

    pub const FIRST_INDEX: u32 = 3;

    /// Layout of map transition entries in full transition arrays.
    pub const ENTRY_KEY_INDEX: i32 = 0;

    pub const ENTRY_TARGET_INDEX: i32 = 1;

    pub const ENTRY_SIZE: i32 = 2;

    /// Conversion from transition number to array indices.
    #[inline]
    pub unsafe fn to_key_index(transition_number: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        (Self::FIRST_INDEX as i32)
            .wrapping_add(transition_number.wrapping_mul(Self::ENTRY_SIZE))
            .wrapping_add(Self::ENTRY_KEY_INDEX)
    }

    #[inline]
    pub unsafe fn to_target_index(transition_number: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        (Self::FIRST_INDEX as i32)
            .wrapping_add(transition_number.wrapping_mul(Self::ENTRY_SIZE))
            .wrapping_add(Self::ENTRY_TARGET_INDEX)
    }

    /// ===== PROTOTYPE TRANSITIONS =====
    /// Cache format:
    ///    0: finger - index of the first free cell in the cache
    ///    1 + i: target map
    pub const PROTO_TRANSITION_HEADER_SIZE: u32 = 1;

    pub const MAX_CACHED_PROTOTYPE_TRANSITIONS: u32 = 256;

    pub const PROTO_TRANSITION_NUMBER_OF_ENTRIES_OFFSET: u32 = 0;

    /// Returns the fixed array length required to hold number_of_transitions
    /// transitions.
    #[inline]
    pub unsafe fn length_for(number_of_transitions: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        Self::to_key_index(number_of_transitions)
    }
}

rt::forward!(TransitionArray as ToKeyIndex: to_key_index(transition_number: i32) -> i32 = Self::to_key_index);

impl TransitionsAccessor {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    // DCHECK_EQ(FullTransitionArray, get_encoding(isolate, raw_transitions));
    pub unsafe fn get_transition_array(
        isolate: *mut Isolate,
        raw_transitions: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> Tagged<TransitionArray> {
        cast::<TransitionArray, HeapObject, _, _>(raw_transitions.base.get_heap_object_assume_strong())
    }

    #[inline]
    pub unsafe fn get_transition_array_map(isolate: *mut Isolate, map: DirectHandle<Map>) -> Tagged<TransitionArray> {
        let raw_transitions = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(map.arrow().arrow().arrow(), ACQUIRE_LOAD));
        Self::get_transition_array(isolate, raw_transitions)
    }

    #[inline]
    pub unsafe fn transitions(this: *mut Self) -> Tagged<TransitionArray> {
        Self::get_transition_array((*this).isolate, (*this).raw_transitions)
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn has_prototype_transitions(this: *mut Self) -> bool {
        TaggedArrayBase::get_with_acquire_load_tag::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(&raw const (*this).base.base, Self::PROTOTYPE_TRANSITIONS_INDEX as u32, ACQUIRE_LOAD)
        .base
        .ne_strong(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn get_prototype_transitions(this: *mut Self) -> Tagged<WeakFixedArray> {
        rt::dcheck!(Self::has_prototype_transitions(this)); // Callers must check first.
        let prototype_transitions = TaggedObject::from_tagged_impl(
            TaggedArrayBase::get_with_acquire_load_tag::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(&raw const (*this).base.base, Self::PROTOTYPE_TRANSITIONS_INDEX as u32, ACQUIRE_LOAD)
            .base
            .get_heap_object_assume_strong()
            .base,
        );
        cast::<WeakFixedArray, Object, _, _>(prototype_transitions)
    }

    /// Accessors for side-step transitions.
    #[inline]
    pub unsafe fn has_side_step_transitions(this: *mut Self) -> bool {
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            &raw const (*this).base.base,
            Self::SIDE_STEP_TRANSITIONS_INDEX as u32,
        )
        .base
        .ne_strong(Smi::zero().base)
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn has_side_step_transitions(this: *mut Self) -> bool {
        if !matches!(Self::encoding(this), TransitionsAccessorEncoding::FullTransitionArray) {
            return false;
        }
        TransitionArray::has_side_step_transitions(Self::transitions(this).arrow())
    }

    #[inline]
    pub unsafe fn get_side_step_transition(this: *mut Self, kind: SideStepTransitionKind) -> TaggedObject {
        rt::dcheck!(Self::has_side_step_transitions(this));
        let res = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            TransitionArray::get_side_step_transitions(Self::transitions(this).arrow()).arrow()
                as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            SideStepTransition::index_of(kind) as u32,
        );
        if res.base.is_smi() {
            rt::dcheck!(
                res.base.eq_strong(SideStepTransition::EMPTY.base)
                    || res.base.eq_strong(SideStepTransition::UNREACHABLE.base)
            );
            return TaggedObject::from_tagged_impl(res.base.to_smi().base);
        }
        let mut target = TaggedHeapObject::new();
        if res.base.get_heap_object_if_weak_weak(&raw mut target) {
            return TaggedObject::from_tagged_impl(target.base);
        }
        rt::dcheck!(res.base.is_cleared_weak());
        TaggedObject::from_tagged_impl(SideStepTransition::EMPTY.base)
    }

    #[inline]
    pub unsafe fn set_side_step_transition(this: *mut Self, kind: SideStepTransitionKind, object: TaggedObject) {
        rt::dcheck!(Self::has_side_step_transitions(this));
        // DCHECK(object == SideStepTransition::UNREACHABLE || is_map(object) || IsCell(object));
        rt::dcheck!(!is_cell(object) || matches!(kind, SideStepTransitionKind::ObjectAssignValidityCell));
        rt::dcheck!((SideStepTransition::index_of(kind) as i128) < SideStepTransition::SIZE as i128);
        rt::dcheck!(SideStepTransition::index_of(kind) >= 0);
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            TransitionArray::get_side_step_transitions(Self::transitions(this).arrow()).arrow()
                as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            SideStepTransition::index_of(kind) as u32,
            make_weak_or_smi(object),
            DEFAULT_MODE,
        );
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn get_side_step_transitions(this: *mut Self) -> Tagged<WeakFixedArray> {
        rt::dcheck!(Self::has_side_step_transitions(this)); // Callers must check first.
        let transitions = TaggedObject::from_tagged_impl(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                &raw const (*this).base.base,
                Self::SIDE_STEP_TRANSITIONS_INDEX as u32,
            )
            .base
            .get_heap_object_assume_strong()
            .base,
        );
        cast::<WeakFixedArray, Object, _, _>(transitions)
    }

    #[inline]
    pub unsafe fn set_side_step_transitions(this: *mut Self, transitions: Tagged<WeakFixedArray>) {
        rt::dcheck!(is_weak_fixed_array_heap_object(transitions.base));
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            this as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::SIDE_STEP_TRANSITIONS_INDEX as u32,
            TaggedUnion::from_tagged(transitions),
            DEFAULT_MODE,
        );
    }

    #[inline]
    // DCHECK(transition_number < number_of_transitions());
    pub unsafe fn get_key_slot(this: *mut Self, transition_number: i32) -> CompressedHeapObjectSlot {
        CompressedHeapObjectSlot::with_slot(
            TaggedArrayBase::raw_field_of_element_at::<CompressedMaybeObjectSlot, MainCage>(
                &raw const (*this).base.base,
                Self::to_key_index(transition_number) as u32,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn set_prototype_transitions(this: *mut Self, transitions: Tagged<WeakFixedArray>) {
        rt::dcheck!(is_weak_fixed_array_heap_object(transitions.base));
        TaggedArrayBase::set_value_release_store_tag(
            this as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::PROTOTYPE_TRANSITIONS_INDEX as u32,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged(
                transitions,
            ),
            RELEASE_STORE,
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn number_of_prototype_transitions(proto_transitions: Tagged<WeakFixedArray>) -> u32 {
        if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            proto_transitions.arrow() as *const FixedArrayBase
        )) == 0
        {
            return 0;
        }
        let raw = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            proto_transitions.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::PROTO_TRANSITION_NUMBER_OF_ENTRIES_OFFSET,
        );
        let transitions = raw.base.to_smi().value();
        rt::dcheck!(transitions >= 0);
        transitions as u32
    }

    #[inline]
    // DCHECK(transition_number < number_of_transitions());
    pub unsafe fn get_key(this: *mut Self, transition_number: i32) -> Tagged<Name> {
        cast::<Name, HeapObject, _, _>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                &raw const (*this).base.base,
                Self::to_key_index(transition_number) as u32,
            )
            .base
            .get_heap_object_assume_strong(),
        )
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn get_key(this: *mut Self, transition_number: i32) -> Tagged<Name> {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => unreachable!(),
            TransitionsAccessorEncoding::WeakRef => {
                let map = cast::<Map, HeapObject, _, Tagged<Map>>(
                    (*this).raw_transitions.base.get_heap_object_assume_weak_weak(),
                );
                Self::get_simple_transition_key(map)
            }
            TransitionsAccessorEncoding::FullTransitionArray => {
                TransitionArray::get_key(Self::transitions(this).arrow(), transition_number)
            }
        }
    }
}

impl TransitionArray {
    /// Accessors for fetching instance transition at transition number.
    #[inline]
    pub unsafe fn set_key(this: *mut Self, transition_number: i32, key: Tagged<Name>) {
        rt::dcheck!(transition_number < Self::number_of_transitions(this));
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            this as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::to_key_index(transition_number) as u32,
            TaggedUnion::from_tagged(key),
            DEFAULT_MODE,
        );
    }

    #[inline]
    // DCHECK(transition_number < number_of_transitions());
    pub unsafe fn get_target_slot(this: *mut Self, transition_number: i32) -> CompressedHeapObjectSlot {
        CompressedHeapObjectSlot::with_slot(
            TaggedArrayBase::raw_field_of_element_at::<CompressedMaybeObjectSlot, MainCage>(
                &raw const (*this).base.base,
                Self::to_target_index(transition_number) as u32,
            )
            .base,
        )
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn get_target_details(name: Tagged<Name>, target: Tagged<Map>) -> PropertyDetails {
        rt::dcheck!(!Self::is_special_transition(get_read_only_roots(), name));
        let descriptor = Map::last_added(target.arrow());
        let descriptors = Map::instance_descriptors_with_acquire_load_tag(target.arrow(), ACQUIRE_LOAD);
        // Transitions are allowed only for the last added property.
        // DCHECK(descriptors->GetKey(descriptor)->Equals(name));
        DescriptorArray::get_details(descriptors.arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn get_simple_target_details(this: *mut Self, transition: Tagged<Map>) -> PropertyDetails {
        Map::get_last_descriptor_details(transition.arrow())
    }

    #[inline]
    pub unsafe fn get_simple_transition_key(transition: Tagged<Map>) -> Tagged<Name> {
        let descriptor = Map::last_added(transition.arrow());
        DescriptorArray::get_key(Map::instance_descriptors(transition.arrow()).arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn get_target_from_raw(
        raw: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> Tagged<Map> {
        cast::<Map, HeapObject, _, _>(raw.base.get_heap_object_assume_weak_weak())
    }
}

impl TransitionArray {
    #[inline]
    // DCHECK(transition_number < number_of_transitions());
    pub unsafe fn get_raw_target(
        this: *mut Self,
        transition_number: i32,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            &raw const (*this).base.base,
            Self::to_target_index(transition_number) as u32,
        )
    }

    #[inline]
    pub unsafe fn get_target(this: *mut Self, transition_number: i32) -> Tagged<Map> {
        let raw = Self::get_raw_target(this, transition_number);
        TransitionsAccessor::get_target_from_raw(raw)
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn get_target(this: *mut Self, transition_number: i32) -> Tagged<Map> {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => unreachable!(),
            TransitionsAccessorEncoding::WeakRef => {
                cast::<Map, HeapObject, _, Tagged<Map>>((*this).raw_transitions.base.get_heap_object_assume_weak_weak())
            }
            TransitionsAccessorEncoding::FullTransitionArray => {
                TransitionArray::get_target(Self::transitions(this).arrow(), transition_number)
            }
        }
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn set_raw_target(
        this: *mut Self,
        transition_number: i32,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        rt::dcheck!(transition_number < Self::number_of_transitions(this));
        rt::dcheck!(value.base.is_weak_or_cleared_weak());
        rt::dcheck!(value.base.is_cleared_weak() || is_map_heap_object(value.base.get_heap_object_assume_weak_weak()));
        rt::dcheck!(!value.base.is_cleared_weak());
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            this as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::to_target_index(transition_number) as u32,
            value,
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn get_target_if_exists(
        this: *mut Self,
        transition_number: i32,
        isolate: *mut Isolate,
        target: *mut Tagged<Map>,
    ) -> bool {
        let raw = Self::get_raw_target(this, transition_number);
        let mut heap_object = TaggedHeapObject::new();
        // If the raw target is a Smi, then this TransitionArray is in the process of
        // being deserialized, and doesn't yet have an initialized entry for this
        // transition.
        if raw.base.is_smi() {
            rt::dcheck!(Isolate::has_active_deserializer(isolate));
            // DCHECK_EQ(raw.to_smi(), Smi::uninitialized_deserialization_value());
            return false;
        }
        if raw.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) && is_undefined(heap_object) {
            return false;
        }
        *target = TransitionsAccessor::get_target_from_raw(raw);
        true
    }

    #[inline]
    pub unsafe fn search_name_for_testing(this: *mut Self, name: Tagged<Name>, out_insertion_index: *mut i32) -> i32 {
        Self::search_name(this, name, /* concurrent_search= */ false, out_insertion_index)
    }

    #[inline]
    pub unsafe fn search_and_get_target_for_testing(
        this: *mut Self,
        kind: PropertyKind,
        name: Tagged<Name>,
        attributes: PropertyAttributes,
    ) -> Tagged<Map> {
        Self::search_and_get_target(this, kind, name, attributes)
    }

    /// Search a non-property transition (like elements kind, observe or frozen
    /// transitions).
    #[inline]
    pub unsafe fn search_special(
        this: *mut Self,
        symbol: Tagged<Symbol>,
        concurrent_search: bool,
        out_insertion_index: *mut i32,
    ) -> i32 {
        Self::search_name(this, Tagged::from_tagged(symbol), concurrent_search, out_insertion_index)
    }

    /// Search a first transition for a given property name.
    #[inline]
    pub unsafe fn search_name(
        this: *mut Self,
        name: Tagged<Name>,
        concurrent_search: bool,
        out_insertion_index: *mut i32,
    ) -> i32 {
        rt::dcheck!(is_unique_name_name(name));
        if Self::number_of_transitions(this) == 0 {
            if !out_insertion_index.is_null() {
                *out_insertion_index = 0;
            }
            return Self::NOT_FOUND;
        }
        if Self::number_of_transitions(this) <= Self::MAX_ELEMENTS_FOR_LINEAR_SEARCH || concurrent_search {
            return Self::linear_search_name(this, name, out_insertion_index);
        }
        Self::binary_search_name(this, name, out_insertion_index)
    }

    #[inline]
    pub unsafe fn binary_search_name(this: *mut Self, name: Tagged<Name>, out_insertion_index: *mut i32) -> i32 {
        let end = Self::number_of_transitions(this);
        // Binary search must not be used for small number of descriptors since
        // the descriptor array is not sorted yet.
        rt::dcheck!(Self::MAX_ELEMENTS_FOR_LINEAR_SEARCH < end);
        let hash = Name::hash(name.arrow());
        // Find the first index whose key's hash is greater-than-or-equal-to the
        // search hash.
        let mut i = LOWER_BOUND
            .call_i32(IOTA.call(0, end), &raw const hash, rt::zeroed!(LessVoid), move |i: i32| -> u32 {
                let entry = Self::get_key(this, i);
                Name::hash(entry.arrow())
            })
            .deref();
        // There may have been hash collisions, so search for the name from the first
        // index until the first non-matching hash.
        while i < end {
            let entry = Self::get_key(this, i);
            if entry.base.base.eq(name.base.base) {
                return i;
            }
            let entry_hash = Name::hash(entry.arrow());
            if entry_hash != hash {
                if !out_insertion_index.is_null() {
                    *out_insertion_index = i + if entry_hash > hash { 0 } else { 1 };
                }
                return Self::NOT_FOUND;
            }
            i += 1;
        }
        if !out_insertion_index.is_null() {
            *out_insertion_index = end;
        }
        Self::NOT_FOUND
    }

    #[inline]
    pub unsafe fn linear_search_name(this: *mut Self, name: Tagged<Name>, out_insertion_index: *mut i32) -> i32 {
        let len = Self::number_of_transitions(this);
        for i in 0..len {
            if Self::get_key(this, i).base.base.eq(name.base.base) {
                return i;
            }
        }
        if !out_insertion_index.is_null() {
            *out_insertion_index = len;
        }
        Self::NOT_FOUND
    }
}

impl TransitionsAccessor {
    /// {concurrent_access} signals that the TransitionsAccessor will only be used
    /// in background threads. It acquires a reader lock for critical paths, as
    /// well as blocking the accessor from modifying the TransitionsArray.
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, map: Tagged<Map>, concurrent_access: bool) -> Self {
        let mut this = Self {
            isolate,
            map,
            raw_transitions: TaggedUnion::from_tagged_union_3::<UnionTransitionArray>(
                Map::raw_transitions_with_acquire_load_tag(map.arrow(), ACQUIRE_LOAD),
            ),
            encoding: TransitionsAccessorEncoding::PrototypeInfo,
            concurrent_access: false,
        };
        this.encoding = Self::get_encoding(this.isolate, this.raw_transitions);
        this.concurrent_access = concurrent_access;
        // DCHECK_IMPLIES(encoding == MigrationTarget, map->is_deprecated());
        this
    }

    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> i32 { TransitionArray::capacity(Self::transitions(this).arrow()) }

    #[inline]
    pub unsafe fn get_encoding(
        isolate: *mut Isolate,
        raw_transitions: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> TransitionsAccessorEncoding {
        let mut heap_object = TaggedHeapObject::new();
        if raw_transitions.base.is_smi() || raw_transitions.base.is_cleared_weak() {
            TransitionsAccessorEncoding::Uninitialized
        } else if raw_transitions.base.is_weak_weak() {
            TransitionsAccessorEncoding::WeakRef
        } else if raw_transitions.base.get_heap_object_if_strong_isolate::<{
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK
        }>(isolate, &raw mut heap_object)
        {
            if is_transition_array(heap_object) {
                TransitionsAccessorEncoding::FullTransitionArray
            } else if is_prototype_info_heap_object(heap_object) {
                TransitionsAccessorEncoding::PrototypeInfo
            } else if is_prototype_shared_closure_info_heap_object(heap_object) {
                TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            } else {
                TransitionsAccessorEncoding::MigrationTarget
            }
        } else {
            unreachable!()
        }
    }

    #[inline]
    pub unsafe fn get_encoding_map(isolate: *mut Isolate, map: DirectHandle<Map>) -> TransitionsAccessorEncoding {
        let raw_transitions = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(map.arrow().arrow().arrow(), ACQUIRE_LOAD));
        Self::get_encoding(isolate, raw_transitions)
    }

    #[inline]
    pub unsafe fn search_transition_isolate(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: Tagged<Name>,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> MaybeHandle<Map> {
        let result = Self::search_transition(&mut Self::new(isolate, map.deref(), false), name, kind, attributes);
        if result.base.is_null() {
            return MaybeHandle::new();
        }
        MaybeHandle::<Map>::with_object::<Tagged<Map>>(result, isolate)
    }

    #[inline]
    pub unsafe fn search_special_isolate(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: Tagged<Symbol>,
    ) -> MaybeHandle<Map> {
        let result = Self::search_special(&mut Self::new(isolate, map.deref(), false), name);
        if result.base.is_null() {
            return MaybeHandle::new();
        }
        MaybeHandle::<Map>::with_object::<Tagged<Map>>(result, isolate)
    }

    /// Convenient helper for calling from the main thread, for other cases
    /// use the instance method above.
    #[inline]
    pub unsafe fn get_prototype_transition_isolate(
        isolate: *mut Isolate,
        map: Tagged<Map>,
        prototype: TaggedObject,
    ) -> optional<Tagged<Map>> {
        // This helper is supposed to be used only from the main thread.
        rt::dcheck!(ThreadId::current().eq(Isolate::thread_id(isolate)));
        Self::get_prototype_transition(&mut Self::new(isolate, map, false), prototype)
    }
}

impl TransitionArray {
    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn number_of_transitions(this: *const Self) -> i32 {
        if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(&raw const (*this).base.base.base))
            < Self::FIRST_INDEX
        {
            return 0;
        }
        let transitions = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            &raw const (*this).base.base,
            Self::TRANSITION_LENGTH_INDEX as u32,
        )
        .base
        .to_smi()
        .value();
        rt::dcheck!(transitions >= 0);
        transitions
    }

    /// Compares two tuples <key, kind, attributes>, returns -1 if
    /// tuple1 is "less" than tuple2, 0 if tuple1 equal to tuple2 and 1 otherwise.
    #[inline]
    pub unsafe fn compare_keys(
        key1: Tagged<Name>,
        hash1: u32,
        kind1: PropertyKind,
        attributes1: PropertyAttributes,
        key2: Tagged<Name>,
        hash2: u32,
        kind2: PropertyKind,
        attributes2: PropertyAttributes,
    ) -> i32 {
        let cmp = Self::compare_names(key1, hash1, key2, hash2);
        if cmp != 0 {
            return cmp;
        }
        Self::compare_details(kind1, attributes1, kind2, attributes2)
    }

    /// Compares keys, returns -1 if key1 is "less" than key2,
    /// 0 if key1 equal to key2 and 1 otherwise.
    #[inline]
    pub unsafe fn compare_names(key1: Tagged<Name>, hash1: u32, key2: Tagged<Name>, hash2: u32) -> i32 {
        if key1.base.base.ne(key2.base.base) {
            // In case of hash collisions key1 is always "less" than key2.
            return if hash1 <= hash2 { -1 } else { 1 };
        }
        0
    }

    /// Compares two details, returns -1 if details1 is "less" than details2,
    /// 0 if details1 equal to details2 and 1 otherwise.
    #[inline]
    pub unsafe fn compare_details(
        kind1: PropertyKind,
        attributes1: PropertyAttributes,
        kind2: PropertyKind,
        attributes2: PropertyAttributes,
    ) -> i32 {
        if kind1 != kind2 {
            return if (kind1 as i32) < kind2 as i32 { -1 } else { 1 };
        }
        if attributes1 != attributes2 {
            return if (attributes1 as i32) < attributes2 as i32 { -1 } else { 1 };
        }
        0
    }

    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        transition_number: i32,
        key: Tagged<Name>,
        target: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            this as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::to_key_index(transition_number) as u32,
            TaggedUnion::from_tagged(key),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            this as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::to_target_index(transition_number) as u32,
            target,
            DEFAULT_MODE,
        );
    }

    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> i32 {
        let len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(&raw const (*this).base.base.base));
        if len <= Self::FIRST_INDEX {
            return 0;
        }
        ((len - Self::FIRST_INDEX) / Self::ENTRY_SIZE as u32) as i32
    }

    #[inline]
    pub unsafe fn set_number_of_transitions(this: *mut Self, number_of_transitions: i32) {
        rt::dcheck!(number_of_transitions <= Self::capacity(this));
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set(
            this as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::TRANSITION_LENGTH_INDEX as u32,
            Smi::from_int(number_of_transitions),
        );
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn is_expected_transition<Char: Copy>(
        this: *mut Self,
        transition_name: Tagged<Name>,
        transition_target: Tagged<Map>,
        key_chars: ConstVector<Char>,
    ) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        if Map::number_of_own_descriptors(transition_target.arrow()) == 0 {
            return false;
        }
        let details = Self::get_simple_target_details(this, transition_target);
        if !matches!(details.location(), PropertyLocation::Field) {
            return false;
        }
        // DCHECK_EQ(PropertyKind::Data, details.kind());
        if details.attributes() != NONE {
            return false;
        }
        if !is_string_heap_object(transition_name.base) {
            return false;
        }
        if !String::is_equal_to::<{ EqualityType::WholeString as i32 }, _>(
            cast::<String, Name, _, Tagged<String>>(transition_name).arrow(),
            key_chars,
        ) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn expected_transition<Char: Copy>(
        this: *mut Self,
        key_chars: ConstVector<Char>,
    ) -> pair<Handle<String>, Handle<Map>>
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => {
                pair::with_u1(Handle::<String>::null(), Handle::<Map>::null())
            }
            TransitionsAccessorEncoding::WeakRef => {
                let target = cast::<Map, HeapObject, _, Tagged<Map>>(
                    (*this).raw_transitions.base.get_heap_object_assume_weak_weak(),
                );
                let name = Self::get_simple_transition_key(target);
                if Self::is_expected_transition(this, name, target, key_chars) {
                    return pair::with_u1(
                        handle::<String, Tagged<String>>(
                            cast::<String, Name, _, Tagged<String>>(name),
                            (*this).isolate,
                        ),
                        handle::<Map, Tagged<Map>>(target, (*this).isolate),
                    );
                }
                pair::with_u1(Handle::<String>::null(), Handle::<Map>::null())
            }
            TransitionsAccessorEncoding::FullTransitionArray => {
                let array = cast::<TransitionArray, HeapObject, _, Tagged<TransitionArray>>(
                    (*this).raw_transitions.base.get_heap_object_assume_strong(),
                );
                let entries = TransitionArray::number_of_transitions(array.arrow());
                // Do linear search for small entries.
                let max_entries_for_linear_search: i32 = 8;
                if entries > max_entries_for_linear_search {
                    return pair::with_u1(Handle::<String>::null(), Handle::<Map>::null());
                }
                let mut i = entries.wrapping_sub(1);
                while i >= 0 {
                    let name = TransitionArray::get_key(array.arrow(), i);
                    let target = TransitionArray::get_target(array.arrow(), i);
                    if Self::is_expected_transition(this, name, target, key_chars) {
                        return pair::with_u1(
                            handle::<String, Tagged<String>>(
                                cast::<String, Name, _, Tagged<String>>(name),
                                (*this).isolate,
                            ),
                            handle::<Map, Tagged<Map>>(Self::get_target(this, i), (*this).isolate),
                        );
                    }
                    i -= 1;
                }
                pair::with_u1(Handle::<String>::null(), Handle::<Map>::null())
            }
        }
    }

    pub unsafe fn for_each_transition_with_key_no_with_key(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        callback: impl Fn(Tagged<Map>) + Copy,
        proto_transition_callback: impl Fn(Tagged<Map>) + Copy,
        side_step_transition_callback: impl Fn(TaggedObject) + Copy,
    ) {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => {}
            TransitionsAccessorEncoding::WeakRef => {
                let target = cast::<Map, HeapObject, _, Tagged<Map>>(
                    (*this).raw_transitions.base.get_heap_object_assume_weak_weak(),
                );
                callback(target);
            }
            TransitionsAccessorEncoding::FullTransitionArray => {
                rt::object!(
                    scope = MutexGuardIf::construct(
                        Isolate::full_transition_array_access((*this).isolate),
                        (*this).concurrent_access
                    )
                );
                let transition_array = Self::transitions(this);
                let num_transitions = TransitionArray::number_of_transitions(transition_array.arrow());
                for i in 0..num_transitions {
                    callback(Self::get_target(this, i));
                }
                if TransitionArray::has_prototype_transitions(Self::transitions(this).arrow()) {
                    let cache = TransitionArray::get_prototype_transitions(Self::transitions(this).arrow());
                    let length = TransitionArray::number_of_prototype_transitions(cache);
                    for i in 0..length {
                        let target = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                            cache.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                            TransitionArray::PROTO_TRANSITION_HEADER_SIZE + i,
                        );
                        let mut heap_object = TaggedHeapObject::new();
                        if target.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                            proto_transition_callback(cast::<Map, HeapObject, _, Tagged<Map>>(heap_object));
                        }
                    }
                }
                if TransitionArray::has_side_step_transitions(Self::transitions(this).arrow()) {
                    let cache = TransitionArray::get_side_step_transitions(Self::transitions(this).arrow());
                    let mut i = SideStepTransition::FIRST_MAP_IDX;
                    while i <= SideStepTransition::LAST_MAP_IDX {
                        let target = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                            cache.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                            i,
                        );
                        if target.base.is_weak_weak() || target.base.eq_strong(SideStepTransition::UNREACHABLE.base) {
                            side_step_transition_callback(target.base.get_heap_object_or_smi());
                        }
                        i += 1;
                    }
                }
            }
        }
    }

    pub unsafe fn for_each_transition_with_key_mutrtcvoid(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        callback: impl Fn(Tagged<Map>) + Copy,
        proto_transition_callback: impl Fn(Tagged<Map>) + Copy,
        side_step_transition_callback: *mut rt::c_void,
    ) {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => {}
            TransitionsAccessorEncoding::WeakRef => {
                let target = cast::<Map, HeapObject, _, Tagged<Map>>(
                    (*this).raw_transitions.base.get_heap_object_assume_weak_weak(),
                );
                callback(target);
            }
            TransitionsAccessorEncoding::FullTransitionArray => {
                rt::object!(
                    scope = MutexGuardIf::construct(
                        Isolate::full_transition_array_access((*this).isolate),
                        (*this).concurrent_access
                    )
                );
                let transition_array = Self::transitions(this);
                let num_transitions = TransitionArray::number_of_transitions(transition_array.arrow());
                for i in 0..num_transitions {
                    callback(Self::get_target(this, i));
                }
                if TransitionArray::has_prototype_transitions(Self::transitions(this).arrow()) {
                    let cache = TransitionArray::get_prototype_transitions(Self::transitions(this).arrow());
                    let length = TransitionArray::number_of_prototype_transitions(cache);
                    for i in 0..length {
                        let target = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                            cache.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                            TransitionArray::PROTO_TRANSITION_HEADER_SIZE + i,
                        );
                        let mut heap_object = TaggedHeapObject::new();
                        if target.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                            proto_transition_callback(cast::<Map, HeapObject, _, Tagged<Map>>(heap_object));
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn get_simple_transition(isolate: *mut Isolate, map: DirectHandle<Map>) -> Tagged<Map> {
        let raw_transitions = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(map.arrow().arrow().arrow(), ACQUIRE_LOAD));
        match Self::get_encoding(isolate, raw_transitions) {
            TransitionsAccessorEncoding::WeakRef => {
                cast::<Map, HeapObject, _, Tagged<Map>>(raw_transitions.base.get_heap_object_assume_weak_weak())
            }
            _ => <Tagged<Map>>::new(),
        }
    }

    pub unsafe fn has_simple_transition_to(this: *mut Self, map: Tagged<Map>) -> bool {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::WeakRef => {
                (*this).raw_transitions.base.get_heap_object_assume_weak_weak().base.eq(map.base.base)
            }
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget
            | TransitionsAccessorEncoding::FullTransitionArray => false,
        }
    }

    pub unsafe fn insert_helper(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        target: DirectHandle<Map>,
        flag: TransitionKindFlag,
    ) {
        rt::dcheck!(!matches!(flag, TransitionKindFlag::PROTOTYPE_TRANSITION));
        let encoding = Self::get_encoding_map(isolate, map);
        rt::dcheck!(!matches!(encoding, TransitionsAccessorEncoding::PrototypeInfo));
        Map::set_back_pointer(target.deref().arrow(), map.deref().base, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // If the map doesn't have any transitions at all yet, install the new one.
        if matches!(encoding, TransitionsAccessorEncoding::Uninitialized | TransitionsAccessorEncoding::MigrationTarget)
        {
            if matches!(flag, TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION) {
                Self::replace_transitions(
                    isolate,
                    map,
                    TaggedUnionMapTransitionArray::from_tagged_weak(make_weak(target.deref())),
                );
                return;
            }
            // If the flag requires a full TransitionArray, allocate one.
            let result = Factory::new_transition_array(Isolate::factory(isolate), 1, 0);
            TransitionArray::set(
                result.arrow().arrow().arrow(),
                0,
                name.deref(),
                TaggedUnion::from_tagged_weak(make_weak(target.deref())),
            );
            Self::replace_transitions_direct_handle(isolate, map, result);
            // DCHECK_EQ(FullTransitionArray, get_encoding(isolate, *result));
            return;
        }
        if matches!(encoding, TransitionsAccessorEncoding::WeakRef) {
            let mut simple_transition = Self::get_simple_transition(isolate, map);
            rt::dcheck!(!simple_transition.base.is_null());
            if matches!(flag, TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION) {
                let key = Self::get_simple_transition_key(simple_transition);
                let old_details = Map::get_last_descriptor_details(simple_transition.arrow());
                let new_details = Self::get_target_details(name.deref(), target.deref());
                if Name::equals(key.arrow(), name.deref())
                    && old_details.kind() == new_details.kind()
                    && old_details.attributes() == new_details.attributes()
                {
                    Self::replace_transitions(
                        isolate,
                        map,
                        TaggedUnionMapTransitionArray::from_tagged_weak(make_weak(target.deref())),
                    );
                    return;
                }
            }
            // Otherwise allocate a full TransitionArray with slack for a new entry.
            let result = Factory::new_transition_array(Isolate::factory(isolate), 1, 1);
            // Reload `simple_transition`. Allocations might have caused it to be
            // cleared.
            simple_transition = Self::get_simple_transition(isolate, map);
            if simple_transition.base.is_null() {
                TransitionArray::set(
                    result.arrow().arrow().arrow(),
                    0,
                    name.deref(),
                    TaggedUnion::from_tagged_weak(make_weak(target.deref())),
                );
                Self::replace_transitions_direct_handle(isolate, map, result);
                // DCHECK_EQ(FullTransitionArray, get_encoding(isolate, *result));
                return;
            }
            // Insert the original transition in index 0.
            TransitionArray::set(
                result.arrow().arrow().arrow(),
                0,
                Self::get_simple_transition_key(simple_transition),
                TaggedUnion::from_tagged_weak(make_weak(simple_transition)),
            );
            // Search for the correct index to insert the new transition.
            let mut insertion_index: i32 = 0;
            let index: i32 = if matches!(flag, TransitionKindFlag::SPECIAL_TRANSITION) {
                TransitionArray::search_special(
                    result.arrow().arrow().arrow(),
                    cast::<Symbol, Name, _, _>(name.deref()),
                    false,
                    &raw mut insertion_index,
                )
            } else {
                let details = Self::get_target_details(name.deref(), target.deref());
                TransitionArray::search(
                    result.arrow().arrow().arrow(),
                    details.kind(),
                    name.deref(),
                    details.attributes(),
                    &raw mut insertion_index,
                )
            };
            rt::dcheck!(index == NOT_FOUND);
            TransitionArray::set_number_of_transitions(result.arrow().arrow().arrow(), 2);
            if insertion_index == 0 {
                // If the new transition will be inserted in index 0, move the original
                // transition to index 1.
                TransitionArray::set(
                    result.arrow().arrow().arrow(),
                    1,
                    Self::get_simple_transition_key(simple_transition),
                    TaggedUnion::from_tagged_weak(make_weak(simple_transition)),
                );
            }
            TransitionArray::set_key(result.arrow().arrow().arrow(), insertion_index, name.deref());
            TransitionArray::set_raw_target(
                result.arrow().arrow().arrow(),
                insertion_index,
                TaggedUnion::from_tagged_weak(make_weak(target.deref())),
            );
            Self::replace_transitions_direct_handle(isolate, map, result);
            // DCHECK_EQ(FullTransitionArray, get_encoding(isolate, *result));
            return;
        }
        // At this point, we know that the map has a full TransitionArray.
        rt::dcheck!(matches!(encoding, TransitionsAccessorEncoding::FullTransitionArray));
        let mut insertion_index = NOT_FOUND;
        let is_special_transition = matches!(flag, TransitionKindFlag::SPECIAL_TRANSITION);
        // DCHECK_EQ(is_special_transition, is_special_transition(roots, *name));
        let details: PropertyDetails = if is_special_transition {
            PropertyDetails::empty(PropertyCellType::NO_CELL)
        } else {
            Self::get_target_details(name.deref(), target.deref())
        };
        let array = Self::get_transition_array_map(isolate, map);
        let mut number_of_transitions = TransitionArray::number_of_transitions(array.arrow());
        let index: i32 = if is_special_transition {
            TransitionArray::search_special(
                array.arrow(),
                cast::<Symbol, Name, _, _>(name.deref()),
                false,
                &raw mut insertion_index,
            )
        } else {
            TransitionArray::search(
                array.arrow(),
                details.kind(),
                name.deref(),
                details.attributes(),
                &raw mut insertion_index,
            )
        };
        // If an existing entry was found, overwrite it and return.
        if index != NOT_FOUND {
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
            TransitionArray::set_raw_target(
                array.arrow(),
                index,
                TaggedUnion::from_tagged_weak(make_weak(target.deref())),
            );
            return;
        }
        let mut new_nof = number_of_transitions.wrapping_add(1);
        let _cmp = cmp_le_impl_i32(new_nof, Self::MAX_NUMBER_OF_TRANSITIONS);
        rt::check!(_cmp, v8_fatal, c"new_nof <= kMaxNumberOfTransitions");
        rt::dcheck!(insertion_index >= 0);
        rt::dcheck!(insertion_index <= number_of_transitions);
        // If there is enough capacity, insert new entry into the existing array.
        if new_nof <= TransitionArray::capacity(array.arrow()) {
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
            TransitionArray::set_number_of_transitions(array.arrow(), new_nof);
            let mut i = number_of_transitions;
            while i > insertion_index {
                TransitionArray::set_key(array.arrow(), i, TransitionArray::get_key(array.arrow(), i - 1));
                TransitionArray::set_raw_target(
                    array.arrow(),
                    i,
                    TransitionArray::get_raw_target(array.arrow(), i - 1),
                );
                i -= 1;
            }
            TransitionArray::set_key(array.arrow(), insertion_index, name.deref());
            TransitionArray::set_raw_target(
                array.arrow(),
                insertion_index,
                TaggedUnion::from_tagged_weak(make_weak(target.deref())),
            );
            // The new size exceeds the threshold for linear search, sort the array
            // for binary search later.
            if new_nof == TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH + 1 {
                TransitionArray::sort(array.arrow(), false);
            }
            return;
        }
        // We're gonna need a bigger TransitionArray.
        let slack = Map::slack_for_array_size(number_of_transitions, Self::MAX_NUMBER_OF_TRANSITIONS);
        // TODO(375937549): Convert these to uint32_t.
        rt::dcheck!(new_nof >= 0);
        rt::dcheck!(slack >= 0);
        let result = Factory::new_transition_array(Isolate::factory(isolate), new_nof as u32, slack as u32);
        // The map's transition array may have shrunk during the allocation above as
        // it was weakly traversed, though it is guaranteed not to disappear. Trim the
        // result copy if needed, and recompute variables.
        let array = Self::get_transition_array_map(isolate, map);
        if TransitionArray::number_of_transitions(array.arrow()) != number_of_transitions {
            // DCHECK_LT(array->number_of_transitions(), number_of_transitions);
            let index: i32 = if is_special_transition {
                TransitionArray::search_special(
                    array.arrow(),
                    cast::<Symbol, Name, _, _>(name.deref()),
                    false,
                    &raw mut insertion_index,
                )
            } else {
                TransitionArray::search(
                    array.arrow(),
                    details.kind(),
                    name.deref(),
                    details.attributes(),
                    &raw mut insertion_index,
                )
            };
            let _cmp = cmp_eq_impl_i32(index, NOT_FOUND);
            rt::check!(_cmp, v8_fatal, c"index == kNotFound");
            rt::dcheck!(insertion_index >= 0);
            rt::dcheck!(insertion_index <= number_of_transitions);
            number_of_transitions = TransitionArray::number_of_transitions(array.arrow());
            new_nof = number_of_transitions.wrapping_add(1);
            TransitionArray::set_number_of_transitions(result.arrow().arrow().arrow(), new_nof);
        }
        if TransitionArray::has_prototype_transitions(array.arrow()) {
            TransitionArray::set_prototype_transitions(
                result.arrow().arrow().arrow(),
                TransitionArray::get_prototype_transitions(array.arrow()),
            );
        }
        if TransitionArray::has_side_step_transitions(array.arrow()) {
            TransitionArray::set_side_step_transitions(
                result.arrow().arrow().arrow(),
                TransitionArray::get_side_step_transitions(array.arrow()),
            );
        }
        rt::dcheck!(NOT_FOUND != insertion_index);
        let mut i: i32 = 0;
        while i < insertion_index {
            TransitionArray::set(
                result.arrow().arrow().arrow(),
                i,
                TransitionArray::get_key(array.arrow(), i),
                TransitionArray::get_raw_target(array.arrow(), i),
            );
            i += 1;
        }
        TransitionArray::set(
            result.arrow().arrow().arrow(),
            insertion_index,
            name.deref(),
            TaggedUnion::from_tagged_weak(make_weak(target.deref())),
        );
        for i in insertion_index..number_of_transitions {
            TransitionArray::set(
                result.arrow().arrow().arrow(),
                i + 1,
                TransitionArray::get_key(array.arrow(), i),
                TransitionArray::get_raw_target(array.arrow(), i),
            );
        }
        // The new size exceeds the threshold for linear search, sort the array
        // for binary search later.
        if new_nof == TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH + 1 {
            TransitionArray::sort(result.arrow().arrow().arrow(), false);
        }
        Self::replace_transitions_direct_handle(isolate, map, result);
    }

    pub unsafe fn search_transition(
        this: *mut Self,
        name: Tagged<Name>,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> Tagged<Map> {
        rt::dcheck!(is_unique_name_name(name));
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => <Tagged<Map>>::new(),
            TransitionsAccessorEncoding::WeakRef => {
                let map = cast::<Map, HeapObject, _, Tagged<Map>>(
                    (*this).raw_transitions.base.get_heap_object_assume_weak_weak(),
                );
                if !Self::is_matching_map(map, name, kind, attributes) {
                    return Tagged::new();
                }
                map
            }
            TransitionsAccessorEncoding::FullTransitionArray => {
                rt::object!(
                    guard = MutexGuardIf::construct(
                        Isolate::full_transition_array_access((*this).isolate),
                        (*this).concurrent_access
                    )
                );
                TransitionArray::search_and_get_target(Self::transitions(this).arrow(), kind, name, attributes)
            }
        }
    }

    /// Searches for a transition with a special symbol.
    pub unsafe fn search_special(this: *mut Self, name: Tagged<Symbol>) -> Tagged<Map> {
        if !matches!(Self::encoding(this), TransitionsAccessorEncoding::FullTransitionArray) {
            return Tagged::new();
        }
        rt::object!(
            guard = MutexGuardIf::construct(
                Isolate::full_transition_array_access((*this).isolate),
                (*this).concurrent_access
            )
        );
        let transition = TransitionArray::search_special(
            Self::transitions(this).arrow(),
            name,
            (*this).concurrent_access,
            ptr::null_mut(),
        );
        if transition == NOT_FOUND {
            return Tagged::new();
        }
        TransitionArray::get_target(Self::transitions(this).arrow(), transition)
    }

    /// Returns true for non-property transitions like elements kind, or
    /// or frozen/sealed transitions.
    pub unsafe fn is_special_transition(roots: ReadOnlyRoots, name: Tagged<Name>) -> bool {
        if !is_symbol_heap_object(name.base) {
            return false;
        }
        name.base.base.eq(roots.nonextensible_symbol().base.base.base)
            || name.base.base.eq(roots.sealed_symbol().base.base.base)
            || name.base.base.eq(roots.frozen_symbol().base.base.base)
            || name.base.base.eq(roots.elements_transition_symbol().base.base.base)
            || name.base.base.eq(roots.detached_symbol().base.base.base)
    }

    pub unsafe fn find_transition_to_field(this: *mut Self, name: DirectHandle<String>) -> MaybeHandle<Map> {
        // DCHECK(is_internalized_string(*name));
        let target = Self::search_transition(this, Tagged::from_tagged(name.deref()), PropertyKind::Data, NONE);
        if target.base.is_null() {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(Handle::with_object(target, (*this).isolate))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Find all transitions with given name and calls the callback.
    /// Neither GCs nor operations requiring Isolate::full_transition_array_access
    /// lock are allowed inside the callback.
    /// If any of the GC- or lock-requiring processing is necessary, it has to be
    /// done outside of the callback.
    pub unsafe fn for_each_transition_to(
        this: *mut Self,
        name: Tagged<Name>,
        callback: *const function<*const __policy_storage, *mut Tagged<Map>>,
        no_gc: *mut DisallowGarbageCollection,
    ) {
        rt::dcheck!(is_unique_name_name(name));
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => {}
            TransitionsAccessorEncoding::WeakRef => {
                let target = cast::<Map, HeapObject, _, Tagged<Map>>(
                    (*this).raw_transitions.base.get_heap_object_assume_weak_weak(),
                );
                let descriptor = Map::last_added(target.arrow());
                let descriptors = Map::instance_descriptors_with_acquire_load_tag(target.arrow(), ACQUIRE_LOAD);
                let key = DescriptorArray::get_key(descriptors.arrow(), descriptor);
                if key.base.base.eq(name.base.base) {
                    function::<*const __policy_storage, *mut Tagged<Map>>::call(callback, target);
                }
            }
            TransitionsAccessorEncoding::FullTransitionArray => {
                rt::object!(
                    guard = MutexGuardIf::construct(
                        Isolate::full_transition_array_access((*this).isolate),
                        (*this).concurrent_access
                    )
                );
                TransitionArray::for_each_transition_to(Self::transitions(this).arrow(), name, callback);
            }
        }
    }

    pub unsafe fn can_have_more_transitions(isolate: *mut Isolate, map: DirectHandle<Map>) -> bool {
        if Map::is_dictionary_map(map.arrow().arrow().arrow()) {
            return false;
        }
        let raw_transitions = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(map.arrow().arrow().arrow(), ACQUIRE_LOAD));
        if matches!(Self::get_encoding(isolate, raw_transitions), TransitionsAccessorEncoding::FullTransitionArray) {
            return TransitionArray::number_of_transitions(
                Self::get_transition_array(isolate, raw_transitions).arrow(),
            ) < Self::MAX_NUMBER_OF_TRANSITIONS;
        }
        true
    }

    pub unsafe fn is_matching_map(
        target: Tagged<Map>,
        name: Tagged<Name>,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> bool {
        let descriptor = Map::last_added(target.arrow());
        let descriptors = Map::instance_descriptors_with_acquire_load_tag(target.arrow(), ACQUIRE_LOAD);
        let key = DescriptorArray::get_key(descriptors.arrow(), descriptor);
        if key.base.base.ne(name.base.base) {
            return false;
        }
        PropertyDetails::has_kind_and_attributes(
            &mut DescriptorArray::get_details(descriptors.arrow(), descriptor),
            kind,
            attributes,
        )
    }
}

impl TransitionArray {
    pub unsafe fn compact_prototype_transition_array(isolate: *mut Isolate, array: Tagged<WeakFixedArray>) -> bool {
        let header = Self::PROTO_TRANSITION_HEADER_SIZE;
        let number_of_transitions = Self::number_of_prototype_transitions(array);
        if number_of_transitions == 0 {
            // Empty array cannot be compacted.
            return false;
        }
        let mut new_number_of_transitions: u32 = 0;
        for i in 0..number_of_transitions {
            let target = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                array.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                header + i,
            );
            rt::dcheck!(
                target.base.is_cleared_weak()
                    || (target.base.is_weak_weak() && is_map_heap_object(target.base.get_heap_object_weak()))
            );
            if !target.base.is_cleared_weak() {
                if new_number_of_transitions != i {
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                        array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        header.wrapping_add(new_number_of_transitions),
                        target,
                        DEFAULT_MODE,
                    );
                }
                new_number_of_transitions = new_number_of_transitions.wrapping_add(1);
            }
        }
        // Fill slots that became free with undefined value.
        let undefined =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged(
                FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>).deref(),
            );
        for i in new_number_of_transitions..number_of_transitions {
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                header + i,
                undefined,
                DEFAULT_MODE,
            );
        }
        if number_of_transitions != new_number_of_transitions {
            Self::set_number_of_prototype_transitions(array, new_number_of_transitions);
        }
        new_number_of_transitions < number_of_transitions
    }

    pub unsafe fn grow_prototype_transition_array(
        array: DirectHandle<WeakFixedArray>,
        mut new_capacity: u32,
        isolate: *mut Isolate,
    ) -> DirectHandle<WeakFixedArray> {
        // Grow array by factor 2 up to MaxCachedPrototypeTransitions.
        let array_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            array.arrow().arrow().arrow() as *const FixedArrayBase
        ));
        let capacity: u32 = if array_len >= Self::PROTO_TRANSITION_HEADER_SIZE {
            array_len - Self::PROTO_TRANSITION_HEADER_SIZE
        } else {
            0
        };
        new_capacity = Self::MAX_CACHED_PROTOTYPE_TRANSITIONS.min(new_capacity);
        rt::dcheck!(new_capacity > capacity);
        let grow_by = new_capacity.wrapping_sub(capacity);
        let new_array = Factory::copy_weak_fixed_array_and_grow(Isolate::factory(isolate), array, grow_by);
        if capacity == 0 {
            // There was no prototype transitions array before, so the size
            // couldn't be copied. Initialize it explicitly.
            Self::set_number_of_prototype_transitions(new_array.deref(), 0);
        }
        new_array
    }
}

impl TransitionsAccessor {
    /// ===== PROTOTYPE TRANSITIONS =====
    /// When you set the prototype of an object using the __proto__ accessor you
    /// need a new map for the object (the prototype is stored in the map).  In
    /// order not to multiply maps unnecessarily we store these as transitions in
    /// the original map.  That way we can transition to the same map if the same
    /// prototype is set, rather than creating a new map every time.  The
    /// transitions are in the form of a map where the keys are prototype objects
    /// and the values are the maps they transition to.
    /// put_prototype_transition can trigger GC.
    pub unsafe fn put_prototype_transition(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        prototype: DirectHandle<Object>,
        target_map: DirectHandle<Map>,
    ) -> bool {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // DCHECK(IsUndefined(map->get_back_pointer()));
        // DCHECK_NE(map->prototype(), *prototype);
        // DCHECK(is_map(Cast<HeapObject>(*prototype)->map()));
        // Only the main thread should write to transition arrays.
        rt::dcheck!(ThreadId::current().eq(Isolate::thread_id(isolate)));
        // It's OK to read the transition array without holding the
        // full_transition_array_access lock in read mode, since this is only called
        // in the main thread, and the main thread is the only writer. In addition, we
        // shouldn't GC while holding the lock, because it will cause a deadlock if a
        // background thread is waiting for the shared mutex outside of a safepoint.

        // Don't cache prototype transition if this map is either shared, or a map of
        // a prototype.
        if Map::is_prototype_map(map.arrow().arrow().arrow()) {
            return false;
        }
        if Map::is_dictionary_map(map.arrow().arrow().arrow()) || !V8_FLAGS.cache_prototype_transitions.to_value() {
            return false;
        }
        let header = TransitionArray::PROTO_TRANSITION_HEADER_SIZE;
        let mut cache = DirectHandle::with_object(
            Self::get_prototype_transitions(&mut Self::new(isolate, map.deref(), false)),
            isolate,
        );
        let cache_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            cache.arrow().arrow().arrow() as *const FixedArrayBase
        ));
        let capacity: u32 = if cache_len >= header { cache_len - header } else { 0 };
        let transitions = TransitionArray::number_of_prototype_transitions(cache.deref()).wrapping_add(1);
        if transitions > capacity {
            // Grow the array if compacting it doesn't free space.
            let compacted: bool = {
                let _guard = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
                TransitionArray::compact_prototype_transition_array(isolate, cache.deref())
            };
            if !compacted {
                if capacity == TransitionArray::MAX_CACHED_PROTOTYPE_TRANSITIONS {
                    return false;
                }
                cache =
                    TransitionArray::grow_prototype_transition_array(cache, 2u32.wrapping_mul(transitions), isolate);
                Self::set_prototype_transitions(isolate, map, cache);
            }
        }
        Map::set_back_pointer(
            target_map.arrow().arrow().arrow(),
            map.deref().base,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Reload number of transitions as they might have been compacted.
        let last = TransitionArray::number_of_prototype_transitions(cache.deref());
        let entry = header.wrapping_add(last);
        {
            let _guard = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                cache.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                entry,
                TaggedUnion::from_tagged_weak(make_weak(target_map.deref())),
                DEFAULT_MODE,
            );
            TransitionArray::set_number_of_prototype_transitions(cache.deref(), last.wrapping_add(1));
        }
        true
    }

    pub unsafe fn get_prototype_transition(this: *mut Self, prototype: TaggedObject) -> optional<Tagged<Map>> {
        if !matches!(Self::encoding(this), TransitionsAccessorEncoding::FullTransitionArray) {
            return optional::new();
        }
        rt::object!(
            guard = MutexGuardIf::construct(
                Isolate::full_transition_array_access((*this).isolate),
                (*this).concurrent_access
            )
        );
        let cache = Self::get_prototype_transitions(this);
        let length = TransitionArray::number_of_prototype_transitions(cache);
        for i in 0..length {
            let target = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                cache.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                TransitionArray::PROTO_TRANSITION_HEADER_SIZE + i,
            );
            rt::dcheck!(target.base.is_weak_or_cleared_weak());
            let mut heap_object = TaggedHeapObject::new();
            if target.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                let target_map = cast::<Map, HeapObject, _, Tagged<Map>>(heap_object);
                if Map::prototype(target_map.arrow()).base.base.eq(prototype.base) {
                    return optional::from_value(target_map);
                }
            }
        }
        optional::new()
    }

    pub unsafe fn get_prototype_transitions(this: *mut Self) -> Tagged<WeakFixedArray> {
        if !Self::has_prototype_transitions(this) {
            return Tagged::from_tagged_read_only(
                ReadOnlyRoots::from_isolate((*this).isolate).empty_weak_fixed_array(),
            );
        }
        TransitionArray::get_prototype_transitions(Self::transitions(this).arrow())
    }
}

impl TransitionArray {
    pub unsafe fn set_number_of_prototype_transitions(proto_transitions: Tagged<WeakFixedArray>, value: u32) {
        // DCHECK_NE(proto_transitions->ulength().value(), 0);
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set(
            proto_transitions.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::PROTO_TRANSITION_NUMBER_OF_ENTRIES_OFFSET,
            Smi::from_uint(value),
        );
    }
}

impl TransitionsAccessor {
    pub unsafe fn number_of_transitions(this: *mut Self) -> i32 {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => 0,
            TransitionsAccessorEncoding::WeakRef => 1,
            TransitionsAccessorEncoding::FullTransitionArray => {
                TransitionArray::number_of_transitions(Self::transitions(this).arrow())
            }
        }
    }

    pub unsafe fn has_prototype_transitions(this: *mut Self) -> bool {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget
            | TransitionsAccessorEncoding::WeakRef => false,
            TransitionsAccessorEncoding::FullTransitionArray => {
                TransitionArray::has_prototype_transitions(Self::transitions(this).arrow())
            }
        }
    }

    /// During the first-time Map::Update and Map::try_update, the migration target
    /// map could be cached in the raw_transitions slot of the old map that is
    /// deprecated from the map transition tree. The next time old map is updated,
    /// we will check this cache slot as a shortcut to get the migration target
    /// map.
    pub unsafe fn set_migration_target(isolate: *mut Isolate, map: DirectHandle<Map>, migration_target: Tagged<Map>) {
        // We only cache the migration target for maps with empty transitions for GC's
        // sake.
        if !matches!(Self::get_encoding_map(isolate, map), TransitionsAccessorEncoding::Uninitialized) {
            return;
        }
        // DCHECK(map->is_deprecated());
        Map::set_raw_transitions_release_store_tag(
            map.arrow().arrow().arrow(),
            TaggedUnion::from_tagged(migration_target),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn get_migration_target(this: *mut Self) -> Tagged<Map> {
        if matches!(Self::encoding(this), TransitionsAccessorEncoding::MigrationTarget) {
            return cast::<Map, UnionTransitionArray, _, _>(Map::raw_transitions_with_acquire_load_tag(
                (*this).map.arrow(),
                ACQUIRE_LOAD,
            ));
        }
        Tagged::new()
    }

    #[inline]
    pub unsafe fn replace_transitions(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_transitions: TaggedUnionMapTransitionArray,
    ) {
        Map::set_raw_transitions_release_store_tag(
            map.arrow().arrow().arrow(),
            TaggedUnion::from_tagged_union_3::<Union3<TransitionArray, Map, Weak<Map>>>(new_transitions),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn replace_transitions_direct_handle(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_transitions: DirectHandle<TransitionArray>,
    ) {
        Self::replace_transitions(isolate, map, TaggedUnionMapTransitionArray::from_tagged(new_transitions.deref()));
    }

    pub unsafe fn set_prototype_transitions(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        proto_transitions: DirectHandle<WeakFixedArray>,
    ) {
        Self::ensure_has_full_transition_array(isolate, map);
        TransitionArray::set_prototype_transitions(
            Self::get_transition_array(
                isolate,
                TaggedUnion::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(
                    map.arrow().arrow().arrow(),
                    ACQUIRE_LOAD,
                )),
            )
            .arrow(),
            proto_transitions.deref(),
        );
    }

    pub unsafe fn ensure_has_full_transition_array(isolate: *mut Isolate, map: DirectHandle<Map>) {
        let mut encoding = Self::get_encoding(
            isolate,
            TaggedUnion::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(
                map.arrow().arrow().arrow(),
                ACQUIRE_LOAD,
            )),
        );
        if matches!(encoding, TransitionsAccessorEncoding::FullTransitionArray) {
            return;
        }
        let nof = if matches!(
            encoding,
            TransitionsAccessorEncoding::Uninitialized | TransitionsAccessorEncoding::MigrationTarget
        ) {
            0i32
        } else {
            1i32
        } as u32;
        let result = Factory::new_transition_array(Isolate::factory(isolate), nof, 0);
        // Reload encoding after possible GC.
        encoding = Self::get_encoding(
            isolate,
            TaggedUnion::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(
                map.arrow().arrow().arrow(),
                ACQUIRE_LOAD,
            )),
        );
        if nof == 1 {
            if matches!(encoding, TransitionsAccessorEncoding::Uninitialized) {
                // If allocation caused GC and cleared the target, trim the new array.
                TransitionArray::set_number_of_transitions(result.arrow().arrow().arrow(), 0);
            } else {
                // Otherwise populate the new array.
                let target = Self::get_simple_transition(isolate, map);
                let key = Self::get_simple_transition_key(target);
                TransitionArray::set(
                    result.arrow().arrow().arrow(),
                    0,
                    key,
                    TaggedUnion::from_tagged_weak(make_weak(target)),
                );
            }
        }
        Self::replace_transitions_direct_handle(isolate, map, result);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn traverse_transition_tree_internal(
        this: *mut Self,
        callback: *const function<*const __policy_storage, *mut Tagged<Map>>,
        no_gc: *mut DisallowGarbageCollection,
    ) {
        // Mostly arbitrary but more than enough to run the test suite in static
        // memory.
        rt::object!(
            SmallVector<Tagged<Map>, 16>,
            stack = <SmallVector<Tagged<Map>, 16>>::construct::<{ INLINE_SIZE_16 }>()
        );
        SmallVector::emplace_back(stack, &raw mut (*this).map);
        // Pre-order iterative depth-first-search.
        while !SmallVector::empty(stack) {
            let current_map = *SmallVector::back_mut(stack);
            SmallVector::pop_back(stack, 1);
            function::<*const __policy_storage, *mut Tagged<Map>>::call(callback, current_map);
            let raw_transitions = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(current_map.arrow(), ACQUIRE_LOAD));
            let encoding = Self::get_encoding((*this).isolate, raw_transitions);
            match encoding {
                TransitionsAccessorEncoding::PrototypeInfo
                | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
                | TransitionsAccessorEncoding::Uninitialized
                | TransitionsAccessorEncoding::MigrationTarget => {}
                TransitionsAccessorEncoding::WeakRef => {
                    SmallVector::emplace_back(
                        stack,
                        &mut cast::<Map, HeapObject, _, Tagged<Map>>(
                            raw_transitions.base.get_heap_object_assume_weak_weak(),
                        ),
                    );
                }
                TransitionsAccessorEncoding::FullTransitionArray => {
                    let transitions = cast::<TransitionArray, HeapObject, _, Tagged<TransitionArray>>(
                        raw_transitions.base.get_heap_object_assume_strong(),
                    );
                    if TransitionArray::has_prototype_transitions(transitions.arrow()) {
                        let proto_trans = TransitionArray::get_prototype_transitions(transitions.arrow());
                        let length = TransitionArray::number_of_prototype_transitions(proto_trans);
                        for i in 0..length {
                            let index = TransitionArray::PROTO_TRANSITION_HEADER_SIZE + i;
                            let target = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                                proto_trans.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                                index,
                            );
                            let mut heap_object = TaggedHeapObject::new();
                            if target.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                                SmallVector::emplace_back(
                                    stack,
                                    &mut cast::<Map, HeapObject, _, Tagged<Map>>(heap_object),
                                );
                                // DCHECK(target.IsCleared());
                            }
                        }
                    }
                    let mut i: i32 = 0;
                    while i < TransitionArray::number_of_transitions(transitions.arrow()) {
                        SmallVector::emplace_back(stack, &mut TransitionArray::get_target(transitions.arrow(), i));
                        i += 1;
                    }
                }
            }
        }
    }
}

impl TransitionArray {
    // Private non-static helper functions (operating on full transition arrays).

    pub unsafe fn search_details(
        this: *mut Self,
        mut transition: i32,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        out_insertion_index: *mut i32,
    ) -> i32 {
        let nof_transitions = Self::number_of_transitions(this);
        rt::dcheck!(transition < nof_transitions);
        let key = Self::get_key(this, transition);
        while transition < nof_transitions && Self::get_key(this, transition).base.base.eq(key.base.base) {
            let target = Self::get_target(this, transition);
            let target_details = TransitionsAccessor::get_target_details(key, target);
            let cmp = Self::compare_details(kind, attributes, target_details.kind(), target_details.attributes());
            if cmp == 0 {
                return transition;
            } else if cmp < 0 {
                break;
            }
            transition += 1;
        }
        if !out_insertion_index.is_null() {
            *out_insertion_index = transition;
        }
        Self::NOT_FOUND
    }

    pub unsafe fn search_details_and_get_target(
        this: *mut Self,
        mut transition: i32,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> Tagged<Map> {
        let nof_transitions = Self::number_of_transitions(this);
        rt::dcheck!(transition < nof_transitions);
        let key = Self::get_key(this, transition);
        while transition < nof_transitions && Self::get_key(this, transition).base.base.eq(key.base.base) {
            let target = Self::get_target(this, transition);
            let target_details = TransitionsAccessor::get_target_details(key, target);
            let cmp = Self::compare_details(kind, attributes, target_details.kind(), target_details.attributes());
            if cmp == 0 {
                return target;
            } else if cmp < 0 {
                break;
            }
            transition += 1;
        }
        Tagged::new()
    }

    /// Search a  transition for a given kind, property name and attributes.
    pub unsafe fn search(
        this: *mut Self,
        kind: PropertyKind,
        name: Tagged<Name>,
        attributes: PropertyAttributes,
        out_insertion_index: *mut i32,
    ) -> i32 {
        let transition = Self::search_name(this, name, false, out_insertion_index);
        if transition == Self::NOT_FOUND {
            return Self::NOT_FOUND;
        }
        Self::search_details(this, transition, kind, attributes, out_insertion_index)
    }

    pub unsafe fn search_and_get_target(
        this: *mut Self,
        kind: PropertyKind,
        name: Tagged<Name>,
        attributes: PropertyAttributes,
    ) -> Tagged<Map> {
        let transition = Self::search_name(this, name, false, ptr::null_mut());
        if transition == Self::NOT_FOUND {
            return Tagged::new();
        }
        Self::search_details_and_get_target(this, transition, kind, attributes)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Find all transitions with given name and calls the callback.
    pub unsafe fn for_each_transition_to(
        this: *mut Self,
        name: Tagged<Name>,
        callback: *const function<*const __policy_storage, *mut Tagged<Map>>,
    ) {
        let mut transition = Self::search_name(this, name, false, ptr::null_mut());
        if transition == Self::NOT_FOUND {
            return;
        }
        let nof_transitions = Self::number_of_transitions(this);
        rt::dcheck!(transition < nof_transitions);
        let key = Self::get_key(this, transition);
        while transition < nof_transitions && Self::get_key(this, transition).base.base.eq(key.base.base) {
            let target = Self::get_target(this, transition);
            function::<*const __policy_storage, *mut Tagged<Map>>::call(callback, target);
            transition += 1;
        }
    }

    pub unsafe fn sort(this: *mut Self, force: bool) {
        // In-place insertion sort.
        let length = Self::number_of_transitions(this);
        // After rehashing, the arrays are no longer in hash-sorted order.
        // In this case, we need to force a re-sort even for small arrays,
        // so that subsequent linear searches can find the correct transition
        // and avoid inserting duplicates.
        if !force && length <= Self::MAX_ELEMENTS_FOR_LINEAR_SEARCH {
            return;
        }
        let roots = get_read_only_roots();
        for i in 1..length {
            let key = Self::get_key(this, i);
            let target = Self::get_raw_target(this, i);
            let mut kind = PropertyKind::Data;
            let mut attributes = NONE;
            if !TransitionsAccessor::is_special_transition(roots, key) {
                let target_map = TransitionsAccessor::get_target_from_raw(target);
                let details = TransitionsAccessor::get_target_details(key, target_map);
                kind = details.kind();
                attributes = details.attributes();
            }
            let mut j = i - 1;
            while j >= 0 {
                let temp_key = Self::get_key(this, j);
                let temp_target = Self::get_raw_target(this, j);
                let mut temp_kind = PropertyKind::Data;
                let mut temp_attributes = NONE;
                if !TransitionsAccessor::is_special_transition(roots, temp_key) {
                    let temp_target_map = TransitionsAccessor::get_target_from_raw(temp_target);
                    let details = TransitionsAccessor::get_target_details(temp_key, temp_target_map);
                    temp_kind = details.kind();
                    temp_attributes = details.attributes();
                }
                let cmp = Self::compare_keys(
                    temp_key,
                    Name::hash(temp_key.arrow()),
                    temp_kind,
                    temp_attributes,
                    key,
                    Name::hash(key.arrow()),
                    kind,
                    attributes,
                );
                if cmp > 0 {
                    Self::set_key(this, j.wrapping_add(1), temp_key);
                    Self::set_raw_target(this, j.wrapping_add(1), temp_target);
                } else {
                    break;
                }
                j -= 1;
            }
            Self::set_key(this, j.wrapping_add(1), key);
            Self::set_raw_target(this, j.wrapping_add(1), target);
        }
        // DCHECK(IsSortedNoDuplicates());
    }
}

impl TransitionsAccessor {
    pub unsafe fn has_integrity_level_transition_to(
        this: *mut Self,
        to: Tagged<Map>,
        out_symbol: *mut Tagged<Symbol>,
        out_integrity_level: *mut PropertyAttributes,
    ) -> bool {
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        if Self::search_special(this, Tagged::from_tagged_read_only(roots.frozen_symbol())).base.base.eq(to.base.base) {
            if !out_integrity_level.is_null() {
                *out_integrity_level = FROZEN;
            }
            if !out_symbol.is_null() {
                Tagged::assign::<ReadOnly<Symbol>, _>(out_symbol, roots.frozen_symbol());
            }
        } else if Self::search_special(this, Tagged::from_tagged_read_only(roots.sealed_symbol()))
            .base
            .base
            .eq(to.base.base)
        {
            if !out_integrity_level.is_null() {
                *out_integrity_level = SEALED;
            }
            if !out_symbol.is_null() {
                Tagged::assign::<ReadOnly<Symbol>, _>(out_symbol, roots.sealed_symbol());
            }
        } else if Self::search_special(this, Tagged::from_tagged_read_only(roots.nonextensible_symbol()))
            .base
            .base
            .eq(to.base.base)
        {
            if !out_integrity_level.is_null() {
                *out_integrity_level = NONE;
            }
            if !out_symbol.is_null() {
                Tagged::assign::<ReadOnly<Symbol>, _>(out_symbol, roots.nonextensible_symbol());
            }
        } else {
            return false;
        }
        true
    }

    pub unsafe fn ensure_has_side_step_transitions(isolate: *mut Isolate, map: DirectHandle<Map>) {
        Self::ensure_has_full_transition_array(isolate, map);
        let transitions = Self::get_transition_array(
            isolate,
            TaggedUnion::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions(map.arrow().arrow().arrow())),
        );
        if TransitionArray::has_side_step_transitions(transitions.arrow()) {
            return;
        }
        TransitionArray::create_side_step_transitions(
            isolate,
            direct_handle_tagged::<TransitionArray, Tagged<TransitionArray>>(transitions, isolate),
        );
    }
}

impl TransitionArray {
    pub unsafe fn create_side_step_transitions(isolate: *mut Isolate, transitions: DirectHandle<Self>) {
        // DCHECK(!transitions->has_side_step_transitions());  // Callers must check first.
        let result = DirectHandle::from_handle(WeakFixedArray::make_isolate(
            isolate,
            SideStepTransition::SIZE,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle_smi(direct_handle_tagged::<Smi, TaggedSmi>(
                SideStepTransition::EMPTY,
                isolate,
            )),
        ));
        Self::set_side_step_transitions(transitions.arrow().arrow().arrow(), result.deref());
    }
}

pub unsafe fn print_side_step_transition_kind(os: *mut ostream, sidestep: SideStepTransitionKind) -> *mut ostream {
    match sidestep {
        SideStepTransitionKind::ObjectAssignValidityCell => {
            print_str(os, c"Object.assign-validity-cell".as_ptr());
        }
        SideStepTransitionKind::ObjectAssign => {
            print_str(os, c"Object.assign-map".as_ptr());
        }
        SideStepTransitionKind::CloneObject => {
            print_str(os, c"Clone-object-IC-map".as_ptr());
        }
    }
    os
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/transitions.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
