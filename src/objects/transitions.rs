// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/transitions-inl.h, src/objects/transitions.cc, src/objects/transitions.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::ranges_lower_bound::lower_bound;
use crate::lib::__functional::operations::less;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__ranges::iota_view::iota;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::mutex::{MutexGuard, MutexGuardIf};
use crate::src::base::small_vector::SmallVector_Tagged_Map_16;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{Vector_const_u16, Vector_const_u8};
use crate::src::common::assert_scope::{AllowJSObjectModification, DisallowGarbageCollection};
use crate::src::common::globals::{allocation_type, kAcquireLoad, kNotFound, kReleaseStore};
use crate::src::copies::base::logging::CmpEQImpl_i32_ResultSentinel;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_4630d;
use crate::src::copies::lib::__optional::optional::optional_Tagged_Map;
use crate::src::copies::lib::__utility::pair::pair_Handle_String__Handle_Map;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, DirectHandle_TransitionArray,
    DirectHandle_WeakFixedArray, Handle_Map, Handle_String_, direct_handle_Smi, direct_handle_TransitionArray,
    handle_Map, handle_String_,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeHandle_Map};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_Map_HeapObject_Tagged, Cast_Map_a853, Cast_Name_HeapObject_Tagged, Cast_String__Name_Tagged,
    Cast_Symbol_Name_Tagged, Cast_TransitionArray_76be, Cast_WeakFixedArray_Object_Tagged,
};
use crate::src::objects::compressed_slots::CompressedHeapObjectSlot;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array::{TaggedArrayBase_WeakFixedArray_MaybeObject, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    IsPrototypeInfo_Tagged_HeapObject, IsPrototypeSharedClosureInfo_Tagged_HeapObject, IsString_Tagged_HeapObject,
    IsSymbol_Tagged_HeapObject, IsTransitionArray,
};
use crate::src::objects::map::{Map, Map_DeprecateTransitionTreeImpl_Lambda};
use crate::src::objects::map_updater::{MapUpdater_UpdateFieldType_Lambda_1297, MapUpdater_UpdateFieldType_Lambda_1298};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    SIMPLE_PROPERTY_TRANSITION, SPECIAL_TRANSITION, TransitionKindFlag, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::property_details::{
    FROZEN, NONE, PropertyAttributes, PropertyDetails, PropertyKind, SEALED, property_cell_type, property_kind,
    property_location,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeWeakOrSmi_Object, MakeWeak_Map, Tagged_9f24, Tagged_HeapObject, Tagged_Map, Tagged_MaybeObject, Tagged_Name,
    Tagged_Object, Tagged_Smi, Tagged_Symbol, Tagged_TransitionArray, Tagged_WeakFixedArray, Tagged_a6bc,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};

impl TransitionsAccessor {
    // static
    #[inline]
    pub unsafe fn GetTransitionArray_Tagged_MaybeObject(
        isolate: *mut Isolate,
        raw_transitions: Tagged_MaybeObject,
    ) -> Tagged_TransitionArray {
        Cast_TransitionArray_76be(raw_transitions.base.GetHeapObjectAssumeStrong(), SourceLocation::CurrentIfDebug())
    }

    // static
    #[inline]
    pub unsafe fn GetTransitionArray(isolate: *mut Isolate, map: DirectHandle_Map) -> Tagged_TransitionArray {
        let raw_transitions = Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(
            map.op_arrow().op_arrow().op_arrow(),
            kAcquireLoad,
        ));
        Self::GetTransitionArray_Tagged_MaybeObject(isolate, raw_transitions)
    }

    #[inline]
    pub unsafe fn transitions(this: *mut Self) -> Tagged_TransitionArray {
        Self::GetTransitionArray_Tagged_MaybeObject((*this).isolate_, (*this).raw_transitions_)
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn HasPrototypeTransitions(this: *mut Self) -> bool {
        TaggedArrayBase_WeakFixedArray_MaybeObject::get_AcquireLoadTag(
            &raw const (*this).base.base,
            Self::kPrototypeTransitionsIndex as u32,
            kAcquireLoad,
        )
        .base
        .op_ne_1_usize(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn GetPrototypeTransitions(this: *mut Self) -> Tagged_WeakFixedArray {
        let prototype_transitions = Tagged_Object::new_TaggedImpl_1_usize(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get_AcquireLoadTag(
                &raw const (*this).base.base,
                Self::kPrototypeTransitionsIndex as u32,
                kAcquireLoad,
            )
            .base
            .GetHeapObjectAssumeStrong()
            .base,
        );
        Cast_WeakFixedArray_Object_Tagged(prototype_transitions, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn HasSideStepTransitions(this: *mut Self) -> bool {
        TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            &raw const (*this).base.base,
            Self::kSideStepTransitionsIndex as u32,
        )
        .base
        .op_ne_1_usize(Smi::zero().base)
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn HasSideStepTransitions(this: *mut Self) -> bool {
        if Self::encoding(this) as i32 != Self::kFullTransitionArray as i32 {
            return false;
        }
        TransitionArray::HasSideStepTransitions(Self::transitions(this).op_arrow())
    }

    #[inline]
    pub unsafe fn GetSideStepTransition(this: *mut Self, kind: SideStepTransition_Kind) -> Tagged_Object {
        let res = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            TransitionArray::GetSideStepTransitions(Self::transitions(this).op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            SideStepTransition::index_of(kind) as u32,
        );
        if res.base.IsSmi() {
            return Tagged_Object::new_TaggedImpl_1_usize(res.base.ToSmi().base);
        }
        let mut target = Tagged_HeapObject::new();
        if res.base.GetHeapObjectIfWeak(&raw mut target) {
            return Tagged_Object::new_TaggedImpl_1_usize(target.base);
        }
        Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base)
    }

    #[inline]
    pub unsafe fn SetSideStepTransition(this: *mut Self, kind: SideStepTransition_Kind, object: Tagged_Object) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            TransitionArray::GetSideStepTransitions(Self::transitions(this).op_arrow()).op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            SideStepTransition::index_of(kind) as u32,
            MakeWeakOrSmi_Object(object),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn GetSideStepTransitions(this: *mut Self) -> Tagged_WeakFixedArray {
        let transitions = Tagged_Object::new_TaggedImpl_1_usize(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                &raw const (*this).base.base,
                Self::kSideStepTransitionsIndex as u32,
            )
            .base
            .GetHeapObjectAssumeStrong()
            .base,
        );
        Cast_WeakFixedArray_Object_Tagged(transitions, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn SetSideStepTransitions(this: *mut Self, transitions: Tagged_WeakFixedArray) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kSideStepTransitionsIndex as u32,
            Tagged_MaybeObject::new_WeakFixedArray(transitions),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn GetKeySlot(this: *mut Self, transition_number: i32) -> CompressedHeapObjectSlot {
        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(
            TaggedArrayBase_WeakFixedArray_MaybeObject::RawFieldOfElementAt(
                &raw const (*this).base.base,
                Self::ToKeyIndex(transition_number) as u32,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn SetPrototypeTransitions(this: *mut Self, transitions: Tagged_WeakFixedArray) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_ReleaseStoreTag(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kPrototypeTransitionsIndex as u32,
            Tagged_MaybeObject::new_WeakFixedArray(transitions),
            kReleaseStore,
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn NumberOfPrototypeTransitions(proto_transitions: Tagged_WeakFixedArray) -> u32 {
        if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*proto_transitions.op_arrow()).base.base,
        )) == 0
        {
            return 0;
        }
        let raw = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            proto_transitions.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kProtoTransitionNumberOfEntriesOffset,
        );
        let transitions: i32 = raw.base.ToSmi().value();
        transitions as u32
    }

    #[inline]
    pub unsafe fn GetKey(this: *mut Self, transition_number: i32) -> Tagged_Name {
        Cast_Name_HeapObject_Tagged(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                &raw const (*this).base.base,
                Self::ToKeyIndex(transition_number) as u32,
            )
            .base
            .GetHeapObjectAssumeStrong(),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn GetKey(this: *mut Self, transition_number: i32) -> Tagged_Name {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kWeakRef => {
                let map = Cast_Map_HeapObject_Tagged(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
                return Self::GetSimpleTransitionKey(map);
            }
            Self::kFullTransitionArray => {
                return TransitionArray::GetKey(Self::transitions(this).op_arrow(), transition_number);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn SetKey(this: *mut Self, transition_number: i32, key: Tagged_Name) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::ToKeyIndex(transition_number) as u32,
            Tagged_MaybeObject::new_Name(key),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn GetTargetSlot(this: *mut Self, transition_number: i32) -> CompressedHeapObjectSlot {
        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(
            TaggedArrayBase_WeakFixedArray_MaybeObject::RawFieldOfElementAt(
                &raw const (*this).base.base,
                Self::ToTargetIndex(transition_number) as u32,
            )
            .base,
        )
    }
}

impl TransitionsAccessor {
    // static
    #[inline]
    pub unsafe fn GetTargetDetails(name: Tagged_Name, target: Tagged_Map) -> PropertyDetails {
        let descriptor = Map::LastAdded(target.op_arrow());
        let descriptors = Map::instance_descriptors_AcquireLoadTag(target.op_arrow(), kAcquireLoad);
        DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn GetSimpleTargetDetails(this: *mut Self, transition: Tagged_Map) -> PropertyDetails {
        Map::GetLastDescriptorDetails(transition.op_arrow())
    }

    // static
    #[inline]
    pub unsafe fn GetSimpleTransitionKey(transition: Tagged_Map) -> Tagged_Name {
        let descriptor = Map::LastAdded(transition.op_arrow());
        DescriptorArray::GetKey(Map::instance_descriptors(transition.op_arrow()).op_arrow(), descriptor)
    }

    // static
    #[inline]
    pub unsafe fn GetTargetFromRaw(raw: Tagged_MaybeObject) -> Tagged_Map {
        Cast_Map_HeapObject_Tagged(raw.base.GetHeapObjectAssumeWeak(), SourceLocation::CurrentIfDebug())
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn GetRawTarget(this: *mut Self, transition_number: i32) -> Tagged_MaybeObject {
        TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            &raw const (*this).base.base,
            Self::ToTargetIndex(transition_number) as u32,
        )
    }

    #[inline]
    pub unsafe fn GetTarget(this: *mut Self, transition_number: i32) -> Tagged_Map {
        let raw = Self::GetRawTarget(this, transition_number);
        TransitionsAccessor::GetTargetFromRaw(raw)
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn GetTarget(this: *mut Self, transition_number: i32) -> Tagged_Map {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kWeakRef => {
                return Cast_Map_HeapObject_Tagged(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
            }
            Self::kFullTransitionArray => {
                return TransitionArray::GetTarget(Self::transitions(this).op_arrow(), transition_number);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn SetRawTarget(this: *mut Self, transition_number: i32, value: Tagged_MaybeObject) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::ToTargetIndex(transition_number) as u32,
            value,
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn GetTargetIfExists(
        this: *mut Self,
        transition_number: i32,
        isolate: *mut Isolate,
        target: *mut Tagged_Map,
    ) -> bool {
        let raw = Self::GetRawTarget(this, transition_number);
        let mut heap_object = Tagged_HeapObject::new();
        // If the raw target is a Smi, then this TransitionArray is in the process of
        // being deserialized, and doesn't yet have an initialized entry for this
        // transition.
        if raw.base.IsSmi() {
            return false;
        }
        if raw.base.GetHeapObjectIfStrong(&raw mut heap_object) && IsUndefined_Tagged_HeapObject(heap_object) {
            return false;
        }
        *target = TransitionsAccessor::GetTargetFromRaw(raw);
        true
    }

    #[inline]
    pub unsafe fn SearchNameForTesting(this: *mut Self, name: Tagged_Name, out_insertion_index: *mut i32) -> i32 {
        Self::SearchName(this, name, false, out_insertion_index)
    }

    #[inline]
    pub unsafe fn SearchAndGetTargetForTesting(
        this: *mut Self,
        kind: PropertyKind,
        name: Tagged_Name,
        attributes: PropertyAttributes,
    ) -> Tagged_Map {
        Self::SearchAndGetTarget(this, kind, name, attributes)
    }

    #[inline]
    pub unsafe fn SearchSpecial(
        this: *mut Self,
        symbol: Tagged_Symbol,
        concurrent_search: bool,
        out_insertion_index: *mut i32,
    ) -> i32 {
        Self::SearchName(this, Tagged_Name::new_Symbol(symbol), concurrent_search, out_insertion_index)
    }

    #[inline]
    pub unsafe fn SearchName(
        this: *mut Self,
        name: Tagged_Name,
        concurrent_search: bool,
        out_insertion_index: *mut i32,
    ) -> i32 {
        if Self::number_of_transitions(this) == 0 {
            if !out_insertion_index.is_null() {
                *out_insertion_index = 0;
            }
            return Self::kNotFound;
        }
        if Self::number_of_transitions(this) <= Self::kMaxElementsForLinearSearch || concurrent_search {
            return Self::LinearSearchName(this, name, out_insertion_index);
        }
        Self::BinarySearchName(this, name, out_insertion_index)
    }

    #[inline]
    pub unsafe fn BinarySearchName(this: *mut Self, name: Tagged_Name, out_insertion_index: *mut i32) -> i32 {
        let end = Self::number_of_transitions(this);
        let hash = Name::hash(name.op_arrow());
        // Find the first index whose key's hash is greater-than-or-equal-to the
        // search hash.
        let mut i: i32 = lower_bound
            .call_2ca2(
                iota.call_i32_i32_ref(0, end),
                &raw const hash,
                rt::zeroed!(less),
                TransitionArray_BinarySearchName_Lambda { this_: this },
            )
            .op_deref();
        // There may have been hash collisions, so search for the name from the first
        // index until the first non-matching hash.
        while i < end {
            let entry = Self::GetKey(this, i);
            if entry.base.base.op_eq_1_usize(name.base.base) {
                return i;
            }
            let entry_hash = Name::hash(entry.op_arrow());
            if entry_hash != hash {
                if !out_insertion_index.is_null() {
                    *out_insertion_index = i.wrapping_add(if entry_hash > hash { 0 } else { 1 });
                }
                return Self::kNotFound;
            }
            i = i.wrapping_add(1);
        }
        if !out_insertion_index.is_null() {
            *out_insertion_index = end;
        }
        Self::kNotFound
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionArray_BinarySearchName_Lambda {
    pub this_: *mut TransitionArray,
}

impl TransitionArray_BinarySearchName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) -> u32 {
        let entry = TransitionArray::GetKey((*this).this_, i);
        Name::hash(entry.op_arrow())
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn LinearSearchName(this: *mut Self, name: Tagged_Name, out_insertion_index: *mut i32) -> i32 {
        let len = Self::number_of_transitions(this);
        for i in 0..len {
            if Self::GetKey(this, i).base.base.op_eq_1_usize(name.base.base) {
                return i;
            }
        }
        if !out_insertion_index.is_null() {
            *out_insertion_index = len;
        }
        Self::kNotFound
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, map: Tagged_Map, concurrent_access: bool) -> Self {
        let mut this = Self {
            isolate_: isolate,
            map_: map,
            raw_transitions_: Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(
                map.op_arrow(),
                kAcquireLoad,
            )),
            encoding_: 0,
            concurrent_access_: false,
        };
        this.encoding_ = Self::GetEncoding_Tagged_MaybeObject(this.isolate_, this.raw_transitions_);
        this.concurrent_access_ = concurrent_access;
        this
    }

    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 { TransitionArray::Capacity(Self::transitions(this).op_arrow()) }

    // static
    #[inline]
    pub unsafe fn GetEncoding_Tagged_MaybeObject(
        isolate: *mut Isolate,
        raw_transitions: Tagged_MaybeObject,
    ) -> TransitionsAccessor_Encoding {
        let mut heap_object = Tagged_HeapObject::new();
        if raw_transitions.base.IsSmi() || raw_transitions.base.IsCleared() {
            Self::kUninitialized
        } else if raw_transitions.base.IsWeak() {
            Self::kWeakRef
        } else if raw_transitions.base.GetHeapObjectIfStrong_Isolate_ptr(isolate, &raw mut heap_object) {
            if IsTransitionArray(heap_object) {
                Self::kFullTransitionArray
            } else if IsPrototypeInfo_Tagged_HeapObject(heap_object) {
                Self::kPrototypeInfo
            } else if IsPrototypeSharedClosureInfo_Tagged_HeapObject(heap_object) {
                Self::kPrototypeSharedClosureInfo
            } else {
                Self::kMigrationTarget
            }
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    // static
    #[inline]
    pub unsafe fn GetEncoding(isolate: *mut Isolate, map: DirectHandle_Map) -> TransitionsAccessor_Encoding {
        let raw_transitions = Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(
            map.op_arrow().op_arrow().op_arrow(),
            kAcquireLoad,
        ));
        Self::GetEncoding_Tagged_MaybeObject(isolate, raw_transitions)
    }

    // static
    #[inline]
    pub unsafe fn SearchTransition_Isolate_ptr(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        name: Tagged_Name,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> MaybeHandle_Map {
        let result = Self::SearchTransition(&mut Self::new(isolate, map.op_deref(), false), name, kind, attributes);
        if result.base.is_null() {
            return MaybeHandle_Map::new();
        }
        MaybeHandle_Map::new_Tagged_Map(result, isolate)
    }

    // static
    #[inline]
    pub unsafe fn SearchSpecial_Isolate_ptr(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        name: Tagged_Symbol,
    ) -> MaybeHandle_Map {
        let result = Self::SearchSpecial(&mut Self::new(isolate, map.op_deref(), false), name);
        if result.base.is_null() {
            return MaybeHandle_Map::new();
        }
        MaybeHandle_Map::new_Tagged_Map(result, isolate)
    }

    // static
    #[inline]
    pub unsafe fn GetPrototypeTransition_Isolate_ptr(
        isolate: *mut Isolate,
        map: Tagged_Map,
        prototype: Tagged_Object,
    ) -> optional_Tagged_Map {
        Self::GetPrototypeTransition(&mut Self::new(isolate, map, false), prototype)
    }
}

impl TransitionArray {
    // TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn number_of_transitions(this: *const Self) -> i32 {
        if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(&raw const (*this).base.base.base))
            < Self::kFirstIndex
        {
            return 0;
        }
        let transitions: i32 = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            &raw const (*this).base.base,
            Self::kTransitionLengthIndex as u32,
        )
        .base
        .ToSmi()
        .value();
        transitions
    }

    #[inline]
    pub unsafe fn CompareKeys(
        key1: Tagged_Name,
        hash1: u32,
        kind1: PropertyKind,
        attributes1: PropertyAttributes,
        key2: Tagged_Name,
        hash2: u32,
        kind2: PropertyKind,
        attributes2: PropertyAttributes,
    ) -> i32 {
        let cmp = Self::CompareNames(key1, hash1, key2, hash2);
        if cmp != 0 {
            return cmp;
        }
        Self::CompareDetails(kind1, attributes1, kind2, attributes2)
    }

    #[inline]
    pub unsafe fn CompareNames(key1: Tagged_Name, hash1: u32, key2: Tagged_Name, hash2: u32) -> i32 {
        if key1.base.base.op_ne_1_usize(key2.base.base) {
            // In case of hash collisions key1 is always "less" than key2.
            return if hash1 <= hash2 { -1 } else { 1 };
        }
        0
    }

    #[inline]
    pub unsafe fn CompareDetails(
        kind1: PropertyKind,
        attributes1: PropertyAttributes,
        kind2: PropertyKind,
        attributes2: PropertyAttributes,
    ) -> i32 {
        if kind1 != kind2 {
            return if kind1 < kind2 { -1 } else { 1 };
        }
        if attributes1 as i32 != attributes2 as i32 {
            return if (attributes1 as i32) < attributes2 as i32 { -1 } else { 1 };
        }
        0
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, transition_number: i32, key: Tagged_Name, target: Tagged_MaybeObject) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::ToKeyIndex(transition_number) as u32,
            Tagged_MaybeObject::new_Name(key),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::ToTargetIndex(transition_number) as u32,
            target,
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }

    // TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 {
        let len =
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(&raw const (*this).base.base.base));
        if len <= Self::kFirstIndex {
            return 0;
        }
        (len.wrapping_sub(Self::kFirstIndex) / Self::kEntrySize as u32) as i32
    }

    #[inline]
    pub unsafe fn SetNumberOfTransitions(this: *mut Self, number_of_transitions: i32) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kTransitionLengthIndex as u32,
            Smi::FromInt(number_of_transitions),
        );
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn IsExpectedTransition_u8(
        this: *mut Self,
        transition_name: Tagged_Name,
        transition_target: Tagged_Map,
        key_chars: Vector_const_u8,
    ) -> bool {
        if Map::NumberOfOwnDescriptors(transition_target.op_arrow()) == 0 {
            return false;
        }
        let details = Self::GetSimpleTargetDetails(this, transition_target);
        if details.location() != property_location::kField {
            return false;
        }
        if details.attributes() as i32 != NONE as i32 {
            return false;
        }
        if !IsString_Tagged_HeapObject(transition_name.base) {
            return false;
        }
        if !String_::IsEqualTo_0_u8(
            Cast_String__Name_Tagged(transition_name, SourceLocation::CurrentIfDebug()).op_arrow(),
            key_chars,
        ) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn IsExpectedTransition_u16(
        this: *mut Self,
        transition_name: Tagged_Name,
        transition_target: Tagged_Map,
        key_chars: Vector_const_u16,
    ) -> bool {
        if Map::NumberOfOwnDescriptors(transition_target.op_arrow()) == 0 {
            return false;
        }
        let details = Self::GetSimpleTargetDetails(this, transition_target);
        if details.location() != property_location::kField {
            return false;
        }
        if details.attributes() as i32 != NONE as i32 {
            return false;
        }
        if !IsString_Tagged_HeapObject(transition_name.base) {
            return false;
        }
        if !String_::IsEqualTo_0_u16(
            Cast_String__Name_Tagged(transition_name, SourceLocation::CurrentIfDebug()).op_arrow(),
            key_chars,
        ) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn ExpectedTransition_u8(this: *mut Self, key_chars: Vector_const_u8) -> pair_Handle_String__Handle_Map {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => {
                return pair_Handle_String__Handle_Map::new_1626(Handle_String_::null(), Handle_Map::null());
            }
            Self::kWeakRef => {
                let target = Cast_Map_HeapObject_Tagged(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
                let name = Self::GetSimpleTransitionKey(target);
                if Self::IsExpectedTransition_u8(this, name, target, key_chars) {
                    return pair_Handle_String__Handle_Map::new_Handle_String__Handle_Map_0(
                        handle_String_(
                            Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()),
                            (*this).isolate_,
                        ),
                        handle_Map(target, (*this).isolate_),
                    );
                }
                return pair_Handle_String__Handle_Map::new_1626(Handle_String_::null(), Handle_Map::null());
            }
            Self::kFullTransitionArray => {
                let array = Cast_TransitionArray_76be(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeStrong(),
                    SourceLocation::CurrentIfDebug(),
                );
                let entries = TransitionArray::number_of_transitions(array.op_arrow());
                // Do linear search for small entries.
                let kMaxEntriesForLinearSearch: i32 = 8;
                if entries > kMaxEntriesForLinearSearch {
                    return pair_Handle_String__Handle_Map::new_1626(Handle_String_::null(), Handle_Map::null());
                }
                let mut i: i32 = entries.wrapping_sub(1);
                while i >= 0 {
                    let name = TransitionArray::GetKey(array.op_arrow(), i);
                    let target = TransitionArray::GetTarget(array.op_arrow(), i);
                    if Self::IsExpectedTransition_u8(this, name, target, key_chars) {
                        return pair_Handle_String__Handle_Map::new_Handle_String__Handle_Map_0(
                            handle_String_(
                                Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()),
                                (*this).isolate_,
                            ),
                            handle_Map(Self::GetTarget(this, i), (*this).isolate_),
                        );
                    }
                    i = i.wrapping_sub(1);
                }
                return pair_Handle_String__Handle_Map::new_1626(Handle_String_::null(), Handle_Map::null());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ExpectedTransition_u16(
        this: *mut Self,
        key_chars: Vector_const_u16,
    ) -> pair_Handle_String__Handle_Map {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => {
                return pair_Handle_String__Handle_Map::new_1626(Handle_String_::null(), Handle_Map::null());
            }
            Self::kWeakRef => {
                let target = Cast_Map_HeapObject_Tagged(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
                let name = Self::GetSimpleTransitionKey(target);
                if Self::IsExpectedTransition_u16(this, name, target, key_chars) {
                    return pair_Handle_String__Handle_Map::new_Handle_String__Handle_Map_0(
                        handle_String_(
                            Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()),
                            (*this).isolate_,
                        ),
                        handle_Map(target, (*this).isolate_),
                    );
                }
                return pair_Handle_String__Handle_Map::new_1626(Handle_String_::null(), Handle_Map::null());
            }
            Self::kFullTransitionArray => {
                let array = Cast_TransitionArray_76be(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeStrong(),
                    SourceLocation::CurrentIfDebug(),
                );
                let entries = TransitionArray::number_of_transitions(array.op_arrow());
                // Do linear search for small entries.
                let kMaxEntriesForLinearSearch: i32 = 8;
                if entries > kMaxEntriesForLinearSearch {
                    return pair_Handle_String__Handle_Map::new_1626(Handle_String_::null(), Handle_Map::null());
                }
                let mut i: i32 = entries.wrapping_sub(1);
                while i >= 0 {
                    let name = TransitionArray::GetKey(array.op_arrow(), i);
                    let target = TransitionArray::GetTarget(array.op_arrow(), i);
                    if Self::IsExpectedTransition_u16(this, name, target, key_chars) {
                        return pair_Handle_String__Handle_Map::new_Handle_String__Handle_Map_0(
                            handle_String_(
                                Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()),
                                (*this).isolate_,
                            ),
                            handle_Map(Self::GetTarget(this, i), (*this).isolate_),
                        );
                    }
                    i = i.wrapping_sub(1);
                }
                return pair_Handle_String__Handle_Map::new_1626(Handle_String_::null(), Handle_Map::null());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ForEachTransitionWithKey_Lambda_Lambda_Lambda_0(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        callback: MapUpdater_UpdateFieldType_Lambda_1297,
        proto_transition_callback: MapUpdater_UpdateFieldType_Lambda_1297,
        side_step_transition_callback: MapUpdater_UpdateFieldType_Lambda_1298,
    ) {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => return,
            Self::kWeakRef => {
                let target = Cast_Map_HeapObject_Tagged(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
                MapUpdater_UpdateFieldType_Lambda_1297::call(&raw const callback, target);
                return;
            }
            Self::kFullTransitionArray => {
                let mut scope = rt::room!(MutexGuardIf);
                MutexGuardIf::ctor(
                    &raw mut scope,
                    Isolate::full_transition_array_access((*this).isolate_),
                    (*this).concurrent_access_,
                );
                let _scope = rt::guard(&raw mut scope);
                let transition_array = Self::transitions(this);
                let num_transitions = TransitionArray::number_of_transitions(transition_array.op_arrow());
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                for i in 0..num_transitions {
                    MapUpdater_UpdateFieldType_Lambda_1297::call(&raw const callback, Self::GetTarget(this, i));
                }
                if TransitionArray::HasPrototypeTransitions(Self::transitions(this).op_arrow()) {
                    let cache = TransitionArray::GetPrototypeTransitions(Self::transitions(this).op_arrow());
                    let length = TransitionArray::NumberOfPrototypeTransitions(cache);
                    for i in 0..length {
                        let target = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                            cache.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                            TransitionArray::kProtoTransitionHeaderSize.wrapping_add(i),
                        );
                        let mut heap_object = Tagged_HeapObject::new();
                        if target.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                            MapUpdater_UpdateFieldType_Lambda_1297::call(
                                &raw const proto_transition_callback,
                                Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()),
                            );
                        }
                    }
                }
                if TransitionArray::HasSideStepTransitions(Self::transitions(this).op_arrow()) {
                    let cache = TransitionArray::GetSideStepTransitions(Self::transitions(this).op_arrow());
                    let mut i: u32 = SideStepTransition::kFirstMapIdx;
                    while i <= SideStepTransition::kLastMapIdx {
                        let target = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                            cache.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                            i,
                        );
                        if target.base.IsWeak() || target.base.op_eq_1_usize(SideStepTransition::Unreachable.base) {
                            MapUpdater_UpdateFieldType_Lambda_1298::call(
                                &raw const side_step_transition_callback,
                                target.base.GetHeapObjectOrSmi(),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                }
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ForEachTransitionWithKey_Lambda_Lambda_mutrtcvoid_0(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        callback: Map_DeprecateTransitionTreeImpl_Lambda,
        proto_transition_callback: Map_DeprecateTransitionTreeImpl_Lambda,
        side_step_transition_callback: *mut rt::c_void,
    ) {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => return,
            Self::kWeakRef => {
                let target = Cast_Map_HeapObject_Tagged(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
                Map_DeprecateTransitionTreeImpl_Lambda::call(&raw const callback, target);
                return;
            }
            Self::kFullTransitionArray => {
                let mut scope = rt::room!(MutexGuardIf);
                MutexGuardIf::ctor(
                    &raw mut scope,
                    Isolate::full_transition_array_access((*this).isolate_),
                    (*this).concurrent_access_,
                );
                let _scope = rt::guard(&raw mut scope);
                let transition_array = Self::transitions(this);
                let num_transitions = TransitionArray::number_of_transitions(transition_array.op_arrow());
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                for i in 0..num_transitions {
                    Map_DeprecateTransitionTreeImpl_Lambda::call(&raw const callback, Self::GetTarget(this, i));
                }
                if TransitionArray::HasPrototypeTransitions(Self::transitions(this).op_arrow()) {
                    let cache = TransitionArray::GetPrototypeTransitions(Self::transitions(this).op_arrow());
                    let length = TransitionArray::NumberOfPrototypeTransitions(cache);
                    for i in 0..length {
                        let target = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                            cache.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                            TransitionArray::kProtoTransitionHeaderSize.wrapping_add(i),
                        );
                        let mut heap_object = Tagged_HeapObject::new();
                        if target.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                            Map_DeprecateTransitionTreeImpl_Lambda::call(
                                &raw const proto_transition_callback,
                                Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()),
                            );
                        }
                    }
                }
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // static
    #[inline]
    pub unsafe fn GetSimpleTransition(isolate: *mut Isolate, map: DirectHandle_Map) -> Tagged_Map {
        let raw_transitions = Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(
            map.op_arrow().op_arrow().op_arrow(),
            kAcquireLoad,
        ));
        match Self::GetEncoding_Tagged_MaybeObject(isolate, raw_transitions) {
            Self::kWeakRef => Cast_Map_HeapObject_Tagged(
                raw_transitions.base.GetHeapObjectAssumeWeak(),
                SourceLocation::CurrentIfDebug(),
            ),
            _ => Tagged_Map::new(),
        }
    }

    pub unsafe fn HasSimpleTransitionTo(this: *mut Self, map: Tagged_Map) -> bool {
        match Self::encoding(this) {
            Self::kWeakRef => {
                return (*this).raw_transitions_.base.GetHeapObjectAssumeWeak().base.op_eq_1_usize(map.base.base);
            }
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget
            | Self::kFullTransitionArray => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // static
    pub unsafe fn InsertHelper(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        name: DirectHandle_Name,
        target: DirectHandle_Map,
        flag: TransitionKindFlag,
    ) {
        let encoding = Self::GetEncoding(isolate, map);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Map::SetBackPointer(target.op_deref().op_arrow(), map.op_deref().base, UPDATE_WRITE_BARRIER);
        // If the map doesn't have any transitions at all yet, install the new one.
        if encoding as i32 == Self::kUninitialized as i32 || encoding as i32 == Self::kMigrationTarget as i32 {
            if flag as i32 == SIMPLE_PROPERTY_TRANSITION as i32 {
                Self::ReplaceTransitions(isolate, map, Tagged_a6bc::new_Weak_Map(MakeWeak_Map(target.op_deref())));
                return;
            }
            // If the flag requires a full TransitionArray, allocate one.
            let result = Factory::NewTransitionArray(Isolate::factory(isolate), 1, 0);
            TransitionArray::Set(
                result.op_arrow().op_arrow().op_arrow(),
                0,
                name.op_deref(),
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(target.op_deref())),
            );
            Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
            return;
        }
        if encoding as i32 == Self::kWeakRef as i32 {
            let mut simple_transition = Self::GetSimpleTransition(isolate, map);
            if flag as i32 == SIMPLE_PROPERTY_TRANSITION as i32 {
                let key = Self::GetSimpleTransitionKey(simple_transition);
                let old_details = Map::GetLastDescriptorDetails(simple_transition.op_arrow());
                let new_details = Self::GetTargetDetails(name.op_deref(), target.op_deref());
                if Name::Equals(key.op_arrow(), name.op_deref())
                    && old_details.kind() == new_details.kind()
                    && old_details.attributes() as i32 == new_details.attributes() as i32
                {
                    Self::ReplaceTransitions(isolate, map, Tagged_a6bc::new_Weak_Map(MakeWeak_Map(target.op_deref())));
                    return;
                }
            }
            // Otherwise allocate a full TransitionArray with slack for a new entry.
            let result = Factory::NewTransitionArray(Isolate::factory(isolate), 1, 1);
            // Reload `simple_transition`. Allocations might have caused it to be
            // cleared.
            simple_transition = Self::GetSimpleTransition(isolate, map);
            if simple_transition.base.is_null() {
                TransitionArray::Set(
                    result.op_arrow().op_arrow().op_arrow(),
                    0,
                    name.op_deref(),
                    Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(target.op_deref())),
                );
                Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
                return;
            }
            // Insert the original transition in index 0.
            TransitionArray::Set(
                result.op_arrow().op_arrow().op_arrow(),
                0,
                Self::GetSimpleTransitionKey(simple_transition),
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(simple_transition)),
            );
            // Search for the correct index to insert the new transition.
            let mut insertion_index: i32 = 0;
            let mut index: i32 = 0;
            if flag as i32 == SPECIAL_TRANSITION as i32 {
                index = TransitionArray::SearchSpecial(
                    result.op_arrow().op_arrow().op_arrow(),
                    Cast_Symbol_Name_Tagged(name.op_deref(), SourceLocation::CurrentIfDebug()),
                    false,
                    &raw mut insertion_index,
                );
            } else {
                let details = Self::GetTargetDetails(name.op_deref(), target.op_deref());
                index = TransitionArray::Search(
                    result.op_arrow().op_arrow().op_arrow(),
                    details.kind(),
                    name.op_deref(),
                    details.attributes(),
                    &raw mut insertion_index,
                );
            }
            TransitionArray::SetNumberOfTransitions(result.op_arrow().op_arrow().op_arrow(), 2);
            if insertion_index == 0 {
                // If the new transition will be inserted in index 0, move the original
                // transition to index 1.
                TransitionArray::Set(
                    result.op_arrow().op_arrow().op_arrow(),
                    1,
                    Self::GetSimpleTransitionKey(simple_transition),
                    Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(simple_transition)),
                );
            }
            TransitionArray::SetKey(result.op_arrow().op_arrow().op_arrow(), insertion_index, name.op_deref());
            TransitionArray::SetRawTarget(
                result.op_arrow().op_arrow().op_arrow(),
                insertion_index,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(target.op_deref())),
            );
            Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
            return;
        }
        let mut insertion_index: i32 = kNotFound;
        let is_special_transition: bool = flag as i32 == SPECIAL_TRANSITION as i32;
        let details: PropertyDetails = if is_special_transition {
            PropertyDetails::Empty(property_cell_type::kNoCell)
        } else {
            Self::GetTargetDetails(name.op_deref(), target.op_deref())
        };
        let array = Self::GetTransitionArray(isolate, map);
        let mut number_of_transitions: i32 = TransitionArray::number_of_transitions(array.op_arrow());
        let mut index: i32 = if is_special_transition {
            TransitionArray::SearchSpecial(
                array.op_arrow(),
                Cast_Symbol_Name_Tagged(name.op_deref(), SourceLocation::CurrentIfDebug()),
                false,
                &raw mut insertion_index,
            )
        } else {
            TransitionArray::Search(
                array.op_arrow(),
                details.kind(),
                name.op_deref(),
                details.attributes(),
                &raw mut insertion_index,
            )
        };
        // If an existing entry was found, overwrite it and return.
        if index != kNotFound {
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
            TransitionArray::SetRawTarget(
                array.op_arrow(),
                index,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(target.op_deref())),
            );
            return;
        }
        let mut new_nof: i32 = number_of_transitions.wrapping_add(1);
        let _cmp = CmpLEImpl_i32_i32(new_nof, Self::kMaxNumberOfTransitions);
        rt::check!(_cmp, V8_Fatal, c"new_nof <= kMaxNumberOfTransitions");
        // If there is enough capacity, insert new entry into the existing array.
        if new_nof <= TransitionArray::Capacity(array.op_arrow()) {
            let _mutex_guard_2 = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
            TransitionArray::SetNumberOfTransitions(array.op_arrow(), new_nof);
            let mut i = number_of_transitions;
            while i > insertion_index {
                TransitionArray::SetKey(
                    array.op_arrow(),
                    i,
                    TransitionArray::GetKey(array.op_arrow(), i.wrapping_sub(1)),
                );
                TransitionArray::SetRawTarget(
                    array.op_arrow(),
                    i,
                    TransitionArray::GetRawTarget(array.op_arrow(), i.wrapping_sub(1)),
                );
                i = i.wrapping_sub(1);
            }
            TransitionArray::SetKey(array.op_arrow(), insertion_index, name.op_deref());
            TransitionArray::SetRawTarget(
                array.op_arrow(),
                insertion_index,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(target.op_deref())),
            );
            // The new size exceeds the threshold for linear search, sort the array
            // for binary search later.
            if new_nof == TransitionArray::kMaxElementsForLinearSearch + 1 {
                TransitionArray::Sort(array.op_arrow(), false);
            }
            return;
        }
        // We're gonna need a bigger TransitionArray.
        let slack = Map::SlackForArraySize(number_of_transitions, Self::kMaxNumberOfTransitions);
        let result = Factory::NewTransitionArray(Isolate::factory(isolate), new_nof as u32, slack as u32);
        // The map's transition array may have shrunk during the allocation above as
        // it was weakly traversed, though it is guaranteed not to disappear. Trim the
        // result copy if needed, and recompute variables.
        let array = Self::GetTransitionArray(isolate, map);
        if TransitionArray::number_of_transitions(array.op_arrow()) != number_of_transitions {
            let mut index: i32 = if is_special_transition {
                TransitionArray::SearchSpecial(
                    array.op_arrow(),
                    Cast_Symbol_Name_Tagged(name.op_deref(), SourceLocation::CurrentIfDebug()),
                    false,
                    &raw mut insertion_index,
                )
            } else {
                TransitionArray::Search(
                    array.op_arrow(),
                    details.kind(),
                    name.op_deref(),
                    details.attributes(),
                    &raw mut insertion_index,
                )
            };
            let _cmp = CmpEQImpl_i32_ResultSentinel(index, kNotFound);
            rt::check!(_cmp, V8_Fatal, c"index == kNotFound");
            number_of_transitions = TransitionArray::number_of_transitions(array.op_arrow());
            new_nof = number_of_transitions.wrapping_add(1);
            TransitionArray::SetNumberOfTransitions(result.op_arrow().op_arrow().op_arrow(), new_nof);
        }
        if TransitionArray::HasPrototypeTransitions(array.op_arrow()) {
            TransitionArray::SetPrototypeTransitions(
                result.op_arrow().op_arrow().op_arrow(),
                TransitionArray::GetPrototypeTransitions(array.op_arrow()),
            );
        }
        if TransitionArray::HasSideStepTransitions(array.op_arrow()) {
            TransitionArray::SetSideStepTransitions(
                result.op_arrow().op_arrow().op_arrow(),
                TransitionArray::GetSideStepTransitions(array.op_arrow()),
            );
        }
        let mut i: i32 = 0;
        while i < insertion_index {
            TransitionArray::Set(
                result.op_arrow().op_arrow().op_arrow(),
                i,
                TransitionArray::GetKey(array.op_arrow(), i),
                TransitionArray::GetRawTarget(array.op_arrow(), i),
            );
            i = i.wrapping_add(1);
        }
        TransitionArray::Set(
            result.op_arrow().op_arrow().op_arrow(),
            insertion_index,
            name.op_deref(),
            Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(target.op_deref())),
        );
        for i in insertion_index..number_of_transitions {
            TransitionArray::Set(
                result.op_arrow().op_arrow().op_arrow(),
                i.wrapping_add(1),
                TransitionArray::GetKey(array.op_arrow(), i),
                TransitionArray::GetRawTarget(array.op_arrow(), i),
            );
        }
        // The new size exceeds the threshold for linear search, sort the array
        // for binary search later.
        if new_nof == TransitionArray::kMaxElementsForLinearSearch + 1 {
            TransitionArray::Sort(result.op_arrow().op_arrow().op_arrow(), false);
        }
        Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
    }

    pub unsafe fn SearchTransition(
        this: *mut Self,
        name: Tagged_Name,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> Tagged_Map {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => return Tagged_Map::new(),
            Self::kWeakRef => {
                let map = Cast_Map_HeapObject_Tagged(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
                if !Self::IsMatchingMap(map, name, kind, attributes) {
                    return Tagged_Map::new();
                }
                return map;
            }
            Self::kFullTransitionArray => {
                let mut guard = rt::room!(MutexGuardIf);
                MutexGuardIf::ctor(
                    &raw mut guard,
                    Isolate::full_transition_array_access((*this).isolate_),
                    (*this).concurrent_access_,
                );
                let _guard = rt::guard(&raw mut guard);
                return TransitionArray::SearchAndGetTarget(Self::transitions(this).op_arrow(), kind, name, attributes);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SearchSpecial(this: *mut Self, name: Tagged_Symbol) -> Tagged_Map {
        if Self::encoding(this) as i32 != Self::kFullTransitionArray as i32 {
            return Tagged_Map::new();
        }
        let mut guard = rt::room!(MutexGuardIf);
        MutexGuardIf::ctor(
            &raw mut guard,
            Isolate::full_transition_array_access((*this).isolate_),
            (*this).concurrent_access_,
        );
        let _guard = rt::guard(&raw mut guard);
        let transition = TransitionArray::SearchSpecial(
            Self::transitions(this).op_arrow(),
            name,
            (*this).concurrent_access_,
            std::ptr::null_mut::<i32>(),
        );
        if transition == kNotFound {
            return Tagged_Map::new();
        }
        TransitionArray::GetTarget(Self::transitions(this).op_arrow(), transition)
    }

    // static
    pub unsafe fn IsSpecialTransition(roots: ReadOnlyRoots, name: Tagged_Name) -> bool {
        if !IsSymbol_Tagged_HeapObject(name.base) {
            return false;
        }
        name.base.base.op_eq_1_usize(roots.nonextensible_symbol().base.base.base)
            || name.base.base.op_eq_1_usize(roots.sealed_symbol().base.base.base)
            || name.base.base.op_eq_1_usize(roots.frozen_symbol().base.base.base)
            || name.base.base.op_eq_1_usize(roots.elements_transition_symbol().base.base.base)
            || name.base.base.op_eq_1_usize(roots.detached_symbol().base.base.base)
    }

    pub unsafe fn FindTransitionToField(this: *mut Self, name: DirectHandle_String_) -> MaybeHandle_Map {
        let target =
            Self::SearchTransition(this, Tagged_Name::new_String_(name.op_deref()), property_kind::kData, NONE);
        if target.base.is_null() {
            return MaybeHandle_Map::new();
        }
        MaybeHandle_Map::new_Map(Handle_Map::new_Tagged_Map_Isolate_ptr(target, (*this).isolate_))
    }

    pub unsafe fn ForEachTransitionTo(
        this: *mut Self,
        name: Tagged_Name,
        callback: *const __Cr_function_fn_4630d,
        no_gc: *mut DisallowGarbageCollection,
    ) {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => return,
            Self::kWeakRef => {
                let target = Cast_Map_HeapObject_Tagged(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeWeak(),
                    SourceLocation::CurrentIfDebug(),
                );
                let descriptor = Map::LastAdded(target.op_arrow());
                let descriptors = Map::instance_descriptors_AcquireLoadTag(target.op_arrow(), kAcquireLoad);
                let key = DescriptorArray::GetKey(descriptors.op_arrow(), descriptor);
                if key.base.base.op_eq_1_usize(name.base.base) {
                    __Cr_function_fn_4630d::call(callback, target);
                }
                return;
            }
            Self::kFullTransitionArray => {
                let mut guard = rt::room!(MutexGuardIf);
                MutexGuardIf::ctor(
                    &raw mut guard,
                    Isolate::full_transition_array_access((*this).isolate_),
                    (*this).concurrent_access_,
                );
                let _guard = rt::guard(&raw mut guard);
                TransitionArray::ForEachTransitionTo(Self::transitions(this).op_arrow(), name, callback);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // static
    pub unsafe fn CanHaveMoreTransitions(isolate: *mut Isolate, map: DirectHandle_Map) -> bool {
        if Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()) {
            return false;
        }
        let raw_transitions = Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(
            map.op_arrow().op_arrow().op_arrow(),
            kAcquireLoad,
        ));
        if Self::GetEncoding_Tagged_MaybeObject(isolate, raw_transitions) as i32 == Self::kFullTransitionArray as i32 {
            return TransitionArray::number_of_transitions(
                Self::GetTransitionArray_Tagged_MaybeObject(isolate, raw_transitions).op_arrow(),
            ) < Self::kMaxNumberOfTransitions;
        }
        true
    }

    // static
    pub unsafe fn IsMatchingMap(
        target: Tagged_Map,
        name: Tagged_Name,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> bool {
        let descriptor = Map::LastAdded(target.op_arrow());
        let descriptors = Map::instance_descriptors_AcquireLoadTag(target.op_arrow(), kAcquireLoad);
        let key = DescriptorArray::GetKey(descriptors.op_arrow(), descriptor);
        if key.base.base.op_ne_1_usize(name.base.base) {
            return false;
        }
        PropertyDetails::HasKindAndAttributes(
            &mut DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor),
            kind,
            attributes,
        )
    }
}

impl TransitionArray {
    // static
    pub unsafe fn CompactPrototypeTransitionArray(isolate: *mut Isolate, array: Tagged_WeakFixedArray) -> bool {
        let header: u32 = Self::kProtoTransitionHeaderSize;
        let number_of_transitions = Self::NumberOfPrototypeTransitions(array);
        if number_of_transitions == 0 {
            // Empty array cannot be compacted.
            return false;
        }
        let mut new_number_of_transitions: u32 = 0;
        for i in 0..number_of_transitions {
            let target = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                header.wrapping_add(i),
            );
            if !target.base.IsCleared() {
                if new_number_of_transitions != i {
                    TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                        array.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                        header.wrapping_add(new_number_of_transitions),
                        target,
                        TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
                    );
                }
                new_number_of_transitions = new_number_of_transitions.wrapping_add(1);
            }
        }
        // Fill slots that became free with undefined value.
        let undefined = Tagged_MaybeObject::new_Undefined(
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        );
        for i in new_number_of_transitions..number_of_transitions {
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                header.wrapping_add(i),
                undefined,
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
        }
        if number_of_transitions != new_number_of_transitions {
            Self::SetNumberOfPrototypeTransitions(array, new_number_of_transitions);
        }
        new_number_of_transitions < number_of_transitions
    }

    // static
    pub unsafe fn GrowPrototypeTransitionArray(
        array: DirectHandle_WeakFixedArray,
        mut new_capacity: u32,
        isolate: *mut Isolate,
    ) -> DirectHandle_WeakFixedArray {
        // Grow array by factor 2 up to MaxCachedPrototypeTransitions.
        let array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let capacity: u32 = if array_len >= Self::kProtoTransitionHeaderSize {
            array_len.wrapping_sub(Self::kProtoTransitionHeaderSize)
        } else {
            0
        };
        new_capacity = Self::kMaxCachedPrototypeTransitions.min(new_capacity);
        let grow_by: u32 = new_capacity.wrapping_sub(capacity);
        let new_array = Factory::CopyWeakFixedArrayAndGrow(Isolate::factory(isolate), array, grow_by);
        if capacity == 0 {
            // There was no prototype transitions array before, so the size
            // couldn't be copied. Initialize it explicitly.
            Self::SetNumberOfPrototypeTransitions(new_array.op_deref(), 0);
        }
        new_array
    }
}

impl TransitionsAccessor {
    // static
    pub unsafe fn PutPrototypeTransition(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        prototype: DirectHandle_Object,
        target_map: DirectHandle_Map,
    ) -> bool {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        // Don't cache prototype transition if this map is either shared, or a map of
        // a prototype.
        if Map::is_prototype_map(map.op_arrow().op_arrow().op_arrow()) {
            return false;
        }
        if Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow())
            || !(*v8_flags.p()).cache_prototype_transitions.to_bool()
        {
            return false;
        }
        let header: u32 = TransitionArray::kProtoTransitionHeaderSize;
        let mut cache = DirectHandle_WeakFixedArray::new_Tagged_WeakFixedArray(
            Self::GetPrototypeTransitions(&mut Self::new(isolate, map.op_deref(), false)),
            isolate,
        );
        let cache_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*cache.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let capacity: u32 = if cache_len >= header { cache_len.wrapping_sub(header) } else { 0 };
        let transitions: u32 = TransitionArray::NumberOfPrototypeTransitions(cache.op_deref()).wrapping_add(1);
        if transitions > capacity {
            // Grow the array if compacting it doesn't free space.
            let mut compacted = false;
            {
                let _guard = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
                compacted = TransitionArray::CompactPrototypeTransitionArray(isolate, cache.op_deref());
            }
            if !compacted {
                if capacity == TransitionArray::kMaxCachedPrototypeTransitions {
                    return false;
                }
                cache = TransitionArray::GrowPrototypeTransitionArray(cache, 2u32.wrapping_mul(transitions), isolate);
                Self::SetPrototypeTransitions(isolate, map, cache);
            }
        }
        Map::SetBackPointer(target_map.op_arrow().op_arrow().op_arrow(), map.op_deref().base, UPDATE_WRITE_BARRIER);
        // Reload number of transitions as they might have been compacted.
        let last = TransitionArray::NumberOfPrototypeTransitions(cache.op_deref());
        let entry: u32 = header.wrapping_add(last);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                cache.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                entry,
                Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(target_map.op_deref())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            TransitionArray::SetNumberOfPrototypeTransitions(cache.op_deref(), last.wrapping_add(1));
        }
        true
    }

    pub unsafe fn GetPrototypeTransition(this: *mut Self, prototype: Tagged_Object) -> optional_Tagged_Map {
        if Self::encoding(this) as i32 != Self::kFullTransitionArray as i32 {
            return optional_Tagged_Map::new();
        }
        let mut guard = rt::room!(MutexGuardIf);
        MutexGuardIf::ctor(
            &raw mut guard,
            Isolate::full_transition_array_access((*this).isolate_),
            (*this).concurrent_access_,
        );
        let _guard = rt::guard(&raw mut guard);
        let cache = Self::GetPrototypeTransitions(this);
        let length = TransitionArray::NumberOfPrototypeTransitions(cache);
        for i in 0..length {
            let target = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                cache.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                TransitionArray::kProtoTransitionHeaderSize.wrapping_add(i),
            );
            let mut heap_object = Tagged_HeapObject::new();
            if target.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                let target_map = Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
                if Map::prototype(target_map.op_arrow()).base.base.op_eq_1_usize(prototype.base) {
                    return optional_Tagged_Map::new_Tagged_Map_0(target_map);
                }
            }
        }
        optional_Tagged_Map::new()
    }

    pub unsafe fn GetPrototypeTransitions(this: *mut Self) -> Tagged_WeakFixedArray {
        if !Self::HasPrototypeTransitions(this) {
            return Tagged_WeakFixedArray::new_ReadOnly_WeakFixedArray(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_weak_fixed_array(),
            );
        }
        TransitionArray::GetPrototypeTransitions(Self::transitions(this).op_arrow())
    }
}

impl TransitionArray {
    // static
    pub unsafe fn SetNumberOfPrototypeTransitions(proto_transitions: Tagged_WeakFixedArray, value: u32) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            proto_transitions.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kProtoTransitionNumberOfEntriesOffset,
            Smi::FromUInt(value),
        );
    }
}

impl TransitionsAccessor {
    pub unsafe fn NumberOfTransitions(this: *mut Self) -> i32 {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => return 0,
            Self::kWeakRef => return 1,
            Self::kFullTransitionArray => {
                return TransitionArray::number_of_transitions(Self::transitions(this).op_arrow());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn HasPrototypeTransitions(this: *mut Self) -> bool {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget
            | Self::kWeakRef => return false,
            Self::kFullTransitionArray => {
                return TransitionArray::HasPrototypeTransitions(Self::transitions(this).op_arrow());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // static
    pub unsafe fn SetMigrationTarget(isolate: *mut Isolate, map: DirectHandle_Map, migration_target: Tagged_Map) {
        // We only cache the migration target for maps with empty transitions for GC's
        // sake.
        if Self::GetEncoding(isolate, map) as i32 != Self::kUninitialized as i32 {
            return;
        }
        Map::set_raw_transitions_ReleaseStoreTag(
            map.op_arrow().op_arrow().op_arrow(),
            Tagged_9f24::new_Map(migration_target),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn GetMigrationTarget(this: *mut Self) -> Tagged_Map {
        if Self::encoding(this) as i32 == Self::kMigrationTarget as i32 {
            return Cast_Map_a853(
                Map::raw_transitions_AcquireLoadTag((*this).map_.op_arrow(), kAcquireLoad),
                SourceLocation::CurrentIfDebug(),
            );
        }
        Tagged_Map::new()
    }

    // static
    #[inline]
    pub unsafe fn ReplaceTransitions(isolate: *mut Isolate, map: DirectHandle_Map, new_transitions: Tagged_a6bc) {
        Map::set_raw_transitions_ReleaseStoreTag(
            map.op_arrow().op_arrow().op_arrow(),
            Tagged_9f24::new_74c7(new_transitions),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
    }

    // static
    #[inline]
    pub unsafe fn ReplaceTransitions_DirectHandle_TransitionArray(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        new_transitions: DirectHandle_TransitionArray,
    ) {
        Self::ReplaceTransitions(isolate, map, Tagged_a6bc::new_TransitionArray(new_transitions.op_deref()));
    }

    // static
    pub unsafe fn SetPrototypeTransitions(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        proto_transitions: DirectHandle_WeakFixedArray,
    ) {
        Self::EnsureHasFullTransitionArray(isolate, map);
        TransitionArray::SetPrototypeTransitions(
            Self::GetTransitionArray_Tagged_MaybeObject(
                isolate,
                Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(
                    map.op_arrow().op_arrow().op_arrow(),
                    kAcquireLoad,
                )),
            )
            .op_arrow(),
            proto_transitions.op_deref(),
        );
    }

    // static
    pub unsafe fn EnsureHasFullTransitionArray(isolate: *mut Isolate, map: DirectHandle_Map) {
        let mut encoding = Self::GetEncoding_Tagged_MaybeObject(
            isolate,
            Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(
                map.op_arrow().op_arrow().op_arrow(),
                kAcquireLoad,
            )),
        );
        if encoding as i32 == Self::kFullTransitionArray as i32 {
            return;
        }
        let nof = if encoding as i32 == Self::kUninitialized as i32 || encoding as i32 == Self::kMigrationTarget as i32
        {
            0i32
        } else {
            1i32
        } as u32;
        let result = Factory::NewTransitionArray(Isolate::factory(isolate), nof, 0);
        // Reload encoding after possible GC.
        encoding = Self::GetEncoding_Tagged_MaybeObject(
            isolate,
            Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(
                map.op_arrow().op_arrow().op_arrow(),
                kAcquireLoad,
            )),
        );
        if nof == 1 {
            if encoding as i32 == Self::kUninitialized as i32 {
                // If allocation caused GC and cleared the target, trim the new array.
                TransitionArray::SetNumberOfTransitions(result.op_arrow().op_arrow().op_arrow(), 0);
            } else {
                // Otherwise populate the new array.
                let target = Self::GetSimpleTransition(isolate, map);
                let key = Self::GetSimpleTransitionKey(target);
                TransitionArray::Set(
                    result.op_arrow().op_arrow().op_arrow(),
                    0,
                    key,
                    Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(target)),
                );
            }
        }
        Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
    }

    pub unsafe fn TraverseTransitionTreeInternal(
        this: *mut Self,
        callback: *const __Cr_function_fn_4630d,
        no_gc: *mut DisallowGarbageCollection,
    ) {
        // Mostly arbitrary but more than enough to run the test suite in static
        // memory.
        rt::large!(stack, SmallVector_Tagged_Map_16);
        SmallVector_Tagged_Map_16::ctor(stack);
        let _stack = rt::guard(stack);
        SmallVector_Tagged_Map_16::emplace_back_Tagged_Map_ref(stack, &raw mut (*this).map_);
        // Pre-order iterative depth-first-search.
        while !SmallVector_Tagged_Map_16::empty(stack) {
            let current_map = *SmallVector_Tagged_Map_16::back(stack);
            SmallVector_Tagged_Map_16::pop_back(stack, 1);
            __Cr_function_fn_4630d::call(callback, current_map);
            let raw_transitions =
                Tagged_MaybeObject::new_d23e(Map::raw_transitions_AcquireLoadTag(current_map.op_arrow(), kAcquireLoad));
            let encoding = Self::GetEncoding_Tagged_MaybeObject((*this).isolate_, raw_transitions);
            match encoding {
                Self::kPrototypeInfo
                | Self::kPrototypeSharedClosureInfo
                | Self::kUninitialized
                | Self::kMigrationTarget => {}
                Self::kWeakRef => {
                    SmallVector_Tagged_Map_16::emplace_back_Tagged_Map(
                        stack,
                        &mut Cast_Map_HeapObject_Tagged(
                            raw_transitions.base.GetHeapObjectAssumeWeak(),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
                Self::kFullTransitionArray => {
                    let transitions = Cast_TransitionArray_76be(
                        raw_transitions.base.GetHeapObjectAssumeStrong(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    if TransitionArray::HasPrototypeTransitions(transitions.op_arrow()) {
                        let proto_trans = TransitionArray::GetPrototypeTransitions(transitions.op_arrow());
                        let length = TransitionArray::NumberOfPrototypeTransitions(proto_trans);
                        for i in 0..length {
                            let index: u32 = TransitionArray::kProtoTransitionHeaderSize.wrapping_add(i);
                            let target = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                                proto_trans.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                                index,
                            );
                            let mut heap_object = Tagged_HeapObject::new();
                            if target.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                                SmallVector_Tagged_Map_16::emplace_back_Tagged_Map(
                                    stack,
                                    &mut Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()),
                                );
                            }
                        }
                    }
                    let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                    let mut i: i32 = 0;
                    while i < TransitionArray::number_of_transitions(transitions.op_arrow()) {
                        SmallVector_Tagged_Map_16::emplace_back_Tagged_Map(
                            stack,
                            &mut TransitionArray::GetTarget(transitions.op_arrow(), i),
                        );
                        i = i.wrapping_add(1);
                    }
                }
                _ => {}
            }
        }
    }
}

impl TransitionArray {
    pub unsafe fn SearchDetails(
        this: *mut Self,
        mut transition: i32,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        out_insertion_index: *mut i32,
    ) -> i32 {
        let nof_transitions = Self::number_of_transitions(this);
        let key = Self::GetKey(this, transition);
        while transition < nof_transitions && Self::GetKey(this, transition).base.base.op_eq_1_usize(key.base.base) {
            let target = Self::GetTarget(this, transition);
            let target_details = TransitionsAccessor::GetTargetDetails(key, target);
            let cmp = Self::CompareDetails(kind, attributes, target_details.kind(), target_details.attributes());
            if cmp == 0 {
                return transition;
            } else if cmp < 0 {
                break;
            }
            transition = transition.wrapping_add(1);
        }
        if !out_insertion_index.is_null() {
            *out_insertion_index = transition;
        }
        Self::kNotFound
    }

    pub unsafe fn SearchDetailsAndGetTarget(
        this: *mut Self,
        mut transition: i32,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> Tagged_Map {
        let nof_transitions = Self::number_of_transitions(this);
        let key = Self::GetKey(this, transition);
        while transition < nof_transitions && Self::GetKey(this, transition).base.base.op_eq_1_usize(key.base.base) {
            let target = Self::GetTarget(this, transition);
            let target_details = TransitionsAccessor::GetTargetDetails(key, target);
            let cmp = Self::CompareDetails(kind, attributes, target_details.kind(), target_details.attributes());
            if cmp == 0 {
                return target;
            } else if cmp < 0 {
                break;
            }
            transition = transition.wrapping_add(1);
        }
        Tagged_Map::new()
    }

    pub unsafe fn Search(
        this: *mut Self,
        kind: PropertyKind,
        name: Tagged_Name,
        attributes: PropertyAttributes,
        out_insertion_index: *mut i32,
    ) -> i32 {
        let transition = Self::SearchName(this, name, false, out_insertion_index);
        if transition == Self::kNotFound {
            return Self::kNotFound;
        }
        Self::SearchDetails(this, transition, kind, attributes, out_insertion_index)
    }

    pub unsafe fn SearchAndGetTarget(
        this: *mut Self,
        kind: PropertyKind,
        name: Tagged_Name,
        attributes: PropertyAttributes,
    ) -> Tagged_Map {
        let transition = Self::SearchName(this, name, false, std::ptr::null_mut::<i32>());
        if transition == Self::kNotFound {
            return Tagged_Map::new();
        }
        Self::SearchDetailsAndGetTarget(this, transition, kind, attributes)
    }

    pub unsafe fn ForEachTransitionTo(this: *mut Self, name: Tagged_Name, callback: *const __Cr_function_fn_4630d) {
        let mut transition = Self::SearchName(this, name, false, std::ptr::null_mut::<i32>());
        if transition == Self::kNotFound {
            return;
        }
        let nof_transitions = Self::number_of_transitions(this);
        let key = Self::GetKey(this, transition);
        while transition < nof_transitions && Self::GetKey(this, transition).base.base.op_eq_1_usize(key.base.base) {
            let target = Self::GetTarget(this, transition);
            __Cr_function_fn_4630d::call(callback, target);
            transition = transition.wrapping_add(1);
        }
    }

    pub unsafe fn Sort(this: *mut Self, force: bool) {
        // In-place insertion sort.
        let length = Self::number_of_transitions(this);
        // After rehashing, the arrays are no longer in hash-sorted order.
        // In this case, we need to force a re-sort even for small arrays,
        // so that subsequent linear searches can find the correct transition
        // and avoid inserting duplicates.
        if !force && length <= Self::kMaxElementsForLinearSearch {
            return;
        }
        let roots = GetReadOnlyRoots();
        for i in 1..length {
            let key = Self::GetKey(this, i);
            let target = Self::GetRawTarget(this, i);
            let mut kind: PropertyKind = property_kind::kData;
            let mut attributes: PropertyAttributes = NONE;
            if !TransitionsAccessor::IsSpecialTransition(roots, key) {
                let target_map = TransitionsAccessor::GetTargetFromRaw(target);
                let details = TransitionsAccessor::GetTargetDetails(key, target_map);
                kind = details.kind();
                attributes = details.attributes();
            }
            let mut j: i32 = i.wrapping_sub(1);
            while j >= 0 {
                let temp_key = Self::GetKey(this, j);
                let temp_target = Self::GetRawTarget(this, j);
                let mut temp_kind: PropertyKind = property_kind::kData;
                let mut temp_attributes: PropertyAttributes = NONE;
                if !TransitionsAccessor::IsSpecialTransition(roots, temp_key) {
                    let temp_target_map = TransitionsAccessor::GetTargetFromRaw(temp_target);
                    let details = TransitionsAccessor::GetTargetDetails(temp_key, temp_target_map);
                    temp_kind = details.kind();
                    temp_attributes = details.attributes();
                }
                let cmp = Self::CompareKeys(
                    temp_key,
                    Name::hash(temp_key.op_arrow()),
                    temp_kind,
                    temp_attributes,
                    key,
                    Name::hash(key.op_arrow()),
                    kind,
                    attributes,
                );
                if cmp > 0 {
                    Self::SetKey(this, j.wrapping_add(1), temp_key);
                    Self::SetRawTarget(this, j.wrapping_add(1), temp_target);
                } else {
                    break;
                }
                j = j.wrapping_sub(1);
            }
            Self::SetKey(this, j.wrapping_add(1), key);
            Self::SetRawTarget(this, j.wrapping_add(1), target);
        }
    }
}

impl TransitionsAccessor {
    pub unsafe fn HasIntegrityLevelTransitionTo(
        this: *mut Self,
        to: Tagged_Map,
        out_symbol: *mut Tagged_Symbol,
        out_integrity_level: *mut PropertyAttributes,
    ) -> bool {
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        if Self::SearchSpecial(this, Tagged_Symbol::new_ReadOnly_Symbol(roots.frozen_symbol()))
            .base
            .base
            .op_eq_1_usize(to.base.base)
        {
            if !out_integrity_level.is_null() {
                *out_integrity_level = FROZEN;
            }
            if !out_symbol.is_null() {
                Tagged_Symbol::op_assign_ReadOnly_Symbol(out_symbol, roots.frozen_symbol());
            }
        } else if Self::SearchSpecial(this, Tagged_Symbol::new_ReadOnly_Symbol(roots.sealed_symbol()))
            .base
            .base
            .op_eq_1_usize(to.base.base)
        {
            if !out_integrity_level.is_null() {
                *out_integrity_level = SEALED;
            }
            if !out_symbol.is_null() {
                Tagged_Symbol::op_assign_ReadOnly_Symbol(out_symbol, roots.sealed_symbol());
            }
        } else if Self::SearchSpecial(this, Tagged_Symbol::new_ReadOnly_Symbol(roots.nonextensible_symbol()))
            .base
            .base
            .op_eq_1_usize(to.base.base)
        {
            if !out_integrity_level.is_null() {
                *out_integrity_level = NONE;
            }
            if !out_symbol.is_null() {
                Tagged_Symbol::op_assign_ReadOnly_Symbol(out_symbol, roots.nonextensible_symbol());
            }
        } else {
            return false;
        }
        true
    }

    // static
    pub unsafe fn EnsureHasSideStepTransitions(isolate: *mut Isolate, map: DirectHandle_Map) {
        Self::EnsureHasFullTransitionArray(isolate, map);
        let transitions = Self::GetTransitionArray_Tagged_MaybeObject(
            isolate,
            Tagged_MaybeObject::new_d23e(Map::raw_transitions(map.op_arrow().op_arrow().op_arrow())),
        );
        if TransitionArray::HasSideStepTransitions(transitions.op_arrow()) {
            return;
        }
        TransitionArray::CreateSideStepTransitions(isolate, direct_handle_TransitionArray(transitions, isolate));
    }
}

impl TransitionArray {
    // static
    pub unsafe fn CreateSideStepTransitions(isolate: *mut Isolate, transitions: DirectHandle_TransitionArray) {
        let result = DirectHandle_WeakFixedArray::new_WeakFixedArray(WeakFixedArray::New_Isolate(
            isolate,
            SideStepTransition::kSize,
            allocation_type::kYoung,
            MaybeDirectHandle_Object::new_Smi(direct_handle_Smi(SideStepTransition::Empty, isolate)),
        ));
        Self::SetSideStepTransitions(transitions.op_arrow().op_arrow().op_arrow(), result.op_deref());
    }
}

pub unsafe fn op_shl(os: *mut ostream, sidestep: SideStepTransition_Kind) -> *mut ostream {
    match sidestep {
        side_step_transition_kind::kObjectAssignValidityCell => {
            op_shl_char_traits_i8_i8_ptr(os, c"Object.assign-validity-cell".as_ptr());
        }
        side_step_transition_kind::kObjectAssign => {
            op_shl_char_traits_i8_i8_ptr(os, c"Object.assign-map".as_ptr());
        }
        side_step_transition_kind::kCloneObject => {
            op_shl_char_traits_i8_i8_ptr(os, c"Clone-object-IC-map".as_ptr());
        }
        _ => {}
    }
    os
}

// Descriptor for the contents of special side-step transition arrays.
// Side-step transitions are accessed through the TransitionsAccessor which
// enforces adherence to this format. The entries are either weak, Empty, or
// Unreachable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SideStepTransition {
    pub _empty: u8,
}

pub type SideStepTransition_Kind = u32;
pub mod side_step_transition_kind {
    pub const kCloneObject: u32 = 0;
    pub const kObjectAssign: u32 = 1;
    pub const kObjectAssignValidityCell: u32 = 2;
}

impl SideStepTransition {
    pub const kSize: u32 = side_step_transition_kind::kObjectAssignValidityCell + 1;

    pub const Empty: Tagged_Smi = Tagged_Smi { base: TaggedImpl_1_usize { ptr_: 0 } };

    pub const Unreachable: Tagged_Smi = Tagged_Smi { base: TaggedImpl_1_usize { ptr_: 2 } };

    #[inline]
    pub unsafe fn index_of(kind: SideStepTransition_Kind) -> i32 { kind as i32 }

    pub const kFirstMapIdx: u32 = side_step_transition_kind::kCloneObject;

    pub const kLastMapIdx: u32 = side_step_transition_kind::kObjectAssign;
}

// TransitionsAccessor is a helper class to encapsulate access to the various
// ways a Map can store transitions to other maps in its respective field at
// Map::kTransitionsOrPrototypeInfo.
// It caches state information internally, which becomes stale when a Map's
// transitions storage changes or when a GC cycle clears dead transitions;
// so while a TransitionsAccessor instance can be used for several read-only
// operations in a row (provided no GC happens between them), it must be
// discarded and recreated after "Insert" and "UpdateHandler" operations.
//
// Internal details: a Map's field either holds an in-place weak reference to a
// transition target, or a StoreIC handler for a transitioning store (which in
// turn points to its target map), or a TransitionArray for several target maps
// and/or handlers as well as prototype and ElementsKind transitions.  Property
// details (and in case of inline target storage, the key) are retrieved from
// the target map's descriptor array.  Stored transitions are weak in the GC
// sense: both single transitions stored inline and TransitionArray fields are
// cleared when the map they refer to is not otherwise reachable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsAccessor {
    pub isolate_: *mut Isolate,
    pub map_: Tagged_Map,
    pub raw_transitions_: Tagged_MaybeObject,
    pub encoding_: TransitionsAccessor_Encoding,
    pub concurrent_access_: bool,
}

impl TransitionsAccessor {
    // Insert a new transition into |map|'s transition array, extending it
    // as necessary. This can trigger GC.
    #[inline]
    pub unsafe fn Insert(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        name: DirectHandle_Name,
        target: DirectHandle_Map,
        flag: TransitionKindFlag,
    ) {
        Self::InsertHelper(isolate, map, name, target, flag);
    }

    #[inline]
    pub unsafe fn ForEachTransition_Lambda_Lambda(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        callback: MapUpdater_UpdateFieldType_Lambda_1297,
        side_step_transition_callback: MapUpdater_UpdateFieldType_Lambda_1298,
    ) {
        Self::ForEachTransitionWithKey_Lambda_Lambda_Lambda_0(
            this,
            no_gc,
            callback,
            callback,
            side_step_transition_callback,
        );
    }

    #[inline]
    pub unsafe fn ForEachTransition_Lambda_mutrtcvoid(
        this: *mut Self,
        no_gc: *mut DisallowGarbageCollection,
        callback: Map_DeprecateTransitionTreeImpl_Lambda,
        side_step_transition_callback: *mut rt::c_void,
    ) {
        Self::ForEachTransitionWithKey_Lambda_Lambda_mutrtcvoid_0(
            this,
            no_gc,
            callback,
            callback,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    // The size of transition arrays are limited so they do not end up in large
    // object space. Otherwise ClearNonLiveReferences would leak memory while
    // applying in-place right trimming.
    pub const kMaxNumberOfTransitions: i32 = 1024 + 512;

    // Traverse the transition tree in preorder.
    #[inline]
    pub unsafe fn TraverseTransitionTree(this: *mut Self, callback: *const __Cr_function_fn_4630d) {
        // Make sure that we do not allocate in the callback.
        let mut no_gc = DisallowGarbageCollection::new();
        let mut mutex_guard = rt::room!(MutexGuardIf);
        MutexGuardIf::ctor(
            &raw mut mutex_guard,
            Isolate::full_transition_array_access((*this).isolate_),
            (*this).concurrent_access_,
        );
        let _mutex_guard = rt::guard(&raw mut mutex_guard);
        Self::TraverseTransitionTreeInternal(this, callback, &raw mut no_gc);
    }
}

// Allow tests to use inheritance to access internals.
pub type TransitionsAccessor_Encoding = u32;
impl TransitionsAccessor {
    pub const kPrototypeInfo: TransitionsAccessor_Encoding = 0;
    pub const kUninitialized: TransitionsAccessor_Encoding = 1;
    pub const kMigrationTarget: TransitionsAccessor_Encoding = 2;
    pub const kWeakRef: TransitionsAccessor_Encoding = 3;
    pub const kFullTransitionArray: TransitionsAccessor_Encoding = 4;
    pub const kPrototypeSharedClosureInfo: TransitionsAccessor_Encoding = 5;

    #[inline]
    pub unsafe fn encoding(this: *mut Self) -> TransitionsAccessor_Encoding { (*this).encoding_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionArray {
    pub base: WeakFixedArray,
}

impl TransitionArray {
    // Do linear search for small arrays, and for searches in the background
    // thread.
    pub const kMaxElementsForLinearSearch: i32 = 32;

    pub const kNotFound: i32 = -1;

    // Layout for full transition arrays.
    pub const kPrototypeTransitionsIndex: i32 = 0;

    pub const kSideStepTransitionsIndex: i32 = 1;

    pub const kTransitionLengthIndex: i32 = 2;

    pub const kFirstIndex: u32 = 3;

    // Layout of map transition entries in full transition arrays.
    pub const kEntryKeyIndex: i32 = 0;

    pub const kEntryTargetIndex: i32 = 1;

    pub const kEntrySize: i32 = 2;

    // Conversion from transition number to array indices.
    #[inline]
    pub unsafe fn ToKeyIndex(transition_number: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        Self::kFirstIndex
            .wrapping_add(transition_number.wrapping_mul(Self::kEntrySize) as u32)
            .wrapping_add(Self::kEntryKeyIndex as u32) as i32
    }

    #[inline]
    pub unsafe fn ToTargetIndex(transition_number: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        Self::kFirstIndex
            .wrapping_add(transition_number.wrapping_mul(Self::kEntrySize) as u32)
            .wrapping_add(Self::kEntryTargetIndex as u32) as i32
    }

    // ===== PROTOTYPE TRANSITIONS =====
    // Cache format:
    //    0: finger - index of the first free cell in the cache
    //    1 + i: target map
    pub const kProtoTransitionHeaderSize: u32 = 1;

    pub const kMaxCachedPrototypeTransitions: u32 = 256;

    pub const kProtoTransitionNumberOfEntriesOffset: u32 = 0;

    // Returns the fixed array length required to hold number_of_transitions
    // transitions.
    #[inline]
    pub unsafe fn LengthFor(number_of_transitions: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        Self::ToKeyIndex(number_of_transitions)
    }
}
