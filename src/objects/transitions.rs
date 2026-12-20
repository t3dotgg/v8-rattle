// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/transitions-inl.h, src/objects/transitions.cc, src/objects/transitions.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::ranges_lower_bound::lower_bound;
use crate::lib::__functional::function::__Cr_function_fn_4630d;
use crate::lib::__functional::operations::__Cr_less_8c751;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ranges::iota_view::iota;
use crate::lib::__utility::pair::pair_Handle_String__Handle_Map;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_a50cb};
use crate::src::base::platform::mutex::{LockGuard, Mutex, MutexGuardIf};
use crate::src::base::small_vector::{SmallVector_Tagged_Map_16, base_kInlineSize_d7631};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::assert_scope::{AllowJSObjectModification, internal_PerThreadAssertScopeEmpty_a2f5d};
use crate::src::common::globals::{allocation_type, kAcquireLoad, kNotFound, kReleaseStore};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, Handle, direct_handle_Smi, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_22055, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array::{TaggedArrayBase_WeakFixedArray_MaybeObject, WeakFixedArray, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    IsPrototypeInfo_Tagged_HeapObject, IsPrototypeSharedClosureInfo_Tagged_HeapObject, IsString_Tagged_HeapObject,
    IsSymbol_Tagged_HeapObject, IsTransitionArray,
};
use crate::src::objects::map::{Map, Map_DeprecateTransitionTreeImpl_Lambda};
use crate::src::objects::map_updater::{MapUpdater_UpdateFieldType_Lambda_1297, MapUpdater_UpdateFieldType_Lambda_1298};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{
    Object, SIMPLE_PROPERTY_TRANSITION, SPECIAL_TRANSITION, TransitionKindFlag, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::property_details::{
    FROZEN, NONE, PropertyAttributes, PropertyDetails, PropertyKind, SEALED, property_cell_type, property_kind,
    property_location,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeWeak, MakeWeakOrSmi_Object, Tagged_9f24, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
    Tagged_a6bc, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{Union_Smi_Map_Weak_Map_07c1, Union_TransitionArray_Map_Weak_Map};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};

impl TransitionsAccessor {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn GetTransitionArray_Tagged_MaybeObject(
        isolate: *mut Isolate,
        raw_transitions: Tagged_MaybeObject,
    ) -> internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject> {
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TransitionArray>(
            raw_transitions.base.GetHeapObjectAssumeStrong(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetTransitionArray(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
    ) -> internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject> {
        let raw_transitions = Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
            Map::raw_transitions_AcquireLoadTag(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        );
        Self::GetTransitionArray_Tagged_MaybeObject(isolate, raw_transitions)
    }

    #[inline]
    pub unsafe fn transitions(this: *mut Self) -> internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject> {
        Self::GetTransitionArray_Tagged_MaybeObject((*this).isolate_, (*this).raw_transitions_)
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn HasPrototypeTransitions(this: *mut Self) -> bool {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_AcquireLoadTag_const_546b8(
            &raw const (*this).base.base,
            Self::kPrototypeTransitionsIndex as u32,
            kAcquireLoad,
        )
        .base
        .op_ne::<1>(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn GetPrototypeTransitions(this: *mut Self) -> internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject> {
        let prototype_transitions = Tagged_Object::new_TaggedImpl_1_usize(
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_AcquireLoadTag_const_546b8(
                &raw const (*this).base.base,
                Self::kPrototypeTransitionsIndex as u32,
                kAcquireLoad,
            )
            .base
            .GetHeapObjectAssumeStrong()
            .base,
        );
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
            prototype_transitions,
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Accessors for side-step transitions.
    #[inline]
    pub unsafe fn HasSideStepTransitions(this: *mut Self) -> bool {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            &raw const (*this).base.base,
            Self::kSideStepTransitionsIndex as u32,
        )
        .base
        .op_ne::<1>(Smi::zero().base)
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn HasSideStepTransitions(this: *mut Self) -> bool {
        if Self::encoding(this) != Self::kFullTransitionArray {
            return false;
        }
        TransitionArray::HasSideStepTransitions(Self::transitions(this).op_arrow())
    }

    #[inline]
    pub unsafe fn GetSideStepTransition(this: *mut Self, kind: SideStepTransition_Kind) -> Tagged_Object {
        let res = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            TransitionArray::GetSideStepTransitions(Self::transitions(this).op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            SideStepTransition::index_of(kind) as u32,
        );
        if res.base.internal_IsSmi_const_be119() {
            return Tagged_Object::new_TaggedImpl_1_usize(res.base.ToSmi().base);
        }
        let mut target = Tagged_HeapObject::new();
        if res.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut target) {
            return Tagged_Object::new_TaggedImpl_1_usize(target.base);
        }
        Tagged_Object::new_TaggedImpl_1_usize(SideStepTransition::Empty.base)
    }

    #[inline]
    pub unsafe fn SetSideStepTransition(this: *mut Self, kind: SideStepTransition_Kind, object: Tagged_Object) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            TransitionArray::GetSideStepTransitions(Self::transitions(this).op_arrow()).op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            SideStepTransition::index_of(kind) as u32,
            MakeWeakOrSmi_Object(object),
            kDefaultMode,
        );
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn GetSideStepTransitions(this: *mut Self) -> internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject> {
        let transitions = Tagged_Object::new_TaggedImpl_1_usize(
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                &raw const (*this).base.base,
                Self::kSideStepTransitionsIndex as u32,
            )
            .base
            .GetHeapObjectAssumeStrong()
            .base,
        );
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
            transitions,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetSideStepTransitions(
        this: *mut Self,
        transitions: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kSideStepTransitionsIndex as u32,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<WeakFixedArray>(transitions),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn GetKeySlot(this: *mut Self, transition_number: i32) -> CompressedHeapObjectSlot {
        CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_RawFieldOfElementAt_u32_const_8fc37(
                &raw const (*this).base.base,
                Self::ToKeyIndex(transition_number) as u32,
            )
            .base,
        )
    }

    #[inline]
    pub unsafe fn SetPrototypeTransitions(
        this: *mut Self,
        transitions: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_ReleaseStoreTag_WriteBar_6ede2(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kPrototypeTransitionsIndex as u32,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<WeakFixedArray>(transitions),
            kReleaseStore,
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn NumberOfPrototypeTransitions(
        proto_transitions: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) -> u32 {
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            proto_transitions.op_arrow() as *const FixedArrayBase,
        )) == 0
        {
            return 0;
        }
        let raw = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            proto_transitions.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kProtoTransitionNumberOfEntriesOffset,
        );
        let transitions = raw.base.ToSmi().value();
        transitions as u32
    }

    #[inline]
    pub unsafe fn GetKey(this: *mut Self, transition_number: i32) -> internal_Tagged_c3d49<Name, Tagged_HeapObject> {
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Name>(
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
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
    pub unsafe fn GetKey(this: *mut Self, transition_number: i32) -> internal_Tagged_c3d49<Name, Tagged_HeapObject> {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kWeakRef => {
                let map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    (*this)
                        .raw_transitions_
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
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
    /// Accessors for fetching instance transition at transition number.
    #[inline]
    pub unsafe fn SetKey(this: *mut Self, transition_number: i32, key: internal_Tagged_c3d49<Name, Tagged_HeapObject>) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::ToKeyIndex(transition_number) as u32,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<Name>(key),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn GetTargetSlot(this: *mut Self, transition_number: i32) -> CompressedHeapObjectSlot {
        CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_RawFieldOfElementAt_u32_const_8fc37(
                &raw const (*this).base.base,
                Self::ToTargetIndex(transition_number) as u32,
            )
            .base,
        )
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn GetTargetDetails(
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        target: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> PropertyDetails {
        let descriptor = Map::LastAdded(target.op_arrow());
        let descriptors = Map::instance_descriptors_AcquireLoadTag(target.op_arrow(), kAcquireLoad);
        // Transitions are allowed only for the last added property.
        DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn GetSimpleTargetDetails(
        this: *mut Self,
        transition: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> PropertyDetails {
        Map::GetLastDescriptorDetails(transition.op_arrow())
    }

    #[inline]
    pub unsafe fn GetSimpleTransitionKey(
        transition: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<Name, Tagged_HeapObject> {
        let descriptor = Map::LastAdded(transition.op_arrow());
        DescriptorArray::GetKey(Map::instance_descriptors(transition.op_arrow()).op_arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn GetTargetFromRaw(raw: Tagged_MaybeObject) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
            raw.base.GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TransitionArray {
    #[inline]
    pub unsafe fn GetRawTarget(this: *mut Self, transition_number: i32) -> Tagged_MaybeObject {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            &raw const (*this).base.base,
            Self::ToTargetIndex(transition_number) as u32,
        )
    }

    #[inline]
    pub unsafe fn GetTarget(this: *mut Self, transition_number: i32) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        let raw = Self::GetRawTarget(this, transition_number);
        TransitionsAccessor::GetTargetFromRaw(raw)
    }
}

impl TransitionsAccessor {
    #[inline]
    pub unsafe fn GetTarget(this: *mut Self, transition_number: i32) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kWeakRef => {
                return internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    (*this)
                        .raw_transitions_
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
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
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::ToTargetIndex(transition_number) as u32,
            value,
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn GetTargetIfExists(
        this: *mut Self,
        transition_number: i32,
        isolate: *mut Isolate,
        target: *mut internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> bool {
        let raw = Self::GetRawTarget(this, transition_number);
        let mut heap_object = Tagged_HeapObject::new();
        // If the raw target is a Smi, then this TransitionArray is in the process of
        // being deserialized, and doesn't yet have an initialized entry for this
        // transition.
        if raw.base.internal_IsSmi_const_be119() {
            return false;
        }
        if raw.base.GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
            && IsUndefined_Tagged_HeapObject(heap_object)
        {
            return false;
        }
        *target = TransitionsAccessor::GetTargetFromRaw(raw);
        true
    }

    #[inline]
    pub unsafe fn SearchNameForTesting(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        out_insertion_index: *mut i32,
    ) -> i32 {
        Self::SearchName(this, name, /* concurrent_search= */ false, out_insertion_index)
    }

    #[inline]
    pub unsafe fn SearchAndGetTargetForTesting(
        this: *mut Self,
        kind: PropertyKind,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        attributes: PropertyAttributes,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        Self::SearchAndGetTarget(this, kind, name, attributes)
    }

    /// Search a non-property transition (like elements kind, observe or frozen
    /// transitions).
    #[inline]
    pub unsafe fn SearchSpecial(
        this: *mut Self,
        symbol: internal_Tagged_c3d49<Symbol, Tagged_HeapObject>,
        concurrent_search: bool,
        out_insertion_index: *mut i32,
    ) -> i32 {
        Self::SearchName(
            this,
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<Symbol>(symbol),
            concurrent_search,
            out_insertion_index,
        )
    }

    /// Search a first transition for a given property name.
    #[inline]
    pub unsafe fn SearchName(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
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
    pub unsafe fn BinarySearchName(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        out_insertion_index: *mut i32,
    ) -> i32 {
        let end = Self::number_of_transitions(this);
        // Binary search must not be used for small number of descriptors since
        // the descriptor array is not sorted yet.
        let hash = Name::hash(name.op_arrow());
        // Find the first index whose key's hash is greater-than-or-equal-to the
        // search hash.
        let mut i = lower_bound
            .call_2ca2(
                iota.call(0, end),
                &raw const hash,
                rt::zeroed!(__Cr_less_8c751),
                TransitionArray_BinarySearchName_Lambda { this_: this },
            )
            .op_deref();
        // There may have been hash collisions, so search for the name from the first
        // index until the first non-matching hash.
        while i < end {
            let entry = Self::GetKey(this, i);
            if entry.base.base.op_eq::<1>(name.base.base) {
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
    pub unsafe fn LinearSearchName(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        out_insertion_index: *mut i32,
    ) -> i32 {
        let len = Self::number_of_transitions(this);
        for i in 0..len {
            if Self::GetKey(this, i).base.base.op_eq::<1>(name.base.base) {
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
    /// {concurrent_access} signals that the TransitionsAccessor will only be used
    /// in background threads. It acquires a reader lock for critical paths, as
    /// well as blocking the accessor from modifying the TransitionsArray.
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        concurrent_access: bool,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            map_: map,
            raw_transitions_: Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
                Map::raw_transitions_AcquireLoadTag(map.op_arrow(), kAcquireLoad),
            ),
            encoding_: 0,
            concurrent_access_: false,
        };
        this.encoding_ = Self::GetEncoding_Tagged_MaybeObject(this.isolate_, this.raw_transitions_);
        this.concurrent_access_ = concurrent_access;
        this
    }

    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 { TransitionArray::Capacity(Self::transitions(this).op_arrow()) }

    #[inline]
    pub unsafe fn GetEncoding_Tagged_MaybeObject(
        isolate: *mut Isolate,
        raw_transitions: Tagged_MaybeObject,
    ) -> TransitionsAccessor_Encoding {
        let mut heap_object = Tagged_HeapObject::new();
        if raw_transitions.base.internal_IsSmi_const_be119()
            || raw_transitions.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
        {
            Self::kUninitialized
        } else if raw_transitions.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            Self::kWeakRef
        } else if raw_transitions
            .base
            .GetHeapObjectIfStrong_Isolate_ptr::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                isolate,
                &raw mut heap_object,
            )
        {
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

    #[inline]
    pub unsafe fn GetEncoding(isolate: *mut Isolate, map: DirectHandle<Map>) -> TransitionsAccessor_Encoding {
        let raw_transitions = Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
            Map::raw_transitions_AcquireLoadTag(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        );
        Self::GetEncoding_Tagged_MaybeObject(isolate, raw_transitions)
    }

    #[inline]
    pub unsafe fn SearchTransition_Isolate_ptr(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> MaybeHandle<Map> {
        let result = Self::SearchTransition(
            &mut Self::new(isolate, map.internal_op_deref_const_6bcd5(), false),
            name,
            kind,
            attributes,
        );
        if result.base.is_null() {
            return MaybeHandle::<Map>::new();
        }
        MaybeHandle::<Map>::new_T_Isolate_ptr(result, isolate)
    }

    #[inline]
    pub unsafe fn SearchSpecial_Isolate_ptr(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: internal_Tagged_c3d49<Symbol, Tagged_HeapObject>,
    ) -> MaybeHandle<Map> {
        let result = Self::SearchSpecial(&mut Self::new(isolate, map.internal_op_deref_const_6bcd5(), false), name);
        if result.base.is_null() {
            return MaybeHandle::<Map>::new();
        }
        MaybeHandle::<Map>::new_T_Isolate_ptr(result, isolate)
    }

    /// Convenient helper for calling from the main thread, for other cases
    /// use the instance method above.
    #[inline]
    pub unsafe fn GetPrototypeTransition_Isolate_ptr(
        isolate: *mut Isolate,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        prototype: Tagged_Object,
    ) -> __Cr_optional_15d95<internal_Tagged_c3d49<Map, Tagged_HeapObject>> {
        // This helper is supposed to be used only from the main thread.
        Self::GetPrototypeTransition(&mut Self::new(isolate, map, false), prototype)
    }
}

impl TransitionArray {
    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn number_of_transitions(this: *const Self) -> i32 {
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            &raw const (*this).base.base.base,
        )) < Self::kFirstIndex
        {
            return 0;
        }
        let transitions = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            &raw const (*this).base.base,
            Self::kTransitionLengthIndex as u32,
        )
        .base
        .ToSmi()
        .value();
        transitions
    }

    /// Compares two tuples <key, kind, attributes>, returns -1 if
    /// tuple1 is "less" than tuple2, 0 if tuple1 equal to tuple2 and 1 otherwise.
    #[inline]
    pub unsafe fn CompareKeys(
        key1: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        hash1: u32,
        kind1: PropertyKind,
        attributes1: PropertyAttributes,
        key2: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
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

    /// Compares keys, returns -1 if key1 is "less" than key2,
    /// 0 if key1 equal to key2 and 1 otherwise.
    #[inline]
    pub unsafe fn CompareNames(
        key1: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        hash1: u32,
        key2: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        hash2: u32,
    ) -> i32 {
        if key1.base.base.op_ne::<1>(key2.base.base) {
            // In case of hash collisions key1 is always "less" than key2.
            return if hash1 <= hash2 { -1 } else { 1 };
        }
        0
    }

    /// Compares two details, returns -1 if details1 is "less" than details2,
    /// 0 if details1 equal to details2 and 1 otherwise.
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
        if attributes1 != attributes2 {
            return if (attributes1 as i32) < attributes2 as i32 { -1 } else { 1 };
        }
        0
    }

    #[inline]
    pub unsafe fn Set(
        this: *mut Self,
        transition_number: i32,
        key: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        target: Tagged_MaybeObject,
    ) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::ToKeyIndex(transition_number) as u32,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<Name>(key),
            kDefaultMode,
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::ToTargetIndex(transition_number) as u32,
            target,
            kDefaultMode,
        );
    }

    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            &raw const (*this).base.base.base,
        ));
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
        transition_name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        transition_target: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        key_chars: base_Vector_d161b<u8>,
    ) -> bool {
        if Map::NumberOfOwnDescriptors(transition_target.op_arrow()) == 0 {
            return false;
        }
        let details = Self::GetSimpleTargetDetails(this, transition_target);
        if details.location() != property_location::kField {
            return false;
        }
        if details.attributes() != NONE {
            return false;
        }
        if !IsString_Tagged_HeapObject(transition_name.base) {
            return false;
        }
        if !String_::IsEqualTo_0_u8(
            internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                transition_name,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            key_chars,
        ) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn IsExpectedTransition_u16(
        this: *mut Self,
        transition_name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        transition_target: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        key_chars: base_Vector_d161b<u16>,
    ) -> bool {
        if Map::NumberOfOwnDescriptors(transition_target.op_arrow()) == 0 {
            return false;
        }
        let details = Self::GetSimpleTargetDetails(this, transition_target);
        if details.location() != property_location::kField {
            return false;
        }
        if details.attributes() != NONE {
            return false;
        }
        if !IsString_Tagged_HeapObject(transition_name.base) {
            return false;
        }
        if !String_::IsEqualTo_0_u16(
            internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                transition_name,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            key_chars,
        ) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn ExpectedTransition_u8(
        this: *mut Self,
        key_chars: base_Vector_d161b<u8>,
    ) -> pair_Handle_String__Handle_Map {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => {
                return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                    Handle::<String_>::null(),
                    Handle::<Map>::null(),
                );
            }
            Self::kWeakRef => {
                let target = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    (*this)
                        .raw_transitions_
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                );
                let name = Self::GetSimpleTransitionKey(target);
                if Self::IsExpectedTransition_u8(this, name, target, key_chars) {
                    return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                        internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                                name,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        ),
                        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(target, (*this).isolate_),
                    );
                }
                return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                    Handle::<String_>::null(),
                    Handle::<Map>::null(),
                );
            }
            Self::kFullTransitionArray => {
                let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TransitionArray>(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeStrong(),
                    SourceLocation::CurrentIfDebug(),
                );
                let entries = TransitionArray::number_of_transitions(array.op_arrow());
                // Do linear search for small entries.
                let kMaxEntriesForLinearSearch: i32 = 8;
                if entries > kMaxEntriesForLinearSearch {
                    return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                        Handle::<String_>::null(),
                        Handle::<Map>::null(),
                    );
                }
                let mut i = entries.wrapping_sub(1);
                while i >= 0 {
                    let name = TransitionArray::GetKey(array.op_arrow(), i);
                    let target = TransitionArray::GetTarget(array.op_arrow(), i);
                    if Self::IsExpectedTransition_u8(this, name, target, key_chars) {
                        return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                            internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                                internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                                    name,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                                (*this).isolate_,
                            ),
                            internal_handle_T_Isolate_ptr_72_3c72b::<Map>(Self::GetTarget(this, i), (*this).isolate_),
                        );
                    }
                    i = i.wrapping_sub(1);
                }
                return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                    Handle::<String_>::null(),
                    Handle::<Map>::null(),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ExpectedTransition_u16(
        this: *mut Self,
        key_chars: base_Vector_d161b<u16>,
    ) -> pair_Handle_String__Handle_Map {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => {
                return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                    Handle::<String_>::null(),
                    Handle::<Map>::null(),
                );
            }
            Self::kWeakRef => {
                let target = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    (*this)
                        .raw_transitions_
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                );
                let name = Self::GetSimpleTransitionKey(target);
                if Self::IsExpectedTransition_u16(this, name, target, key_chars) {
                    return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                        internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                                name,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        ),
                        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(target, (*this).isolate_),
                    );
                }
                return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                    Handle::<String_>::null(),
                    Handle::<Map>::null(),
                );
            }
            Self::kFullTransitionArray => {
                let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TransitionArray>(
                    (*this).raw_transitions_.base.GetHeapObjectAssumeStrong(),
                    SourceLocation::CurrentIfDebug(),
                );
                let entries = TransitionArray::number_of_transitions(array.op_arrow());
                // Do linear search for small entries.
                let kMaxEntriesForLinearSearch: i32 = 8;
                if entries > kMaxEntriesForLinearSearch {
                    return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                        Handle::<String_>::null(),
                        Handle::<Map>::null(),
                    );
                }
                let mut i = entries.wrapping_sub(1);
                while i >= 0 {
                    let name = TransitionArray::GetKey(array.op_arrow(), i);
                    let target = TransitionArray::GetTarget(array.op_arrow(), i);
                    if Self::IsExpectedTransition_u16(this, name, target, key_chars) {
                        return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                            internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                                internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                                    name,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                                (*this).isolate_,
                            ),
                            internal_handle_T_Isolate_ptr_72_3c72b::<Map>(Self::GetTarget(this, i), (*this).isolate_),
                        );
                    }
                    i = i.wrapping_sub(1);
                }
                return pair_Handle_String__Handle_Map::__Cr_new_T_T_155_a811d(
                    Handle::<String_>::null(),
                    Handle::<Map>::null(),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ForEachTransitionWithKey_Lambda_Lambda_Lambda_0(
        this: *mut Self,
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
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
                let target = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    (*this)
                        .raw_transitions_
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                );
                MapUpdater_UpdateFieldType_Lambda_1297::call(&raw const callback, target);
                return;
            }
            Self::kFullTransitionArray => {
                rt::local!(scope, MutexGuardIf);
                MutexGuardIf::ctor(
                    scope,
                    Isolate::full_transition_array_access((*this).isolate_),
                    (*this).concurrent_access_,
                );
                let _scope = rt::guard(scope);
                let transition_array = Self::transitions(this);
                let num_transitions = TransitionArray::number_of_transitions(transition_array.op_arrow());
                for i in 0..num_transitions {
                    MapUpdater_UpdateFieldType_Lambda_1297::call(&raw const callback, Self::GetTarget(this, i));
                }
                if TransitionArray::HasPrototypeTransitions(Self::transitions(this).op_arrow()) {
                    let cache = TransitionArray::GetPrototypeTransitions(Self::transitions(this).op_arrow());
                    let length = TransitionArray::NumberOfPrototypeTransitions(cache);
                    for i in 0..length {
                        let target = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                            cache.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                            TransitionArray::kProtoTransitionHeaderSize.wrapping_add(i),
                        );
                        let mut heap_object = Tagged_HeapObject::new();
                        if target.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                            &raw mut heap_object,
                        ) {
                            MapUpdater_UpdateFieldType_Lambda_1297::call(
                                &raw const proto_transition_callback,
                                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                                    heap_object,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                            );
                        }
                    }
                }
                if TransitionArray::HasSideStepTransitions(Self::transitions(this).op_arrow()) {
                    let cache = TransitionArray::GetSideStepTransitions(Self::transitions(this).op_arrow());
                    let mut i = SideStepTransition::kFirstMapIdx;
                    while i <= SideStepTransition::kLastMapIdx {
                        let target = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                            cache.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                            i,
                        );
                        if target.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                            || target.base.op_eq::<1>(SideStepTransition::Unreachable.base)
                        {
                            MapUpdater_UpdateFieldType_Lambda_1298::call(
                                &raw const side_step_transition_callback,
                                target
                                    .base
                                    .GetHeapObjectOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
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
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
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
                let target = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    (*this)
                        .raw_transitions_
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                );
                Map_DeprecateTransitionTreeImpl_Lambda::call(&raw const callback, target);
                return;
            }
            Self::kFullTransitionArray => {
                rt::local!(scope, MutexGuardIf);
                MutexGuardIf::ctor(
                    scope,
                    Isolate::full_transition_array_access((*this).isolate_),
                    (*this).concurrent_access_,
                );
                let _scope = rt::guard(scope);
                let transition_array = Self::transitions(this);
                let num_transitions = TransitionArray::number_of_transitions(transition_array.op_arrow());
                for i in 0..num_transitions {
                    Map_DeprecateTransitionTreeImpl_Lambda::call(&raw const callback, Self::GetTarget(this, i));
                }
                if TransitionArray::HasPrototypeTransitions(Self::transitions(this).op_arrow()) {
                    let cache = TransitionArray::GetPrototypeTransitions(Self::transitions(this).op_arrow());
                    let length = TransitionArray::NumberOfPrototypeTransitions(cache);
                    for i in 0..length {
                        let target = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                            cache.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                            TransitionArray::kProtoTransitionHeaderSize.wrapping_add(i),
                        );
                        let mut heap_object = Tagged_HeapObject::new();
                        if target.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                            &raw mut heap_object,
                        ) {
                            Map_DeprecateTransitionTreeImpl_Lambda::call(
                                &raw const proto_transition_callback,
                                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                                    heap_object,
                                    SourceLocation::CurrentIfDebug(),
                                ),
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

    #[inline]
    pub unsafe fn GetSimpleTransition(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        let raw_transitions = Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
            Map::raw_transitions_AcquireLoadTag(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        );
        match Self::GetEncoding_Tagged_MaybeObject(isolate, raw_transitions) {
            Self::kWeakRef => internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                raw_transitions.base.GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                SourceLocation::CurrentIfDebug(),
            ),
            _ => internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new(),
        }
    }

    pub unsafe fn HasSimpleTransitionTo(this: *mut Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
        match Self::encoding(this) {
            Self::kWeakRef => {
                return (*this)
                    .raw_transitions_
                    .base
                    .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                    .base
                    .op_eq::<1>(map.base.base);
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

    pub unsafe fn InsertHelper(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        target: DirectHandle<Map>,
        flag: TransitionKindFlag,
    ) {
        let encoding = Self::GetEncoding(isolate, map);
        Map::SetBackPointer(
            target.internal_op_deref_const_6bcd5().op_arrow(),
            map.internal_op_deref_const_6bcd5().base,
            UPDATE_WRITE_BARRIER,
        );
        // If the map doesn't have any transitions at all yet, install the new one.
        if encoding == Self::kUninitialized || encoding == Self::kMigrationTarget {
            if flag == SIMPLE_PROPERTY_TRANSITION {
                Self::ReplaceTransitions(
                    isolate,
                    map,
                    Tagged_a6bc::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                        target.internal_op_deref_const_6bcd5(),
                    )),
                );
                return;
            }
            // If the flag requires a full TransitionArray, allocate one.
            let result = Factory::NewTransitionArray(Isolate::factory(isolate), 1, 0);
            TransitionArray::Set(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                0,
                name.internal_op_deref_const_6bcd5(),
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    target.internal_op_deref_const_6bcd5(),
                )),
            );
            Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
            return;
        }
        if encoding == Self::kWeakRef {
            let mut simple_transition = Self::GetSimpleTransition(isolate, map);
            if flag == SIMPLE_PROPERTY_TRANSITION {
                let key = Self::GetSimpleTransitionKey(simple_transition);
                let old_details = Map::GetLastDescriptorDetails(simple_transition.op_arrow());
                let new_details = Self::GetTargetDetails(
                    name.internal_op_deref_const_6bcd5(),
                    target.internal_op_deref_const_6bcd5(),
                );
                if Name::Equals(key.op_arrow(), name.internal_op_deref_const_6bcd5())
                    && old_details.kind() == new_details.kind()
                    && old_details.attributes() == new_details.attributes()
                {
                    Self::ReplaceTransitions(
                        isolate,
                        map,
                        Tagged_a6bc::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                            target.internal_op_deref_const_6bcd5(),
                        )),
                    );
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
                    result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    0,
                    name.internal_op_deref_const_6bcd5(),
                    Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                        target.internal_op_deref_const_6bcd5(),
                    )),
                );
                Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
                return;
            }
            // Insert the original transition in index 0.
            TransitionArray::Set(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                0,
                Self::GetSimpleTransitionKey(simple_transition),
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(simple_transition)),
            );
            // Search for the correct index to insert the new transition.
            let mut insertion_index: i32 = 0;
            let index: i32 = if flag == SPECIAL_TRANSITION {
                TransitionArray::SearchSpecial(
                    result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, Symbol>(
                        name.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    false,
                    &raw mut insertion_index,
                )
            } else {
                let details = Self::GetTargetDetails(
                    name.internal_op_deref_const_6bcd5(),
                    target.internal_op_deref_const_6bcd5(),
                );
                TransitionArray::Search(
                    result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    details.kind(),
                    name.internal_op_deref_const_6bcd5(),
                    details.attributes(),
                    &raw mut insertion_index,
                )
            };
            TransitionArray::SetNumberOfTransitions(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 2);
            if insertion_index == 0 {
                // If the new transition will be inserted in index 0, move the original
                // transition to index 1.
                TransitionArray::Set(
                    result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    1,
                    Self::GetSimpleTransitionKey(simple_transition),
                    Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(simple_transition)),
                );
            }
            TransitionArray::SetKey(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                insertion_index,
                name.internal_op_deref_const_6bcd5(),
            );
            TransitionArray::SetRawTarget(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                insertion_index,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    target.internal_op_deref_const_6bcd5(),
                )),
            );
            Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
            return;
        }
        // At this point, we know that the map has a full TransitionArray.
        let mut insertion_index = kNotFound;
        let is_special_transition = flag == SPECIAL_TRANSITION;
        let details: PropertyDetails = if is_special_transition {
            PropertyDetails::Empty(property_cell_type::kNoCell)
        } else {
            Self::GetTargetDetails(name.internal_op_deref_const_6bcd5(), target.internal_op_deref_const_6bcd5())
        };
        let array = Self::GetTransitionArray(isolate, map);
        let mut number_of_transitions = TransitionArray::number_of_transitions(array.op_arrow());
        let index: i32 = if is_special_transition {
            TransitionArray::SearchSpecial(
                array.op_arrow(),
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, Symbol>(
                    name.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                ),
                false,
                &raw mut insertion_index,
            )
        } else {
            TransitionArray::Search(
                array.op_arrow(),
                details.kind(),
                name.internal_op_deref_const_6bcd5(),
                details.attributes(),
                &raw mut insertion_index,
            )
        };
        // If an existing entry was found, overwrite it and return.
        if index != kNotFound {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::full_transition_array_access(isolate)));
            TransitionArray::SetRawTarget(
                array.op_arrow(),
                index,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    target.internal_op_deref_const_6bcd5(),
                )),
            );
            return;
        }
        let mut new_nof = number_of_transitions.wrapping_add(1);
        let _cmp = CmpLEImpl_i32_i32(new_nof, Self::kMaxNumberOfTransitions);
        rt::check!(_cmp, V8_Fatal, c"new_nof <= kMaxNumberOfTransitions");
        // If there is enough capacity, insert new entry into the existing array.
        if new_nof <= TransitionArray::Capacity(array.op_arrow()) {
            let _mutex_guard_2 = rt::scoped(LockGuard::<Mutex>::new(Isolate::full_transition_array_access(isolate)));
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
            TransitionArray::SetKey(array.op_arrow(), insertion_index, name.internal_op_deref_const_6bcd5());
            TransitionArray::SetRawTarget(
                array.op_arrow(),
                insertion_index,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    target.internal_op_deref_const_6bcd5(),
                )),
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
        // TODO(375937549): Convert these to uint32_t.
        let result = Factory::NewTransitionArray(Isolate::factory(isolate), new_nof as u32, slack as u32);
        // The map's transition array may have shrunk during the allocation above as
        // it was weakly traversed, though it is guaranteed not to disappear. Trim the
        // result copy if needed, and recompute variables.
        let array = Self::GetTransitionArray(isolate, map);
        if TransitionArray::number_of_transitions(array.op_arrow()) != number_of_transitions {
            let index: i32 = if is_special_transition {
                TransitionArray::SearchSpecial(
                    array.op_arrow(),
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, Symbol>(
                        name.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    false,
                    &raw mut insertion_index,
                )
            } else {
                TransitionArray::Search(
                    array.op_arrow(),
                    details.kind(),
                    name.internal_op_deref_const_6bcd5(),
                    details.attributes(),
                    &raw mut insertion_index,
                )
            };
            let _cmp = base_CmpEQImpl_T_T_424_a50cb(index, kNotFound);
            rt::check!(_cmp, V8_Fatal, c"index == kNotFound");
            number_of_transitions = TransitionArray::number_of_transitions(array.op_arrow());
            new_nof = number_of_transitions.wrapping_add(1);
            TransitionArray::SetNumberOfTransitions(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                new_nof,
            );
        }
        if TransitionArray::HasPrototypeTransitions(array.op_arrow()) {
            TransitionArray::SetPrototypeTransitions(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                TransitionArray::GetPrototypeTransitions(array.op_arrow()),
            );
        }
        if TransitionArray::HasSideStepTransitions(array.op_arrow()) {
            TransitionArray::SetSideStepTransitions(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                TransitionArray::GetSideStepTransitions(array.op_arrow()),
            );
        }
        let mut i: i32 = 0;
        while i < insertion_index {
            TransitionArray::Set(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
                TransitionArray::GetKey(array.op_arrow(), i),
                TransitionArray::GetRawTarget(array.op_arrow(), i),
            );
            i = i.wrapping_add(1);
        }
        TransitionArray::Set(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            insertion_index,
            name.internal_op_deref_const_6bcd5(),
            Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                target.internal_op_deref_const_6bcd5(),
            )),
        );
        for i in insertion_index..number_of_transitions {
            TransitionArray::Set(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i.wrapping_add(1),
                TransitionArray::GetKey(array.op_arrow(), i),
                TransitionArray::GetRawTarget(array.op_arrow(), i),
            );
        }
        // The new size exceeds the threshold for linear search, sort the array
        // for binary search later.
        if new_nof == TransitionArray::kMaxElementsForLinearSearch + 1 {
            TransitionArray::Sort(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
        }
        Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
    }

    pub unsafe fn SearchTransition(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => return internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new(),
            Self::kWeakRef => {
                let map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    (*this)
                        .raw_transitions_
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                );
                if !Self::IsMatchingMap(map, name, kind, attributes) {
                    return internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
                }
                return map;
            }
            Self::kFullTransitionArray => {
                rt::local!(guard, MutexGuardIf);
                MutexGuardIf::ctor(
                    guard,
                    Isolate::full_transition_array_access((*this).isolate_),
                    (*this).concurrent_access_,
                );
                let _guard = rt::guard(guard);
                return TransitionArray::SearchAndGetTarget(Self::transitions(this).op_arrow(), kind, name, attributes);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Searches for a transition with a special symbol.
    pub unsafe fn SearchSpecial(
        this: *mut Self,
        name: internal_Tagged_c3d49<Symbol, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        if Self::encoding(this) != Self::kFullTransitionArray {
            return internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        }
        rt::local!(guard, MutexGuardIf);
        MutexGuardIf::ctor(guard, Isolate::full_transition_array_access((*this).isolate_), (*this).concurrent_access_);
        let _guard = rt::guard(guard);
        let transition = TransitionArray::SearchSpecial(
            Self::transitions(this).op_arrow(),
            name,
            (*this).concurrent_access_,
            std::ptr::null_mut::<i32>(),
        );
        if transition == kNotFound {
            return internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        }
        TransitionArray::GetTarget(Self::transitions(this).op_arrow(), transition)
    }

    /// Returns true for non-property transitions like elements kind, or
    /// or frozen/sealed transitions.
    pub unsafe fn IsSpecialTransition(
        roots: ReadOnlyRoots,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    ) -> bool {
        if !IsSymbol_Tagged_HeapObject(name.base) {
            return false;
        }
        name.base.base.op_eq::<1>(roots.nonextensible_symbol().base.base.base)
            || name.base.base.op_eq::<1>(roots.sealed_symbol().base.base.base)
            || name.base.base.op_eq::<1>(roots.frozen_symbol().base.base.base)
            || name.base.base.op_eq::<1>(roots.elements_transition_symbol().base.base.base)
            || name.base.base.op_eq::<1>(roots.detached_symbol().base.base.base)
    }

    pub unsafe fn FindTransitionToField(this: *mut Self, name: DirectHandle<String_>) -> MaybeHandle<Map> {
        let target = Self::SearchTransition(
            this,
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                name.internal_op_deref_const_6bcd5(),
            ),
            property_kind::kData,
            NONE,
        );
        if target.base.is_null() {
            return MaybeHandle::<Map>::new();
        }
        MaybeHandle::<Map>::new_T_39::<Map>(Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(target, (*this).isolate_))
    }

    /// Find all transitions with given name and calls the callback.
    /// Neither GCs nor operations requiring Isolate::full_transition_array_access
    /// lock are allowed inside the callback.
    /// If any of the GC- or lock-requiring processing is necessary, it has to be
    /// done outside of the callback.
    pub unsafe fn ForEachTransitionTo(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        callback: *const __Cr_function_fn_4630d,
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        match Self::encoding(this) {
            Self::kPrototypeInfo
            | Self::kPrototypeSharedClosureInfo
            | Self::kUninitialized
            | Self::kMigrationTarget => return,
            Self::kWeakRef => {
                let target = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    (*this)
                        .raw_transitions_
                        .base
                        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                );
                let descriptor = Map::LastAdded(target.op_arrow());
                let descriptors = Map::instance_descriptors_AcquireLoadTag(target.op_arrow(), kAcquireLoad);
                let key = DescriptorArray::GetKey(descriptors.op_arrow(), descriptor);
                if key.base.base.op_eq::<1>(name.base.base) {
                    __Cr_function_fn_4630d::__Cr_call_T_const_031c3(callback, target);
                }
                return;
            }
            Self::kFullTransitionArray => {
                rt::local!(guard, MutexGuardIf);
                MutexGuardIf::ctor(
                    guard,
                    Isolate::full_transition_array_access((*this).isolate_),
                    (*this).concurrent_access_,
                );
                let _guard = rt::guard(guard);
                TransitionArray::ForEachTransitionTo(Self::transitions(this).op_arrow(), name, callback);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn CanHaveMoreTransitions(isolate: *mut Isolate, map: DirectHandle<Map>) -> bool {
        if Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        let raw_transitions = Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
            Map::raw_transitions_AcquireLoadTag(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        );
        if Self::GetEncoding_Tagged_MaybeObject(isolate, raw_transitions) == Self::kFullTransitionArray {
            return TransitionArray::number_of_transitions(
                Self::GetTransitionArray_Tagged_MaybeObject(isolate, raw_transitions).op_arrow(),
            ) < Self::kMaxNumberOfTransitions;
        }
        true
    }

    pub unsafe fn IsMatchingMap(
        target: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        kind: PropertyKind,
        attributes: PropertyAttributes,
    ) -> bool {
        let descriptor = Map::LastAdded(target.op_arrow());
        let descriptors = Map::instance_descriptors_AcquireLoadTag(target.op_arrow(), kAcquireLoad);
        let key = DescriptorArray::GetKey(descriptors.op_arrow(), descriptor);
        if key.base.base.op_ne::<1>(name.base.base) {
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
    pub unsafe fn CompactPrototypeTransitionArray(
        isolate: *mut Isolate,
        array: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
    ) -> bool {
        let header = Self::kProtoTransitionHeaderSize;
        let number_of_transitions = Self::NumberOfPrototypeTransitions(array);
        if number_of_transitions == 0 {
            // Empty array cannot be compacted.
            return false;
        }
        let mut new_number_of_transitions: u32 = 0;
        for i in 0..number_of_transitions {
            let target = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                array.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                header.wrapping_add(i),
            );
            if !target.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                if new_number_of_transitions != i {
                    TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(array.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject, header.wrapping_add(new_number_of_transitions), target, kDefaultMode);
                }
                new_number_of_transitions = new_number_of_transitions.wrapping_add(1);
            }
        }
        // Fill slots that became free with undefined value.
        let undefined = Tagged_MaybeObject::internal_new_T_674_e6ea9::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
        );
        for i in new_number_of_transitions..number_of_transitions {
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                array.op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                header.wrapping_add(i),
                undefined,
                kDefaultMode,
            );
        }
        if number_of_transitions != new_number_of_transitions {
            Self::SetNumberOfPrototypeTransitions(array, new_number_of_transitions);
        }
        new_number_of_transitions < number_of_transitions
    }

    pub unsafe fn GrowPrototypeTransitionArray(
        array: DirectHandle<WeakFixedArray>,
        mut new_capacity: u32,
        isolate: *mut Isolate,
    ) -> DirectHandle<WeakFixedArray> {
        // Grow array by factor 2 up to MaxCachedPrototypeTransitions.
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let capacity: u32 = if array_len >= Self::kProtoTransitionHeaderSize {
            array_len.wrapping_sub(Self::kProtoTransitionHeaderSize)
        } else {
            0
        };
        new_capacity = Self::kMaxCachedPrototypeTransitions.min(new_capacity);
        let grow_by = new_capacity.wrapping_sub(capacity);
        let new_array = Factory::CopyWeakFixedArrayAndGrow(Isolate::factory(isolate), array, grow_by);
        if capacity == 0 {
            // There was no prototype transitions array before, so the size
            // couldn't be copied. Initialize it explicitly.
            Self::SetNumberOfPrototypeTransitions(new_array.internal_op_deref_const_6bcd5(), 0);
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
    /// PutPrototypeTransition can trigger GC.
    pub unsafe fn PutPrototypeTransition(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        prototype: DirectHandle<Object>,
        target_map: DirectHandle<Map>,
    ) -> bool {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        // Only the main thread should write to transition arrays.
        // It's OK to read the transition array without holding the
        // full_transition_array_access lock in read mode, since this is only called
        // in the main thread, and the main thread is the only writer. In addition, we
        // shouldn't GC while holding the lock, because it will cause a deadlock if a
        // background thread is waiting for the shared mutex outside of a safepoint.

        // Don't cache prototype transition if this map is either shared, or a map of
        // a prototype.
        if Map::is_prototype_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        if Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || !(*v8_flags.p()).cache_prototype_transitions.to_bool()
        {
            return false;
        }
        let header = TransitionArray::kProtoTransitionHeaderSize;
        let mut cache = DirectHandle::<WeakFixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::GetPrototypeTransitions(&mut Self::new(isolate, map.internal_op_deref_const_6bcd5(), false)),
            isolate,
        );
        let cache_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let capacity: u32 = if cache_len >= header { cache_len.wrapping_sub(header) } else { 0 };
        let transitions =
            TransitionArray::NumberOfPrototypeTransitions(cache.internal_op_deref_const_6bcd5()).wrapping_add(1);
        if transitions > capacity {
            // Grow the array if compacting it doesn't free space.
            let compacted: bool = {
                let _guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::full_transition_array_access(isolate)));
                TransitionArray::CompactPrototypeTransitionArray(isolate, cache.internal_op_deref_const_6bcd5())
            };
            if !compacted {
                if capacity == TransitionArray::kMaxCachedPrototypeTransitions {
                    return false;
                }
                cache = TransitionArray::GrowPrototypeTransitionArray(cache, 2u32.wrapping_mul(transitions), isolate);
                Self::SetPrototypeTransitions(isolate, map, cache);
            }
        }
        Map::SetBackPointer(
            target_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            map.internal_op_deref_const_6bcd5().base,
            UPDATE_WRITE_BARRIER,
        );
        // Reload number of transitions as they might have been compacted.
        let last = TransitionArray::NumberOfPrototypeTransitions(cache.internal_op_deref_const_6bcd5());
        let entry = header.wrapping_add(last);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(Isolate::full_transition_array_access(isolate)));
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                entry,
                Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(
                    target_map.internal_op_deref_const_6bcd5(),
                )),
                kDefaultMode,
            );
            TransitionArray::SetNumberOfPrototypeTransitions(
                cache.internal_op_deref_const_6bcd5(),
                last.wrapping_add(1),
            );
        }
        true
    }

    pub unsafe fn GetPrototypeTransition(
        this: *mut Self,
        prototype: Tagged_Object,
    ) -> __Cr_optional_15d95<internal_Tagged_c3d49<Map, Tagged_HeapObject>> {
        if Self::encoding(this) != Self::kFullTransitionArray {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<Map, Tagged_HeapObject>>::__Cr_new_0c043();
        }
        rt::local!(guard, MutexGuardIf);
        MutexGuardIf::ctor(guard, Isolate::full_transition_array_access((*this).isolate_), (*this).concurrent_access_);
        let _guard = rt::guard(guard);
        let cache = Self::GetPrototypeTransitions(this);
        let length = TransitionArray::NumberOfPrototypeTransitions(cache);
        for i in 0..length {
            let target = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                cache.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                TransitionArray::kProtoTransitionHeaderSize.wrapping_add(i),
            );
            let mut heap_object = Tagged_HeapObject::new();
            if target
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
            {
                let target_map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    heap_object,
                    SourceLocation::CurrentIfDebug(),
                );
                if Map::prototype(target_map.op_arrow()).base.base.op_eq::<1>(prototype.base) {
                    return __Cr_optional_15d95::<internal_Tagged_c3d49<Map, Tagged_HeapObject>>::__Cr_new_T_389_124fd(
                        target_map,
                    );
                }
            }
        }
        __Cr_optional_15d95::<internal_Tagged_c3d49<Map, Tagged_HeapObject>>::__Cr_new_0c043()
    }

    pub unsafe fn GetPrototypeTransitions(this: *mut Self) -> internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject> {
        if !Self::HasPrototypeTransitions(this) {
            return internal_Tagged_c3d49::<WeakFixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                WeakFixedArray,
            >(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_weak_fixed_array());
        }
        TransitionArray::GetPrototypeTransitions(Self::transitions(this).op_arrow())
    }
}

impl TransitionArray {
    pub unsafe fn SetNumberOfPrototypeTransitions(
        proto_transitions: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
        value: u32,
    ) {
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

    /// During the first-time Map::Update and Map::TryUpdate, the migration target
    /// map could be cached in the raw_transitions slot of the old map that is
    /// deprecated from the map transition tree. The next time old map is updated,
    /// we will check this cache slot as a shortcut to get the migration target
    /// map.
    pub unsafe fn SetMigrationTarget(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        migration_target: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        // We only cache the migration target for maps with empty transitions for GC's
        // sake.
        if Self::GetEncoding(isolate, map) != Self::kUninitialized {
            return;
        }
        Map::set_raw_transitions_ReleaseStoreTag(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_9f24::internal_new_T_674_e6ea9::<Map>(migration_target),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn GetMigrationTarget(this: *mut Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        if Self::encoding(this) == Self::kMigrationTarget {
            return internal_Cast_T_SourceLocation_520_22055::<Union_Smi_Map_Weak_Map_07c1, Map>(
                Map::raw_transitions_AcquireLoadTag((*this).map_.op_arrow(), kAcquireLoad),
                SourceLocation::CurrentIfDebug(),
            );
        }
        internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new()
    }

    #[inline]
    pub unsafe fn ReplaceTransitions(isolate: *mut Isolate, map: DirectHandle<Map>, new_transitions: Tagged_a6bc) {
        Map::set_raw_transitions_ReleaseStoreTag(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_9f24::internal_new_T_674_85e65::<Union_TransitionArray_Map_Weak_Map>(new_transitions),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn ReplaceTransitions_DirectHandle_TransitionArray(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_transitions: DirectHandle<TransitionArray>,
    ) {
        Self::ReplaceTransitions(
            isolate,
            map,
            Tagged_a6bc::internal_new_T_674_e6ea9::<TransitionArray>(new_transitions.internal_op_deref_const_6bcd5()),
        );
    }

    pub unsafe fn SetPrototypeTransitions(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        proto_transitions: DirectHandle<WeakFixedArray>,
    ) {
        Self::EnsureHasFullTransitionArray(isolate, map);
        TransitionArray::SetPrototypeTransitions(
            Self::GetTransitionArray_Tagged_MaybeObject(
                isolate,
                Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
                    Map::raw_transitions_AcquireLoadTag(
                        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        kAcquireLoad,
                    ),
                ),
            )
            .op_arrow(),
            proto_transitions.internal_op_deref_const_6bcd5(),
        );
    }

    pub unsafe fn EnsureHasFullTransitionArray(isolate: *mut Isolate, map: DirectHandle<Map>) {
        let mut encoding = Self::GetEncoding_Tagged_MaybeObject(
            isolate,
            Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
                Map::raw_transitions_AcquireLoadTag(
                    map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                ),
            ),
        );
        if encoding == Self::kFullTransitionArray {
            return;
        }
        let nof =
            if encoding == Self::kUninitialized || encoding == Self::kMigrationTarget { 0i32 } else { 1i32 } as u32;
        let result = Factory::NewTransitionArray(Isolate::factory(isolate), nof, 0);
        // Reload encoding after possible GC.
        encoding = Self::GetEncoding_Tagged_MaybeObject(
            isolate,
            Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
                Map::raw_transitions_AcquireLoadTag(
                    map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                ),
            ),
        );
        if nof == 1 {
            if encoding == Self::kUninitialized {
                // If allocation caused GC and cleared the target, trim the new array.
                TransitionArray::SetNumberOfTransitions(
                    result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    0,
                );
            } else {
                // Otherwise populate the new array.
                let target = Self::GetSimpleTransition(isolate, map);
                let key = Self::GetSimpleTransitionKey(target);
                TransitionArray::Set(
                    result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    0,
                    key,
                    Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(target)),
                );
            }
        }
        Self::ReplaceTransitions_DirectHandle_TransitionArray(isolate, map, result);
    }

    pub unsafe fn TraverseTransitionTreeInternal(
        this: *mut Self,
        callback: *const __Cr_function_fn_4630d,
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        // Mostly arbitrary but more than enough to run the test suite in static
        // memory.
        rt::local!(stack, SmallVector_Tagged_Map_16);
        SmallVector_Tagged_Map_16::ctor::<{ base_kInlineSize_d7631 }>(stack);
        let _stack = rt::guard(stack);
        SmallVector_Tagged_Map_16::base_emplace_back_T_219_b70d1(stack, &raw mut (*this).map_);
        // Pre-order iterative depth-first-search.
        while !SmallVector_Tagged_Map_16::empty(stack) {
            let current_map = *SmallVector_Tagged_Map_16::back(stack);
            SmallVector_Tagged_Map_16::base_pop_back_usize_7af63(stack, 1);
            __Cr_function_fn_4630d::__Cr_call_T_const_031c3(callback, current_map);
            let raw_transitions = Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(
                Map::raw_transitions_AcquireLoadTag(current_map.op_arrow(), kAcquireLoad),
            );
            let encoding = Self::GetEncoding_Tagged_MaybeObject((*this).isolate_, raw_transitions);
            match encoding {
                Self::kPrototypeInfo
                | Self::kPrototypeSharedClosureInfo
                | Self::kUninitialized
                | Self::kMigrationTarget => {}
                Self::kWeakRef => {
                    SmallVector_Tagged_Map_16::base_emplace_back_T_219_b70d1(
                        stack,
                        &mut internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                            raw_transitions
                                .base
                                .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
                Self::kFullTransitionArray => {
                    let transitions = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TransitionArray>(
                        raw_transitions.base.GetHeapObjectAssumeStrong(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    if TransitionArray::HasPrototypeTransitions(transitions.op_arrow()) {
                        let proto_trans = TransitionArray::GetPrototypeTransitions(transitions.op_arrow());
                        let length = TransitionArray::NumberOfPrototypeTransitions(proto_trans);
                        for i in 0..length {
                            let index = TransitionArray::kProtoTransitionHeaderSize.wrapping_add(i);
                            let target = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
                                proto_trans.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                                index,
                            );
                            let mut heap_object = Tagged_HeapObject::new();
                            if target.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                                &raw mut heap_object,
                            ) {
                                SmallVector_Tagged_Map_16::base_emplace_back_T_219_b70d1(
                                    stack,
                                    &mut internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                                        heap_object,
                                        SourceLocation::CurrentIfDebug(),
                                    ),
                                );
                            }
                        }
                    }
                    let mut i: i32 = 0;
                    while i < TransitionArray::number_of_transitions(transitions.op_arrow()) {
                        SmallVector_Tagged_Map_16::base_emplace_back_T_219_b70d1(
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
    // Private non-static helper functions (operating on full transition arrays).

    pub unsafe fn SearchDetails(
        this: *mut Self,
        mut transition: i32,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        out_insertion_index: *mut i32,
    ) -> i32 {
        let nof_transitions = Self::number_of_transitions(this);
        let key = Self::GetKey(this, transition);
        while transition < nof_transitions && Self::GetKey(this, transition).base.base.op_eq::<1>(key.base.base) {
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
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        let nof_transitions = Self::number_of_transitions(this);
        let key = Self::GetKey(this, transition);
        while transition < nof_transitions && Self::GetKey(this, transition).base.base.op_eq::<1>(key.base.base) {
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
        internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new()
    }

    /// Search a  transition for a given kind, property name and attributes.
    pub unsafe fn Search(
        this: *mut Self,
        kind: PropertyKind,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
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
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        attributes: PropertyAttributes,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        let transition = Self::SearchName(this, name, false, std::ptr::null_mut::<i32>());
        if transition == Self::kNotFound {
            return internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        }
        Self::SearchDetailsAndGetTarget(this, transition, kind, attributes)
    }

    /// Find all transitions with given name and calls the callback.
    pub unsafe fn ForEachTransitionTo(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        callback: *const __Cr_function_fn_4630d,
    ) {
        let mut transition = Self::SearchName(this, name, false, std::ptr::null_mut::<i32>());
        if transition == Self::kNotFound {
            return;
        }
        let nof_transitions = Self::number_of_transitions(this);
        let key = Self::GetKey(this, transition);
        while transition < nof_transitions && Self::GetKey(this, transition).base.base.op_eq::<1>(key.base.base) {
            let target = Self::GetTarget(this, transition);
            __Cr_function_fn_4630d::__Cr_call_T_const_031c3(callback, target);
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
            let mut kind = property_kind::kData;
            let mut attributes = NONE;
            if !TransitionsAccessor::IsSpecialTransition(roots, key) {
                let target_map = TransitionsAccessor::GetTargetFromRaw(target);
                let details = TransitionsAccessor::GetTargetDetails(key, target_map);
                kind = details.kind();
                attributes = details.attributes();
            }
            let mut j = i.wrapping_sub(1);
            while j >= 0 {
                let temp_key = Self::GetKey(this, j);
                let temp_target = Self::GetRawTarget(this, j);
                let mut temp_kind = property_kind::kData;
                let mut temp_attributes = NONE;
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
        to: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        out_symbol: *mut internal_Tagged_c3d49<Symbol, Tagged_HeapObject>,
        out_integrity_level: *mut PropertyAttributes,
    ) -> bool {
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        if Self::SearchSpecial(
            this,
            internal_Tagged_c3d49::<Symbol, Tagged_HeapObject>::internal_new_T_768_ad19d::<Symbol>(
                roots.frozen_symbol(),
            ),
        )
        .base
        .base
        .op_eq::<1>(to.base.base)
        {
            if !out_integrity_level.is_null() {
                *out_integrity_level = FROZEN;
            }
            if !out_symbol.is_null() {
                internal_Tagged_c3d49::<Symbol, Tagged_HeapObject>::internal_op_assign_T_758_6858d::<Symbol>(
                    out_symbol,
                    roots.frozen_symbol(),
                );
            }
        } else if Self::SearchSpecial(
            this,
            internal_Tagged_c3d49::<Symbol, Tagged_HeapObject>::internal_new_T_768_ad19d::<Symbol>(
                roots.sealed_symbol(),
            ),
        )
        .base
        .base
        .op_eq::<1>(to.base.base)
        {
            if !out_integrity_level.is_null() {
                *out_integrity_level = SEALED;
            }
            if !out_symbol.is_null() {
                internal_Tagged_c3d49::<Symbol, Tagged_HeapObject>::internal_op_assign_T_758_6858d::<Symbol>(
                    out_symbol,
                    roots.sealed_symbol(),
                );
            }
        } else if Self::SearchSpecial(
            this,
            internal_Tagged_c3d49::<Symbol, Tagged_HeapObject>::internal_new_T_768_ad19d::<Symbol>(
                roots.nonextensible_symbol(),
            ),
        )
        .base
        .base
        .op_eq::<1>(to.base.base)
        {
            if !out_integrity_level.is_null() {
                *out_integrity_level = NONE;
            }
            if !out_symbol.is_null() {
                internal_Tagged_c3d49::<Symbol, Tagged_HeapObject>::internal_op_assign_T_758_6858d::<Symbol>(
                    out_symbol,
                    roots.nonextensible_symbol(),
                );
            }
        } else {
            return false;
        }
        true
    }

    pub unsafe fn EnsureHasSideStepTransitions(isolate: *mut Isolate, map: DirectHandle<Map>) {
        Self::EnsureHasFullTransitionArray(isolate, map);
        let transitions = Self::GetTransitionArray_Tagged_MaybeObject(
            isolate,
            Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_Map_Weak_Map_07c1>(Map::raw_transitions(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
        );
        if TransitionArray::HasSideStepTransitions(transitions.op_arrow()) {
            return;
        }
        TransitionArray::CreateSideStepTransitions(
            isolate,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<TransitionArray>(transitions, isolate),
        );
    }
}

impl TransitionArray {
    pub unsafe fn CreateSideStepTransitions(isolate: *mut Isolate, transitions: DirectHandle<Self>) {
        let result = DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(WeakFixedArray::New_Isolate(
            isolate,
            SideStepTransition::kSize,
            allocation_type::kYoung,
            MaybeDirectHandle::<Object>::new_T_259::<Smi>(direct_handle_Smi(SideStepTransition::Empty, isolate)),
        ));
        Self::SetSideStepTransitions(
            transitions.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            result.internal_op_deref_const_6bcd5(),
        );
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

/// Descriptor for the contents of special side-step transition arrays.
/// Side-step transitions are accessed through the TransitionsAccessor which
/// enforces adherence to this format. The entries are either weak, Empty, or
/// Unreachable.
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

    pub const Empty: Tagged_Smi = Tagged_Smi { base: TaggedImpl::<1, usize> { ptr_: 0 } };

    pub const Unreachable: Tagged_Smi = Tagged_Smi { base: TaggedImpl::<1, usize> { ptr_: 2 } };

    #[inline]
    pub unsafe fn index_of(kind: SideStepTransition_Kind) -> i32 { kind as i32 }

    pub const kFirstMapIdx: u32 = side_step_transition_kind::kCloneObject;

    pub const kLastMapIdx: u32 = side_step_transition_kind::kObjectAssign;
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
    pub isolate_: *mut Isolate,
    pub map_: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    pub raw_transitions_: Tagged_MaybeObject,
    pub encoding_: TransitionsAccessor_Encoding,
    pub concurrent_access_: bool,
}

impl TransitionsAccessor {
    /// Insert a new transition into |map|'s transition array, extending it
    /// as necessary. This can trigger GC.
    #[inline]
    pub unsafe fn Insert(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        target: DirectHandle<Map>,
        flag: TransitionKindFlag,
    ) {
        Self::InsertHelper(isolate, map, name, target, flag);
    }

    #[inline]
    pub unsafe fn ForEachTransition_Lambda_Lambda(
        this: *mut Self,
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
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
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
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

    /// The size of transition arrays are limited so they do not end up in large
    /// object space. Otherwise ClearNonLiveReferences would leak memory while
    /// applying in-place right trimming.
    pub const kMaxNumberOfTransitions: i32 = 1024 + 512;

    /// Traverse the transition tree in preorder.
    #[inline]
    pub unsafe fn TraverseTransitionTree(this: *mut Self, callback: *const __Cr_function_fn_4630d) {
        // Make sure that we do not allocate in the callback.
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        rt::local!(mutex_guard, MutexGuardIf);
        MutexGuardIf::ctor(
            mutex_guard,
            Isolate::full_transition_array_access((*this).isolate_),
            (*this).concurrent_access_,
        );
        let _mutex_guard = rt::guard(mutex_guard);
        Self::TraverseTransitionTreeInternal(this, callback, &raw mut no_gc);
    }
}

/// Allow tests to use inheritance to access internals.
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
    /// Do linear search for small arrays, and for searches in the background
    /// thread.
    pub const kMaxElementsForLinearSearch: i32 = 32;

    pub const kNotFound: i32 = -1;

    /// Layout for full transition arrays.
    pub const kPrototypeTransitionsIndex: i32 = 0;

    pub const kSideStepTransitionsIndex: i32 = 1;

    pub const kTransitionLengthIndex: i32 = 2;

    pub const kFirstIndex: u32 = 3;

    /// Layout of map transition entries in full transition arrays.
    pub const kEntryKeyIndex: i32 = 0;

    pub const kEntryTargetIndex: i32 = 1;

    pub const kEntrySize: i32 = 2;

    /// Conversion from transition number to array indices.
    #[inline]
    pub unsafe fn ToKeyIndex(transition_number: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        (Self::kFirstIndex as i32)
            .wrapping_add(transition_number.wrapping_mul(Self::kEntrySize))
            .wrapping_add(Self::kEntryKeyIndex)
    }

    #[inline]
    pub unsafe fn ToTargetIndex(transition_number: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        (Self::kFirstIndex as i32)
            .wrapping_add(transition_number.wrapping_mul(Self::kEntrySize))
            .wrapping_add(Self::kEntryTargetIndex)
    }

    /// ===== PROTOTYPE TRANSITIONS =====
    /// Cache format:
    ///    0: finger - index of the first free cell in the cache
    ///    1 + i: target map
    pub const kProtoTransitionHeaderSize: u32 = 1;

    pub const kMaxCachedPrototypeTransitions: u32 = 256;

    pub const kProtoTransitionNumberOfEntriesOffset: u32 = 0;

    /// Returns the fixed array length required to hold number_of_transitions
    /// transitions.
    #[inline]
    pub unsafe fn LengthFor(number_of_transitions: i32) -> i32 {
        // TODO(375937549): Consider returning uint32_t.
        Self::ToKeyIndex(number_of_transitions)
    }
}
