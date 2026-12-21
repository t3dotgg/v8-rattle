// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-inl.h, src/objects/map.cc, src/objects/map.h

use crate::instance_types;
use crate::include::v8_internal::Internals;
use crate::lib::algorithm::min;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBitsEx, AtomicMapBits1, AtomicMapBits3, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_29, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_20,
    BIT_FIELD_SHIFT_21, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24, BIT_FIELD_SHIFT_25,
    BIT_FIELD_SHIFT_26, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_29, BIT_FIELD_SHIFT_3,
    BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SIZE_10, BitField,
};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{
    check, check_eq, check_ge, check_implies, check_le, check_lt, cmp_le_impl_lhs_i32, cmp_lt_impl, unreachable,
    v8_fatal,
};
use crate::src::base::numerics::safe_conversions::checked_cast_u8_i32;
use crate::src::common::assert_scope::{AllowJSObjectModification, DisallowDeoptimization, DisallowGarbageCollection};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationType, ConcurrencyMode, ExtendedMapKind, HeapObjectReferenceType, MAX_UINT8,
    RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, StoreOrigin,
    TAGGED_SIZE, TAGGED_SIZE_LOG2, is_concurrent,
};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_object_object;
use crate::src::copies::base::macros::is_aligned_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::heap::heap_layout::AllowFrom;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::logging::log::log;
use crate::src::objects::objects;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{
    CastTraitsHeapObject, CastTraitsImpl, cast, is_union_tagged, try_cast, unchecked_cast_2,
    unchecked_cast_heap_object, unchecked_cast_ptr,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::elements_kind::{
    ELEMENTS_KIND_COUNT, ElementsKind, get_next_transition_elements_kind, is_any_nonextensible_elements_kind,
    is_dictionary_elements_kind, is_fast_elements_kind, is_fast_packed_elements_kind, is_frozen_elements_kind,
    is_more_general_elements_kind_transition, is_nonextensible_elements_kind, is_sealed_elements_kind,
    is_sloppy_arguments_elements_kind, is_slow_arguments_elements_kind, is_string_wrapper_elements_kind,
    is_terminal_elements_kind, is_transition_elements_kind, is_transitionable_fast_elements_kind,
    is_typed_array_elements_kind, is_typed_array_or_rab_gsab_typed_array_elements_kind, is_wasm_array_elements_kind,
};
use crate::src::objects::field_type::{FieldType, is_any, is_class};
use crate::src::objects::fixed_array::{DEFAULT_MODE, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    CastTraitsMap, CastTraitsPrototypeSharedClosureInfo, HeapObject, eq_tagged_impl, is_accessor_pair,
    is_dependent_code, is_map, is_map_heap_object, is_native_context, is_prototype_info,
    is_weak_fixed_array_heap_object,
};
use crate::src::objects::instance_type::{
    InstanceType, STRING_ENCODING_MASK, STRING_REPRESENTATION_MASK, is_any_wasm_object_map, is_js_api_object,
    is_js_object, is_js_object_map, is_js_receiver_map, is_maybe_read_only_js_object, is_shortcut_candidate,
    kConsStringTag, kExternalStringTag, kOneByteStringTag, kSeqStringTag, kSlicedStringTag, kThinStringTag,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{
    is_any_object_that_can_be_tracked_as_prototype, is_js_object_that_can_be_tracked_as_prototype_heap_object,
};
use crate::src::objects::objects::{
    AccessorComponent, Object, PropertyNormalizationMode, TransitionFlag, TransitionKindFlag, WriteBarrierMode,
    is_custom_elements_receiver_map, is_special_receiver_map,
};
use crate::src::objects::oddball_predicates::{
    is_null, is_null_object, is_undefined, is_undefined_object, is_uninitialized_hole_object,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{
    DESCRIPTOR_INDEX_BIT_COUNT, ENUMERABLE_STRINGS, FROZEN, FieldStorageLocation, INVALID_ENUM_CACHE_SENTINEL,
    MAX_NUMBER_OF_DESCRIPTORS, ONLY_ENUMERABLE, PropertyAttributes, PropertyConstness, PropertyDetails, PropertyKind,
    PropertyLocation, Representation, SEALED, is_generalizable_to_property_constness,
};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedClearedWeakValue, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionPrototypeInfo,
    make_weak,
};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{JSPrototype, MaybeObject, Union, Union3, UnionTransitionArray};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::utils::memcopy::copy_tagged;
use crate::src::wasm::wasm_objects::{WasmCustomMap, WasmStruct, WasmTypeInfo};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::heap::heap_layout::HeapLayout, src::objects::elements_kind::get_packed_elements_kind,
    src::objects::elements_kind::is_holey_elements_kind, src::objects::heap_object::is_function_template_info,
    src::objects::property_details::is_generalizable_to,
};

/// Objects with the same visitor id are processed in the same way by
/// the heap visitors. The visitor ids for data only objects must precede
/// other visitor ids. We rely on DataOnlyVisitorIdCount for quick check
/// of whether an object contains only data or may contain pointers.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VisitorId {
    VisitBigInt,
    VisitCoverageInfo,
    VisitFeedbackMetadata,
    VisitFiller,
    VisitHeapNumber,
    VisitHashSeedWrapper,
    VisitUninitializedHeapNumber,
    VisitHole,
    VisitSeqOneByteString,
    VisitSeqTwoByteString,
    VisitTurbofanBitsetType,
    VisitTurbofanOtherNumberConstantType,
    VisitTurbofanRangeType,
    VisitTurboshaftFloat64RangeType,
    VisitTurboshaftFloat64SetType,
    VisitTurboshaftWord32RangeType,
    VisitTurboshaftWord32SetType,
    VisitTurboshaftWord64RangeType,
    VisitTurboshaftWord64SetType,
    VisitWasmNull,
    DataOnlyVisitorIdCount,
    VisitAccessorInfo,
    VisitAllocationSite,
    VisitBytecodeWrapper,
    VisitCallSiteInfo,
    VisitCell,
    VisitCodeWrapper,
    VisitConsString,
    VisitContext,
    VisitContextCell,
    VisitCppHeapExternalObject,
    VisitCppGCManagedBase,
    VisitDataHandler,
    VisitDescriptorArray,
    VisitDoubleStringCache,
    VisitEmbedderDataArray,
    VisitEphemeronHashTable,
    VisitExternalString,
    VisitFeedbackCell,
    VisitFeedbackVector,
    VisitForeign,
    VisitFreeSpace,
    VisitFunctionTemplateInfo,
    VisitInterceptorInfo,
    VisitJSApiObject,
    VisitJSArrayBuffer,
    VisitJSDataViewOrRabGsabDataView,
    VisitJSDate,
    VisitJSExternalObject,
    VisitJSFinalizationRegistry,
    VisitJSFunction,
    VisitJSGlobalProxy,
    VisitJSObject,
    VisitJSObjectFast,
    VisitJSProxy,
    VisitJSRegExp,
    VisitJSTypedArray,
    VisitJSWeakCollection,
    VisitJSWeakRef,
    VisitMap,
    VisitMegaDomHandler,
    VisitNativeContext,
    VisitOddball,
    VisitOnHeapBasicBlockProfilerData,
    VisitPreparseData,
    VisitPropertyArray,
    VisitPropertyCell,
    VisitPrototypeInfo,
    VisitPrototypeSharedClosureInfo,
    VisitRegExpBoilerplateDescription,
    VisitRegExpDataWrapper,
    VisitScopeInfo,
    VisitSharedFunctionInfo,
    VisitShortcutCandidate,
    VisitSlicedString,
    VisitSmallOrderedHashMap,
    VisitSmallOrderedHashSet,
    VisitSmallOrderedNameDictionary,
    VisitSortState,
    VisitSourceTextModule,
    VisitStruct,
    VisitSwissNameDictionary,
    VisitSymbol,
    VisitTurbofanHeapConstantType,
    VisitTurbofanUnionType,
    VisitSyntheticModule,
    VisitThinString,
    VisitTransitionArray,
    VisitWasmArray,
    VisitWasmCustomMap,
    VisitWasmFuncRef,
    VisitWasmGlobalObject,
    VisitWasmInstanceObject,
    VisitWasmMemoryObject,
    VisitWasmResumeData,
    VisitWasmStruct,
    VisitWasmSuspendingObject,
    VisitWasmContinuationObject,
    VisitWasmFastApiCallData,
    VisitWasmStackObject,
    VisitWasmStringViewIter,
    VisitWasmTableObject,
    VisitWasmTagObject,
    VisitWasmTypeInfo,
    VisitWeakCell,
    VisitArrayList,
    VisitByteArray,
    VisitClosureFeedbackCellArray,
    VisitFixedArray,
    VisitFixedDoubleArray,
    VisitObjectBoilerplateDescription,
    VisitRegExpMatchInfo,
    VisitScriptContextTable,
    VisitSloppyArgumentsElements,
    VisitWeakArrayList,
    VisitWeakFixedArray,
    VisitWeakHomomorphicFixedArray,
    VisitBytecodeArray,
    VisitCode,
    VisitDebugInfo,
    VisitInstructionStream,
    VisitInterpreterData,
    VisitUncompiledDataWithPreparseData,
    VisitUncompiledDataWithoutPreparseData,
    VisitUncompiledDataWithPreparseDataAndJob,
    VisitUncompiledDataWithoutPreparseDataWithJob,
    VisitSharedFunctionInfoWrapper,
    VisitProtectedFixedArray,
    VisitProtectedWeakFixedArray,
    VisitTrustedByteArray,
    VisitTrustedFixedArray,
    VisitTrustedForeign,
    VisitTrustedWeakFixedArray,
    VisitAtomRegExpData,
    VisitIrRegExpData,
    VisitRegExpData,
    VisitWasmImportData,
    VisitWasmCapiFunctionData,
    VisitWasmDispatchTable,
    VisitWasmDispatchTableForImports,
    VisitWasmExportedFunctionData,
    VisitWasmInternalFunction,
    VisitWasmTrustedInstanceData,
    VisitWasmSuspenderObject,
    VisitorIdCount,
}

impl VisitorId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::VisitorIdCount as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectFields {
    DataOnly,
    MaybePointers,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map {
    pub base: HeapObject,
    pub instance_size_in_words: atomic<u8, __atomic_base<u8>>,
    pub inobject_properties_start_or_constructor_function_index: atomic<u8, __atomic_base<u8>>,
    pub used_or_unused_instance_size_in_words: atomic<u8, __atomic_base<u8>>,
    pub visitor_id: atomic<u8, __atomic_base<u8>>,
    pub instance_type: atomic<u16, __atomic_base<u16>>,
    pub bit_field: AtomicMapBits1,
    pub bit_field2: MapBits2,
    pub bit_field3: AtomicMapBits3,
    pub prototype: TaggedMember<JSPrototype>,
    pub constructor_or_back_pointer_or_native_context: TaggedMember<Object>,
    pub instance_descriptors: TaggedMember<Union<DescriptorArray, WasmStruct>>,
    pub dependent_code: TaggedMember<Union<DependentCode, Map>>,
    pub prototype_validity_cell: TaggedMember<Union<Smi, Cell>>,
    pub transitions_or_prototype_info: TaggedMember<UnionTransitionArray>,
}

rt::derives!(Map, base: HeapObject);
// Ensure that Torque-defined bit widths for |bit_field3| are as expected.
const _: () = assert!(BIT_FIELD_SIZE_10 == DESCRIPTOR_INDEX_BIT_COUNT);
const _: () = assert!(BIT_FIELD_SIZE_10 == DESCRIPTOR_INDEX_BIT_COUNT);
const _: () = assert!(<BitField<i32, 10, 10>>::MAX >= MAX_NUMBER_OF_DESCRIPTORS as u32);
const _: () = assert!(Map::SLACK_TRACKING_COUNTER_START as u32 <= <BitField<i32, 29, 3>>::MAX);

///
/// Bit positions for |bit_field|. The order must match MapBits1 in
/// map.tq.
///
/// The compilers test is_callable | is_undetectable (typeof checks) and
/// has_named_interceptor | is_access_check_needed (special receiver checks)
/// as one mask each. Keeping the bits of each pair adjacent makes those masks
/// contiguous, so they encode as arm64 logical immediates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapBits1 {
    pub base: BitFieldGroup<MapBits1, u8>,
}

rt::derives!(MapBits1, base: BitFieldGroup<MapBits1, u8>);

///
/// Bit field 2.
///
/// Bit positions for |bit_field2|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapBits2 {
    pub base: BitFieldGroup<MapBits2, u8>,
}

rt::derives!(MapBits2, base: BitFieldGroup<MapBits2, u8>);

impl MapBits2 {
    #[inline]
    pub unsafe fn elements_kind(self) -> ElementsKind { self.get::<ElementsKind, 2, 6, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_elements_kind(self, value: ElementsKind) -> Self {
        self.with::<ElementsKind, 2, 6, 0, 0, 0, { BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND }, 0>(value)
    }
}

///
/// Bit field 3.
///
/// Bit positions for |bit_field3|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapBits3 {
    pub base: BitFieldGroup<MapBits3, u32>,
}

rt::derives!(MapBits3, base: BitFieldGroup<MapBits3, u32>);

impl MapBits3 {
    #[inline]
    pub unsafe fn enum_length(self) -> i32 {
        self.get::<i32, 0, 10, { <BitField<i32, 0, 10>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }, 0>()
    }

    #[inline]
    pub unsafe fn with_enum_length(self, value: i32) -> Self {
        self.with::<i32, 0, 10, { <BitField<i32, 0, 10>>::MASK_I32 }, { <BitField<i32, 0, 10>>::MAX }, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn number_of_own_descriptors(self) -> i32 {
        self.get::<i32, 10, 10, { <BitField<i32, 10, 10>>::MASK_I32 }, { BIT_FIELD_SHIFT_10 }, 0>()
    }

    #[inline]
    pub unsafe fn with_number_of_own_descriptors(self, value: i32) -> Self {
        self.with::<i32, 10, 10, { <BitField<i32, 10, 10>>::MASK_I32 }, { <BitField<i32, 10, 10>>::MAX }, { BIT_FIELD_SHIFT_10 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_dictionary_map(self) -> bool {
        self.get::<bool, 21, 1, { <BitField<bool, 21, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_dictionary_map(self, value: bool) -> Self {
        self.with::<bool, 21, 1, { <BitField<bool, 21, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_21 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_owns_descriptors(self, value: bool) -> Self {
        self.with::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_22 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_in_retained_map_list(self, value: bool) -> Self {
        self.with::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_23 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_deprecated(self, value: bool) -> Self {
        self.with::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_24 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_unstable(self) -> bool { self.get::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_is_unstable(self, value: bool) -> Self {
        self.with::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_25 }, 0, 0>(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldCounts {
    pub mutable_count: i32,
    pub const_count: i32,
}

impl FieldCounts {
    #[inline]
    pub unsafe fn new(mutable_count: i32, const_count: i32) -> Self { Self { mutable_count, const_count } }
}

impl Map {
    /// Index of the constructor function in the native context (primitives only),
    /// or the special sentinel value to indicate that there is no object wrapper
    /// for the primitive (i.e. in case of null or undefined).
    pub const NO_CONSTRUCTOR_FUNCTION_INDEX: i32 = 0;

    /// Instance type.
    /// Inline definition here to avoid a circular dependency in map-inl.h
    /// with instance-types-inl.h
    #[inline]
    pub unsafe fn instance_type(&self) -> InstanceType {
        // TODO(solanes, v8:7790, v8:11353, v8:11945): Make this and the setter
        // non-atomic when TSAN sees the map's store synchronization.
        self.instance_type.load(MEMORY_ORDER_RELAXED)
    }
}

impl MapBits1 {
    #[inline]
    pub unsafe fn new(p1: u8) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

impl MapBits2 {
    #[inline]
    pub unsafe fn from_u8(p1: u8) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u8>::new() } }
}

impl MapBits3 {
    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl Map {
    pub const SLACK_TRACKING_COUNTER_START: i32 = 7;

    pub const SLACK_TRACKING_COUNTER_END: i32 = 1;

    pub const NO_SLACK_TRACKING: i32 = 0;

    // Inobject slack tracking is the way to reclaim unused inobject space.
    //
    // The instance size is initially determined by adding some slack to
    // expected_nof_properties (to allow for a few extra properties added
    // after the constructor). There is no guarantee that the extra space
    // will not be wasted.
    //
    // Here is the algorithm to reclaim the unused inobject space:
    // - Detect the first constructor call for this JSFunction.
    //   When it happens enter the "in progress" state: initialize construction
    //   counter in the initial_map.
    // - While the tracking is in progress initialize unused properties of a new
    //   object with one_pointer_filler_map instead of undefined_value (the "used"
    //   part is initialized with undefined_value as usual). This way they can
    //   be resized quickly and safely.
    // - Once enough objects have been created  compute the 'slack'
    //   (traverse the map transition tree starting from the
    //   initial_map and find the lowest value of unused_property_fields).
    // - Traverse the transition tree again and decrease the instance size
    //   of every map. Existing objects will resize automatically (they are
    //   filled with one_pointer_filler_map). All further allocations will
    //   use the adjusted instance size.
    // - SharedFunctionInfo's expected_nof_properties left unmodified since
    //   allocations made using different closures could actually create different
    //   kind of objects (see prototype inheritance pattern).
    //
    //  Important: inobject slack tracking is not attempted during the snapshot
    //  creation.

    pub const GENEROUS_ALLOCATION_COUNT: i32 =
        Self::SLACK_TRACKING_COUNTER_START - Self::SLACK_TRACKING_COUNTER_END + 1;

    /// Invalid state for prototype validity cell. Everything else is considered
    /// as valid state.
    pub const PROTOTYPE_CHAIN_INVALID: TaggedClearedWeakValue = CLEARED_WEAK_VALUE;

    /// This sentinel is used in IC data handlers instead of actual validity cell
    /// when there's nothing to guard against (when direct prototype is null or
    /// Proxy).
    pub const NO_VALIDITY_CELL_SENTINEL: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 0 } };

    #[inline]
    pub unsafe fn normalize_elements_kind(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
        mode: PropertyNormalizationMode,
        use_cache: bool,
        reason: Ptr<i8>,
    ) -> Handle_2<Self> {
        Self::normalize_instance_type_bool(
            isolate,
            map,
            map.instance_type(),
            new_elements_kind,
            new_prototype,
            mode,
            use_cache,
            reason,
        )
    }

    #[inline]
    pub unsafe fn normalize_instance_type(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        new_instance_type: InstanceType,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
        mode: PropertyNormalizationMode,
        reason: Ptr<i8>,
    ) -> Handle_2<Self> {
        let use_cache = true;
        Self::normalize_instance_type_bool(
            isolate,
            map,
            new_instance_type,
            new_elements_kind,
            new_prototype,
            mode,
            use_cache,
            reason,
        )
    }

    #[inline]
    pub unsafe fn object_fields_from(visitor_id: VisitorId) -> ObjectFields {
        if (visitor_id as i32) < VisitorId::DataOnlyVisitorIdCount as i32 {
            ObjectFields::DataOnly
        } else {
            ObjectFields::MaybePointers
        }
    }
}

rt::forward!(MapBits1 as New<u8>: new(p1: u8) -> Self = Self::new);
rt::forward!(MapBits2 as New<u8>: new(p1: u8) -> Self = Self::from_u8);
rt::forward!(MapBits3 as New<u32>: new(p1: u32) -> Self = Self::from_u32);

impl Map {
    pub const SIZE: i32 = size_of::<Self>() as i32;
}

const _: () = assert!(offset_of!(Map, instance_type) == Internals::MAP_INSTANCE_TYPE_OFFSET as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendedMap {
    pub map_bytes: [u8; 4],
    pub instance_size_in_words: atomic<u8, __atomic_base<u8>>,
    pub inobject_properties_start_or_constructor_function_index: atomic<u8, __atomic_base<u8>>,
    pub used_or_unused_instance_size_in_words: atomic<u8, __atomic_base<u8>>,
    pub visitor_id: atomic<u8, __atomic_base<u8>>,
    pub instance_type_bytes: [u8; 2],
    pub bit_field: AtomicMapBits1,
    pub bit_field2: MapBits2,
    pub bit_field3_bytes: [u8; 4],
    pub prototype_bytes: [u8; 4],
    pub constructor_or_back_pointer_or_native_context_bytes: [u8; 4],
    pub instance_descriptors_bytes: [u8; 4],
    pub dependent_code_bytes: [u8; 4],
    pub prototype_validity_cell_bytes: [u8; 4],
    pub transitions_or_prototype_info_bytes: [u8; 4],
    pub bit_field_ex: AtomicBitsEx,
}

/// Bit positions for |bit_field_ex|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsEx {
    pub base: BitFieldGroup<BitsEx, u8>,
}

rt::derives!(BitsEx, base: BitFieldGroup<BitsEx, u8>);

impl BitsEx {
    #[inline]
    pub unsafe fn map_kind(self) -> ExtendedMapKind { self.get::<ExtendedMapKind, 0, 3, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_map_kind(self, value: ExtendedMapKind) -> Self {
        self.with::<ExtendedMapKind, 0, 3, 0, 0, 0, { BitField::<ExtendedMapKind, 0, 3, u8>::MASK_EXTENDED_MAP_KIND }, 0>(value)
    }

    #[inline]
    pub unsafe fn map_size_in_words(self) -> u8 { self.get::<u8, 3, 5, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_map_size_in_words(self, value: u8) -> Self {
        self.with::<u8, 3, 5, 0, 0, 0, { BitField::<u8, 3, 5, u8>::MASK_U8 }, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u8(p1: u8) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u8>::new() } }
}

rt::derives!(ExtendedMap as Map);

rt::forward!(BitsEx as New<u8>: new(p1: u8) -> Self = Self::from_u8);

impl ExtendedMap {
    /// Defined out-of-line because offsetof / sizeof on ExtendedMap cannot appear
    /// inside ExtendedMap's own class body.
    pub const MINIMUM_SIZE: i32 =
        (size_of::<Self>() as i32).wrapping_add(TAGGED_SIZE.wrapping_sub(1)) & -(TAGGED_SIZE as isize) as i32;

    pub const START_OF_STRONG_EXTENDED_FIELDS_OFFSET: i32 = Self::MINIMUM_SIZE;
}

/// The cache for maps used by normalized (dictionary mode) objects.
/// Such maps do not have property descriptors, so a typical program
/// needs very limited number of distinct normalized maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalizedMapCache {
    pub base: WeakFixedArray,
}

rt::derives!(NormalizedMapCache, base: WeakFixedArray);

impl NormalizedMapCache {
    pub const ENTRIES: u32 = 64;
}

impl Map {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    // `instance_descriptors` is a TaggedMember<UnionOf<DescriptorArray,
    // WasmStruct>> on Wasm builds; the `instance_descriptors` and
    // `custom_descriptor` accessors are deliberately overlapping narrower views
    // of that single slot, dispatched on instance type by the caller.

    /// [instance descriptors]: describes the object.
    #[inline]
    pub unsafe fn instance_descriptors(&self) -> Tagged<DescriptorArray> {
        let value = cast::<DescriptorArray, Union<DescriptorArray, WasmStruct>, _, Tagged<DescriptorArray>>(
            self.instance_descriptors.load_2(),
        );
        // Fetching the instance descriptors of a Wasm map is safe as long as
        // that's the empty descriptor array (and not a Custom Descriptor).
        // DCHECK(!is_wasm_struct_map(this) || HeapLayout::in_read_only_space(value));
        value
    }

    #[inline]
    pub unsafe fn set_custom_descriptor(&self, value: Tagged<WasmStruct>, mode: WriteBarrierMode) {
        // DCHECK(is_wasm_struct_map(this));
        self.instance_descriptors.store_heap_object_ptr(
            self.p().cast(),
            <TaggedUnion<Union<DescriptorArray, WasmStruct>>>::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn instance_descriptors_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> Tagged<DescriptorArray> {
        cast::<DescriptorArray, Union<DescriptorArray, WasmStruct>, _, _>(
            self.instance_descriptors.acquire_load::<TaggedUnion<Union<DescriptorArray, WasmStruct>>>(),
        )
    }

    /// Use the high-level instance_descriptors/SetInstanceDescriptors instead.
    #[inline]
    pub unsafe fn set_instance_descriptors(
        &self,
        value: Tagged<DescriptorArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.instance_descriptors.release_store(
            self.p().cast(),
            <TaggedUnion<Union<DescriptorArray, WasmStruct>>>::from_tagged(value),
            mode,
        );
    }

    /// `raw_transitions` is a reinterpret-load of the shared
    /// `transitions_or_prototype_info` slot. The returned value may be any
    /// member of the full field union (transitions or prototype info);
    /// consumers dispatch on the runtime type (see
    /// TransitionsAccessor::get_encoding). The `prototype_info` accessors are
    /// a separate narrower view restricted by is_prototype_map() /
    /// is_any_wasm_object_map() DCHECKs at the call site.
    #[inline]
    pub unsafe fn raw_transitions(
        &self,
    ) -> TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.transitions_or_prototype_info.load_4()
    }

    #[inline]
    pub unsafe fn set_raw_transitions(
        &self,
        value: TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        self.transitions_or_prototype_info.store_heap_object_ptr_3(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn raw_transitions_with_acquire_load_tag(
        &self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.transitions_or_prototype_info.acquire_load::<TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_raw_transitions_release_store_tag(
        &self,
        value: TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.transitions_or_prototype_info.release_store(self.p().cast(), value, mode);
    }

    /// [prototype]: implicit prototype object.
    #[inline]
    pub unsafe fn prototype(&self) -> TaggedUnion<JSPrototype> { self.prototype.load_2() }

    /// [prototype]: implicit prototype object.
    #[inline]
    pub unsafe fn set_prototype(&self, value: TaggedUnion<JSPrototype>, mode: WriteBarrierMode) {
        // DCHECK(is_null(value) || is_js_proxy(value) || is_wasm_object(value) || (is_js_object(value) &&
        //     (HeapLayout::in_writable_shared_space(value) || value->map()->is_prototype_map())));
        self.prototype.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    /// [prototype_info]: Per-prototype metadata. Aliased with transitions
    /// (which prototype maps don't have).
    #[inline]
    // DCHECK(this->is_prototype_map() || is_any_wasm_object_map(this));
    pub unsafe fn prototype_info(&self) -> TaggedUnionPrototypeInfo {
        cast::<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, UnionTransitionArray, _, _>(
            self.transitions_or_prototype_info.load_4(),
        )
    }

    #[inline]
    pub unsafe fn prototype_info_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> TaggedUnionPrototypeInfo {
        cast::<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, UnionTransitionArray, _, _>(self.transitions_or_prototype_info.acquire_load::<TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>())
    }

    #[inline]
    pub unsafe fn set_prototype_info(
        &self,
        value: TaggedUnionPrototypeInfo,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.transitions_or_prototype_info.release_store(self.p().cast(), TaggedUnion::<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3(value), mode);
    }

    /// Sets prototype and constructor fields to null.
    #[inline]
    pub unsafe fn init_prototype_and_constructor_or_back_pointer(&self, roots: ReadOnlyRoots) {
        let null = roots.null_value().base.base;
        self.constructor_or_back_pointer_or_native_context.store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(null.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        self.prototype.store_heap_object_ptr(
            self.p().cast(),
            cast::<JSPrototype, HeapObject, _, TaggedUnion<JSPrototype>>(null),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// As above, but safe to call during early RO-heap bootstrapping
    /// where get_read_only_roots (used by Cast's is_null) is not yet usable.
    #[inline]
    pub unsafe fn init_prototype_and_constructor_or_back_pointer_during_bootstrap(&self, roots: ReadOnlyRoots) {
        let null = roots.null_value().base.base;
        self.constructor_or_back_pointer_or_native_context.store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(null.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // UncheckedCast because Cast<JSPrototype>'s is_null check goes through
        // get_read_only_roots() which is not yet usable during early RO-heap
        // initialization.
        self.prototype.store_heap_object_ptr(
            self.p().cast(),
            unchecked_cast_heap_object::<TaggedUnion<JSPrototype>>(null),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// Tells whether the Map represents a meta Map or extended Map (which
    /// has more fields than a normal Map) as opposed to regular Map.
    /// |bit_field| fields.
    /// Concurrent access to |is_extended_map| is explicitly allowlisted here.
    /// It is never modified after the map is setup but it's being read by concurrent
    /// marker when pointer compression is enabled.
    #[inline]
    pub unsafe fn is_extended_map(&self) -> bool {
        // |bit_field| fields.
        // Concurrent access to |is_extended_map| is explicitly allowlisted here.
        // It is never modified after the map is setup but it's being read by concurrent
        // marker when pointer compression is enabled.
        self.relaxed_bit_field().get::<bool, 6, 1, 0, 0, { BitField::<bool, 6, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_is_extended_map(&self, value: bool) {
        // |bit_field| fields.
        // Concurrent access to |is_extended_map| is explicitly allowlisted here.
        // It is never modified after the map is setup but it's being read by concurrent
        // marker when pointer compression is enabled.
        self.set_relaxed_bit_field(
            self.relaxed_bit_field()
                .with::<bool, 6, 1, 0, 0, { BIT_FIELD_SHIFT_6 }, { BitField::<bool, 6, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// Tells whether the instance has a [[Call]] internal method.
    /// This property is implemented according to ES6, section 7.2.3.
    /// These are fine to be written as non-atomic since we don't have data races.
    /// However, they have to be read atomically from the background since the
    /// |bit_field| as a whole can mutate when using the above setters.
    #[inline]
    pub unsafe fn is_callable(&self) -> bool {
        // These are fine to be written as non-atomic since we don't have data races.
        // However, they have to be read atomically from the background since the
        // |bit_field| as a whole can mutate when using the above setters.
        self.relaxed_bit_field().get::<bool, 0, 1, 0, 0, { BitField::<bool, 0, 1, u8>::MASK_BOOL }>()
    }

    pub unsafe fn is_callable_raw(p0: *const Self) -> bool { (*p0).is_callable() }

    #[inline]
    pub unsafe fn set_is_callable(&self, value: bool) {
        // These are fine to be written as non-atomic since we don't have data races.
        // However, they have to be read atomically from the background since the
        // |bit_field| as a whole can mutate when using the above setters.
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 0, 1, 0, 0, { BIT_FIELD_SHIFT_0 }, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// Records and queries whether the instance has a named interceptor.
    #[inline]
    pub unsafe fn has_named_interceptor(&self) -> bool {
        self.relaxed_bit_field().get::<bool, 2, 1, 0, 0, { BitField::<bool, 2, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_has_named_interceptor(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 2, 1, 0, 0, { BIT_FIELD_SHIFT_2 }, { BitField::<bool, 2, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// Records and queries whether the instance has an indexed interceptor.
    #[inline]
    pub unsafe fn has_indexed_interceptor(&self) -> bool {
        self.relaxed_bit_field().get::<bool, 4, 1, 0, 0, { BitField::<bool, 4, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_has_indexed_interceptor(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 4, 1, 0, 0, { BIT_FIELD_SHIFT_4 }, { BitField::<bool, 4, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// Tells whether the instance is undetectable.
    /// An undetectable object is a special class of JSObject: 'typeof' operator
    /// returns undefined, ToBoolean returns false. Otherwise it behaves like
    /// a normal JS object.  It is useful for implementing undetectable
    /// document.all in Firefox & Safari.
    /// See https://bugzilla.mozilla.org/show_bug.cgi?id=248549.
    #[inline]
    pub unsafe fn is_undetectable(&self) -> bool {
        self.relaxed_bit_field().get::<bool, 1, 1, 0, 0, { BitField::<bool, 1, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_is_undetectable(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 1, 1, 0, 0, { BIT_FIELD_SHIFT_1 }, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// Tells whether the instance needs security checks when accessing its
    /// properties.
    #[inline]
    pub unsafe fn is_access_check_needed(&self) -> bool {
        self.relaxed_bit_field().get::<bool, 3, 1, 0, 0, { BitField::<bool, 3, 1, u8>::MASK_BOOL }>()
    }

    pub unsafe fn is_access_check_needed_raw(p0: *const Self) -> bool { (*p0).is_access_check_needed() }

    #[inline]
    pub unsafe fn set_is_access_check_needed(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 3, 1, 0, 0, { BIT_FIELD_SHIFT_3 }, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// Tells whether the instance has a [[Construct]] internal method.
    /// This property is implemented according to ES6, section 7.2.4.
    #[inline]
    pub unsafe fn is_constructor(&self) -> bool {
        self.relaxed_bit_field().get::<bool, 5, 1, 0, 0, { BitField::<bool, 5, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_is_constructor(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 5, 1, 0, 0, { BIT_FIELD_SHIFT_5 }, { BitField::<bool, 5, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// |bit_field2| fields.
    #[inline]
    pub unsafe fn new_target_is_base(&self) -> bool {
        // |bit_field2| fields.
        self.bit_field2().get::<bool, 0, 1, 0, 0, { BitField::<bool, 0, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_new_target_is_base(&self, value: bool) {
        // |bit_field2| fields.
        self.set_bit_field2(
            self.bit_field2()
                .with::<bool, 0, 1, 0, 0, { BIT_FIELD_SHIFT_0 }, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_immutable_proto(&self) -> bool {
        self.bit_field2().get::<bool, 1, 1, 0, 0, { BitField::<bool, 1, 1, u8>::MASK_BOOL }>()
    }

    #[inline]
    pub unsafe fn set_is_immutable_proto(&self, value: bool) {
        self.set_bit_field2(
            self.bit_field2()
                .with::<bool, 1, 1, 0, 0, { BIT_FIELD_SHIFT_1 }, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0>(value),
        );
    }

    /// |bit_field3| fields.
    #[inline]
    pub unsafe fn owns_descriptors(&self) -> bool {
        // |bit_field3| fields.
        self.relaxed_bit_field3().get::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_owns_descriptors(&self, value: bool) {
        // |bit_field3| fields.
        self.set_relaxed_bit_field3(
            self.relaxed_bit_field3()
                .with::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_22 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_deprecated(&self) -> bool {
        self.release_acquire_bit_field3().get::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_deprecated(&self, value: bool) {
        self.set_release_acquire_bit_field3(
            self.release_acquire_bit_field3()
                .with::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_24 }, 0, 0>(value),
        );
    }

    /// Whether the instance has been added to the retained map list by
    /// Heap::add_retained_map.
    #[inline]
    pub unsafe fn is_in_retained_map_list(&self) -> bool {
        self.relaxed_bit_field3().get::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_in_retained_map_list(&self, value: bool) {
        self.set_relaxed_bit_field3(
            self.relaxed_bit_field3()
                .with::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_23 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_prototype_map(&self) -> bool {
        self.release_acquire_bit_field3().get::<bool, 20, 1, { <BitField<bool, 20, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_prototype_map(&self, value: bool) {
        self.set_release_acquire_bit_field3(
            self.release_acquire_bit_field3()
                .with::<bool, 20, 1, { <BitField<bool, 20, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_20 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_migration_target(&self) -> bool {
        self.relaxed_bit_field3().get::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_migration_target(&self, value: bool) {
        self.set_relaxed_bit_field3(
            self.relaxed_bit_field3()
                .with::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_26 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_extensible(&self) -> bool {
        self.relaxed_bit_field3().get::<bool, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_extensible(&self, value: bool) {
        self.set_bit_field3(
            self.bit_field3()
                .with::<bool, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_27 }, 0, 0>(value),
        );
    }

    /// Tells whether the instance with this map may have properties for
    /// interesting symbols on it.
    /// An "interesting symbol" is one for which Name::is_interesting()
    /// returns true, i.e. a well-known symbol like @@toStringTag.
    #[inline]
    pub unsafe fn may_have_interesting_properties(&self) -> bool {
        self.bit_field3().get::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, 0>()
    }

    pub unsafe fn may_have_interesting_properties_raw(p0: *const Self) -> bool {
        (*p0).may_have_interesting_properties()
    }

    #[inline]
    pub unsafe fn set_may_have_interesting_properties(&self, value: bool) {
        self.set_bit_field3(
            self.bit_field3()
                .with::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_28 }, 0, 0>(value),
        );
    }

    /// This counter is used for in-object slack tracking.
    /// The in-object slack tracking is considered enabled when the counter is
    /// non zero. The counter only has a valid count for initial maps. For
    /// transitioned maps only NO_SLACK_TRACKING has a meaning, namely that inobject
    /// slack tracking already finished for the transition tree. Any other value
    /// indicates that either inobject slack tracking is still in progress, or that
    /// the map isn't part of the transition tree anymore.
    #[inline]
    pub unsafe fn construction_counter(&self) -> i32 {
        self.relaxed_bit_field3().get::<i32, 29, 3, { BIT_FIELD_MASK_29 }, { BIT_FIELD_SHIFT_29 }, 0>()
    }

    #[inline]
    pub unsafe fn set_construction_counter(&self, value: i32) {
        self.set_relaxed_bit_field3(self.relaxed_bit_field3().with::<i32, 29, 3, { BIT_FIELD_MASK_29 }, { <BitField<i32, 29, 3>>::MAX }, { BIT_FIELD_SHIFT_29 }, 0, 0>(value));
    }
}

#[inline]
pub unsafe fn is_meta_map(map: Tagged<Map>) -> bool { map.map().base.base.eq(map.base.base) }

#[inline(always)]
pub unsafe fn is_meta_map_heap_object(obj: TaggedHeapObject) -> bool {
    if !is_map_heap_object(obj) {
        return false;
    }
    is_meta_map(unchecked_cast_heap_object(obj))
}

#[inline]
pub unsafe fn is_meta_map_heap_object_ptr(obj: Ptr<HeapObject>) -> bool {
    is_meta_map_heap_object(TaggedHeapObject::from_heap_object(obj))
}

#[inline]
// DCHECK_IMPLIES(map->is_extended_map(), !is_meta_map(map));
pub unsafe fn is_extended_map(map: Tagged<Map>) -> bool { map.is_extended_map() }

#[inline(always)]
pub unsafe fn is_extended_map_heap_object(obj: TaggedHeapObject) -> bool {
    if !is_map_heap_object(obj) {
        return false;
    }
    is_extended_map(unchecked_cast_heap_object(obj))
}

#[inline]
pub unsafe fn is_js_interceptor_map(map: Tagged<Map>) -> bool {
    is_extended_map(map)
        && matches!(unchecked_cast_2::<_, Tagged<ExtendedMap>>(map).map_kind(), ExtendedMapKind::JSInterceptorMap)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsExtendedMap {
    pub _empty: u8,
}

rt::forward!(CastTraitsExtendedMap as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsExtendedMap {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_extended_map_heap_object(value) }
}

impl Map {
    /// Returns true if the |field_type| is the most general one for
    /// given |representation|.
    #[inline]
    pub unsafe fn is_most_general_field_type(
        representation: Representation,
        field_type: Tagged<FieldType, TaggedObject>,
    ) -> bool {
        !representation.is_heap_object() || is_any(field_type)
    }

    /// Returns true if objects with given instance type are allowed to have
    /// fast transitionable elements kinds. This predicate is used to ensure
    /// that objects that can have transitionable fast elements kind will not
    /// get in-place generalizable fields because the elements kind transition
    /// performed by stubs or optimized code can't properly generalize such
    /// fields.
    #[inline]
    pub unsafe fn can_have_fast_transitionable_elements_kind_with_instance_type(instance_type: InstanceType) -> bool {
        instance_type == instance_types::JS_ARRAY_TYPE
            || instance_type == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
            || instance_type == instance_types::JS_ARGUMENTS_OBJECT_TYPE
    }

    #[inline]
    pub unsafe fn can_have_fast_transitionable_elements_kind(&self) -> bool {
        Self::can_have_fast_transitionable_elements_kind_with_instance_type(self.instance_type())
    }

    /// Weakly checks whether a map is detached from all transition trees. If this
    /// returns true, the map is guaranteed to be detached. If it returns false,
    /// there is no guarantee it is attached.
    #[inline]
    pub unsafe fn is_detached(&self, isolate: Ptr<Isolate>) -> bool {
        if self.is_prototype_map() {
            return true;
        }
        self.instance_type() == instance_types::JS_OBJECT_TYPE
            && self.number_of_own_descriptors() > 0
            && is_undefined(self.get_back_pointer())
    }

    /// Generalizes representation and field_type if objects with given
    /// instance type can have fast elements that can be transitioned by
    /// stubs or optimized code to more general elements kind.
    /// This generalization is necessary in order to ensure that elements kind
    /// transitions performed by stubs / optimized code don't silently transition
    /// fields with representation "Tagged" back to "Smi" or "HeapObject" or
    /// fields with HeapObject representation and "Any" type back to "Class" type.
    #[inline]
    pub unsafe fn generalize_if_can_have_transitionable_fast_elements_kind(
        isolate: Ptr<Isolate>,
        instance_type: InstanceType,
        representation: Ptr<Representation>,
        field_type: Ptr<DirectHandle<FieldType>>,
    ) {
        if Self::can_have_fast_transitionable_elements_kind_with_instance_type(instance_type) {
            // We don't support propagation of field generalization through elements
            // kind transitions because they are inserted into the transition tree
            // before field transitions. In order to avoid complexity of handling
            // such a case we ensure that all maps with transitionable elements kinds
            // have the most general field representation and type.
            *field_type.m() = FieldType::any_with_isolate(isolate);
            *representation.m() = Representation::tagged();
        }
    }

    #[inline]
    pub unsafe fn normalize(
        isolate: Ptr<Isolate>,
        fast_map: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
        reason: Ptr<i8>,
    ) -> Handle_2<Self> {
        let use_cache = true;
        Self::normalize_elements_kind(
            isolate,
            fast_map,
            fast_map.elements_kind(),
            DirectHandle::new(),
            mode,
            use_cache,
            reason,
        )
    }

    /// Maximal number of fast properties. Used to restrict the number of map
    /// transitions to avoid an explosion in the number of maps for objects used as
    /// dictionaries.
    #[inline]
    pub unsafe fn too_many_fast_properties(&self, store_origin: StoreOrigin) -> bool {
        if self.unused_property_fields() != 0 {
            return false;
        }
        if !matches!(store_origin, StoreOrigin::MaybeKeyed) {
            return false;
        }
        if self.is_prototype_map() {
            return false;
        }
        let limit = V8_FLAGS.fast_properties_soft_limit.value().max(self.get_in_object_properties());
        let external =
            self.number_of_fields(ConcurrencyMode::Synchronous).wrapping_sub(self.get_in_object_properties());
        external > limit
    }

    #[inline]
    pub unsafe fn get_last_descriptor_details(&self) -> PropertyDetails {
        self.instance_descriptors().get_details(self.last_added())
    }

    #[inline]
    pub unsafe fn last_added(&self) -> InternalIndex {
        let number_of_own_descriptors = self.number_of_own_descriptors();
        rt::dcheck!(number_of_own_descriptors > 0);
        InternalIndex::new(number_of_own_descriptors.wrapping_sub(1) as usize)
    }

    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn number_of_own_descriptors(&self) -> i32 {
        self.release_acquire_bit_field3().number_of_own_descriptors()
    }

    pub unsafe fn number_of_own_descriptors_raw(p0: *const Self) -> i32 { (*p0).number_of_own_descriptors() }

    #[inline]
    pub unsafe fn set_number_of_own_descriptors(&self, number: i32) {
        // DCHECK_LE(number, instance_descriptors()->number_of_descriptors());
        check_le!(
            number as u32,
            MAX_NUMBER_OF_DESCRIPTORS as u32,
            c"static_cast<unsigned>(number) <= static_cast<unsigned>(kMaxNumberOfDescriptors)"
        );
        self.set_release_acquire_bit_field3(self.bit_field3().with_number_of_own_descriptors(number));
    }

    #[inline]
    pub unsafe fn iterate_own_descriptors(&self) -> InternalIndexRange {
        InternalIndexRange::new(self.number_of_own_descriptors() as usize)
    }

    #[inline]
    pub unsafe fn enum_length(&self) -> i32 { self.bit_field3().enum_length() }

    #[inline]
    pub unsafe fn set_enum_length(&self, length: i32) {
        if length != INVALID_ENUM_CACHE_SENTINEL {
            rt::dcheck!(length <= self.number_of_own_descriptors());
            check_le!(
                length as u32,
                MAX_NUMBER_OF_DESCRIPTORS as u32,
                c"static_cast<unsigned>(length) <= static_cast<unsigned>(kMaxNumberOfDescriptors)"
            );
        }
        self.set_relaxed_bit_field3(self.bit_field3().with_enum_length(length));
    }

    #[inline]
    pub unsafe fn get_initial_elements(&self) -> Tagged<FixedArrayBase> {
        let result = <Tagged<FixedArrayBase>>::new();
        if self.has_fast_elements() || self.has_fast_string_wrapper_elements() || self.has_any_nonextensible_elements()
        {
            result.assign_fixed_array(get_read_only_roots().empty_fixed_array());
        } else if self.has_typed_array_or_rab_gsab_typed_array_elements() {
            result.assign_byte_array(get_read_only_roots().empty_byte_array());
        } else if self.has_dictionary_elements() {
            result.assign_number_dictionary(get_read_only_roots().empty_slow_element_dictionary());
        } else {
            unreachable!();
        }
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(result.base));
        result
    }

    #[inline]
    pub unsafe fn visitor_id(&self) -> VisitorId {
        VisitorId::from_raw(self.visitor_id.load(MEMORY_ORDER_RELAXED) as u32)
    }

    #[inline]
    pub unsafe fn set_visitor_id(&self, id: VisitorId) {
        let _cmp = cmp_lt_impl(id as u32, 256);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(id) < 256");
        self.visitor_id.store(id as u8, MEMORY_ORDER_RELAXED);
    }

    /// Size in words or VARIABLE_SIZE_SENTINEL if instances do not have
    /// a fixed size.
    #[inline]
    pub unsafe fn instance_size_in_words(&self) -> i32 { self.instance_size_in_words.load(MEMORY_ORDER_RELAXED) as i32 }

    #[inline]
    pub unsafe fn instance_size_in_words_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> i32 {
        self.instance_size_in_words.load(MEMORY_ORDER_ACQUIRE) as i32
    }

    /// Size in words or VARIABLE_SIZE_SENTINEL if instances do not have
    /// a fixed size.
    #[inline]
    pub unsafe fn set_instance_size_in_words(&self, value: i32) {
        self.instance_size_in_words.store(value as u8, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn set_instance_size_in_words_with_release_store_tag(&self, value: i32, p2: ReleaseStoreTag) {
        self.instance_size_in_words.store(value as u8, MEMORY_ORDER_RELEASE);
    }

    /// Instance size.
    /// Size in bytes or VARIABLE_SIZE_SENTINEL if instances do not have
    /// a fixed size.
    #[inline]
    pub unsafe fn instance_size(&self) -> i32 { self.instance_size_in_words() << TAGGED_SIZE_LOG2 }

    #[inline]
    pub unsafe fn instance_size_with_tag(&self, tag: AcquireLoadTag) -> i32 {
        self.instance_size_in_words_with_acquire_load_tag(tag) << TAGGED_SIZE_LOG2
    }

    #[inline(always)]
    pub unsafe fn instance_size_in_words_from_bytes(size_in_bytes: i32) -> i32 {
        check!(is_aligned_i32_i32(size_in_bytes, TAGGED_SIZE), c"IsAligned(size_in_bytes, kTaggedSize)");
        rt::dcheck!(size_in_bytes as u32 <= JSObject::MAX_INSTANCE_SIZE as u32);
        let size_in_words = size_in_bytes >> TAGGED_SIZE_LOG2;
        let _cmp = cmp_le_impl_lhs_i32(size_in_words as u32, MAX_UINT8);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(size_in_words) <= kMaxUInt8");
        size_in_words
    }

    /// Instance size.
    /// Size in bytes or VARIABLE_SIZE_SENTINEL if instances do not have
    /// a fixed size.
    #[inline]
    pub unsafe fn set_instance_size(&self, size_in_bytes: i32) {
        self.set_instance_size_in_words(Self::instance_size_in_words_from_bytes(size_in_bytes));
    }

    #[inline]
    pub unsafe fn set_instance_size_with_tag(&self, size_in_bytes: i32, tag: ReleaseStoreTag) {
        self.set_instance_size_in_words_with_release_store_tag(
            Self::instance_size_in_words_from_bytes(size_in_bytes),
            tag,
        );
    }

    /// [inobject_properties_start_or_constructor_function_index]:
    /// Provides access to the inobject properties start offset in words in case of
    /// JSObject maps, or the constructor function index in case of primitive maps.
    #[inline]
    pub unsafe fn inobject_properties_start_or_constructor_function_index(&self) -> u8 {
        // TODO(solanes, v8:7790, v8:11353): Make this and the setter non-atomic
        // when TSAN sees the map's store synchronization.
        self.inobject_properties_start_or_constructor_function_index.load(MEMORY_ORDER_RELAXED)
    }

    /// [inobject_properties_start_or_constructor_function_index]:
    /// Provides access to the inobject properties start offset in words in case of
    /// JSObject maps, or the constructor function index in case of primitive maps.
    #[inline]
    pub unsafe fn set_inobject_properties_start_or_constructor_function_index(&self, value: u8) {
        self.inobject_properties_start_or_constructor_function_index.store(value, MEMORY_ORDER_RELAXED);
    }

    /// Get/set the in-object property area start offset in words in the object.
    #[inline]
    // DCHECK(is_js_object_map(this));
    pub unsafe fn get_in_object_properties_start_in_words(&self) -> u8 {
        self.inobject_properties_start_or_constructor_function_index()
    }

    pub unsafe fn get_in_object_properties_start_in_words_raw(p0: *const Self) -> u8 {
        (*p0).get_in_object_properties_start_in_words()
    }

    #[inline]
    pub unsafe fn set_in_object_properties_start_in_words(&self, value: u8) {
        check!(is_js_object_map(Tagged::from_ptr(self.p())), c"IsJSObjectMap(this)");
        self.set_inobject_properties_start_or_constructor_function_index(value);
    }

    #[inline]
    pub unsafe fn set_in_object_properties_start_in_words_i32(&self, value: i32) {
        self.set_in_object_properties_start_in_words(checked_cast_u8_i32(value));
    }

    #[inline]
    pub unsafe fn has_out_of_object_properties(&self) -> bool {
        let ret_ = self.used_or_unused_instance_size_in_words() < JSObject::FIELDS_ADDED;
        rt::dcheck!(ret_ == (self.get_in_object_properties() < self.number_of_fields(ConcurrencyMode::Synchronous)));
        ret_
    }

    /// Count of properties allocated in the object (JSObject only).
    #[inline]
    // DCHECK(is_js_object_map(this));
    pub unsafe fn get_in_object_properties(&self) -> i32 {
        self.instance_size_in_words().wrapping_sub(self.get_in_object_properties_start_in_words() as i32)
    }

    pub unsafe fn get_in_object_properties_raw(p0: *const Self) -> i32 { (*p0).get_in_object_properties() }

    #[inline]
    pub unsafe fn get_constructor_function_index(&self) -> i32 {
        // We allow WasmNull here so builtins can produce error messages when
        // called from Wasm, without having to special-case WasmNull at every
        // caller of such a builtin.
        // DCHECK(is_primitive_map(this) || instance_type() == WASM_NULL_TYPE);
        self.inobject_properties_start_or_constructor_function_index() as i32
    }

    #[inline]
    pub unsafe fn set_constructor_function_index(&self, value: i32) {
        check!(is_primitive_map(Tagged::from_ptr(self.p())), c"IsPrimitiveMap(this)");
        self.set_inobject_properties_start_or_constructor_function_index(value as u8);
    }

    #[inline]
    pub unsafe fn get_in_object_property_offset(&self, index: i32) -> i32 {
        (self.get_in_object_properties_start_in_words() as i32).wrapping_add(index).wrapping_mul(TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn set_instance_type(&self, value: InstanceType) {
        self.instance_type.store(value, MEMORY_ORDER_RELAXED);
    }

    /// Size of this map object.
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        if self.is_extended_map() {
            // This is an extended map, figure out its size from the extended map kind.
            let self_ = unchecked_cast_ptr::<ExtendedMap, _, Tagged<Self>>(self.p());
            // DCHECK_LE(ExtendedMap::MINIMUM_SIZE, self->map_size());
            return self_.map_size();
        }
        // This is either a meta map or a regular map. Currently they have the same
        // size.
        Self::SIZE
    }

    /// Tells how many unused property fields (in-object or out-of object) are
    /// available in the instance (only used for JSObject in fast mode).
    #[inline]
    pub unsafe fn unused_property_fields(&self) -> i32 {
        // DCHECK(!is_any_wasm_object_map(this));
        let value = self.used_or_unused_instance_size_in_words();
        // DCHECK_IMPLIES(!is_js_object_map(this), value == 0);
        let unused: i32 = if value >= JSObject::FIELDS_ADDED {
            self.instance_size_in_words().wrapping_sub(value)
        } else {
            // For out of object properties "used_or_unused_instance_size_in_words"
            // byte encodes the slack in the property array.
            value
        };
        unused
    }

    /// Tells how many unused in-object property words are present.
    #[inline]
    pub unsafe fn unused_in_object_properties(&self) -> i32 {
        // Like Map::unused_property_fields(), but returns 0 for out of object
        // properties.

        // DCHECK(!is_any_wasm_object_map(this));
        let value = self.used_or_unused_instance_size_in_words();
        // DCHECK_IMPLIES(!is_js_object_map(this), value == 0);
        if value >= JSObject::FIELDS_ADDED {
            return self.instance_size_in_words().wrapping_sub(value);
        }
        0
    }

    /// This byte encodes either the instance size without the in-object slack or
    /// the slack size in properties backing store.
    /// Let H be JSObject::HEADER_SIZE / TAGGED_SIZE.
    /// If value >= H then:
    ///     - all field properties are stored in the object.
    ///     - there is no property array.
    ///     - value * TAGGED_SIZE is the actual object size without the slack.
    /// Otherwise:
    ///     - there is no slack in the object.
    ///     - the property array has value slack slots.
    /// Note that this encoding requires that H = JSObject::FIELDS_ADDED.
    #[inline]
    pub unsafe fn used_or_unused_instance_size_in_words(&self) -> i32 {
        self.used_or_unused_instance_size_in_words.load(MEMORY_ORDER_RELAXED) as i32
    }

    /// This byte encodes either the instance size without the in-object slack or
    /// the slack size in properties backing store.
    /// Let H be JSObject::HEADER_SIZE / TAGGED_SIZE.
    /// If value >= H then:
    ///     - all field properties are stored in the object.
    ///     - there is no property array.
    ///     - value * TAGGED_SIZE is the actual object size without the slack.
    /// Otherwise:
    ///     - there is no slack in the object.
    ///     - the property array has value slack slots.
    /// Note that this encoding requires that H = JSObject::FIELDS_ADDED.
    #[inline]
    pub unsafe fn set_used_or_unused_instance_size_in_words(&self, value: i32) {
        let _cmp = cmp_le_impl_lhs_i32(value as u32, 255);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(value) <= 255");
        self.used_or_unused_instance_size_in_words.store(value as u8, MEMORY_ORDER_RELAXED);
    }

    /// Returns the size of the used in-object area including object header
    /// (only used for JSObject in fast mode, for the other kinds of objects it
    /// is equal to the instance size).
    #[inline]
    pub unsafe fn used_instance_size(&self) -> i32 {
        // DCHECK(!is_any_wasm_object_map(this));
        let words = self.used_or_unused_instance_size_in_words();
        if words < JSObject::FIELDS_ADDED {
            // All in-object properties are used and the words is tracking the slack
            // in the property array.
            return self.instance_size();
        }
        words.wrapping_mul(TAGGED_SIZE)
    }

    /// Updates the counters tracking unused fields in the object.
    #[inline]
    pub unsafe fn set_in_object_unused_property_fields(&self, value: i32) {
        const { assert!(JSObject::FIELDS_ADDED == JSObject::HEADER_SIZE / TAGGED_SIZE) };
        if !is_js_object_map(Tagged::from_ptr(self.p())) {
            check_eq!(0, value, c"0 == value");
            self.set_used_or_unused_instance_size_in_words(0);
            return;
        }
        check_le!(0, value, c"0 <= value");
        rt::dcheck!(value <= self.get_in_object_properties());
        let used_inobject_properties = self.get_in_object_properties().wrapping_sub(value);
        self.set_used_or_unused_instance_size_in_words(
            self.get_in_object_property_offset(used_inobject_properties) / TAGGED_SIZE,
        );
        rt::dcheck!(value == self.unused_property_fields());
    }

    /// Updates the counters tracking unused fields in the property array.
    #[inline]
    pub unsafe fn set_out_of_object_unused_property_fields(&self, value: i32) {
        const { assert!(JSObject::FIELDS_ADDED == JSObject::HEADER_SIZE / TAGGED_SIZE) };
        let _cmp = cmp_lt_impl(value as u32, JSObject::FIELDS_ADDED);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(value) < JSObject::kFieldsAdded");
        // For out of object properties "used_instance_size_in_words" byte encodes
        // the slack in the property array.
        self.set_used_or_unused_instance_size_in_words(value);
        rt::dcheck!(value == self.unused_property_fields());
    }

    #[inline]
    pub unsafe fn copy_unused_property_fields(&self, map: Tagged<Self>) {
        self.set_used_or_unused_instance_size_in_words(map.used_or_unused_instance_size_in_words());
        // DCHECK_EQ(unused_property_fields(), map->unused_property_fields());
    }

    #[inline]
    pub unsafe fn account_added_property_field(&self) {
        // Update used instance size and unused property fields number.
        const { assert!(JSObject::FIELDS_ADDED == JSObject::HEADER_SIZE / TAGGED_SIZE) };
        let value = self.used_or_unused_instance_size_in_words();
        if value >= JSObject::FIELDS_ADDED {
            if value == self.instance_size_in_words() {
                self.account_added_out_of_object_property_field(0);
            } else {
                // The property is added in-object, so simply increment the counter.
                self.set_used_or_unused_instance_size_in_words(value.wrapping_add(1));
            }
        } else {
            self.account_added_out_of_object_property_field(value);
        }
        // DCHECK_EQ(new_unused, unused_property_fields());
    }

    #[inline]
    pub unsafe fn account_added_out_of_object_property_field(&self, mut unused_in_property_array: i32) {
        unused_in_property_array = unused_in_property_array.wrapping_sub(1);
        if unused_in_property_array < 0 {
            unused_in_property_array += JSObject::FIELDS_ADDED;
        }
        let _cmp = cmp_lt_impl(unused_in_property_array as u32, JSObject::FIELDS_ADDED);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(unused_in_property_array) < JSObject::kFieldsAdded");
        self.set_used_or_unused_instance_size_in_words(unused_in_property_array);
        rt::dcheck!(unused_in_property_array == self.unused_property_fields());
    }

    /// Maps for Wasm objects can use certain fields for other purposes.
    #[inline]
    // DCHECK(is_any_wasm_object_map(this));
    pub unsafe fn wasm_byte1(&self) -> u8 { self.inobject_properties_start_or_constructor_function_index() }

    #[inline]
    // DCHECK(is_any_wasm_object_map(this));
    pub unsafe fn wasm_byte2(&self) -> u8 { self.used_or_unused_instance_size_in_words() as u8 }

    #[inline]
    pub unsafe fn set_wasm_byte1(&self, value: u8) {
        check!(is_any_wasm_object_map(Tagged::from_ptr(self.p())), c"IsAnyWasmObjectMap(this)");
        self.set_inobject_properties_start_or_constructor_function_index(value);
    }

    #[inline]
    pub unsafe fn set_wasm_byte2(&self, value: u8) {
        check!(is_any_wasm_object_map(Tagged::from_ptr(self.p())), c"IsAnyWasmObjectMap(this)");
        self.set_used_or_unused_instance_size_in_words(value as i32);
    }

    /// Bit field.
    ///
    /// The setter in this pair calls the relaxed setter if concurrent marking is
    /// on, or performs the write non-atomically if it's off. The read is always
    /// non-atomically. This is done to have wider TSAN coverage on the cases where
    /// it's possible.
    #[inline]
    pub unsafe fn bit_field(&self) -> MapBits1 {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        self.relaxed_bit_field()
    }

    /// Bit field.
    ///
    /// The setter in this pair calls the relaxed setter if concurrent marking is
    /// on, or performs the write non-atomically if it's off. The read is always
    /// non-atomically. This is done to have wider TSAN coverage on the cases where
    /// it's possible.
    #[inline]
    pub unsafe fn set_bit_field(&self, value: MapBits1) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        self.set_relaxed_bit_field(value);
    }

    /// Atomic accessors, used for allowlisting legitimate concurrent accesses.
    #[inline]
    pub unsafe fn relaxed_bit_field(&self) -> MapBits1 {
        AtomicBaseFalse::<MapBits1, __cxx_atomic_base_impl<MapBits1>>::load(&self.bit_field, MEMORY_ORDER_RELAXED)
    }

    /// Atomic accessors, used for allowlisting legitimate concurrent accesses.
    #[inline]
    pub unsafe fn set_relaxed_bit_field(&self, value: MapBits1) {
        AtomicBaseFalse::<MapBits1, __cxx_atomic_base_impl<MapBits1>>::store(
            &self.bit_field,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn bit_field2(&self) -> MapBits2 { self.bit_field2 }

    #[inline]
    pub unsafe fn set_bit_field2(&self, value: MapBits2) { self.m().bit_field2 = value; }

    /// {bit_field3} calls the relaxed accessors if concurrent marking is on, or
    /// performs the read/write non-atomically if it's off. This is done to have
    /// wider TSAN coverage on the cases where it's possible.
    #[inline]
    pub unsafe fn bit_field3(&self) -> MapBits3 {
        // TODO(solanes, v8:7790, v8:11353): Make this and the setter non-atomic
        // when TSAN sees the map's store synchronization.
        self.relaxed_bit_field3()
    }

    /// {bit_field3} calls the relaxed accessors if concurrent marking is on, or
    /// performs the read/write non-atomically if it's off. This is done to have
    /// wider TSAN coverage on the cases where it's possible.
    #[inline]
    pub unsafe fn set_bit_field3(&self, value: MapBits3) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        self.set_relaxed_bit_field3(value);
    }

    #[inline]
    pub unsafe fn relaxed_bit_field3(&self) -> MapBits3 {
        AtomicBaseFalse::<MapBits3, __cxx_atomic_base_impl<MapBits3>>::load(&self.bit_field3, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_relaxed_bit_field3(&self, value: MapBits3) {
        AtomicBaseFalse::<MapBits3, __cxx_atomic_base_impl<MapBits3>>::store(
            &self.bit_field3,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn release_acquire_bit_field3(&self) -> MapBits3 {
        AtomicBaseFalse::<MapBits3, __cxx_atomic_base_impl<MapBits3>>::load(&self.bit_field3, MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn set_release_acquire_bit_field3(&self, value: MapBits3) {
        AtomicBaseFalse::<MapBits3, __cxx_atomic_base_impl<MapBits3>>::store(
            &self.bit_field3,
            value,
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline]
    pub unsafe fn is_abandoned_prototype_map(&self) -> bool { self.is_prototype_map() && !self.owns_descriptors() }

    #[inline]
    pub unsafe fn should_be_fast_prototype_map(&self) -> bool {
        rt::dcheck!(self.is_prototype_map());
        if !self.has_prototype_info() {
            return false;
        }
        cast::<PrototypeInfo, Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, _, Tagged<PrototypeInfo>>(
            self.prototype_info(),
        )
        .should_be_fast_map()
    }

    #[inline]
    // DCHECK(is_prototype_map());
    pub unsafe fn has_prototype_info(&self) -> bool { is_prototype_info(self.prototype_info().base) }

    #[inline]
    pub unsafe fn try_get_prototype_info(&self, result: Ptr<Tagged<PrototypeInfo>>) -> bool {
        // DCHECK(is_prototype_map() || is_any_wasm_object_map(this));
        let maybe_proto_info = self.prototype_info().base;
        if !is_prototype_info(maybe_proto_info) {
            return false;
        }
        *result.m() = cast::<PrototypeInfo, Object, _, _>(maybe_proto_info);
        true
    }

    #[inline]
    pub unsafe fn try_get_prototype_shared_closure_info(
        &self,
        result: Ptr<Tagged<PrototypeSharedClosureInfo>>,
    ) -> bool {
        if !self.is_prototype_map() {
            return false;
        }
        let mut proto_info = <Tagged<PrototypeInfo>>::new();
        if self.try_get_prototype_info(proto_info.p()) {
            let maybe_proto_shared_closure_info =
                TaggedObject::from_tagged_impl(proto_info.prototype_shared_closure_info().base.base);
            if try_cast::<
                PrototypeSharedClosureInfo,
                Object,
                _,
                _,
                CastTraitsImpl<PrototypeSharedClosureInfo>,
                CastTraitsPrototypeSharedClosureInfo,
                (),
                _,
                CastTraitsPrototypeSharedClosureInfo,
                (),
                _,
                _,
                _,
                _,
            >(maybe_proto_shared_closure_info, result)
            {
                return true;
            }
        } else {
            let maybe_proto_shared_closure_info = self.prototype_info().base;
            if try_cast::<
                PrototypeSharedClosureInfo,
                Object,
                _,
                _,
                CastTraitsImpl<PrototypeSharedClosureInfo>,
                CastTraitsPrototypeSharedClosureInfo,
                (),
                _,
                CastTraitsPrototypeSharedClosureInfo,
                (),
                _,
                _,
                _,
                _,
            >(maybe_proto_shared_closure_info, result)
            {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn set_prototype_shared_closure_info(&self, closure_infos: Tagged<PrototypeSharedClosureInfo>) {
        rt::dcheck!(self.is_prototype_map());
        let mut proto_info = <Tagged<PrototypeInfo>>::new();
        if self.try_get_prototype_info(proto_info.p()) {
            proto_info.set_prototype_shared_closure_info(
                TaggedUnion::from_tagged(closure_infos),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            self.set_prototype_info(
                TaggedUnionPrototypeInfo::from_tagged(closure_infos),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn try_get_validity_cell_holder_map(
        map: Tagged<Self>,
        isolate: Ptr<Isolate>,
        out_validity_cell_holder_map: Ptr<Tagged<Self>>,
    ) -> bool {
        if map.is_prototype_map() {
            // For prototype maps we can use their validity cell for guarding changes.
            *out_validity_cell_holder_map.m() = map;
            return true;
        }
        // For non-prototype maps we use prototype's map's validity cell.
        let maybe_prototype =
            TaggedObject::from_tagged_impl(map.get_prototype_chain_root_map(isolate).prototype().base.base);
        if !is_any_object_that_can_be_tracked_as_prototype(maybe_prototype) {
            return false;
        }
        *out_validity_cell_holder_map.m() = cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(maybe_prototype).map();
        true
    }

    #[inline]
    pub unsafe fn set_elements_kind(&self, elements_kind: ElementsKind) {
        let _cmp = (elements_kind as i32) < ELEMENTS_KIND_COUNT;
        rt::check!(_cmp, v8_fatal, c"static_cast<int>(elements_kind) < kElementsKindCount");
        self.set_bit_field2(self.bit_field2().with_elements_kind(elements_kind));
    }

    #[inline]
    pub unsafe fn elements_kind(&self) -> ElementsKind { self.bit_field2().elements_kind() }

    pub unsafe fn elements_kind_raw(p0: *const Self) -> ElementsKind { (*p0).elements_kind() }

    #[inline]
    pub unsafe fn has_fast_elements(&self) -> bool { is_fast_elements_kind(self.elements_kind()) }

    #[inline]
    pub unsafe fn has_fast_packed_elements(&self) -> bool { is_fast_packed_elements_kind(self.elements_kind()) }

    #[inline]
    pub unsafe fn has_sloppy_arguments_elements(&self) -> bool {
        is_sloppy_arguments_elements_kind(self.elements_kind())
    }

    #[inline]
    pub unsafe fn has_fast_string_wrapper_elements(&self) -> bool {
        matches!(self.elements_kind(), ElementsKind::FAST_STRING_WRAPPER_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_typed_array_or_rab_gsab_typed_array_elements(&self) -> bool {
        is_typed_array_or_rab_gsab_typed_array_elements_kind(self.elements_kind())
    }

    #[inline]
    pub unsafe fn has_any_typed_array_or_wasm_array_elements(&self) -> bool {
        let kind = self.elements_kind();
        // V8_ENABLE_WEBASSEMBLY
        is_typed_array_or_rab_gsab_typed_array_elements_kind(kind) || is_wasm_array_elements_kind(kind)
    }

    #[inline]
    pub unsafe fn has_dictionary_elements(&self) -> bool { is_dictionary_elements_kind(self.elements_kind()) }

    #[inline]
    pub unsafe fn has_any_nonextensible_elements(&self) -> bool {
        is_any_nonextensible_elements_kind(self.elements_kind())
    }

    #[inline]
    pub unsafe fn has_nonextensible_elements(&self) -> bool { is_nonextensible_elements_kind(self.elements_kind()) }

    #[inline]
    pub unsafe fn has_sealed_elements(&self) -> bool { is_sealed_elements_kind(self.elements_kind()) }

    #[inline]
    pub unsafe fn has_frozen_elements(&self) -> bool { is_frozen_elements_kind(self.elements_kind()) }

    /// Tells whether the map is used for JSObjects in dictionary mode (ie
    /// normalized objects, ie objects for which has_fast_properties returns false).
    /// A map can never be used for both dictionary mode and fast mode JSObjects.
    /// False by default and for HeapObjects that are not JSObjects.
    #[inline]
    pub unsafe fn set_is_dictionary_map(&self, value: bool) {
        self.set_bit_field3(self.bit_field3().with_is_dictionary_map(value).with_is_unstable(value));
    }

    /// Tells whether the map is used for JSObjects in dictionary mode (ie
    /// normalized objects, ie objects for which has_fast_properties returns false).
    /// A map can never be used for both dictionary mode and fast mode JSObjects.
    /// False by default and for HeapObjects that are not JSObjects.
    #[inline]
    pub unsafe fn is_dictionary_map(&self) -> bool { self.relaxed_bit_field3().is_dictionary_map() }

    pub unsafe fn is_dictionary_map_raw(p0: *const Self) -> bool { (*p0).is_dictionary_map() }

    #[inline]
    pub unsafe fn mark_unstable(&self) {
        self.set_release_acquire_bit_field3(self.bit_field3().with_is_unstable(true));
    }

    #[inline]
    pub unsafe fn is_stable(&self) -> bool { !self.release_acquire_bit_field3().is_unstable() }

    #[inline]
    pub unsafe fn can_be_deprecated(&self) -> bool {
        let range = self.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let details = self.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD).get_details(i);
            if details.representation().might_cause_map_deprecation() {
                return true;
            }
            if matches!(details.kind(), PropertyKind::Data)
                && matches!(details.location(), PropertyLocation::Descriptor)
            {
                return true;
            }
            begin.inc();
        }
        false
    }

    /// Fires when the layout of an object with a leaf map changes.
    /// This includes adding transitions to the leaf map or changing
    /// the descriptor array.
    #[inline]
    pub unsafe fn notify_leaf_map_layout_change(&self, isolate: Ptr<Isolate>) {
        if self.is_stable() {
            self.mark_unstable();
            DependentCode::deoptimize_dependency_groups_tagged_map(
                isolate,
                Tagged::from_ptr(self.p()),
                Flags::from_flag(DependentCode::PROTOTYPE_CHECK_GROUP),
            );
        }
    }

    #[inline]
    pub unsafe fn can_transition(&self) -> bool {
        // Only JSObject and subtypes have map transitions and back pointers.
        let type_ = self.instance_type();
        // JSExternalObjects are non-extensible and thus the map is allocated in
        // read only sapce.
        rt::dcheck!(
            !is_maybe_read_only_js_object(type_)
                || HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.p().cast()))
        );
        is_js_object(type_) && !is_maybe_read_only_js_object(type_)
    }
}

#[inline]
pub unsafe fn is_boolean_map(map: Tagged<Map>) -> bool {
    map.base.base.eq(get_read_only_roots().boolean_map().base.base.base)
}

#[inline]
pub unsafe fn is_null_or_undefined_map(map: Tagged<Map>) -> bool {
    let roots = get_read_only_roots();
    map.base.base.eq(roots.null_map().base.base.base) || map.base.base.eq(roots.undefined_map().base.base.base)
}

#[inline]
pub unsafe fn is_primitive_map(map: Tagged<Map>) -> bool {
    map.instance_type() <= instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_primitive(obj: TaggedObject) -> bool {
    if obj.is_smi() {
        return true;
    }
    is_primitive_map(cast::<HeapObject, Object, _, TaggedHeapObject>(obj).map())
}

impl Map {
    #[inline]
    pub unsafe fn update_descriptors(&self, descriptors: Tagged<DescriptorArray>, number_of_own_descriptors: i32) {
        self.set_instance_descriptors_i32(
            descriptors,
            number_of_own_descriptors,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn initialize_descriptors(&self, descriptors: Tagged<DescriptorArray>) {
        self.set_instance_descriptors_i32(
            descriptors,
            descriptors.number_of_descriptors() as i32,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn append_descriptor(&self, isolate: Ptr<Isolate>, desc: Ptr<Descriptor>) {
        rt::dcheck!(AllowJSObjectModification::is_allowed(isolate));
        let descriptors = self.instance_descriptors();
        let number_of_own_descriptors = self.number_of_own_descriptors();
        // DCHECK(descriptors->number_of_descriptors() == number_of_own_descriptors);
        // The following two operations need to happen before the marking write
        // barrier.
        descriptors.append(desc);
        self.set_number_of_own_descriptors(number_of_own_descriptors.wrapping_add(1));
        // Properly mark the map if the {desc} is an "interesting symbol".
        if desc.get_key().is_interesting(isolate) {
            self.set_may_have_interesting_properties(true);
        }
        let details = desc.get_details();
        if matches!(details.location(), PropertyLocation::Field) {
            rt::dcheck!(self.unused_property_fields() > 0);
            self.account_added_property_field();
        }
    }

    /// This is the replacement for is_map() which avoids reading the instance type
    /// but compares the object's map against given meta_map, so it can be used
    /// concurrently without acquire load.
    #[inline(always)]
    pub unsafe fn concurrent_is_heap_object_with_map(object: TaggedObject, meta_map: Tagged<Self>) -> bool {
        if !HeapObject::is_heap_object_object(object) {
            return false;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        heap_object.map().base.base.eq(meta_map.base.base)
    }

    /// [back pointer]: points back to the parent map from which a transition
    /// leads to this map. The field overlaps with the constructor (see above).
    #[inline]
    pub unsafe fn get_back_pointer(&self) -> TaggedHeapObject {
        let mut back_pointer = <Tagged<Self>>::new();
        if self.try_get_back_pointer(back_pointer.p()) {
            return back_pointer.base;
        }
        get_read_only_roots().undefined_value().base.base
    }

    #[inline]
    pub unsafe fn try_get_back_pointer(&self, back_pointer: Ptr<Tagged<Self>>) -> bool {
        let object = self.constructor_or_back_pointer_with_relaxed_load_tag(RELAXED_LOAD);
        // We don't expect maps from another native context in the transition tree,
        // so just compare object's map against current map's meta map.
        let meta_map = self.map();
        if Self::concurrent_is_heap_object_with_map(object, meta_map) {
            rt::dcheck!(is_map(object));
            // Sanity check - only contextful maps can transition.
            // DCHECK(IsNativeContext(meta_map->native_context_or_null()));
            *back_pointer.m() = cast::<Self, Object, _, _>(object);
            return true;
        }
        // If it was a map that'd mean that there are maps from different native
        // contexts in the transition tree.
        rt::dcheck!(!is_map(object));
        false
    }

    #[inline]
    pub unsafe fn set_back_pointer(&self, value: TaggedHeapObject, mode: WriteBarrierMode) {
        check_ge!(
            self.instance_type(),
            instance_types::FIRST_JS_RECEIVER_TYPE,
            c"instance_type() >= FIRST_JS_RECEIVER_TYPE"
        );
        check!(is_map_heap_object(value), c"IsMap(value)");
        check!(is_undefined(self.get_back_pointer()), c"IsUndefined(GetBackPointer())");
        let _cmp = cmp_eq_impl_lhs_object_object(
            cast::<Self, HeapObject, _, Tagged<Self>>(value).get_constructor_raw(),
            self.constructor_or_back_pointer(),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Map>(value)->GetConstructorRaw() == constructor_or_back_pointer()");
        self.set_constructor_or_back_pointer(TaggedObject::from_tagged_impl(value.base), mode);
    }

    #[inline]
    pub unsafe fn elements_transition_map(&self, isolate: Ptr<Isolate>, cmode: ConcurrencyMode) -> Tagged<Self> {
        Ptr::to(&mut TransitionsAccessor::new(isolate, Tagged::from_ptr(self.p()), is_concurrent(cmode)))
            .search_special(Tagged::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(isolate).elements_transition_symbol(),
            ))
    }

    /// [dependent code]: list of optimized codes that weakly embed this map.
    #[inline]
    pub unsafe fn dependent_code(&self) -> Tagged<DependentCode> {
        let value = TaggedObject::from_tagged_impl(self.dependent_code.load_2().base.base);
        if !is_dependent_code(value) {
            // DCHECK(is_wasm_struct_map(this) || is_wasm_custom_map(Tagged<Map>(this)));
            return DependentCode::empty_dependent_code(Ptr::to(&mut get_read_only_roots()));
        }
        cast::<DependentCode, Object, _, _>(value)
    }

    /// [dependent code]: list of optimized codes that weakly embed this map.
    #[inline]
    pub unsafe fn set_dependent_code(&self, value: Tagged<DependentCode>, mode: WriteBarrierMode) {
        // Only the Factory may call this for Wasm object maps, when default-
        // initializing them. Use the WB mode as a sentinel for that situation.
        // DCHECK(mode == SKIP_WRITE_BARRIER || !is_any_wasm_object_map(this));
        self.dependent_code.store_heap_object_ptr(
            self.p().cast(),
            <TaggedUnion<Union<DependentCode, Self>>>::from_tagged(value),
            mode,
        );
    }

    /// [immediate_supertype_map]: overlaid onto the "dependent_code" field,
    /// Wasm maps with custom descriptors store their immediate supertype map
    /// (i.e. the canonical RTT for their static type) here, for fast access
    /// from type checks in generated code.
    #[inline]
    pub unsafe fn immediate_supertype_map(&self) -> Tagged<Self> {
        // DCHECK(is_any_wasm_object_map(this));
        // dependent_code slot is reused for the supertype map on Wasm maps.
        cast::<Self, Union<DependentCode, Self>, _, _>(self.dependent_code.load_2())
    }

    #[inline]
    // DCHECK(is_any_wasm_object_map(this));
    pub unsafe fn has_immediate_supertype_map(&self) -> bool {
        is_union_tagged::<Self, _, _, CastTraitsMap, _>(self.dependent_code.load_2())
    }

    /// [immediate_supertype_map]: overlaid onto the "dependent_code" field,
    /// Wasm maps with custom descriptors store their immediate supertype map
    /// (i.e. the canonical RTT for their static type) here, for fast access
    /// from type checks in generated code.
    #[inline]
    pub unsafe fn set_immediate_supertype_map(&self, value: Tagged<Self>, mode: WriteBarrierMode) {
        // DCHECK(is_any_wasm_object_map(this));
        self.dependent_code.store_heap_object_ptr(
            self.p().cast(),
            <TaggedUnion<Union<DependentCode, Self>>>::from_tagged(value),
            mode,
        );
    }

    /// [prototype_validity_cell]: Cell containing the validity bit for prototype
    /// chains or Tagged<Smi>(0) if uninitialized.
    /// The meaning of this validity cell is different for prototype maps and
    /// non-prototype maps.
    /// For prototype maps the validity bit "guards" modifications of prototype
    /// chains going through this object. When a prototype object changes, both its
    /// own validity cell and those of all "downstream" prototypes are invalidated;
    /// handlers for a given receiver embed the currently valid cell for that
    /// receiver's prototype during their creation and check it on execution.
    /// For non-prototype maps which are used as transitioning store handlers this
    /// field contains the validity cell which guards modifications of this map's
    /// prototype.
    #[inline]
    pub unsafe fn prototype_validity_cell(&self, p1: RelaxedLoadTag) -> TaggedUnion<Union<Smi, Cell>, TaggedObject> {
        self.prototype_validity_cell.relaxed_load::<TaggedUnion<Union<Smi, Cell>, TaggedObject>>()
    }

    /// [prototype_validity_cell]: Cell containing the validity bit for prototype
    /// chains or Tagged<Smi>(0) if uninitialized.
    /// The meaning of this validity cell is different for prototype maps and
    /// non-prototype maps.
    /// For prototype maps the validity bit "guards" modifications of prototype
    /// chains going through this object. When a prototype object changes, both its
    /// own validity cell and those of all "downstream" prototypes are invalidated;
    /// handlers for a given receiver embed the currently valid cell for that
    /// receiver's prototype during their creation and check it on execution.
    /// For non-prototype maps which are used as transitioning store handlers this
    /// field contains the validity cell which guards modifications of this map's
    /// prototype.
    #[inline]
    pub unsafe fn set_prototype_validity_cell(
        &self,
        value: TaggedUnion<Union<Smi, Cell>, TaggedObject>,
        p2: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.prototype_validity_cell.relaxed_store(self.p().cast(), value, mode);
    }

    /// [constructor]: points back to the function or FunctionTemplateInfo
    /// responsible for this map.
    /// The field overlaps with the back pointer. All maps in a transition tree
    /// have the same constructor, so maps with back pointers can walk the
    /// back pointer chain until they find the map holding their constructor.
    /// Returns null_value if there's neither a constructor function nor a
    /// FunctionTemplateInfo available.
    /// The field also overlaps with the native context pointer for context maps,
    /// and with the Wasm type info for WebAssembly object maps.
    #[inline]
    pub unsafe fn constructor_or_back_pointer(&self) -> TaggedObject {
        let value = self.constructor_or_back_pointer_or_native_context.load_object();
        // DCHECK(!is_context_map(this));
        value
    }

    /// [constructor]: points back to the function or FunctionTemplateInfo
    /// responsible for this map.
    /// The field overlaps with the back pointer. All maps in a transition tree
    /// have the same constructor, so maps with back pointers can walk the
    /// back pointer chain until they find the map holding their constructor.
    /// Returns null_value if there's neither a constructor function nor a
    /// FunctionTemplateInfo available.
    /// The field also overlaps with the native context pointer for context maps,
    /// and with the Wasm type info for WebAssembly object maps.
    #[inline]
    pub unsafe fn set_constructor_or_back_pointer(&self, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(is_null(value) || !is_context_map(this));
        self.constructor_or_back_pointer_or_native_context.store_object(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn constructor_or_back_pointer_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> TaggedObject {
        let value = self.constructor_or_back_pointer_or_native_context.relaxed_load::<TaggedObject>();
        // DCHECK(!is_context_map(this));
        value
    }

    #[inline]
    // DCHECK(is_context_map(this) || is_meta_map(this));
    pub unsafe fn native_context(&self) -> Tagged<NativeContext> {
        cast::<NativeContext, Object, _, _>(self.constructor_or_back_pointer_or_native_context.load_object())
    }

    #[inline]
    pub unsafe fn set_native_context(&self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        // DCHECK(is_context_map(this) || is_meta_map(this));
        self.constructor_or_back_pointer_or_native_context.store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context_or_null(&self) -> TaggedObject {
        let value = self.constructor_or_back_pointer_or_native_context.load_object();
        // DCHECK((is_null(value) || IsNativeContext(value)) && (is_context_map(this) || is_meta_map(this)));
        value
    }

    /// Unlike native_context_or_null() this getter allows the value to be
    /// equal to Smi::uninitialized_deserialization_value().
    #[inline]
    pub unsafe fn raw_native_context_or_null(&self) -> TaggedObject {
        let value = self.constructor_or_back_pointer_or_native_context.load_object();
        // DCHECK(is_null(value) || IsNativeContext(value) || value == Smi::uninitialized_deserialization_value());
        // DCHECK(is_context_map(this) || is_meta_map(this));
        value
    }

    #[inline]
    // DCHECK(is_wasm_struct_map(this) || is_wasm_array_map(this) || is_wasm_func_ref_map(this) ||
    //     is_wasm_continuation_object_map(this) || is_wasm_custom_map_map(this));
    pub unsafe fn wasm_type_info(&self) -> Tagged<WasmTypeInfo> {
        cast::<WasmTypeInfo, Object, _, _>(self.constructor_or_back_pointer_or_native_context.load_object())
    }

    #[inline]
    pub unsafe fn set_wasm_type_info(&self, value: Tagged<WasmTypeInfo>, mode: WriteBarrierMode) {
        // DCHECK(is_wasm_struct_map(this) || is_wasm_array_map(this) || is_wasm_func_ref_map(this) ||
        //     is_wasm_continuation_object_map(this) || is_wasm_custom_map_map(this));
        self.constructor_or_back_pointer_or_native_context.store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    /// Returns true if prototype validity cell value represents "valid" prototype
    /// chain state.
    #[inline]
    pub unsafe fn is_prototype_validity_cell_valid(&self) -> bool {
        let validity_cell = self.prototype_validity_cell(RELAXED_LOAD).base;
        if validity_cell.eq(Self::NO_VALIDITY_CELL_SENTINEL.base) {
            // Smi validity cells should always be considered valid.
            return true;
        }
        cast::<Cell, Object, _, Tagged<Cell>>(validity_cell).maybe_value().ne(Self::PROTOTYPE_CHAIN_INVALID.base)
    }

    #[inline]
    pub unsafe fn belongs_to_same_native_context_as(&self, context: Tagged<Context>) -> bool {
        let context_meta_map = context.map().map();
        let this_meta_map = self.map();
        // DCHECK_NE(context_meta_map, get_read_only_roots().meta_map());
        this_meta_map.base.base.eq(context_meta_map.base.base)
    }

    /// Gets |constructor_or_back_pointer| field value from the root map.
    /// The result might be null, JSFunction, FunctionTemplateInfo or a Tuple2
    /// for JSFunctions with non-instance prototypes.
    #[inline]
    pub unsafe fn get_constructor_raw(&self) -> TaggedObject {
        let mut maybe_constructor = self.constructor_or_back_pointer();
        // Follow any back pointers.
        // We don't expect maps from another native context in the transition tree,
        // so just compare object's map against current map's meta map.
        let meta_map = self.map();
        while Self::concurrent_is_heap_object_with_map(maybe_constructor, meta_map) {
            rt::dcheck!(is_map(maybe_constructor));
            // Sanity check - only contextful maps can transition.
            // DCHECK(IsNativeContext(meta_map->native_context_or_null()));
            maybe_constructor = cast::<Self, Object, _, Tagged<Self>>(maybe_constructor).constructor_or_back_pointer();
        }
        // If it was a map that'd mean that there are maps from different native
        // contexts in the transition tree.
        rt::dcheck!(!is_map(maybe_constructor));
        maybe_constructor
    }

    /// Gets constructor value from the root map.
    /// The result returned might be null, JSFunction or FunctionTemplateInfo.
    #[inline]
    pub unsafe fn get_constructor(&self) -> TaggedObject { self.get_constructor_raw() }

    #[inline]
    pub unsafe fn set_constructor(&self, constructor: TaggedObject, mode: WriteBarrierMode) {
        // Never overwrite a back pointer with a constructor.
        check!(!is_map(self.constructor_or_back_pointer()), c"!IsMap(constructor_or_back_pointer())");
        self.set_constructor_or_back_pointer(constructor, mode);
    }

    #[inline]
    pub unsafe fn copy_initial_map(isolate: Ptr<Isolate>, map: DirectHandle<Self>) -> Handle_2<Self> {
        Self::copy_initial_map_with_instance_size(
            isolate,
            map,
            map.instance_size(),
            map.get_in_object_properties(),
            map.unused_property_fields(),
        )
    }

    /// True if the object constructions countdown counter is a range
    /// [SLACK_TRACKING_COUNTER_END, SLACK_TRACKING_COUNTER_START].
    #[inline]
    pub unsafe fn is_inobject_slack_tracking_in_progress(&self) -> bool {
        self.construction_counter() != Self::NO_SLACK_TRACKING
    }

    /// Does the tracking step.
    #[inline]
    pub unsafe fn inobject_slack_tracking_step(&self, isolate: Ptr<Isolate>) {
        // Slack tracking should only be performed on an initial map.
        rt::dcheck!(is_undefined(self.get_back_pointer()));
        if !self.is_inobject_slack_tracking_in_progress() {
            return;
        }
        let counter = self.construction_counter();
        if counter == Self::SLACK_TRACKING_COUNTER_END {
            // The last decrement must happen under the map_updater_access mutex,
            // together with the instance size changes.
            MapUpdater::complete_inobject_slack_tracking(isolate, Tagged::from_ptr(self.p()));
        } else {
            self.set_construction_counter(counter.wrapping_sub(1));
        }
    }

    #[inline]
    pub unsafe fn slack_for_array_size(old_size: i32, size_limit: i32) -> i32 {
        let max_slack = size_limit.wrapping_sub(old_size);
        check_le!(0, max_slack, c"0 <= max_slack");
        if old_size < 4 {
            rt::dcheck!(1 <= max_slack);
            return 1;
        }
        max_slack.min(old_size / 4)
    }

    #[inline]
    pub unsafe fn instance_size_from_slack(&self, slack: i32) -> i32 {
        self.instance_size().wrapping_sub(slack.wrapping_mul(TAGGED_SIZE))
    }
}

#[inline]
pub unsafe fn extended_map_size_for_kind(kind: ExtendedMapKind) -> i32 {
    match kind {
        ExtendedMapKind::JSInterceptorMap => size_of::<JSInterceptorMap>() as i32,
    }
}

impl ExtendedMap {
    #[inline]
    pub unsafe fn relaxed_bit_field_ex(&self) -> BitsEx {
        AtomicBaseFalse::<BitsEx, __cxx_atomic_base_impl<BitsEx>>::load(&self.bit_field_ex, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_relaxed_bit_field_ex(&self, value: BitsEx) {
        AtomicBaseFalse::<BitsEx, __cxx_atomic_base_impl<BitsEx>>::store(
            &self.bit_field_ex,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn bit_field_ex(&self) -> BitsEx {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        self.relaxed_bit_field_ex()
    }

    #[inline]
    pub unsafe fn set_bit_field_ex(&self, value: BitsEx) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        self.set_relaxed_bit_field_ex(value);
    }

    #[inline]
    pub unsafe fn map_kind(&self) -> ExtendedMapKind { self.relaxed_bit_field_ex().map_kind() }

    #[inline]
    pub unsafe fn map_size_in_words(&self) -> u8 { self.relaxed_bit_field_ex().map_size_in_words() }

    #[inline]
    pub unsafe fn map_size(&self) -> i32 { (self.map_size_in_words() as i32) << TAGGED_SIZE_LOG2 }

    #[inline]
    pub unsafe fn set_map_kind_and_size(&self, kind: ExtendedMapKind, size_in_bytes: i32) {
        rt::dcheck!(is_aligned_i32_i32(size_in_bytes, TAGGED_SIZE));
        let size_in_words = size_in_bytes >> TAGGED_SIZE_LOG2;
        let _cmp = cmp_le_impl_lhs_i32(size_in_words as u32, MAX_UINT8);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(size_in_words) <= kMaxUInt8");
        self.set_relaxed_bit_field_ex(BitsEx::new().with_map_kind(kind).with_map_size_in_words(size_in_words as u8));
    }
}

impl NormalizedMapCache {
    #[inline]
    pub unsafe fn get_index(isolate: Ptr<Isolate>, map: Tagged<Map>, prototype: TaggedHeapObject) -> i32 {
        (map.hash(isolate, prototype) as u32 % Self::ENTRIES) as i32
    }
}

#[inline(always)]
pub unsafe fn is_normalized_map_cache(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_normalized_map_cache_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_normalized_map_cache_heap_object(obj: TaggedHeapObject) -> bool {
    if !is_weak_fixed_array_heap_object(obj) {
        return false;
    }
    if *Ptr::to(&mut cast::<WeakFixedArray, HeapObject, _, Tagged<WeakFixedArray>>(obj).ulength()).value_move()
        != NormalizedMapCache::ENTRIES
    {
        return false;
    }
    true
}

impl Map {
    /// Return the map of the root of object's prototype chain.
    pub unsafe fn get_prototype_chain_root_map(&self, isolate: Ptr<Isolate>) -> Tagged<Self> {
        if is_js_receiver_map(Tagged::from_ptr(self.p())) {
            return Tagged::from_ptr(self.p());
        }
        let constructor_function_index = self.get_constructor_function_index();
        if constructor_function_index != Self::NO_CONSTRUCTOR_FUNCTION_INDEX {
            let native_context = <Tagged<Context>>::from_tagged(isolate.context().native_context());
            let constructor_function = cast::<JSFunction, Object, _, Tagged<JSFunction>>(
                native_context.get_no_cell(constructor_function_index),
            );
            return constructor_function.initial_map();
        }
        ReadOnlyRoots::from_isolate(isolate).null_value().base.map()
    }

    pub unsafe fn get_constructor_function(
        map: Tagged<Self>,
        native_context: Tagged<Context>,
    ) -> optional_3<Tagged<JSFunction>> {
        if is_primitive_map(map) {
            let constructor_function_index = map.get_constructor_function_index();
            if constructor_function_index != Self::NO_CONSTRUCTOR_FUNCTION_INDEX {
                return optional_3::from_value(cast::<JSFunction, Object, _, Tagged<JSFunction>>(
                    native_context.get_no_cell(constructor_function_index),
                ));
            }
        }
        optional_3::new()
    }

    /// LINT.IfChange(get_visitor_id)
    pub unsafe fn get_visitor_id(map: Tagged<Self>) -> VisitorId {
        const { assert!(VisitorId::VisitorIdCount as i32 <= 256) };
        let instance_type = map.instance_type() as i32;
        if instance_type < instance_types::FIRST_NONSTRING_TYPE as i32 {
            match instance_type as u32 & STRING_REPRESENTATION_MASK {
                kSeqStringTag => {
                    if (instance_type as u32 & STRING_ENCODING_MASK) == kOneByteStringTag {
                        return VisitorId::VisitSeqOneByteString;
                    } else {
                        return VisitorId::VisitSeqTwoByteString;
                    }
                }
                kConsStringTag => {
                    if is_shortcut_candidate(instance_type) {
                        return VisitorId::VisitShortcutCandidate;
                    } else {
                        return VisitorId::VisitConsString;
                    }
                }
                kSlicedStringTag => return VisitorId::VisitSlicedString,
                kExternalStringTag => return VisitorId::VisitExternalString,
                kThinStringTag => return VisitorId::VisitThinString,
                _ => {}
            }
            unreachable!();
        }
        if is_js_api_object(map.instance_type()) {
            return VisitorId::VisitJSApiObject;
        }
        match instance_type as InstanceType {
            instance_types::FILLER_TYPE => return VisitorId::VisitFiller,
            instance_types::FREE_SPACE_TYPE => return VisitorId::VisitFreeSpace,
            instance_types::EMBEDDER_DATA_ARRAY_TYPE => return VisitorId::VisitEmbedderDataArray,
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE
            | instance_types::REGISTERED_SYMBOL_TABLE_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::ORDERED_HASH_MAP_TYPE
            | instance_types::ORDERED_HASH_SET_TYPE
            | instance_types::ORDERED_NAME_DICTIONARY_TYPE
            | instance_types::NAME_DICTIONARY_TYPE
            | instance_types::SIMPLE_NAME_DICTIONARY_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => return VisitorId::VisitFixedArray,
            instance_types::AWAIT_CONTEXT_TYPE
            | instance_types::BLOCK_CONTEXT_TYPE
            | instance_types::CATCH_CONTEXT_TYPE
            | instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
            | instance_types::EVAL_CONTEXT_TYPE
            | instance_types::FUNCTION_CONTEXT_TYPE
            | instance_types::MODULE_CONTEXT_TYPE
            | instance_types::SCRIPT_CONTEXT_TYPE
            | instance_types::WITH_CONTEXT_TYPE => return VisitorId::VisitContext,
            instance_types::NATIVE_CONTEXT_TYPE => return VisitorId::VisitNativeContext,
            instance_types::CONTEXT_CELL_TYPE => return VisitorId::VisitContextCell,
            instance_types::EPHEMERON_HASH_TABLE_TYPE => return VisitorId::VisitEphemeronHashTable,
            instance_types::PROPERTY_ARRAY_TYPE => return VisitorId::VisitPropertyArray,
            instance_types::SCOPE_INFO_TYPE => return VisitorId::VisitScopeInfo,
            instance_types::DESCRIPTOR_ARRAY_TYPE => return VisitorId::VisitDescriptorArray,
            instance_types::FEEDBACK_CELL_TYPE => return VisitorId::VisitFeedbackCell,
            instance_types::FEEDBACK_METADATA_TYPE => return VisitorId::VisitFeedbackMetadata,
            instance_types::FEEDBACK_VECTOR_TYPE => return VisitorId::VisitFeedbackVector,
            instance_types::ODDBALL_TYPE => return VisitorId::VisitOddball,
            instance_types::HOLE_TYPE => return VisitorId::VisitHole,
            instance_types::MAP_TYPE => return VisitorId::VisitMap,
            instance_types::CELL_TYPE => return VisitorId::VisitCell,
            instance_types::PROPERTY_CELL_TYPE => return VisitorId::VisitPropertyCell,
            instance_types::MEGA_DOM_HANDLER_TYPE => return VisitorId::VisitMegaDomHandler,
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
                return VisitorId::VisitOnHeapBasicBlockProfilerData;
            }
            instance_types::SORT_STATE_TYPE => return VisitorId::VisitSortState,
            instance_types::WASM_FAST_API_CALL_DATA_TYPE => return VisitorId::VisitWasmFastApiCallData,
            instance_types::WASM_STRING_VIEW_ITER_TYPE => return VisitorId::VisitWasmStringViewIter,
            instance_types::TURBOFAN_BITSET_TYPE_TYPE => return VisitorId::VisitTurbofanBitsetType,
            instance_types::TURBOFAN_UNION_TYPE_TYPE => return VisitorId::VisitTurbofanUnionType,
            instance_types::TURBOFAN_RANGE_TYPE_TYPE => return VisitorId::VisitTurbofanRangeType,
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => return VisitorId::VisitTurbofanHeapConstantType,
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
                return VisitorId::VisitTurbofanOtherNumberConstantType;
            }
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => return VisitorId::VisitTurboshaftWord32RangeType,
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => return VisitorId::VisitTurboshaftWord32SetType,
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => return VisitorId::VisitTurboshaftWord64RangeType,
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => return VisitorId::VisitTurboshaftWord64SetType,
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => return VisitorId::VisitTurboshaftFloat64RangeType,
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => return VisitorId::VisitTurboshaftFloat64SetType,
            instance_types::TRANSITION_ARRAY_TYPE => return VisitorId::VisitTransitionArray,
            instance_types::JS_WEAK_MAP_TYPE | instance_types::JS_WEAK_SET_TYPE => {
                return VisitorId::VisitJSWeakCollection;
            }
            instance_types::ACCESSOR_INFO_TYPE => return VisitorId::VisitAccessorInfo,
            instance_types::INTERCEPTOR_INFO_TYPE => return VisitorId::VisitInterceptorInfo,
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE => return VisitorId::VisitFunctionTemplateInfo,
            instance_types::OBJECT_TEMPLATE_INFO_TYPE | instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => {
                return VisitorId::VisitStruct;
            }
            instance_types::SYMBOL_TYPE => return VisitorId::VisitSymbol,
            instance_types::JS_ARRAY_BUFFER_TYPE => return VisitorId::VisitJSArrayBuffer,
            instance_types::JS_DATA_VIEW_TYPE | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
                return VisitorId::VisitJSDataViewOrRabGsabDataView;
            }
            instance_types::JS_EXTERNAL_OBJECT_TYPE => return VisitorId::VisitJSExternalObject,
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
            | instance_types::JS_FUNCTION_TYPE
            | instance_types::JS_CLASS_CONSTRUCTOR_TYPE
            | instance_types::JS_PROMISE_CONSTRUCTOR_TYPE
            | instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE
            | instance_types::JS_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return VisitorId::VisitJSFunction,
            instance_types::JS_TYPED_ARRAY_TYPE => return VisitorId::VisitJSTypedArray,
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => return VisitorId::VisitJSTypedArray,
            instance_types::DOUBLE_STRING_CACHE_TYPE => return VisitorId::VisitDoubleStringCache,
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => return VisitorId::VisitSmallOrderedHashMap,
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => return VisitorId::VisitSmallOrderedHashSet,
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => return VisitorId::VisitSmallOrderedNameDictionary,
            instance_types::SWISS_NAME_DICTIONARY_TYPE => return VisitorId::VisitSwissNameDictionary,
            instance_types::SHARED_FUNCTION_INFO_TYPE => return VisitorId::VisitSharedFunctionInfo,
            instance_types::PREPARSE_DATA_TYPE => return VisitorId::VisitPreparseData,
            instance_types::COVERAGE_INFO_TYPE => return VisitorId::VisitCoverageInfo,
            // Objects that may have embedder fields but otherwise are just a regular
            // JSObject.
            instance_types::JS_PROMISE_TYPE => {
                let has_raw_data_fields = JSObject::get_embedder_field_count_with_map(map) > 0;
                return if has_raw_data_fields { VisitorId::VisitJSObject } else { VisitorId::VisitJSObjectFast };
            }
            // Objects that are guaranteed to not have any embedder fields and just
            // behave like regular JSObject.
            instance_types::JS_ARGUMENTS_OBJECT_TYPE
            | instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_ARRAY_ITERATOR_TYPE
            | instance_types::JS_ARRAY_TYPE
            | instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE
            | instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE
            | instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE
            | instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
            | instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE
            | instance_types::JS_DISPOSABLE_STACK_BASE_TYPE
            | instance_types::JS_ERROR_TYPE
            | instance_types::JS_GENERATOR_OBJECT_TYPE
            | instance_types::JS_ITERATOR_FILTER_HELPER_TYPE
            | instance_types::JS_ITERATOR_MAP_HELPER_TYPE
            | instance_types::JS_ITERATOR_TAKE_HELPER_TYPE
            | instance_types::JS_ITERATOR_DROP_HELPER_TYPE
            | instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE
            | instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE
            | instance_types::JS_ITERATOR_ZIP_HELPER_TYPE
            | instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE
            | instance_types::JS_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_MAP_KEY_ITERATOR_TYPE
            | instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_MAP_TYPE
            | instance_types::JS_MAP_VALUE_ITERATOR_TYPE
            | instance_types::JS_MESSAGE_OBJECT_TYPE
            | instance_types::JS_MODULE_NAMESPACE_TYPE
            | instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
            | instance_types::JS_OBJECT_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_TYPE
            | instance_types::JS_PRIMITIVE_WRAPPER_TYPE
            | instance_types::JS_PROMISE_PROTOTYPE_TYPE
            | instance_types::JS_REG_EXP_PROTOTYPE_TYPE
            | instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE
            | instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_SET_PROTOTYPE_TYPE
            | instance_types::JS_SET_TYPE
            | instance_types::JS_SET_VALUE_ITERATOR_TYPE
            | instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE
            | instance_types::JS_SHADOW_REALM_TYPE
            | instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_STRING_ITERATOR_TYPE
            | instance_types::JS_TEMPORAL_DURATION_TYPE
            | instance_types::JS_TEMPORAL_INSTANT_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE
            | instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE
            | instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE
            | instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE
            | instance_types::JS_RAW_JSON_TYPE
            | instance_types::JS_V8_BREAK_ITERATOR_TYPE
            | instance_types::JS_COLLATOR_TYPE
            | instance_types::JS_DATE_TIME_FORMAT_TYPE
            | instance_types::JS_DISPLAY_NAMES_TYPE
            | instance_types::JS_DURATION_FORMAT_TYPE
            | instance_types::JS_LIST_FORMAT_TYPE
            | instance_types::JS_LOCALE_TYPE
            | instance_types::JS_NUMBER_FORMAT_TYPE
            | instance_types::JS_PLURAL_RULES_TYPE
            | instance_types::JS_RELATIVE_TIME_FORMAT_TYPE
            | instance_types::JS_SEGMENT_ITERATOR_TYPE
            | instance_types::JS_SEGMENTER_TYPE
            | instance_types::JS_SEGMENTS_TYPE
            | instance_types::WASM_EXCEPTION_PACKAGE_TYPE
            | instance_types::WASM_MODULE_OBJECT_TYPE
            | instance_types::WASM_VALUE_OBJECT_TYPE
            | instance_types::JS_BOUND_FUNCTION_TYPE
            | instance_types::JS_WRAPPED_FUNCTION_TYPE => {
                check_eq!(
                    0,
                    JSObject::get_embedder_field_count_with_map(map),
                    c"0 == JSObject::GetEmbedderFieldCount(map)"
                );
                return VisitorId::VisitJSObjectFast;
            }
            instance_types::JS_REG_EXP_TYPE => return VisitorId::VisitJSRegExp,
            // Objects that are used as API wrapper objects and can have embedder
            // fields. Note that there's more of these kinds (e.g. JS_ARRAY_BUFFER_TYPE)
            // but they have their own visitor id for other reasons
            instance_types::JS_GLOBAL_PROXY_TYPE => return VisitorId::VisitJSGlobalProxy,
            instance_types::JS_API_OBJECT_TYPE
            | instance_types::JS_GLOBAL_OBJECT_TYPE
            | instance_types::JS_SPECIAL_API_OBJECT_TYPE => return VisitorId::VisitJSApiObject,
            instance_types::CPP_GCMANAGED_BASE_TYPE => return VisitorId::VisitCppGCManagedBase,
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => return VisitorId::VisitCppHeapExternalObject,
            instance_types::JS_DATE_TYPE => return VisitorId::VisitJSDate,
            instance_types::JS_WEAK_REF_TYPE => return VisitorId::VisitJSWeakRef,
            instance_types::JS_PROXY_TYPE => return VisitorId::VisitJSProxy,
            instance_types::WEAK_CELL_TYPE => return VisitorId::VisitWeakCell,
            instance_types::JS_FINALIZATION_REGISTRY_TYPE => return VisitorId::VisitJSFinalizationRegistry,
            instance_types::HEAP_NUMBER_TYPE => return VisitorId::VisitHeapNumber,
            instance_types::HASH_SEED_WRAPPER_TYPE => return VisitorId::VisitHashSeedWrapper,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => return VisitorId::VisitUninitializedHeapNumber,
            instance_types::FOREIGN_TYPE => return VisitorId::VisitForeign,
            instance_types::BIGINT_TYPE => return VisitorId::VisitBigInt,
            instance_types::ALLOCATION_SITE_TYPE => return VisitorId::VisitAllocationSite,
            // Here we list all structs explicitly on purpose. This forces new structs
            // to choose a VisitorId explicitly.
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE
            | instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE
            | instance_types::CALLABLE_TASK_TYPE
            | instance_types::CALLBACK_TASK_TYPE
            | instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE
            | instance_types::ASYNC_RESUME_TASK_TYPE
            | instance_types::ACCESS_CHECK_INFO_TYPE
            | instance_types::ACCESSOR_PAIR_TYPE
            | instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE
            | instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::ASYNC_GENERATOR_REQUEST_TYPE
            | instance_types::BREAK_POINT_TYPE
            | instance_types::BREAK_POINT_INFO_TYPE
            | instance_types::CLASS_BOILERPLATE_TYPE
            | instance_types::CLASS_POSITIONS_TYPE
            | instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE
            | instance_types::ENUM_CACHE_TYPE
            | instance_types::ERROR_STACK_DATA_TYPE
            | instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE
            | instance_types::MODULE_REQUEST_TYPE
            | instance_types::PROMISE_CAPABILITY_TYPE
            | instance_types::PROMISE_REACTION_TYPE
            | instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE
            | instance_types::SCRIPT_TYPE
            | instance_types::SCRIPT_OR_MODULE_TYPE
            | instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE
            | instance_types::STACK_FRAME_INFO_TYPE
            | instance_types::STACK_TRACE_INFO_TYPE
            | instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE
            | instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE
            | instance_types::TUPLE2_TYPE
            | instance_types::WASM_EXCEPTION_TAG_TYPE => return VisitorId::VisitStruct,
            instance_types::PROTOTYPE_INFO_TYPE => return VisitorId::VisitPrototypeInfo,
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => return VisitorId::VisitPrototypeSharedClosureInfo,
            instance_types::CALL_SITE_INFO_TYPE => return VisitorId::VisitCallSiteInfo,
            instance_types::BYTECODE_WRAPPER_TYPE => return VisitorId::VisitBytecodeWrapper,
            instance_types::CODE_WRAPPER_TYPE => return VisitorId::VisitCodeWrapper,
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                return VisitorId::VisitRegExpBoilerplateDescription;
            }
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => return VisitorId::VisitRegExpDataWrapper,
            instance_types::LOAD_HANDLER_TYPE | instance_types::STORE_HANDLER_TYPE => {
                return VisitorId::VisitDataHandler;
            }
            instance_types::SOURCE_TEXT_MODULE_TYPE => return VisitorId::VisitSourceTextModule,
            instance_types::SYNTHETIC_MODULE_TYPE => return VisitorId::VisitSyntheticModule,
            instance_types::WASM_ARRAY_TYPE => return VisitorId::VisitWasmArray,
            instance_types::WASM_CUSTOM_MAP_TYPE => return VisitorId::VisitWasmCustomMap,
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => return VisitorId::VisitJSObject,
            instance_types::WASM_FUNC_REF_TYPE => return VisitorId::VisitWasmFuncRef,
            instance_types::WASM_GLOBAL_OBJECT_TYPE => return VisitorId::VisitWasmGlobalObject,
            instance_types::WASM_INSTANCE_OBJECT_TYPE => return VisitorId::VisitWasmInstanceObject,
            instance_types::WASM_MEMORY_OBJECT_TYPE => return VisitorId::VisitWasmMemoryObject,
            instance_types::WASM_NULL_TYPE => return VisitorId::VisitWasmNull,
            instance_types::WASM_RESUME_DATA_TYPE => return VisitorId::VisitWasmResumeData,
            instance_types::WASM_STRUCT_TYPE => return VisitorId::VisitWasmStruct,
            instance_types::WASM_CONTINUATION_OBJECT_TYPE => return VisitorId::VisitWasmContinuationObject,
            instance_types::WASM_STACK_OBJECT_TYPE => return VisitorId::VisitWasmStackObject,
            instance_types::WASM_SUSPENDING_OBJECT_TYPE => return VisitorId::VisitWasmSuspendingObject,
            instance_types::WASM_TABLE_OBJECT_TYPE => return VisitorId::VisitWasmTableObject,
            instance_types::WASM_TAG_OBJECT_TYPE => return VisitorId::VisitWasmTagObject,
            instance_types::WASM_TYPE_INFO_TYPE => return VisitorId::VisitWasmTypeInfo,
            instance_types::ARRAY_LIST_TYPE => return VisitorId::VisitArrayList,
            instance_types::BYTE_ARRAY_TYPE => return VisitorId::VisitByteArray,
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => return VisitorId::VisitClosureFeedbackCellArray,
            instance_types::FIXED_ARRAY_TYPE => return VisitorId::VisitFixedArray,
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => return VisitorId::VisitFixedDoubleArray,
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => return VisitorId::VisitObjectBoilerplateDescription,
            instance_types::REG_EXP_MATCH_INFO_TYPE => return VisitorId::VisitRegExpMatchInfo,
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE => return VisitorId::VisitScriptContextTable,
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => return VisitorId::VisitSloppyArgumentsElements,
            instance_types::WEAK_ARRAY_LIST_TYPE => return VisitorId::VisitWeakArrayList,
            instance_types::WEAK_FIXED_ARRAY_TYPE => return VisitorId::VisitWeakFixedArray,
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => return VisitorId::VisitWeakHomomorphicFixedArray,
            instance_types::BYTECODE_ARRAY_TYPE => return VisitorId::VisitBytecodeArray,
            instance_types::CODE_TYPE => return VisitorId::VisitCode,
            instance_types::DEBUG_INFO_TYPE => return VisitorId::VisitDebugInfo,
            instance_types::INSTRUCTION_STREAM_TYPE => return VisitorId::VisitInstructionStream,
            instance_types::INTERPRETER_DATA_TYPE => return VisitorId::VisitInterpreterData,
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
                return VisitorId::VisitUncompiledDataWithPreparseData;
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
                return VisitorId::VisitUncompiledDataWithoutPreparseData;
            }
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
                return VisitorId::VisitUncompiledDataWithPreparseDataAndJob;
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
                return VisitorId::VisitUncompiledDataWithoutPreparseDataWithJob;
            }
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => return VisitorId::VisitSharedFunctionInfoWrapper,
            instance_types::PROTECTED_FIXED_ARRAY_TYPE => return VisitorId::VisitProtectedFixedArray,
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => return VisitorId::VisitProtectedWeakFixedArray,
            instance_types::TRUSTED_BYTE_ARRAY_TYPE => return VisitorId::VisitTrustedByteArray,
            instance_types::TRUSTED_FIXED_ARRAY_TYPE => return VisitorId::VisitTrustedFixedArray,
            instance_types::TRUSTED_FOREIGN_TYPE => return VisitorId::VisitTrustedForeign,
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => return VisitorId::VisitTrustedWeakFixedArray,
            instance_types::ATOM_REG_EXP_DATA_TYPE => return VisitorId::VisitAtomRegExpData,
            instance_types::IR_REG_EXP_DATA_TYPE => return VisitorId::VisitIrRegExpData,
            instance_types::REG_EXP_DATA_TYPE => return VisitorId::VisitRegExpData,
            instance_types::WASM_IMPORT_DATA_TYPE => return VisitorId::VisitWasmImportData,
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => return VisitorId::VisitWasmCapiFunctionData,
            instance_types::WASM_DISPATCH_TABLE_TYPE => return VisitorId::VisitWasmDispatchTable,
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => return VisitorId::VisitWasmDispatchTableForImports,
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => return VisitorId::VisitWasmExportedFunctionData,
            instance_types::WASM_INTERNAL_FUNCTION_TYPE => return VisitorId::VisitWasmInternalFunction,
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => return VisitorId::VisitWasmTrustedInstanceData,
            instance_types::WASM_SUSPENDER_OBJECT_TYPE => return VisitorId::VisitWasmSuspenderObject,
            _ => {}
        }
        rt::object!(string, name = objects::to_string(map.instance_type()));
        v8_fatal(c"Instance type %s (code %d) not mapped to VisitorId.".p(), rt::va!(name.c_str(), instance_type))
    }

    // LINT.ThenChange()

    pub unsafe fn wrap_field_type(type_: DirectHandle<FieldType>) -> MaybeObjectDirectHandle {
        if is_class(type_.deref_field_type()) {
            return MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_map(
                FieldType::as_class_direct_handle(type_),
            ));
        }
        MaybeObjectDirectHandle::with_object(DirectHandle::<Object, Handle<Object>>::from_direct_handle_field_type(
            type_,
        ))
    }

    pub unsafe fn unwrap_field_type(
        wrapped_type: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> Tagged<FieldType, TaggedObject> {
        rt::dcheck!(!wrapped_type.base.is_cleared_weak());
        let mut heap_object = TaggedHeapObject::new();
        if wrapped_type.get_heap_object_if_weak_weak(heap_object.p()) {
            return cast::<FieldType, HeapObject, _, _>(heap_object);
        }
        cast::<FieldType, MaybeObject, _, _>(wrapped_type)
    }

    pub unsafe fn copy_with_field(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        name: DirectHandle<Name>,
        mut type_: DirectHandle<FieldType>,
        attributes: PropertyAttributes,
        mut constness: PropertyConstness,
        mut representation: Representation,
        flag: TransitionFlag,
    ) -> MaybeHandle<Self> {
        // DCHECK(map->instance_descriptors() ->search(*name, map->number_of_own_descriptors()) .is_not_found());
        // Ensure the descriptor array does not get too big.
        if map.number_of_own_descriptors() >= MAX_NUMBER_OF_DESCRIPTORS {
            return MaybeHandle::new();
        }
        // Compute the new offset for new field.
        let offset = map.next_free_field_storage_location();
        if map.instance_type() == instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE {
            constness = PropertyConstness::Mutable;
            representation = Representation::tagged();
            type_ = FieldType::any_with_isolate(isolate);
        } else {
            Self::generalize_if_can_have_transitionable_fast_elements_kind(
                isolate,
                map.instance_type(),
                representation.p(),
                type_.p(),
            );
        }
        let wrapped_type = Self::wrap_field_type(type_);
        let mut d = Descriptor::data_field(name, offset, attributes, constness, representation, wrapped_type.p());
        MaybeHandle::from_handle(Self::copy_add_descriptor(isolate, map, d.p(), flag))
    }

    pub unsafe fn copy_with_constant(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        name: DirectHandle<Name>,
        constant: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
        flag: TransitionFlag,
    ) -> MaybeHandle<Self> {
        // Ensure the descriptor array does not get too big.
        if map.number_of_own_descriptors() >= MAX_NUMBER_OF_DESCRIPTORS {
            return MaybeHandle::new();
        }
        let representation = Object::optimal_representation(constant.deref_object());
        let type_ = Object::optimal_type(constant.deref_object(), isolate, representation);
        Self::copy_with_field(isolate, map, name, type_, attributes, PropertyConstness::Const, representation, flag)
    }

    /// TODO(ishell): candidate with JSObject::migrate_to_map().
    pub unsafe fn instances_need_rewriting(&self, target: Tagged<Self>, cmode: ConcurrencyMode) -> bool {
        let target_number_of_fields = target.number_of_fields(cmode);
        let target_inobject = target.get_in_object_properties();
        let target_unused = target.unused_property_fields();
        let mut old_number_of_fields: i32 = 0;
        self.instances_need_rewriting_i32(
            target,
            target_number_of_fields,
            target_inobject,
            target_unused,
            old_number_of_fields.p(),
            cmode,
        )
    }

    pub unsafe fn instances_need_rewriting_i32(
        &self,
        target: Tagged<Self>,
        target_number_of_fields: i32,
        target_inobject: i32,
        target_unused: i32,
        old_number_of_fields: Ptr<i32>,
        cmode: ConcurrencyMode,
    ) -> bool {
        // If fields were added (or removed), rewrite the instance.
        *old_number_of_fields.m() = self.number_of_fields(cmode);
        rt::dcheck!(target_number_of_fields >= *old_number_of_fields);
        if target_number_of_fields != *old_number_of_fields {
            return true;
        }
        // If smi descriptors were replaced by double descriptors, rewrite.
        let old_desc: Tagged<DescriptorArray> = if is_concurrent(cmode) {
            self.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD)
        } else {
            self.instance_descriptors()
        };
        let new_desc: Tagged<DescriptorArray> = if is_concurrent(cmode) {
            target.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD)
        } else {
            target.instance_descriptors()
        };
        let range = self.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if new_desc.get_details(i).representation().is_double()
                != old_desc.get_details(i).representation().is_double()
            {
                return true;
            }
            begin.inc();
        }
        // If no fields were added, and no inobject properties were removed, setting
        // the map is sufficient.
        if target_inobject == self.get_in_object_properties() {
            return false;
        }
        // In-object slack tracking may have reduced the object size of the new map.
        // In that case, succeed if all existing fields were inobject, and they still
        // fit within the new inobject size.
        rt::dcheck!(target_inobject < self.get_in_object_properties());
        if target_number_of_fields <= target_inobject {
            rt::dcheck!(target_number_of_fields.wrapping_add(target_unused) == target_inobject);
            return false;
        }
        // Otherwise, properties will need to be moved to the backing store.
        true
    }

    pub unsafe fn number_of_fields(&self, cmode: ConcurrencyMode) -> i32 {
        let descriptors: Tagged<DescriptorArray> = if is_concurrent(cmode) {
            self.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD)
        } else {
            self.instance_descriptors()
        };
        let mut result: i32 = 0;
        let range = self.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if matches!(descriptors.get_details(i).location(), PropertyLocation::Field) {
                result = result.wrapping_add(1);
            }
            begin.inc();
        }
        result
    }

    pub unsafe fn get_field_counts(&self) -> FieldCounts {
        let descriptors = self.instance_descriptors();
        let mut mutable_count: i32 = 0;
        let mut const_count: i32 = 0;
        let range = self.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let details = descriptors.get_details(i);
            if matches!(details.location(), PropertyLocation::Field) {
                match details.constness() {
                    PropertyConstness::Mutable => {
                        mutable_count = mutable_count.wrapping_add(1);
                    }
                    PropertyConstness::Const => {
                        const_count = const_count.wrapping_add(1);
                    }
                }
            }
            begin.inc();
        }
        FieldCounts::new(mutable_count, const_count)
    }

    pub unsafe fn deprecate_transition_tree(&self, isolate: Ptr<Isolate>) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        rt::dcheck!(self.can_be_deprecated());
        self.deprecate_transition_tree_impl(isolate);
    }

    pub unsafe fn deprecate_transition_tree_impl(&self, isolate: Ptr<Isolate>) {
        if self.is_deprecated() {
            return;
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let transitions = TransitionsAccessor::new(isolate, Tagged::from_ptr(self.p()), false);
        transitions.for_each_transition_ptrrtcvoid(
            no_gc.p(),
            move |map: Tagged<Self>| {
                map.deprecate_transition_tree_impl(isolate);
            },
            Ptr::null(),
        );
        rt::dcheck!(!is_function_template_info(self.constructor_or_back_pointer()));
        self.set_is_deprecated(true);
        if V8_FLAGS.log_maps.to_value() {
            if V8_FLAGS.log.to_value() {
                isolate.v8_file_logger().map_event_disallow_garbage_collection(
                    no_gc.p(),
                    c"Deprecate".p(),
                    Tagged::from_ptr(self.p()),
                    <Tagged<Self>>::new(),
                    Ptr::null(),
                    TaggedHeapObject::new(),
                );
            }
        }
        DependentCode::deoptimize_dependency_groups_tagged_map(
            isolate,
            Tagged::from_ptr(self.p()),
            Flags::from_flag(DependentCode::TRANSITION_GROUP),
        );
        self.notify_leaf_map_layout_change(isolate);
    }

    /// Installs |new_descriptors| over the current instance_descriptors to ensure
    /// proper sharing of descriptor arrays.
    pub unsafe fn replace_descriptors(&self, isolate: Ptr<Isolate>, new_descriptors: Tagged<DescriptorArray>) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // Don't overwrite the empty descriptor array, initial map's descriptors, or
        // special transition map's descriptors (such as an elements kind transition
        // or integrity level transition).
        let nof = self.number_of_own_descriptors();
        let back_pointer = TaggedObject::from_tagged_impl(self.get_back_pointer().base);
        if nof == 0
            || is_undefined_object(back_pointer)
            || cast::<Self, Object, _, Tagged<Self>>(back_pointer).number_of_own_descriptors() == nof
        {
            return;
        }
        let to_replace = self.instance_descriptors();
        // Replace descriptors by new_descriptors in all maps that share it. The old
        // descriptors will not be trimmed in the mark-compactor, we need to mark
        // all its elements.
        let mut current = Tagged::from_ptr(self.p());
        while current.instance_descriptors().base.base.eq(to_replace.base.base) {
            let mut next = <Tagged<Self>>::new();
            if !current.try_get_back_pointer(next.p()) {
                // Stop overwriting at initial map.
                break;
            }
            current.set_enum_length(INVALID_ENUM_CACHE_SENTINEL);
            current.update_descriptors(new_descriptors, current.number_of_own_descriptors());
            current = next;
        }
        self.set_owns_descriptors(false);
    }

    pub unsafe fn find_root_map(&self) -> Tagged<Self> {
        let mut result = Tagged::from_ptr(self.p());
        loop {
            let mut parent = <Tagged<Self>>::new();
            if !result.try_get_back_pointer(parent.p()) {
                return result;
            }
            result = parent;
        }
    }

    pub unsafe fn find_field_owner(&self, descriptor: InternalIndex) -> Tagged<Self> {
        // DCHECK_EQ(PropertyLocation::kField, instance_descriptors(ACQUIRE_LOAD)->get_details(descriptor).location());
        let mut result = Tagged::from_ptr(self.p());
        loop {
            let mut parent = <Tagged<Self>>::new();
            if !result.try_get_back_pointer(parent.p()) {
                break;
            }
            if parent.number_of_own_descriptors() <= descriptor.as_int() {
                break;
            }
            result = parent;
        }
        result
    }
}

pub unsafe fn search_migration_target(isolate: Ptr<Isolate>, old_map: Tagged<Map>) -> Tagged<Map> {
    let mut target = old_map;
    loop {
        target = Ptr::to(&mut TransitionsAccessor::new(isolate, target, false)).get_migration_target();
        if !(!target.base.is_null() && target.is_deprecated()) {
            break;
        }
    }
    if target.base.is_null() {
        return Tagged::new();
    }
    target
}

impl Map {
    pub unsafe fn try_update(isolate: Ptr<Isolate>, old_map: Handle_2<Self>) -> MaybeHandle<Self> {
        rt::object!(no_deoptimization = DisallowDeoptimization::construct_with_isolate(isolate));
        if !old_map.is_deprecated() {
            return MaybeHandle::from_handle(old_map);
        }
        if FlagValues::FAST_MAP_UPDATE.to_value() {
            let target_map = search_migration_target(isolate, old_map.deref());
            if !target_map.base.is_null() {
                return MaybeHandle::from_handle(handle::<_, Handle_2<Self>>(target_map, isolate));
            }
        }
        let new_map = MapUpdater::try_update_no_lock(isolate, old_map.deref(), ConcurrencyMode::Synchronous);
        if !new_map.base.base.base.base.base.has_value() {
            return MaybeHandle::new();
        }
        if FlagValues::FAST_MAP_UPDATE.to_value() {
            TransitionsAccessor::set_migration_target(
                isolate,
                DirectHandle::from_handle(old_map),
                *new_map.deref_mut_2(),
            );
        }
        MaybeHandle::from_handle(handle::<_, Handle_2<Self>>(*new_map.deref_mut_2(), isolate))
    }

    /// Tries to replay property transitions starting from this (root) map using
    /// the descriptor array of the |map|. The |root_map| is expected to have
    /// proper elements kind and therefore elements kinds transitions are not
    /// taken by this function. Returns |nullptr| if matching transition map is
    /// not found.
    pub unsafe fn try_replay_property_transitions(
        &self,
        isolate: Ptr<Isolate>,
        old_map: Tagged<Self>,
        cmode: ConcurrencyMode,
    ) -> Tagged<Self> {
        let root_nof = self.number_of_own_descriptors();
        let old_nof = old_map.number_of_own_descriptors();
        // TODO(jgruber,chromium:1239009): The main thread should use non-atomic
        // reads, but this currently leads to odd behavior (see the linked bug).
        // Investigate and fix this properly. Also below and in called functions.
        let old_descriptors = old_map.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD);
        let mut new_map = Tagged::from_ptr(self.p());
        let range = InternalIndexRange::with_max(root_nof as usize, old_nof as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let old_details = old_descriptors.get_details(i);
            let transition = Ptr::to(&mut TransitionsAccessor::new(isolate, new_map, is_concurrent(cmode)))
                .search_transition(old_descriptors.get_key(i), old_details.kind(), old_details.attributes());
            if transition.base.is_null() {
                return Tagged::new();
            }
            new_map = transition;
            let new_descriptors = new_map.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD);
            let new_details = new_descriptors.get_details(i);
            rt::dcheck!(old_details.kind() == new_details.kind());
            rt::dcheck!(old_details.attributes() == new_details.attributes());
            if !is_generalizable_to_property_constness(old_details.constness(), new_details.constness()) {
                return Tagged::new();
            }
            rt::dcheck!(is_generalizable_to(old_details.location(), new_details.location()));
            if !old_details.representation().fits_into(new_details.representation()) {
                return Tagged::new();
            }
            if matches!(new_details.location(), PropertyLocation::Field) {
                if matches!(new_details.kind(), PropertyKind::Data) {
                    let new_type = new_descriptors.get_field_type(i);
                    rt::dcheck!(matches!(old_details.kind(), PropertyKind::Data));
                    rt::dcheck!(matches!(old_details.location(), PropertyLocation::Field));
                    let old_type = old_descriptors.get_field_type(i);
                    if !FieldType::now_is(old_type, new_type) {
                        return Tagged::new();
                    }
                } else {
                    rt::dcheck!(matches!(new_details.kind(), PropertyKind::Accessor));
                    unreachable!();
                }
            } else if matches!(old_details.location(), PropertyLocation::Field)
                || old_descriptors.get_strong_value(i).ne(new_descriptors.get_strong_value(i).base)
            {
                return Tagged::new();
            }
            begin.inc();
        }
        if new_map.number_of_own_descriptors() != old_nof {
            return Tagged::new();
        }
        new_map
    }

    pub unsafe fn update(isolate: Ptr<Isolate>, map: DirectHandle<Self>) -> DirectHandle<Self> {
        if !map.is_deprecated() {
            return map;
        }
        if FlagValues::FAST_MAP_UPDATE.to_value() {
            let target_map = search_migration_target(isolate, map.deref());
            if !target_map.base.is_null() {
                return <DirectHandle<Self>>::with_object(target_map, isolate);
            }
        }
        rt::local!(t = MapUpdater::construct(isolate, map));
        DirectHandle::from_handle(t.update())
    }

    pub unsafe fn ensure_descriptor_slack(isolate: Ptr<Isolate>, map: DirectHandle<Self>, slack: i32) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // Only supports adding slack to owned descriptors.
        check!(map.owns_descriptors(), c"map->owns_descriptors()");
        let descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
        let old_size = map.number_of_own_descriptors();
        if slack <= descriptors.number_of_slack_descriptors() as i32 {
            return;
        }
        // Since this map owns the descriptor array and we are going to replace the
        // old descriptor array with a new one, we can reuse the previous lookup
        // table and remove it from the old descriptor array.
        let new_descriptors =
            DescriptorArray::copy_up_to(isolate, descriptors, old_size, slack, /* replace_source= */ true);
        if old_size == 0 {
            map.update_descriptors(new_descriptors.deref(), map.number_of_own_descriptors());
            return;
        }
        // If the source descriptors had an enum cache we copy it. This ensures
        // that the maps to which we push the new descriptor array back can rely
        // on a cache always being available once it is set. If the map has more
        // enumerated descriptors than available in the original cache, the cache
        // will be lazily replaced by the extended cache when needed.
        new_descriptors.copy_enum_cache_from(descriptors.deref());
        // Update the descriptors from {map} (inclusive) until the initial map
        // (exclusive). In the case that {map} is the initial map, update it.
        map.update_descriptors(new_descriptors.deref(), map.number_of_own_descriptors());
        let next = TaggedObject::from_tagged_impl(map.get_back_pointer().base);
        if is_undefined_object(next) {
            return;
        }
        let mut current = cast::<Self, Object, _, Tagged<Self>>(next);
        while current.instance_descriptors().base.base.eq(descriptors.deref().base.base) {
            next.assign(current.get_back_pointer().base);
            // Initial maps and special transition maps never share their descriptors
            // with child property transitions, so {current} must be a property
            // transition map and cannot be an initial map or a special transition map.
            check!(!is_undefined_object(next), c"!IsUndefined(next)");
            // DCHECK_NE(Cast<Map>(next)->number_of_own_descriptors(), current->number_of_own_descriptors());
            current.update_descriptors(new_descriptors.deref(), current.number_of_own_descriptors());
            current = cast::<Self, Object, _, Tagged<Self>>(next);
        }
    }

    /// Returns the map to be used for instances when the given {prototype} is
    /// passed to an Object.create call. Might transition the given {prototype}.
    pub unsafe fn get_object_create_map(
        isolate: Ptr<Isolate>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) -> DirectHandle<Self> {
        let mut map =
            <DirectHandle<Self>>::with_object(isolate.native_context().object_function().initial_map(), isolate);
        if map.prototype().base.base.eq(prototype.deref_2().base.base) {
            return map;
        }
        if is_null(prototype.deref_2().base) {
            return DirectHandle::from_handle(isolate.slow_object_with_null_prototype_map());
        }
        if is_js_object_that_can_be_tracked_as_prototype_heap_object(prototype.deref_2().base) {
            let js_prototype = cast::<JSObject, JSPrototype, _, DirectHandle<JSObject>>(prototype);
            if !js_prototype.map().is_prototype_map() {
                JSObject::optimize_as_prototype(js_prototype, true);
            }
            if js_prototype.map().belongs_to_same_native_context_as(isolate.context()) {
                let info = Self::get_or_create_prototype_info(
                    DirectHandle::from_direct_handle_js_object(js_prototype),
                    isolate,
                );
                // TODO(verwaest): Use inobject slack tracking for this map.
                let mut map_obj = TaggedHeapObject::new();
                if info.object_create_map(isolate.context()).get_heap_object_if_weak_weak(map_obj.p()) {
                    map = direct_handle_tagged::<Self, _, Handle_2<Self>>(
                        cast::<Self, HeapObject, _, Tagged<Self>>(map_obj),
                        isolate,
                    );
                } else {
                    map = <DirectHandle<Self>>::from_handle(Self::copy_initial_map(isolate, map));
                    Self::set_prototype_isolate(isolate, map, prototype, true);
                    PrototypeInfo::set_object_create_map(info, map, isolate);
                }
                return map;
            }
        }
        DirectHandle::from_handle(Self::transition_root_map_to_prototype_for_new_object(isolate, map, prototype))
    }

    /// Returns the map to be used for instances when the given {prototype} is
    /// passed to Reflect.construct or proxy constructors.
    pub unsafe fn get_derived_map(
        isolate: Ptr<Isolate>,
        from: DirectHandle<Self>,
        prototype: DirectHandle<JSReceiver>,
    ) -> Handle_2<Self> {
        // DCHECK(IsUndefined(from->get_back_pointer()));
        if is_js_object_that_can_be_tracked_as_prototype_heap_object(prototype.deref().base) {
            let js_prototype = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(prototype);
            if !js_prototype.map().is_prototype_map() {
                JSObject::optimize_as_prototype(js_prototype, true);
            }
            let info =
                Self::get_or_create_prototype_info(DirectHandle::from_direct_handle_js_object(js_prototype), isolate);
            let mut map_obj = TaggedHeapObject::new();
            let map: Handle_2<Self>;
            if info.get_derived_map(from).get_heap_object_if_weak_weak(map_obj.p()) {
                map = handle::<_, Handle_2<Self>>(cast::<Self, HeapObject, _, Tagged<Self>>(map_obj), isolate);
            } else {
                map = Self::copy_initial_map(isolate, from);
                map.set_new_target_is_base(false);
                if map.prototype().base.base.ne(prototype.deref().base.base) {
                    Self::set_prototype_isolate(
                        isolate,
                        DirectHandle::from_handle(map),
                        DirectHandle::from_direct_handle_js_receiver(prototype),
                        true,
                    );
                }
                PrototypeInfo::add_derived_map(info, DirectHandle::from_handle(map), isolate);
            }
            return map;
        }
        if from.prototype().base.base.eq(prototype.deref().base.base) {
            return handle(from.deref(), isolate);
        }
        // The TransitionToPrototype map will not have new_target_is_base reset. But
        // we don't need it to for proxies.
        Self::transition_root_map_to_prototype_for_new_object(
            isolate,
            from,
            DirectHandle::from_direct_handle_js_receiver(prototype),
        )
    }
}

pub unsafe fn contains_map(maps: span<DirectHandle<Map>>, map: Tagged<Map>) -> bool {
    rt::dcheck!(!map.base.is_null());
    for current in rt::values(maps.begin().__i, maps.end().__i) {
        if !current.is_null() && current.deref().base.base.eq(map.base.base) {
            return true;
        }
    }
    false
}

pub unsafe fn has_elements_kind(maps: span<DirectHandle<Map>>, elements_kind: ElementsKind) -> bool {
    for current in rt::values(maps.begin().__i, maps.end().__i) {
        if !current.is_null() && current.elements_kind() == elements_kind {
            return true;
        }
    }
    false
}

impl Map {
    pub unsafe fn find_elements_kind_transitioned_map(
        &self,
        isolate: Ptr<Isolate>,
        candidates: span<DirectHandle<Self>>,
        cmode: ConcurrencyMode,
    ) -> Tagged<Self> {
        if self.is_detached(isolate) {
            return Tagged::new();
        }
        let kind = self.elements_kind();
        let mut is_packed = is_fast_packed_elements_kind(kind);
        let mut transition = <Tagged<Self>>::new();
        if is_transitionable_fast_elements_kind(kind) {
            // Check the state of the root map.
            let mut root_map = self.find_root_map();
            if !self.equivalent_to_for_elements_kind_transition(root_map, cmode) {
                return Tagged::new();
            }
            root_map = root_map.lookup_elements_transition_map(isolate, kind, cmode);
            rt::dcheck!(!root_map.base.is_null());
            // Starting from the next existing elements kind transition try to
            // replay the property transitions that does not involve instance rewriting
            // (ElementsTransitionAndStoreStub does not support that).
            root_map = root_map.elements_transition_map(isolate, cmode);
            while !root_map.base.is_null() && root_map.has_fast_elements() {
                'next: {
                    // If root_map's elements kind doesn't match any of the elements kind in
                    // the candidates there is no need to do any additional work.
                    if !has_elements_kind(candidates, root_map.elements_kind()) {
                        break 'next;
                    }
                    let current = root_map.try_replay_property_transitions(isolate, Tagged::from_ptr(self.p()), cmode);
                    if current.base.is_null() {
                        break 'next;
                    }
                    if self.instances_need_rewriting(current, cmode) {
                        break 'next;
                    }
                    let current_is_packed = is_fast_packed_elements_kind(current.elements_kind());
                    if contains_map(candidates, current) && (is_packed || !current_is_packed) {
                        transition = current;
                        is_packed = is_packed && current_is_packed;
                    }
                }
                root_map = root_map.elements_transition_map(isolate, cmode);
            }
        }
        transition
    }
}

pub unsafe fn find_closest_elements_transition(
    isolate: Ptr<Isolate>,
    map: Tagged<Map>,
    to_kind: ElementsKind,
    cmode: ConcurrencyMode,
) -> Tagged<Map> {
    // Ensure we are requested to search elements kind transition "near the root".
    // DCHECK_EQ(map->find_root_map()->number_of_own_descriptors(), map->number_of_own_descriptors());
    let mut current_map = map;
    let mut kind = map.elements_kind();
    while kind != to_kind {
        let next_map = current_map.elements_transition_map(isolate, cmode);
        if next_map.base.is_null() {
            return current_map;
        }
        kind = next_map.elements_kind();
        current_map = next_map;
    }
    // DCHECK_EQ(to_kind, current_map->elements_kind());
    current_map
}

impl Map {
    /// Returns the map that this (root) map transitions to if its elements_kind
    /// is changed to |elements_kind|, or |nullptr| if no such map is cached yet.
    pub unsafe fn lookup_elements_transition_map(
        &self,
        isolate: Ptr<Isolate>,
        to_kind: ElementsKind,
        cmode: ConcurrencyMode,
    ) -> Tagged<Self> {
        let to_map = find_closest_elements_transition(isolate, Tagged::from_ptr(self.p()), to_kind, cmode);
        if to_map.elements_kind() == to_kind {
            return to_map;
        }
        Tagged::new()
    }

    /// Returns true if this map belongs to the initial Array.prototype or
    /// Object.prototype of any native context (i.e. objects guarded by the
    /// isolate-wide "no elements" protector).
    pub unsafe fn is_map_in_array_prototype_chain(&self, isolate: Ptr<Isolate>) -> bool {
        let type_ = self.instance_type();
        if type_ == instance_types::JS_OBJECT_PROTOTYPE_TYPE {
            return true;
        }
        if type_ == instance_types::JS_ARRAY_TYPE {
            // Keep in sync with Isolate::is_in_creation_context.
            let metamap = self.map();
            // Filter out native-context independent objects.
            if metamap.base.base.eq(ReadOnlyRoots::from_isolate(isolate).meta_map().base.base.base) {
                return false;
            }
            let native_context = metamap.native_context();
            return eq_tagged_impl(native_context.initial_array_prototype().map().base.base, self.p().cast());
        }
        false
    }

    /// Returns a new map with all transitions dropped from the given map and
    /// the ElementsKind set.
    pub unsafe fn transition_elements_to(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        to_kind: ElementsKind,
    ) -> DirectHandle<Self> {
        let from_kind = map.elements_kind();
        if from_kind == to_kind {
            return map;
        }
        // We should never be trying to go backwards in the elements kind manifold.
        rt::dcheck!(!is_holey_elements_kind(from_kind) || to_kind != get_packed_elements_kind(from_kind));
        let native_context = <Tagged<Context>>::from_tagged(isolate.context().native_context());
        if matches!(from_kind, ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS) {
            if map.deref().base.base.eq(native_context.fast_aliased_arguments_map().base.base) {
                rt::dcheck!(matches!(to_kind, ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS));
                return direct_handle_tagged(native_context.slow_aliased_arguments_map(), isolate);
            }
        } else if matches!(from_kind, ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS) {
            if map.deref().base.base.eq(native_context.slow_aliased_arguments_map().base.base) {
                rt::dcheck!(matches!(to_kind, ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS));
                return direct_handle_tagged(native_context.fast_aliased_arguments_map(), isolate);
            }
        } else if is_fast_elements_kind(from_kind) && is_fast_elements_kind(to_kind) {
            // Reuse map transitions for JSArrays.
            if native_context.get_initial_js_array_map(from_kind).base.base.eq(map.deref().base.base) {
                let maybe_transitioned_map = native_context.get_no_cell(Context::array_map_index(to_kind));
                if is_map(maybe_transitioned_map) {
                    return direct_handle_tagged(
                        cast::<Self, Object, _, Tagged<Self>>(maybe_transitioned_map),
                        isolate,
                    );
                }
            }
        }
        // DCHECK(!IsUndefined(*map));
        let mut allow_store_transition = is_transition_elements_kind(from_kind);
        // Only store fast element maps in ascending generality.
        if is_fast_elements_kind(to_kind) {
            allow_store_transition = allow_store_transition
                && is_transitionable_fast_elements_kind(from_kind)
                && is_more_general_elements_kind_transition(from_kind, to_kind);
        }
        if !allow_store_transition {
            return DirectHandle::from_handle(Self::copy_as_elements_kind(
                isolate,
                map,
                to_kind,
                TransitionFlag::OMIT_TRANSITION,
            ));
        }
        rt::local!(t = MapUpdater::construct(isolate, map));
        t.reconfigure_elements_kind(to_kind)
    }
}

pub unsafe fn add_missing_elements_transitions(
    isolate: Ptr<Isolate>,
    map: Handle_2<Map>,
    to_kind: ElementsKind,
) -> Handle_2<Map> {
    // DCHECK(is_transition_elements_kind(map->elements_kind()));
    let mut current_map = map;
    let mut kind = map.elements_kind();
    let mut flag = TransitionFlag::INSERT_TRANSITION;
    if map.is_detached(isolate) {
        flag = TransitionFlag::OMIT_TRANSITION;
    } else {
        flag = TransitionFlag::INSERT_TRANSITION;
        if is_fast_elements_kind(kind) {
            while kind != to_kind && !is_terminal_elements_kind(kind) {
                kind = get_next_transition_elements_kind(kind);
                current_map = Map::copy_as_elements_kind(isolate, DirectHandle::from_handle(current_map), kind, flag);
            }
        }
    }
    // In case we are exiting the fast elements kind system, just add the map in
    // the end.
    if kind != to_kind {
        current_map = Map::copy_as_elements_kind(isolate, DirectHandle::from_handle(current_map), to_kind, flag);
    }
    // DCHECK(current_map->elements_kind() == to_kind);
    current_map
}

impl Map {
    pub unsafe fn try_as_elements_kind(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        kind: ElementsKind,
        cmode: ConcurrencyMode,
    ) -> optional_3<Tagged<Self>> {
        let closest_map = find_closest_elements_transition(isolate, map.deref(), kind, cmode);
        if closest_map.elements_kind() != kind {
            return optional_3::new();
        }
        optional_3::from_value(closest_map)
    }

    pub unsafe fn as_elements_kind(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        kind: ElementsKind,
    ) -> Handle_2<Self> {
        let closest_map = Handle_2::with_object(
            find_closest_elements_transition(isolate, map.deref(), kind, ConcurrencyMode::Synchronous),
            isolate,
        );
        if closest_map.elements_kind() == kind {
            return closest_map;
        }
        add_missing_elements_transitions(isolate, closest_map, kind)
    }

    /// Returns the number of enumerable properties.
    pub unsafe fn number_of_enumerable_properties(&self) -> i32 {
        let mut result: i32 = 0;
        let descs = self.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD);
        let range = self.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if (descs.get_details(i).attributes() & ONLY_ENUMERABLE) == 0
                && !Object::filter_key(TaggedObject::from_tagged_impl(descs.get_key(i).base.base), ENUMERABLE_STRINGS)
            {
                result = result.wrapping_add(1);
            }
            begin.inc();
        }
        result
    }

    /// Returns the next free property offset (only valid for FAST MODE).
    pub unsafe fn next_free_field_storage_location(&self) -> FieldStorageLocation {
        let number_of_own_descriptors = self.number_of_own_descriptors();
        let descs = self.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD);
        // Search properties backwards to find the last field.
        let mut i = number_of_own_descriptors.wrapping_sub(1);
        while i >= 0 {
            let details = descs.get_details(InternalIndex::new(i as usize));
            if matches!(details.location(), PropertyLocation::Field) {
                return details.storage_location().next(self.instance_size_in_words(), details.field_width_in_words());
            }
            i -= 1;
        }
        // We didn't find a field, so this must be the first field in the object.
        FieldStorageLocation::first(self.get_in_object_properties_start_in_words(), self.instance_size_in_words())
    }

    /// Checks whether all properties are stored either in the map or on the object
    /// (inobject, properties, or elements backing store), requiring no special
    /// checks.
    pub unsafe fn only_has_simple_properties(&self) -> bool {
        // Wrapped string elements aren't explicitly stored in the elements backing
        // store, but are loaded indirectly from the underlying string.
        !is_string_wrapper_elements_kind(self.elements_kind())
            && !is_special_receiver_map(Tagged::from_ptr(self.p()))
            && !self.is_dictionary_map()
    }

    /// Returns true if there is an object with potentially read-only elements
    /// in the prototype chain. It could be a Proxy, a string wrapper,
    /// an object with DICTIONARY_ELEMENTS potentially containing read-only
    /// elements or an object with any frozen elements, or a slow arguments object.
    pub unsafe fn should_check_for_read_only_elements_in_prototype_chain(&self, isolate: Ptr<Isolate>) -> bool {
        // If this map has TypedArray elements kind, we won't look at the prototype
        // chain, so we can return early.
        if is_typed_array_elements_kind(self.elements_kind()) {
            return false;
        }
        let iter = PrototypeIterator::new(isolate, Tagged::from_ptr(self.p()), WhereToEnd::END_AT_NULL);
        while !iter.is_at_end() {
            // Be conservative, don't look into any JSReceivers that may have custom
            // elements. For example, into JSProxies, String wrappers (which have have
            // non-configurable, non-writable elements), API objects, etc.
            if is_custom_elements_receiver_map(iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base.map()) {
                return true;
            }
            let current = iter.get_current::<JSObject, Tagged<JSObject>>();
            let elements_kind = current.get_elements_kind();
            // If this prototype has TypedArray elements kind, we won't look any further
            // in the prototype chain, so we can return early.
            if is_typed_array_elements_kind(elements_kind) {
                return false;
            }
            if is_frozen_elements_kind(elements_kind) {
                return true;
            }
            if is_dictionary_elements_kind(elements_kind) && current.element_dictionary().requires_slow_elements() {
                return true;
            }
            if is_slow_arguments_elements_kind(elements_kind) {
                let elements = cast::<SloppyArgumentsElements, FixedArrayBase, _, Tagged<SloppyArgumentsElements>>(
                    current.elements(),
                );
                let arguments = TaggedObject::from_tagged_impl(elements.arguments().base.base);
                if cast::<NumberDictionary, Object, _, Tagged<NumberDictionary>>(arguments).requires_slow_elements() {
                    return true;
                }
            }
            iter.advance();
        }
        false
    }

    pub unsafe fn raw_copy(
        isolate: Ptr<Isolate>,
        src_handle: DirectHandle<Self>,
        instance_size: i32,
        inobject_properties: i32,
    ) -> Handle_2<Self> {
        let map_size = src_handle.allocated_size();
        let result = isolate.factory().new_map(
            DirectHandle::from_direct_handle_map(src_handle),
            map_size,
            src_handle.instance_type(),
            instance_size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            AllocationType::Map,
        );
        // We have to set the bitfields before any potential GCs could happen because
        // heap verification might fail otherwise.
        let src = src_handle.deref();
        let raw = result.deref();
        raw.set_constructor_or_back_pointer(src.get_constructor_raw(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set_bit_field(src.bit_field());
        raw.set_bit_field2(src.bit_field2());
        let mut bits3 = src
            .bit_field3()
            .with_owns_descriptors(true)
            .with_number_of_own_descriptors(0)
            .with_enum_length(INVALID_ENUM_CACHE_SENTINEL)
            .with_is_deprecated(false)
            .with_is_in_retained_map_list(false);
        if !bits3.is_dictionary_map() {
            bits3 = bits3.with_is_unstable(false);
        }
        // Same as bit_field comment above.
        raw.set_bit_field3(bits3);
        if V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
            let mut infos = <Tagged<PrototypeSharedClosureInfo>>::new();
            if src_handle.try_get_prototype_shared_closure_info(infos.p()) {
                raw.set_prototype_shared_closure_info(infos);
            }
        }
        if raw.is_extended_map() {
            rt::dcheck!(ExtendedMap::MINIMUM_SIZE <= map_size);
            let src_addr = src.address().wrapping_add(Self::SIZE as usize);
            let raw_addr = raw.address().wrapping_add(Self::SIZE as usize);
            let mut count = map_size.wrapping_sub(Self::SIZE) / TAGGED_SIZE;
            rt::dcheck!(0 < count);
            // Copy bit_field_ex along with other raw bitfields and padding
            // (within one TAGGED_SIZE), followed by other tagged fields.
            copy_tagged(raw_addr, src_addr, count as u32);
            count = count.wrapping_sub(1);
            if count != 0 {
                // Trigger write barrier for the remaining tagged fields.
                let slot = CompressedObjectSlot::new(raw_addr.wrapping_add(TAGGED_SIZE as usize));
                WriteBarrier::for_range(isolate.heap_mut(), raw.base, slot, slot.add(count as u32));
            }
        }
        let prototype = DirectHandle::with_object_tagged(src_handle.prototype(), isolate);
        Self::set_prototype_isolate(isolate, DirectHandle::from_handle(result), prototype, true);
        result
    }

    pub unsafe fn normalize_instance_type_bool(
        isolate: Ptr<Isolate>,
        fast_map: DirectHandle<Self>,
        new_instance_type: InstanceType,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
        mode: PropertyNormalizationMode,
        mut use_cache: bool,
        reason: Ptr<i8>,
    ) -> Handle_2<Self> {
        // DCHECK(!fast_map->is_dictionary_map());
        let meta_map = fast_map.map();
        if fast_map.is_prototype_map() {
            use_cache = false;
        }
        if fast_map.instance_type() != new_instance_type {
            use_cache = false;
        }
        let mut cache = <DirectHandle<NormalizedMapCache>>::new();
        if use_cache {
            let maybe_native_context = meta_map.native_context_or_null();
            rt::dcheck!(!is_null_object(maybe_native_context));
            let normalized_map_cache =
                cast::<NativeContext, Object, _, Tagged<NativeContext>>(maybe_native_context).normalized_map_cache();
            use_cache = !is_undefined_object(normalized_map_cache);
            if use_cache {
                cache =
                    cast::<NormalizedMapCache, Object, _, DirectHandle<NormalizedMapCache>>(direct_handle_tagged::<
                        Object,
                        _,
                        Handle<Object>,
                    >(
                        normalized_map_cache,
                        isolate,
                    ));
            }
        }
        let mut new_map = Handle_2::<Self>::new();
        if use_cache
            && cache
                .get(
                    isolate,
                    fast_map,
                    new_elements_kind,
                    (if new_prototype.is_null() { fast_map.prototype() } else { new_prototype.deref_2() }).base,
                    mode,
                )
                .to_handle(new_map.p())
        {
            if V8_FLAGS.log_maps.to_value() {
                log!(
                    isolate,
                    map_event(c"NormalizeCached".p(), fast_map, <DirectHandle<Self>>::from_handle(new_map), reason)
                );
            }
        } else {
            new_map = Self::copy_normalized(isolate, fast_map, mode);
            new_map.set_instance_type(new_instance_type);
            new_map.set_elements_kind(new_elements_kind);
            if !new_prototype.is_null() {
                Self::set_prototype_isolate(isolate, DirectHandle::from_handle(new_map), new_prototype, true);
                // DCHECK(new_map->is_dictionary_map() && !new_map->is_deprecated());
            }
            if use_cache {
                cache.set(isolate, fast_map, DirectHandle::from_handle(new_map));
            }
            if V8_FLAGS.log_maps.to_value() {
                log!(
                    isolate,
                    map_event(c"Normalize".p(), fast_map, <DirectHandle<Self>>::from_handle(new_map), reason)
                );
            }
        }
        fast_map.notify_leaf_map_layout_change(isolate);
        new_map
    }

    pub unsafe fn copy_normalized(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
    ) -> Handle_2<Self> {
        let mut new_instance_size = map.instance_size();
        if matches!(mode, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES) {
            new_instance_size =
                new_instance_size.wrapping_sub(map.get_in_object_properties().wrapping_mul(TAGGED_SIZE));
        }
        let result = Self::raw_copy(
            isolate,
            map,
            new_instance_size,
            if matches!(mode, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES) {
                0
            } else {
                map.get_in_object_properties()
            },
        );
        let raw = result.deref();
        // Clear the unused_property_fields explicitly as this field should not
        // be accessed for normalized maps.
        raw.set_in_object_unused_property_fields(0);
        raw.set_is_dictionary_map(true);
        raw.set_is_migration_target(false);
        raw.set_may_have_interesting_properties(true);
        raw.set_construction_counter(Self::NO_SLACK_TRACKING);
        result
    }

    // Return an immutable prototype exotic object version of the input map.
    // Never even try to cache it in the transition tree, as it is intended
    // for the global object and its prototype chain, and excluding it saves
    // memory on the map transition tree.

    pub unsafe fn transition_to_immutable_proto(isolate: Ptr<Isolate>, map: DirectHandle<Self>) -> DirectHandle<Self> {
        let new_map = <DirectHandle<Self>>::from_handle(Self::copy(
            isolate,
            map,
            c"ImmutablePrototype".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        new_map.set_is_immutable_proto(true);
        new_map
    }

    pub unsafe fn copy_initial_map_normalized(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
    ) -> DirectHandle<Self> {
        DirectHandle::from_handle(Self::copy_normalized(isolate, map, mode))
    }

    pub unsafe fn copy_initial_map_with_instance_size(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        instance_size: i32,
        inobject_properties: i32,
        unused_property_fields: i32,
    ) -> Handle_2<Self> {
        let result = Self::raw_copy(isolate, map, instance_size, inobject_properties);
        // Please note instance_type and instance_size are set when allocated.
        result.set_in_object_unused_property_fields(unused_property_fields);
        let number_of_own_descriptors = map.number_of_own_descriptors();
        if number_of_own_descriptors > 0 {
            // The copy will use the same descriptors array without ownership.
            let descriptors = map.instance_descriptors();
            result.set_owns_descriptors(false);
            result.update_descriptors(descriptors, number_of_own_descriptors);
            // DCHECK_EQ(result->number_of_fields(ConcurrencyMode::Synchronous), result->get_in_object_properties() -
            //     result->unused_property_fields());
        }
        result
    }

    pub unsafe fn copy_drop_descriptors(isolate: Ptr<Isolate>, map: DirectHandle<Self>) -> Handle_2<Self> {
        let result = Self::raw_copy(
            isolate,
            map,
            map.instance_size(),
            if is_js_object_map(map.deref()) { map.get_in_object_properties() } else { 0 },
        );
        // Please note instance_type and instance_size are set when allocated.
        if is_js_object_map(map.deref()) {
            result.copy_unused_property_fields(map.deref());
        }
        map.notify_leaf_map_layout_change(isolate);
        result
    }

    pub unsafe fn share_descriptor(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        mut descriptors: DirectHandle<DescriptorArray>,
        descriptor: Ptr<Descriptor>,
    ) -> Handle_2<Self> {
        // Sanity check. This path is only to be taken if the map owns its descriptor
        // array, implying that its number_of_own_descriptors equals the number of
        // descriptors in the descriptor array.
        // DCHECK_EQ(map->number_of_own_descriptors(), map->instance_descriptors()->number_of_descriptors());
        let result = Self::copy_drop_descriptors(isolate, map);
        let name = descriptor.get_key();
        // Properly mark the {result} if the {name} is an "interesting symbol".
        if name.is_interesting(isolate) {
            result.set_may_have_interesting_properties(true);
        }
        // Ensure there's space for the new descriptor in the shared descriptor array.
        if descriptors.number_of_slack_descriptors() == 0 {
            let old_size = descriptors.number_of_descriptors() as i32;
            if old_size == 0 {
                descriptors = <DirectHandle<DescriptorArray>>::from_handle(DescriptorArray::allocate_isolate(
                    isolate,
                    0,
                    1,
                    AllocationType::Young,
                ));
            } else {
                let slack = Self::slack_for_array_size(old_size, MAX_NUMBER_OF_DESCRIPTORS);
                Self::ensure_descriptor_slack(isolate, map, slack);
                descriptors = direct_handle_tagged::<DescriptorArray, _, Handle_2<DescriptorArray>>(
                    map.instance_descriptors(),
                    isolate,
                );
            }
        }
        descriptors.append(descriptor);
        result.initialize_descriptors(descriptors.deref());
        // Account for the field before publishing the transition.
        if matches!(descriptor.get_details().location(), PropertyLocation::Field) {
            result.account_added_property_field();
        }
        // DCHECK(result->number_of_own_descriptors() == map->number_of_own_descriptors() + 1);
        Self::connect_transition(
            isolate,
            map,
            DirectHandle::from_handle(result),
            name,
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
            false,
        );
        result
    }

    pub unsafe fn connect_transition(
        isolate: Ptr<Isolate>,
        parent: DirectHandle<Self>,
        child: DirectHandle<Self>,
        name: DirectHandle<Name>,
        transition_kind: TransitionKindFlag,
        force_connect: bool,
    ) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // DCHECK_EQ(parent->map(), child->map());
        // DCHECK_IMPLIES(name->is_interesting(isolate), child->may_have_interesting_properties());
        // DCHECK_IMPLIES(parent->may_have_interesting_properties(), child->may_have_interesting_properties());
        if !is_undefined(parent.get_back_pointer()) {
            parent.set_owns_descriptors(false);
        } else if !parent.is_detached(isolate) {
            // |parent| is initial map and it must not contain descriptors in the
            // descriptors array that do not belong to the map.
            // DCHECK_EQ(parent->number_of_own_descriptors(), parent->instance_descriptors()->number_of_descriptors());
        }
        if parent.is_detached(isolate) && !force_connect {
            // DCHECK(child->is_detached(isolate));
            if V8_FLAGS.log_maps.to_value() {
                if V8_FLAGS.log.to_value() {
                    isolate.v8_file_logger().map_event(
                        c"Transition".p(),
                        parent,
                        child,
                        c"prototype".p(),
                        <DirectHandle<HeapObject>>::from_direct_handle_name(name),
                    );
                }
            }
        } else {
            TransitionsAccessor::insert(isolate, parent, name, child, transition_kind);
            if V8_FLAGS.log_maps.to_value() {
                if V8_FLAGS.log.to_value() {
                    isolate.v8_file_logger().map_event(
                        c"Transition".p(),
                        parent,
                        child,
                        Ptr::new(rt::EMPTY.as_ptr()),
                        <DirectHandle<HeapObject>>::from_direct_handle_name(name),
                    );
                }
            }
        }
    }

    pub unsafe fn copy_replace_descriptors(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        flag: TransitionFlag,
        maybe_name: MaybeDirectHandle<Name>,
        reason: Ptr<i8>,
        transition_kind: TransitionKindFlag,
    ) -> Handle_2<Self> {
        // Special transitions need to pass an init_map function to initialize the map
        // before inserting it into the transition tree.
        check_implies!(matches!(flag, TransitionFlag::INSERT_TRANSITION), matches!(transition_kind, TransitionKindFlag::PROPERTY_TRANSITION | TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION), c"flag == INSERT_TRANSITION implies transition_kind == PROPERTY_TRANSITION || transition_kind == SIMPLE_PROPERTY_TRANSITION");
        Self::copy_replace_descriptors_closure(
            isolate,
            map,
            descriptors,
            flag,
            |_: Handle_2<Self>| {},
            maybe_name,
            reason,
            transition_kind,
        )
    }

    pub unsafe fn copy_replace_descriptors_closure(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        flag: TransitionFlag,
        init_map: impl Fn(Handle_2<Self>) + Copy,
        maybe_name: MaybeDirectHandle<Name>,
        reason: Ptr<i8>,
        transition_kind: TransitionKindFlag,
    ) -> Handle_2<Self> {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        let result = Self::copy_drop_descriptors(isolate, map);
        let mut is_connected = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = <DirectHandle<Name>>::new();
        if maybe_name.to_handle(name.p()) && name.is_interesting(isolate) {
            result.set_may_have_interesting_properties(true);
        }
        let mut insert_transition = false;
        if map.is_prototype_map() {
            result.initialize_descriptors(descriptors.deref());
        } else if matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
        {
            insert_transition = true;
            result.initialize_descriptors(descriptors.deref());
            // DCHECK(!maybe_name.is_null());
            is_connected = true;
        } else if matches!(transition_kind, TransitionKindFlag::PROTOTYPE_TRANSITION)
            || isolate.bootstrapper().is_active()
        {
            // Prototype transitions are always between root maps. UpdatePrototype
            // uses the MapUpdater and instance migration. Thus, field generalization
            // is allowed to happen lazily.
            // DCHECK_IMPLIES(transition_kind == PROTOTYPE_TRANSITION, IsUndefined(map->get_back_pointer()));
            result.initialize_descriptors(descriptors.deref());
        } else {
            descriptors.generalize_all_fields();
            result.initialize_descriptors(descriptors.deref());
        }
        if insert_transition {
            Self::connect_transition(isolate, map, DirectHandle::from_handle(result), name, transition_kind, false);
        }
        if V8_FLAGS.log_maps.to_value() && !is_connected {
            if V8_FLAGS.log.to_value() {
                isolate.v8_file_logger().map_event(
                    c"ReplaceDescriptors".p(),
                    map,
                    <DirectHandle<Self>>::from_handle(result),
                    reason,
                    if maybe_name.is_null() {
                        <DirectHandle<HeapObject>>::new()
                    } else {
                        <DirectHandle<HeapObject>>::from_direct_handle_name(name)
                    },
                );
            }
        }
        result
    }

    pub unsafe fn copy_replace_descriptors_closure_2(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        flag: TransitionFlag,
        init_map: impl Fn(Handle_2<Self>) + Copy,
        maybe_name: MaybeDirectHandle<Name>,
        reason: Ptr<i8>,
        transition_kind: TransitionKindFlag,
    ) -> Handle_2<Self> {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        let result = Self::copy_drop_descriptors(isolate, map);
        let mut is_connected = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = <DirectHandle<Name>>::new();
        if maybe_name.to_handle(name.p()) && name.is_interesting(isolate) {
            result.set_may_have_interesting_properties(true);
        }
        let mut insert_transition = false;
        if map.is_prototype_map() {
            result.initialize_descriptors(descriptors.deref());
        } else if matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
        {
            insert_transition = true;
            result.initialize_descriptors(descriptors.deref());
            // DCHECK(!maybe_name.is_null());
            is_connected = true;
        } else if matches!(transition_kind, TransitionKindFlag::PROTOTYPE_TRANSITION)
            || isolate.bootstrapper().is_active()
        {
            // Prototype transitions are always between root maps. UpdatePrototype
            // uses the MapUpdater and instance migration. Thus, field generalization
            // is allowed to happen lazily.
            // DCHECK_IMPLIES(transition_kind == PROTOTYPE_TRANSITION, IsUndefined(map->get_back_pointer()));
            result.initialize_descriptors(descriptors.deref());
        } else {
            descriptors.generalize_all_fields();
            result.initialize_descriptors(descriptors.deref());
        }
        init_map(result);
        if insert_transition {
            Self::connect_transition(isolate, map, DirectHandle::from_handle(result), name, transition_kind, false);
        }
        if V8_FLAGS.log_maps.to_value() && !is_connected {
            if V8_FLAGS.log.to_value() {
                isolate.v8_file_logger().map_event(
                    c"ReplaceDescriptors".p(),
                    map,
                    <DirectHandle<Self>>::from_handle(result),
                    reason,
                    if maybe_name.is_null() {
                        <DirectHandle<HeapObject>>::new()
                    } else {
                        <DirectHandle<HeapObject>>::from_direct_handle_name(name)
                    },
                );
            }
        }
        result
    }

    pub unsafe fn copy_replace_descriptors_closure_3(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        flag: TransitionFlag,
        init_map: impl Fn(DirectHandle<Self>) + Copy,
        maybe_name: MaybeDirectHandle<Name>,
        reason: Ptr<i8>,
        transition_kind: TransitionKindFlag,
    ) -> Handle_2<Self> {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        let result = Self::copy_drop_descriptors(isolate, map);
        let mut is_connected = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = <DirectHandle<Name>>::new();
        if maybe_name.to_handle(name.p()) && name.is_interesting(isolate) {
            result.set_may_have_interesting_properties(true);
        }
        let mut insert_transition = false;
        if map.is_prototype_map() {
            result.initialize_descriptors(descriptors.deref());
        } else if matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
        {
            insert_transition = true;
            result.initialize_descriptors(descriptors.deref());
            // DCHECK(!maybe_name.is_null());
            is_connected = true;
        } else if matches!(transition_kind, TransitionKindFlag::PROTOTYPE_TRANSITION)
            || isolate.bootstrapper().is_active()
        {
            // Prototype transitions are always between root maps. UpdatePrototype
            // uses the MapUpdater and instance migration. Thus, field generalization
            // is allowed to happen lazily.
            // DCHECK_IMPLIES(transition_kind == PROTOTYPE_TRANSITION, IsUndefined(map->get_back_pointer()));
            result.initialize_descriptors(descriptors.deref());
        } else {
            descriptors.generalize_all_fields();
            result.initialize_descriptors(descriptors.deref());
        }
        init_map(<DirectHandle<Self>>::from_handle(result));
        if insert_transition {
            Self::connect_transition(isolate, map, DirectHandle::from_handle(result), name, transition_kind, false);
        }
        if V8_FLAGS.log_maps.to_value() && !is_connected {
            if V8_FLAGS.log.to_value() {
                isolate.v8_file_logger().map_event(
                    c"ReplaceDescriptors".p(),
                    map,
                    <DirectHandle<Self>>::from_handle(result),
                    reason,
                    if maybe_name.is_null() {
                        <DirectHandle<HeapObject>>::new()
                    } else {
                        <DirectHandle<HeapObject>>::from_direct_handle_name(name)
                    },
                );
            }
        }
        result
    }

    /// Creates transition tree starting from |split_map| and adding all descriptors
    /// starting from descriptor with index |split_map|.number_of_own_descriptors().
    /// The way how it is done is tricky because of GC and special descriptors
    /// marking logic.
    pub unsafe fn add_missing_transitions(
        isolate: Ptr<Isolate>,
        split_map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
    ) -> Handle_2<Self> {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        let split_nof = split_map.number_of_own_descriptors();
        let nof_descriptors = descriptors.number_of_descriptors() as i32;
        check_lt!(split_nof, nof_descriptors, c"split_nof < nof_descriptors");
        // Start with creating last map which will own full descriptors array.
        // This is necessary to guarantee that GC will mark the whole descriptor
        // array if any of the allocations happening below fail.
        // Number of unused properties is temporarily incorrect and the layout
        // descriptor could unnecessarily be in slow mode but we will fix after
        // all the other intermediate maps are created.
        // Also the last map might have interesting symbols, we temporarily set
        // the flag and clear it right before the descriptors are installed. This
        // makes heap verification happy and ensures the flag ends up accurate.
        let last_map = Self::copy_drop_descriptors(isolate, split_map);
        last_map.set_in_object_unused_property_fields(0);
        last_map.initialize_descriptors(descriptors.deref());
        last_map.set_may_have_interesting_properties(true);
        // During creation of intermediate maps we violate descriptors sharing
        // invariant since the last map is not yet connected to the transition tree
        // we create here. But it is safe because GC never trims map's descriptors
        // if there are no dead transitions from that map and this is exactly the
        // case for all the intermediate maps we create here.
        let mut map = split_map;
        let range = InternalIndexRange::with_max(split_nof as usize, (nof_descriptors - 1) as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let new_map = <DirectHandle<Self>>::from_handle(Self::copy_drop_descriptors(isolate, map));
            // Force connection of these maps to prevent split_map being a root map to
            // be treated as detached.
            Self::install_descriptors(isolate, map, new_map, i, descriptors, /* force_connect */ true);
            // DCHECK_EQ(new_map->get_back_pointer(), *map);
            map = new_map;
            begin.inc();
        }
        map.notify_leaf_map_layout_change(isolate);
        last_map.set_may_have_interesting_properties(false);
        Self::install_descriptors(
            isolate,
            map,
            DirectHandle::from_handle(last_map),
            InternalIndex::new((nof_descriptors - 1) as usize),
            descriptors,
            false,
        );
        last_map
    }

    /// Since this method is used to rewrite an existing transition tree, it can
    /// always insert transitions without checking.
    pub unsafe fn install_descriptors(
        isolate: Ptr<Isolate>,
        parent: DirectHandle<Self>,
        child: DirectHandle<Self>,
        new_descriptor: InternalIndex,
        descriptors: DirectHandle<DescriptorArray>,
        force_connect: bool,
    ) {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        child.set_instance_descriptors_i32(
            descriptors.deref(),
            new_descriptor.as_int().wrapping_add(1),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        child.copy_unused_property_fields(parent.deref());
        let details = descriptors.get_details(new_descriptor);
        if matches!(details.location(), PropertyLocation::Field) {
            child.account_added_property_field();
        }
        let name = <DirectHandle<Name>>::with_object(descriptors.get_key(new_descriptor), isolate);
        if parent.may_have_interesting_properties() || name.is_interesting(isolate) {
            child.set_may_have_interesting_properties(true);
        }
        Self::connect_transition(
            isolate,
            parent,
            child,
            name,
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
            force_connect,
        );
    }

    pub unsafe fn as_detached_typed_array(isolate: Ptr<Isolate>, map: DirectHandle<Self>) -> Handle_2<Self> {
        // DCHECK(InstanceTypeChecker::is_js_typed_array(map->instance_type()));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let mut new_map = Handle_2::<Self>::new();
        if !TransitionsAccessor::search_special_isolate(
            isolate,
            map,
            Tagged::from_tagged_read_only(roots.detached_symbol()),
        )
        .to_handle(new_map.p())
        {
            new_map = Self::copy(isolate, map, c"detached TypedArray".p(), TransitionKindFlag::SPECIAL_TRANSITION);
            new_map.set_instance_type(instance_types::JS_DETACHED_TYPED_ARRAY_TYPE);
            if TransitionsAccessor::can_have_more_transitions(isolate, map) {
                let name = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().detached_symbol());
                Self::connect_transition(
                    isolate,
                    map,
                    DirectHandle::from_handle(new_map),
                    name,
                    TransitionKindFlag::SPECIAL_TRANSITION,
                    false,
                );
            }
            map.notify_leaf_map_layout_change(isolate);
        }
        new_map
    }

    pub unsafe fn copy_as_elements_kind(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        kind: ElementsKind,
        flag: TransitionFlag,
    ) -> Handle_2<Self> {
        // Only certain objects are allowed to have non-terminal fast transitional
        // elements kinds.
        // DCHECK(is_js_object_map(*map));
        // DCHECK_IMPLIES(!map->can_have_fast_transitionable_elements_kind(), is_dictionary_elements_kind(kind) ||
        //     is_terminal_elements_kind(kind));
        let mut maybe_elements_transition_map = <Tagged<Self>>::new();
        if matches!(flag, TransitionFlag::INSERT_TRANSITION) {
            // Ensure we are requested to add elements kind transition "near the root".
            // DCHECK_EQ(map->find_root_map()->number_of_own_descriptors(), map->number_of_own_descriptors());
            maybe_elements_transition_map = map.elements_transition_map(isolate, ConcurrencyMode::Synchronous);
            // DCHECK(maybe_elements_transition_map.is_null() || (maybe_elements_transition_map->elements_kind() ==
            //     DICTIONARY_ELEMENTS && kind == DICTIONARY_ELEMENTS));
            // DCHECK(!IsFastElementsKind(kind) || is_more_general_elements_kind_transition(map->elements_kind(), kind));
            // DCHECK(kind != map->elements_kind());
        }
        let insert_transition = matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
            && maybe_elements_transition_map.base.is_null();
        if insert_transition {
            let new_map = Self::copy_for_elements_transition(isolate, map);
            new_map.set_elements_kind(kind);
            let name = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().elements_transition_symbol());
            Self::connect_transition(
                isolate,
                map,
                DirectHandle::from_handle(new_map),
                name,
                TransitionKindFlag::SPECIAL_TRANSITION,
                false,
            );
            return new_map;
        }
        // Create a new free-floating map only if we are not allowed to store it.
        let new_map = Self::copy(isolate, map, c"CopyAsElementsKind".p(), TransitionKindFlag::SPECIAL_TRANSITION);
        new_map.set_elements_kind(kind);
        new_map
    }

    /// Returns a copy of the map, prepared for inserting into the transition
    /// tree (if the |map| owns descriptors then the new one will share
    /// descriptors with |map|).
    pub unsafe fn copy_for_elements_transition(isolate: Ptr<Isolate>, map: DirectHandle<Self>) -> Handle_2<Self> {
        // DCHECK(!map->is_detached(isolate));
        // DCHECK(!map->is_dictionary_map());
        let new_map = Self::copy_drop_descriptors(isolate, map);
        if map.owns_descriptors() {
            // In case the map owned its own descriptors, share the descriptors and
            // transfer ownership to the new map.
            // The properties did not change, so reuse descriptors.
            map.set_owns_descriptors(false);
            new_map.initialize_descriptors(map.instance_descriptors());
        } else {
            // In case the map did not own its own descriptors, a split is forced by
            // copying the map; creating a new descriptor array cell.
            let descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
            let number_of_own_descriptors = map.number_of_own_descriptors();
            let new_descriptors =
                DescriptorArray::copy_up_to(isolate, descriptors, number_of_own_descriptors, 0, false);
            new_map.initialize_descriptors(new_descriptors.deref());
        }
        new_map
    }

    /// Returns a copy of the map, prepared for inserting into the transition
    /// tree as a prototype transition.
    pub unsafe fn copy_for_prototype_transition(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) -> Handle_2<Self> {
        // For simplicity we always copy descriptors although it would be possible to
        // share them in some situations.
        let new_map = Self::copy(isolate, map, c"TransitionToPrototype".p(), TransitionKindFlag::PROTOTYPE_TRANSITION);
        Self::set_prototype_isolate(isolate, DirectHandle::from_handle(new_map), prototype, true);
        new_map
    }

    /// Returns a copy of the map, with all transitions dropped from the
    /// instance descriptors.
    pub unsafe fn copy(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        reason: Ptr<i8>,
        kind: TransitionKindFlag,
    ) -> Handle_2<Self> {
        let descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
        let number_of_own_descriptors = map.number_of_own_descriptors();
        let new_descriptors = DescriptorArray::copy_up_to(isolate, descriptors, number_of_own_descriptors, 0, false);
        let res = Self::copy_replace_descriptors(
            isolate,
            map,
            new_descriptors,
            TransitionFlag::OMIT_TRANSITION,
            MaybeDirectHandle::new(),
            reason,
            kind,
        );
        res
    }

    pub unsafe fn create(isolate: Ptr<Isolate>, mut inobject_properties: i32) -> Handle_2<Self> {
        let copy_handle = Self::copy(
            isolate,
            direct_handle_tagged(isolate.object_function().initial_map(), isolate),
            c"MapCreate".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        );
        let copy = copy_handle.deref();
        // Check that we do not overflow the instance size when adding the extra
        // inobject properties. If the instance size overflows, we allocate as many
        // properties as we can as inobject properties.
        if inobject_properties > JSObject::MAX_IN_OBJECT_PROPERTIES {
            inobject_properties = JSObject::MAX_IN_OBJECT_PROPERTIES;
        }
        let new_instance_size = JSObject::HEADER_SIZE.wrapping_add(TAGGED_SIZE.wrapping_mul(inobject_properties));
        // Adjust the map with the extra inobject properties.
        copy.set_instance_size(new_instance_size);
        copy.set_in_object_properties_start_in_words_i32(JSObject::HEADER_SIZE / TAGGED_SIZE);
        // DCHECK_EQ(copy->get_in_object_properties(), inobject_properties);
        copy.set_in_object_unused_property_fields(inobject_properties);
        copy.set_visitor_id(Self::get_visitor_id(copy));
        copy_handle
    }

    pub unsafe fn copy_for_prevent_extensions(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        attrs_to_add: PropertyAttributes,
        transition_marker: DirectHandle<Symbol>,
        reason: Ptr<i8>,
        old_map_is_dictionary_elements_kind: bool,
    ) -> Handle_2<Self> {
        let num_descriptors = map.number_of_own_descriptors();
        let new_desc = DescriptorArray::copy_up_to_add_attributes(
            isolate,
            direct_handle_tagged(map.instance_descriptors(), isolate),
            num_descriptors,
            attrs_to_add,
            0,
            false,
        );
        let init_map = move |new_map: Handle_2<Self>| {
            new_map.set_is_extensible(false);
            if !is_typed_array_or_rab_gsab_typed_array_elements_kind(map.elements_kind()) {
                let mut new_kind: ElementsKind = if is_string_wrapper_elements_kind(map.elements_kind()) {
                    ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
                } else {
                    ElementsKind::DICTIONARY_ELEMENTS
                };
                if !old_map_is_dictionary_elements_kind {
                    match map.elements_kind() {
                        ElementsKind::PACKED_ELEMENTS => {
                            if attrs_to_add == SEALED {
                                new_kind = ElementsKind::PACKED_SEALED_ELEMENTS;
                            } else if attrs_to_add == FROZEN {
                                new_kind = ElementsKind::PACKED_FROZEN_ELEMENTS;
                            } else {
                                new_kind = ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS;
                            }
                        }
                        ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS => {
                            if attrs_to_add == SEALED {
                                new_kind = ElementsKind::PACKED_SEALED_ELEMENTS;
                            } else if attrs_to_add == FROZEN {
                                new_kind = ElementsKind::PACKED_FROZEN_ELEMENTS;
                            }
                        }
                        ElementsKind::PACKED_SEALED_ELEMENTS => {
                            if attrs_to_add == FROZEN {
                                new_kind = ElementsKind::PACKED_FROZEN_ELEMENTS;
                            }
                        }
                        ElementsKind::HOLEY_ELEMENTS => {
                            if attrs_to_add == SEALED {
                                new_kind = ElementsKind::HOLEY_SEALED_ELEMENTS;
                            } else if attrs_to_add == FROZEN {
                                new_kind = ElementsKind::HOLEY_FROZEN_ELEMENTS;
                            } else {
                                new_kind = ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS;
                            }
                        }
                        ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS => {
                            if attrs_to_add == SEALED {
                                new_kind = ElementsKind::HOLEY_SEALED_ELEMENTS;
                            } else if attrs_to_add == FROZEN {
                                new_kind = ElementsKind::HOLEY_FROZEN_ELEMENTS;
                            }
                        }
                        ElementsKind::HOLEY_SEALED_ELEMENTS => {
                            if attrs_to_add == FROZEN {
                                new_kind = ElementsKind::HOLEY_FROZEN_ELEMENTS;
                            }
                        }
                        _ => {}
                    }
                }
                new_map.set_elements_kind(new_kind);
            }
        };
        // Do not track transitions during bootstrapping.
        let flag: TransitionFlag = if isolate.bootstrapper().is_active() {
            TransitionFlag::OMIT_TRANSITION
        } else {
            TransitionFlag::INSERT_TRANSITION
        };
        Self::copy_replace_descriptors_closure_2(
            isolate,
            map,
            new_desc,
            flag,
            init_map,
            MaybeDirectHandle::<Name>::from_direct_handle_symbol(transition_marker),
            reason,
            TransitionKindFlag::SPECIAL_TRANSITION,
        )
    }
}

pub unsafe fn can_hold_value(
    descriptors: Tagged<DescriptorArray>,
    descriptor: InternalIndex,
    constness: PropertyConstness,
    value: TaggedObject,
) -> bool {
    let details = descriptors.get_details(descriptor);
    if matches!(details.location(), PropertyLocation::Field) {
        if matches!(details.kind(), PropertyKind::Data) {
            if !is_generalizable_to_property_constness(constness, details.constness()) {
                return false;
            }
            if is_uninitialized_hole_object(value) {
                return true;
            }
            Object::fits_representation(value, details.representation(), true)
                && FieldType::now_contains_tagged(descriptors.get_field_type(descriptor), value)
        } else {
            false
        }
    } else {
        false
    }
}

pub unsafe fn update_descriptor_for_value(
    isolate: Ptr<Isolate>,
    map: DirectHandle<Map>,
    descriptor: InternalIndex,
    constness: PropertyConstness,
    value: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<Map> {
    if can_hold_value(map.instance_descriptors(), descriptor, constness, value.deref_object()) {
        return map;
    }
    let attributes = map.instance_descriptors().get_details(descriptor).attributes();
    let representation = Object::optimal_representation(value.deref_object());
    let type_ = Object::optimal_type(value.deref_object(), isolate, representation);
    rt::local!(mu = MapUpdater::construct(isolate, map));
    DirectHandle::from_handle(mu.reconfigure_to_data_field(descriptor, attributes, constness, representation, type_))
}

impl Map {
    pub unsafe fn prepare_for_data_property(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        descriptor: InternalIndex,
        constness: PropertyConstness,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<Self> {
        // The map should already be fully updated before storing the property.
        // DCHECK(!map->is_deprecated());
        // Dictionaries can store any property value.
        // DCHECK(!map->is_dictionary_map());
        update_descriptor_for_value(isolate, map, descriptor, constness, value)
    }

    pub unsafe fn transition_to_data_property(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        store_origin: StoreOrigin,
    ) -> DirectHandle<Self> {
        // DCHECK(is_unique_name(*name));
        // DCHECK(!map->is_dictionary_map());
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        let maybe_transition =
            TransitionsAccessor::search_transition_isolate(isolate, map, name.deref(), PropertyKind::Data, attributes);
        let mut transition = Handle_2::<Self>::new();
        if maybe_transition.to_handle(transition.p()) {
            let descriptor = transition.last_added();
            // DCHECK_EQ(attributes, transition->instance_descriptors() ->get_details(descriptor) .attributes());
            return update_descriptor_for_value(
                isolate,
                DirectHandle::from_handle(transition),
                descriptor,
                constness,
                value,
            );
        }
        // Do not track transitions during bootstrapping.
        let flag: TransitionFlag = if isolate.bootstrapper().is_active() {
            TransitionFlag::OMIT_TRANSITION
        } else {
            TransitionFlag::INSERT_TRANSITION
        };
        let mut maybe_map = MaybeDirectHandle::<Self>::new();
        if !map.too_many_fast_properties(store_origin) {
            let representation = Object::optimal_representation(value.deref_object());
            let type_ = Object::optimal_type(value.deref_object(), isolate, representation);
            maybe_map = MaybeDirectHandle::from_maybe_handle(Self::copy_with_field(
                isolate,
                map,
                name,
                type_,
                attributes,
                constness,
                representation,
                flag,
            ));
        }
        let mut result = <DirectHandle<Self>>::new();
        if !maybe_map.to_handle(result.p()) {
            let reason = c"TooManyFastProperties".p();
            return DirectHandle::from_handle(Self::normalize(
                isolate,
                map,
                PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                reason,
            ));
        }
        result
    }

    pub unsafe fn transition_to_accessor_property(
        isolate: Ptr<Isolate>,
        mut map: DirectHandle<Self>,
        name: DirectHandle<Name>,
        descriptor: InternalIndex,
        getter: DirectHandle<Object, Handle<Object>>,
        setter: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> DirectHandle<Self> {
        // At least one of the accessors needs to be a new value.
        rt::dcheck!(!is_null_object(getter.deref_object()) || !is_null_object(setter.deref_object()));
        // DCHECK(is_unique_name(*name));
        // Migrate to the newest map before transitioning to the new property.
        map = Self::update(isolate, map);
        // Dictionary maps can always have additional data properties.
        if map.is_dictionary_map() {
            return map;
        }
        let mode: PropertyNormalizationMode = if map.is_prototype_map() {
            PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES
        } else {
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES
        };
        let maybe_transition = MaybeDirectHandle::from_maybe_handle(TransitionsAccessor::search_transition_isolate(
            isolate,
            map,
            name.deref(),
            PropertyKind::Accessor,
            attributes,
        ));
        let mut transition = <DirectHandle<Self>>::new();
        if maybe_transition.to_handle(transition.p()) {
            let descriptors = transition.instance_descriptors();
            let last_descriptor = transition.last_added();
            // DCHECK(descriptors->GetKey(last_descriptor)->Equals(*name));
            // DCHECK_EQ(PropertyKind::Accessor, descriptors->get_details(last_descriptor).kind());
            // DCHECK_EQ(attributes, descriptors->get_details(last_descriptor).attributes());
            let maybe_pair = DirectHandle::<Object, Handle<Object>>::with_object_object(
                descriptors.get_strong_value(last_descriptor),
                isolate,
            );
            if !is_accessor_pair(maybe_pair.deref_object()) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"TransitionToAccessorFromNonPair".p(),
                ));
            }
            let pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(maybe_pair);
            if !pair.arrow().arrow().arrow().equals(getter.deref_object(), setter.deref_object()) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"TransitionToDifferentAccessor".p(),
                ));
            }
            return transition;
        }
        let old_descriptors = map.instance_descriptors();
        let pair: DirectHandle<AccessorPair> = if descriptor.is_found() {
            if descriptor.ne(map.last_added()) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonLast".p(),
                ));
            }
            let old_details = old_descriptors.get_details(descriptor);
            if !matches!(old_details.kind(), PropertyKind::Accessor) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonAccessors".p(),
                ));
            }
            if old_details.attributes() != attributes {
                return DirectHandle::from_handle(Self::normalize(isolate, map, mode, c"AccessorsWithAttributes".p()));
            }
            let maybe_pair = DirectHandle::<Object, Handle<Object>>::with_object_object(
                old_descriptors.get_strong_value(descriptor),
                isolate,
            );
            if !is_accessor_pair(maybe_pair.deref_object()) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonPair".p(),
                ));
            }
            let current_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(maybe_pair);
            if current_pair.arrow().arrow().arrow().equals(getter.deref_object(), setter.deref_object()) {
                return map;
            }
            let mut overwriting_accessor = false;
            if !is_null_object(getter.deref_object())
                && !is_null_object(current_pair.get(AccessorComponent::ACCESSOR_GETTER))
                && current_pair.get(AccessorComponent::ACCESSOR_GETTER).ne(getter.deref_object().base)
            {
                overwriting_accessor = true;
            }
            if !is_null_object(setter.deref_object())
                && !is_null_object(current_pair.get(AccessorComponent::ACCESSOR_SETTER))
                && current_pair.get(AccessorComponent::ACCESSOR_SETTER).ne(setter.deref_object().base)
            {
                overwriting_accessor = true;
            }
            if overwriting_accessor {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingAccessors".p(),
                ));
            }
            AccessorPair::copy(isolate, cast::<AccessorPair, Object, _, _>(maybe_pair))
        } else if map.number_of_own_descriptors() >= MAX_NUMBER_OF_DESCRIPTORS
            || map.too_many_fast_properties(StoreOrigin::Named)
        {
            return DirectHandle::from_handle(Self::normalize(
                isolate,
                map,
                PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                c"TooManyAccessors".p(),
            ));
        } else {
            <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair())
        };
        pair.set_components(getter.deref_object(), setter.deref_object());
        // Do not track transitions during bootstrapping.
        let flag: TransitionFlag = if isolate.bootstrapper().is_active() {
            TransitionFlag::OMIT_TRANSITION
        } else {
            TransitionFlag::INSERT_TRANSITION
        };
        let mut d = Descriptor::accessor_constant(
            name,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair),
            attributes,
        );
        DirectHandle::from_handle(Self::copy_insert_descriptor(isolate, map, d.p(), flag))
    }

    pub unsafe fn copy_add_descriptor(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        descriptor: Ptr<Descriptor>,
        flag: TransitionFlag,
    ) -> Handle_2<Self> {
        let descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
        let nof = map.number_of_own_descriptors();
        // Share descriptors only if map owns descriptors and is not an initial map
        // or a special transition (such as an elements kind transition or integrity
        // level transition).
        if matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && map.owns_descriptors()
            && !is_undefined(map.get_back_pointer())
            && cast::<Self, HeapObject, _, Tagged<Self>>(map.get_back_pointer()).number_of_own_descriptors() != nof
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
        {
            return Self::share_descriptor(isolate, map, descriptors, descriptor);
        }
        let new_descriptors = DescriptorArray::copy_up_to(isolate, descriptors, nof, 1, false);
        new_descriptors.append(descriptor);
        let init_map = move |new_map: DirectHandle<Self>| {
            if matches!(descriptor.get_details().location(), PropertyLocation::Field) {
                new_map.account_added_property_field();
            }
        };
        Self::copy_replace_descriptors_closure_3(
            isolate,
            map,
            new_descriptors,
            flag,
            init_map,
            MaybeDirectHandle::from_direct_handle(descriptor.get_key()),
            c"CopyAddDescriptor".p(),
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
        )
    }

    pub unsafe fn copy_insert_descriptor(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        descriptor: Ptr<Descriptor>,
        flag: TransitionFlag,
    ) -> Handle_2<Self> {
        let old_descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
        // We replace the key if it is already present.
        let index = old_descriptors.search_with_cache(isolate, descriptor.get_key().deref(), map.deref());
        if index.is_found() {
            return Self::copy_replace_descriptor(isolate, map, old_descriptors, descriptor, index, flag);
        }
        Self::copy_add_descriptor(isolate, map, descriptor, flag)
    }

    pub unsafe fn copy_replace_descriptor(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        descriptor: Ptr<Descriptor>,
        insertion_index: InternalIndex,
        flag: TransitionFlag,
    ) -> Handle_2<Self> {
        let key = descriptor.get_key();
        // DCHECK_EQ(*key, descriptors->GetKey(insertion_index));
        // This function does not support replacing property fields as
        // that would break property field counters.
        rt::dcheck!(!matches!(descriptor.get_details().location(), PropertyLocation::Field));
        // DCHECK_NE(PropertyLocation::kField, descriptors->get_details(insertion_index).location());
        let new_descriptors =
            DescriptorArray::copy_up_to(isolate, descriptors, map.number_of_own_descriptors(), 0, false);
        new_descriptors.replace(insertion_index, descriptor);
        let simple_flag: TransitionKindFlag =
            if insertion_index.as_int() == descriptors.number_of_descriptors() as i32 - 1 {
                TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION
            } else {
                TransitionKindFlag::PROPERTY_TRANSITION
            };
        Self::copy_replace_descriptors(
            isolate,
            map,
            new_descriptors,
            flag,
            MaybeDirectHandle::from_direct_handle(key),
            c"CopyReplaceDescriptor".p(),
            simple_flag,
        )
    }

    /// Computes a hash value for this map, to be used e.g. in HashTables. The
    /// prototype value should be either the Map's prototype or another prototype
    /// in case the hash is supposed to be computed for a copy of this map with a
    /// changed prototype value.
    pub unsafe fn hash(&self, isolate: Ptr<Isolate>, prototype: TaggedHeapObject) -> i32 {
        // Hash the prototype, instance type and bit_field2, mixing their bits before
        // NormalizedMapCache reduces the hash to a cache index.

        let prototype_hash: i32 = if is_null(prototype) {
            // No identity hash for null, so just pick a random number.
            1
        } else {
            let receiver = cast::<JSReceiver, HeapObject, _, Tagged<JSReceiver>>(prototype);
            receiver.get_or_create_identity_hash(isolate).value()
        };
        let hash = Hasher::combine_with_3_args_3(
            prototype_hash,
            Ptr::to(&mut (self.bit_field2().to_value() as i32)),
            Ptr::to(&mut (self.instance_type() as i32)),
        );
        (hash & 0x7FFFFFFF) as i32
    }
}

pub unsafe fn check_equivalent_modulo_proto(first: Tagged<Map>, second: Tagged<Map>) -> bool {
    first.get_constructor_raw().eq(second.get_constructor_raw().base)
        && first.instance_type() == second.instance_type()
        && first.bit_field().to_value() == second.bit_field().to_value()
        && first.is_extensible() == second.is_extensible()
        && first.new_target_is_base() == second.new_target_is_base()
}

impl Map {
    pub unsafe fn equivalent_to_for_transition(
        &self,
        other: Tagged<Self>,
        cmode: ConcurrencyMode,
        new_prototype: DirectHandle<HeapObject>,
        new_instance_type: optional_2<u16>,
    ) -> bool {
        let _cmp = cmp_eq_impl_lhs_object_object(self.get_constructor(), other.get_constructor());
        rt::check!(_cmp, v8_fatal, c"GetConstructor() == other->GetConstructor()");
        if new_instance_type.to_bool() {
            if *new_instance_type.deref_mut() != other.instance_type() {
                return false;
            }
        } else if self.instance_type() != other.instance_type() {
            return false;
        }
        if self.bit_field().to_value() != other.bit_field().to_value() {
            return false;
        }
        if new_prototype.is_null() {
            if self.prototype().base.base.ne(other.prototype().base.base) {
                return false;
            }
        } else if new_prototype.deref_heap_object().base.ne(other.prototype().base.base) {
            return false;
        }
        if self.new_target_is_base() != other.new_target_is_base() {
            return false;
        }
        true
    }

    pub unsafe fn equivalent_to_for_elements_kind_transition(
        &self,
        other: Tagged<Self>,
        cmode: ConcurrencyMode,
    ) -> bool {
        if !self.equivalent_to_for_transition(other, cmode, DirectHandle::new(), optional_2::new()) {
            return false;
        }
        true
    }

    /// Compares this map to another to see if they describe equivalent objects,
    /// up to the given |elements_kind| and |prototype|. If |mode| is set to
    /// CLEAR_INOBJECT_PROPERTIES, |other| is treated as if it had exactly zero
    /// inobject properties. The "shared" flags of both this map and |other| are
    /// ignored.
    pub unsafe fn equivalent_to_for_normalization(
        &self,
        other: Tagged<Self>,
        elements_kind: ElementsKind,
        other_prototype: TaggedHeapObject,
        mode: PropertyNormalizationMode,
    ) -> bool {
        let properties: i32 = if matches!(mode, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES) {
            0
        } else {
            other.get_in_object_properties()
        };
        // Make sure the elements_kind bits are in bit_field2.
        rt::dcheck!(self.elements_kind() == self.bit_field2().elements_kind());
        let adjusted_other_bit_field2 = other.bit_field2().with_elements_kind(elements_kind);
        check_equivalent_modulo_proto(Tagged::from_ptr(self.p()), other)
            && self.prototype().base.base.eq(other_prototype.base)
            && self.bit_field2().to_value() == adjusted_other_bit_field2.to_value()
            && self.get_in_object_properties() == properties
            && JSObject::get_embedder_field_count_with_map(Tagged::from_ptr(self.p()))
                == JSObject::get_embedder_field_count_with_map(other)
    }

    /// Computes inobject slack for the transition tree starting at this initial
    /// map.
    pub unsafe fn compute_min_object_slack(&self, isolate: Ptr<Isolate>) -> i32 {
        // Has to be an initial map.
        rt::dcheck!(is_undefined(self.get_back_pointer()));
        let mut slack = self.unused_property_fields();
        let transitions = TransitionsAccessor::new(isolate, Tagged::from_ptr(self.p()), false);
        rt::scoped!(
            function<*const __policy_storage, *mut Tagged<Self>>,
            callback = rt::function!({
                let slack = slack.p();
                move |map: *mut Tagged<Self>| {
                    let map = *map;
                    *slack.m() = *min(slack, Ptr::to(&mut map.unused_property_fields()));
                }
            })
        );
        transitions.traverse_transition_tree(callback.p());
        slack
    }

    pub unsafe fn set_instance_descriptors_i32(
        &self,
        descriptors: Tagged<DescriptorArray>,
        number_of_own_descriptors: i32,
        barrier_mode: WriteBarrierMode,
    ) {
        rt::dcheck!(
            !matches!(barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER)
                || HeapLayout::in_read_only_space(descriptors.base)
        );
        self.set_instance_descriptors(descriptors, RELEASE_STORE, barrier_mode);
        self.set_number_of_own_descriptors(number_of_own_descriptors);
    }

    /// PrototypeInfo is created lazily using this helper (which installs it on
    /// the given prototype's map).
    pub unsafe fn get_or_create_prototype_info(
        prototype: DirectHandle<JSReceiver>,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<PrototypeInfo> {
        // DCHECK(is_any_object_that_can_be_tracked_as_prototype(*prototype));
        let mut prototype_info = <Tagged<PrototypeInfo>>::new();
        if prototype.map().try_get_prototype_info(prototype_info.p()) {
            return direct_handle_tagged(prototype_info, isolate);
        }
        let proto_info = isolate.factory().new_prototype_info();
        if V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
            let mut closure_infos = <Tagged<PrototypeSharedClosureInfo>>::new();
            if prototype.map().try_get_prototype_shared_closure_info(closure_infos.p()) {
                proto_info.set_prototype_shared_closure_info(
                    TaggedUnion::from_tagged(closure_infos),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        prototype.map().set_prototype_info(
            TaggedUnionPrototypeInfo::from_tagged(proto_info.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        proto_info
    }

    pub unsafe fn get_or_create_prototype_info_map(
        prototype_map: DirectHandle<Self>,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<PrototypeInfo> {
        let maybe_proto_info = prototype_map.prototype_info().base;
        if is_prototype_info(maybe_proto_info) {
            return direct_handle_tagged(
                cast::<PrototypeInfo, Object, _, Tagged<PrototypeInfo>>(maybe_proto_info),
                isolate,
            );
        }
        let proto_info = isolate.factory().new_prototype_info();
        if V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
            let mut closure_infos = <Tagged<PrototypeSharedClosureInfo>>::new();
            if prototype_map.try_get_prototype_shared_closure_info(closure_infos.p()) {
                proto_info.set_prototype_shared_closure_info(
                    TaggedUnion::from_tagged(closure_infos),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        prototype_map.set_prototype_info(
            TaggedUnionPrototypeInfo::from_tagged(proto_info.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        proto_info
    }

    pub unsafe fn set_should_be_fast_prototype_map(map: DirectHandle<Self>, value: bool, isolate: Ptr<Isolate>) {
        // DCHECK(map->is_prototype_map());
        if value == false && !map.has_prototype_info() {
            // "False" is the implicit default value, so there's nothing to do.
            return;
        }
        Self::get_or_create_prototype_info_map(map, isolate).set_should_be_fast_map(value);
    }

    /// [prototype chain validity cell]: Associated with a prototype object,
    /// stored in that object's map, indicates that prototype chains through this
    /// object are currently valid. The cell will be invalidated and replaced when
    /// the prototype chain changes. When there's nothing to guard (for example,
    /// when direct prototype is null or Proxy) this function returns Smi
    /// |NO_VALIDITY_CELL_SENTINEL| value.
    /// If |out_prototype_info| is provided then the function sets it to
    /// the PrototypeInfo object that corresponds to validity cell's owner.
    pub unsafe fn get_or_create_prototype_chain_validity_cell(
        map: DirectHandle<Self>,
        isolate: Ptr<Isolate>,
        out_prototype_info: Ptr<DirectHandle<PrototypeInfo>>,
    ) -> Handle<Union<Smi, Cell>> {
        let mut holder_map = <Tagged<Self>>::new();
        if !Self::try_get_validity_cell_holder_map(map.deref(), isolate, holder_map.p()) {
            // Prototype value is not a JSObject.
            return Handle::from_handle_smi(handle(Self::NO_VALIDITY_CELL_SENTINEL, isolate));
        }
        let validity_cell_holder_map = direct_handle_tagged::<Self, _, Handle_2<Self>>(holder_map, isolate);
        // Ensure the prototype is registered with its own prototypes so its cell
        // will be invalidated when necessary.
        JSObject::lazy_register_prototype_user(validity_cell_holder_map, isolate);
        if !out_prototype_info.is_null() {
            *out_prototype_info.m() = Self::get_or_create_prototype_info_map(validity_cell_holder_map, isolate);
        }
        let maybe_cell = validity_cell_holder_map.prototype_validity_cell(RELAXED_LOAD).base;
        // Return existing cell if it's still valid.
        if maybe_cell.ne(Self::NO_VALIDITY_CELL_SENTINEL.base) {
            let cell = cast::<Cell, Object, _, Tagged<Cell>>(maybe_cell);
            if cell.maybe_value().ne(Self::PROTOTYPE_CHAIN_INVALID.base) {
                return Handle::from_handle(handle::<_, Handle_2<Cell>>(cell, isolate));
            }
        }
        // Otherwise create a new cell.
        let cell = isolate.factory().new_cell();
        'once: {
            let meta_map = validity_cell_holder_map.map();
            if !is_meta_map(meta_map) {
                // DCHECK(is_wasm_custom_map(*validity_cell_holder_map));
                cell.set_maybe_value(
                    TaggedUnion::from_tagged_weak(make_weak(
                        cast::<WasmCustomMap, Self, _, DirectHandle<WasmCustomMap>>(validity_cell_holder_map)
                            .native_context_for_wrapper(),
                    )),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                break 'once;
            }
            rt::dcheck!(is_meta_map(meta_map));
            // The meta map's context slot is Null for the RO meta map (shared
            // across all contexts). Legacy code reinterpret-loaded the slot as
            // NativeContext and MakeWeak'd it; since Null is immortal the
            // resulting weak reference never clears. Preserve that: store the
            // weak reference when there's a real context, store Null directly
            // otherwise.
            // TODO(jgruber): The RO path produces an effectively immortal cell.
            // Consider returning NO_VALIDITY_CELL_SENTINEL earlier for RO-meta-map
            // holders instead of creating a cell at all.
            let maybe_context = meta_map.raw_native_context_or_null();
            if is_native_context(maybe_context) {
                cell.set_maybe_value(
                    TaggedUnion::from_tagged_weak(make_weak(cast::<NativeContext, Object, _, Tagged<NativeContext>>(
                        maybe_context,
                    ))),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                rt::dcheck!(is_null_object(maybe_context));
                cell.set_maybe_value(
                    TaggedUnion::from_tagged_object(maybe_context),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        validity_cell_holder_map.set_prototype_validity_cell(
            TaggedUnion::from_tagged(cell.deref()),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Handle::from_handle(cell)
    }

    pub unsafe fn set_prototype_isolate(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
        enable_prototype_setup_mode: bool,
    ) {
        if is_js_object_that_can_be_tracked_as_prototype_heap_object(prototype.deref_2().base) {
            let prototype_jsobj = cast::<JSObject, JSPrototype, _, DirectHandle<JSObject>>(prototype);
            JSObject::optimize_as_prototype(prototype_jsobj, enable_prototype_setup_mode);
            // DCHECK(is_null(*prototype) || is_js_proxy(*prototype) || is_wasm_object(*prototype) ||
            //     HeapLayout::in_writable_shared_space(*prototype));
        }
        if is_js_interceptor_map(map.deref()) && map.prototype().base.base.ne(prototype.deref_2().base.base) {
            cast::<JSInterceptorMap, Self, _, Tagged<JSInterceptorMap>>(map.deref()).set_fast_case_validity_cell(
                Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).invalid_prototype_validity_cell()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let wb_mode: WriteBarrierMode = if is_null(prototype.deref_2().base) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        map.set_prototype(prototype.deref_2(), wb_mode);
    }

    /// Starts the tracking by initializing object constructions countdown counter.
    pub unsafe fn start_inobject_slack_tracking(&self) {
        rt::dcheck!(!self.is_inobject_slack_tracking_in_progress());
        if self.unused_property_fields() == 0 {
            return;
        }
        self.set_construction_counter(Self::SLACK_TRACKING_COUNTER_START);
    }

    pub unsafe fn transition_root_map_to_prototype_for_new_object(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) -> Handle_2<Self> {
        // DCHECK(IsUndefined(map->get_back_pointer()));
        // DCHECK_NE(map->prototype(), *prototype);
        let new_map = Self::transition_to_update_prototype(isolate, map, prototype);
        if new_map.get_back_pointer().base.ne(map.deref().base.base) && map.is_inobject_slack_tracking_in_progress() {
            // Advance the construction count on the base map to keep it in sync with
            // the transitioned map.
            map.inobject_slack_tracking_step(isolate);
        }
        new_map
    }

    pub unsafe fn transition_to_update_prototype(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) -> Handle_2<Self> {
        // DCHECK(IsUndefined(map->get_back_pointer()));
        // DCHECK_NE(map->prototype(), *prototype);
        let maybe_map = TransitionsAccessor::get_prototype_transition_isolate(
            isolate,
            map.deref(),
            TaggedObject::from_tagged_impl(prototype.deref_2().base.base),
        );
        let new_map: Handle_2<Self>;
        if maybe_map.to_bool() {
            new_map = handle::<_, Handle_2<Self>>(*maybe_map.deref_mut_2(), isolate);
        } else {
            new_map = Self::copy_for_prototype_transition(isolate, map, prototype);
            if !map.is_detached(isolate) {
                TransitionsAccessor::put_prototype_transition(
                    isolate,
                    map,
                    DirectHandle::from_direct_handle_js_prototype(prototype),
                    DirectHandle::from_handle(new_map),
                );
            }
        }
        // DCHECK_IMPLIES(map->is_inobject_slack_tracking_in_progress(), new_map->is_inobject_slack_tracking_in_progress());
        check_implies!(map.is_inobject_slack_tracking_in_progress(), map.construction_counter() <= new_map.construction_counter(), c"map->IsInobjectSlackTrackingInProgress() implies map->construction_counter() <= new_map->construction_counter()");
        new_map
    }
}

impl NormalizedMapCache {
    pub unsafe fn make(isolate: Ptr<Isolate>) -> DirectHandle<Self> {
        let array = <DirectHandle<WeakFixedArray>>::from_handle(
            isolate.factory().new_weak_fixed_array(Self::ENTRIES, AllocationType::Old),
        );
        cast::<Self, WeakFixedArray, _, _>(array)
    }

    pub unsafe fn get(
        &self,
        isolate: Ptr<Isolate>,
        fast_map: DirectHandle<Map>,
        elements_kind: ElementsKind,
        prototype: TaggedHeapObject,
        mode: PropertyNormalizationMode,
    ) -> MaybeHandle<Map> {
        let value = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            self,
            Self::get_index(isolate, fast_map.deref(), prototype) as u32,
        );
        let mut heap_object = TaggedHeapObject::new();
        if !value.get_heap_object_if_weak_weak(heap_object.p()) {
            return MaybeHandle::new();
        }
        let normalized_map = cast::<Map, HeapObject, _, Tagged<Map>>(heap_object);
        check!(normalized_map.is_dictionary_map(), c"normalized_map->is_dictionary_map()");
        if !normalized_map.equivalent_to_for_normalization(fast_map.deref(), elements_kind, prototype, mode) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(handle::<_, Handle_2<Map>>(normalized_map, isolate))
    }

    pub unsafe fn set(&self, isolate: Ptr<Isolate>, fast_map: DirectHandle<Map>, normalized_map: DirectHandle<Map>) {
        // DCHECK(normalized_map->is_dictionary_map());
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            self,
            Self::get_index(isolate, fast_map.deref(), normalized_map.prototype().base) as u32,
            TaggedUnion::from_tagged_weak(make_weak(normalized_map.deref())),
            DEFAULT_MODE,
        );
    }
}

pub unsafe fn to_string(visitor_id: VisitorId) -> Ptr<i8> {
    match visitor_id {
        VisitorId::VisitBigInt => c"BigInt".p(),
        VisitorId::VisitCoverageInfo => c"CoverageInfo".p(),
        VisitorId::VisitFeedbackMetadata => c"FeedbackMetadata".p(),
        VisitorId::VisitFiller => c"Filler".p(),
        VisitorId::VisitHeapNumber => c"HeapNumber".p(),
        VisitorId::VisitHashSeedWrapper => c"HashSeedWrapper".p(),
        VisitorId::VisitUninitializedHeapNumber => c"UninitializedHeapNumber".p(),
        VisitorId::VisitHole => c"Hole".p(),
        VisitorId::VisitSeqOneByteString => c"SeqOneByteString".p(),
        VisitorId::VisitSeqTwoByteString => c"SeqTwoByteString".p(),
        VisitorId::VisitTurbofanBitsetType => c"TurbofanBitsetType".p(),
        VisitorId::VisitTurbofanOtherNumberConstantType => c"TurbofanOtherNumberConstantType".p(),
        VisitorId::VisitTurbofanRangeType => c"TurbofanRangeType".p(),
        VisitorId::VisitTurboshaftFloat64RangeType => c"TurboshaftFloat64RangeType".p(),
        VisitorId::VisitTurboshaftFloat64SetType => c"TurboshaftFloat64SetType".p(),
        VisitorId::VisitTurboshaftWord32RangeType => c"TurboshaftWord32RangeType".p(),
        VisitorId::VisitTurboshaftWord32SetType => c"TurboshaftWord32SetType".p(),
        VisitorId::VisitTurboshaftWord64RangeType => c"TurboshaftWord64RangeType".p(),
        VisitorId::VisitTurboshaftWord64SetType => c"TurboshaftWord64SetType".p(),
        VisitorId::VisitWasmNull => c"WasmNull".p(),
        VisitorId::VisitAccessorInfo => c"AccessorInfo".p(),
        VisitorId::VisitAllocationSite => c"AllocationSite".p(),
        VisitorId::VisitBytecodeWrapper => c"BytecodeWrapper".p(),
        VisitorId::VisitCallSiteInfo => c"CallSiteInfo".p(),
        VisitorId::VisitCell => c"Cell".p(),
        VisitorId::VisitCodeWrapper => c"CodeWrapper".p(),
        VisitorId::VisitConsString => c"ConsString".p(),
        VisitorId::VisitContext => c"Context".p(),
        VisitorId::VisitContextCell => c"ContextCell".p(),
        VisitorId::VisitCppHeapExternalObject => c"CppHeapExternalObject".p(),
        VisitorId::VisitCppGCManagedBase => c"CppGCManagedBase".p(),
        VisitorId::VisitDataHandler => c"DataHandler".p(),
        VisitorId::VisitDescriptorArray => c"DescriptorArray".p(),
        VisitorId::VisitDoubleStringCache => c"DoubleStringCache".p(),
        VisitorId::VisitEmbedderDataArray => c"EmbedderDataArray".p(),
        VisitorId::VisitEphemeronHashTable => c"EphemeronHashTable".p(),
        VisitorId::VisitExternalString => c"ExternalString".p(),
        VisitorId::VisitFeedbackCell => c"FeedbackCell".p(),
        VisitorId::VisitFeedbackVector => c"FeedbackVector".p(),
        VisitorId::VisitForeign => c"Foreign".p(),
        VisitorId::VisitFreeSpace => c"FreeSpace".p(),
        VisitorId::VisitFunctionTemplateInfo => c"FunctionTemplateInfo".p(),
        VisitorId::VisitInterceptorInfo => c"InterceptorInfo".p(),
        VisitorId::VisitJSApiObject => c"JSApiObject".p(),
        VisitorId::VisitJSArrayBuffer => c"JSArrayBuffer".p(),
        VisitorId::VisitJSDataViewOrRabGsabDataView => c"JSDataViewOrRabGsabDataView".p(),
        VisitorId::VisitJSDate => c"JSDate".p(),
        VisitorId::VisitJSExternalObject => c"JSExternalObject".p(),
        VisitorId::VisitJSFinalizationRegistry => c"JSFinalizationRegistry".p(),
        VisitorId::VisitJSFunction => c"JSFunction".p(),
        VisitorId::VisitJSGlobalProxy => c"JSGlobalProxy".p(),
        VisitorId::VisitJSObject => c"JSObject".p(),
        VisitorId::VisitJSObjectFast => c"JSObjectFast".p(),
        VisitorId::VisitJSProxy => c"JSProxy".p(),
        VisitorId::VisitJSRegExp => c"JSRegExp".p(),
        VisitorId::VisitJSTypedArray => c"JSTypedArray".p(),
        VisitorId::VisitJSWeakCollection => c"JSWeakCollection".p(),
        VisitorId::VisitJSWeakRef => c"JSWeakRef".p(),
        VisitorId::VisitMap => c"Map".p(),
        VisitorId::VisitMegaDomHandler => c"MegaDomHandler".p(),
        VisitorId::VisitNativeContext => c"NativeContext".p(),
        VisitorId::VisitOddball => c"Oddball".p(),
        VisitorId::VisitOnHeapBasicBlockProfilerData => c"OnHeapBasicBlockProfilerData".p(),
        VisitorId::VisitPreparseData => c"PreparseData".p(),
        VisitorId::VisitPropertyArray => c"PropertyArray".p(),
        VisitorId::VisitPropertyCell => c"PropertyCell".p(),
        VisitorId::VisitPrototypeInfo => c"PrototypeInfo".p(),
        VisitorId::VisitPrototypeSharedClosureInfo => c"PrototypeSharedClosureInfo".p(),
        VisitorId::VisitRegExpBoilerplateDescription => c"RegExpBoilerplateDescription".p(),
        VisitorId::VisitRegExpDataWrapper => c"RegExpDataWrapper".p(),
        VisitorId::VisitScopeInfo => c"ScopeInfo".p(),
        VisitorId::VisitSharedFunctionInfo => c"SharedFunctionInfo".p(),
        VisitorId::VisitShortcutCandidate => c"ShortcutCandidate".p(),
        VisitorId::VisitSlicedString => c"SlicedString".p(),
        VisitorId::VisitSmallOrderedHashMap => c"SmallOrderedHashMap".p(),
        VisitorId::VisitSmallOrderedHashSet => c"SmallOrderedHashSet".p(),
        VisitorId::VisitSmallOrderedNameDictionary => c"SmallOrderedNameDictionary".p(),
        VisitorId::VisitSortState => c"SortState".p(),
        VisitorId::VisitSourceTextModule => c"SourceTextModule".p(),
        VisitorId::VisitStruct => c"Struct".p(),
        VisitorId::VisitSwissNameDictionary => c"SwissNameDictionary".p(),
        VisitorId::VisitSymbol => c"Symbol".p(),
        VisitorId::VisitTurbofanHeapConstantType => c"TurbofanHeapConstantType".p(),
        VisitorId::VisitTurbofanUnionType => c"TurbofanUnionType".p(),
        VisitorId::VisitSyntheticModule => c"SyntheticModule".p(),
        VisitorId::VisitThinString => c"ThinString".p(),
        VisitorId::VisitTransitionArray => c"TransitionArray".p(),
        VisitorId::VisitWasmArray => c"WasmArray".p(),
        VisitorId::VisitWasmCustomMap => c"WasmCustomMap".p(),
        VisitorId::VisitWasmFuncRef => c"WasmFuncRef".p(),
        VisitorId::VisitWasmGlobalObject => c"WasmGlobalObject".p(),
        VisitorId::VisitWasmInstanceObject => c"WasmInstanceObject".p(),
        VisitorId::VisitWasmMemoryObject => c"WasmMemoryObject".p(),
        VisitorId::VisitWasmResumeData => c"WasmResumeData".p(),
        VisitorId::VisitWasmStruct => c"WasmStruct".p(),
        VisitorId::VisitWasmSuspendingObject => c"WasmSuspendingObject".p(),
        VisitorId::VisitWasmContinuationObject => c"WasmContinuationObject".p(),
        VisitorId::VisitWasmFastApiCallData => c"WasmFastApiCallData".p(),
        VisitorId::VisitWasmStackObject => c"WasmStackObject".p(),
        VisitorId::VisitWasmStringViewIter => c"WasmStringViewIter".p(),
        VisitorId::VisitWasmTableObject => c"WasmTableObject".p(),
        VisitorId::VisitWasmTagObject => c"WasmTagObject".p(),
        VisitorId::VisitWasmTypeInfo => c"WasmTypeInfo".p(),
        VisitorId::VisitWeakCell => c"WeakCell".p(),
        VisitorId::VisitArrayList => c"ArrayList".p(),
        VisitorId::VisitByteArray => c"ByteArray".p(),
        VisitorId::VisitClosureFeedbackCellArray => c"ClosureFeedbackCellArray".p(),
        VisitorId::VisitFixedArray => c"FixedArray".p(),
        VisitorId::VisitFixedDoubleArray => c"FixedDoubleArray".p(),
        VisitorId::VisitObjectBoilerplateDescription => c"ObjectBoilerplateDescription".p(),
        VisitorId::VisitRegExpMatchInfo => c"RegExpMatchInfo".p(),
        VisitorId::VisitScriptContextTable => c"ScriptContextTable".p(),
        VisitorId::VisitSloppyArgumentsElements => c"SloppyArgumentsElements".p(),
        VisitorId::VisitWeakArrayList => c"WeakArrayList".p(),
        VisitorId::VisitWeakFixedArray => c"WeakFixedArray".p(),
        VisitorId::VisitWeakHomomorphicFixedArray => c"WeakHomomorphicFixedArray".p(),
        VisitorId::VisitBytecodeArray => c"BytecodeArray".p(),
        VisitorId::VisitCode => c"Code".p(),
        VisitorId::VisitDebugInfo => c"DebugInfo".p(),
        VisitorId::VisitInstructionStream => c"InstructionStream".p(),
        VisitorId::VisitInterpreterData => c"InterpreterData".p(),
        VisitorId::VisitUncompiledDataWithPreparseData => c"UncompiledDataWithPreparseData".p(),
        VisitorId::VisitUncompiledDataWithoutPreparseData => c"UncompiledDataWithoutPreparseData".p(),
        VisitorId::VisitUncompiledDataWithPreparseDataAndJob => c"UncompiledDataWithPreparseDataAndJob".p(),
        VisitorId::VisitUncompiledDataWithoutPreparseDataWithJob => c"UncompiledDataWithoutPreparseDataWithJob".p(),
        VisitorId::VisitSharedFunctionInfoWrapper => c"SharedFunctionInfoWrapper".p(),
        VisitorId::VisitProtectedFixedArray => c"ProtectedFixedArray".p(),
        VisitorId::VisitProtectedWeakFixedArray => c"ProtectedWeakFixedArray".p(),
        VisitorId::VisitTrustedByteArray => c"TrustedByteArray".p(),
        VisitorId::VisitTrustedFixedArray => c"TrustedFixedArray".p(),
        VisitorId::VisitTrustedForeign => c"TrustedForeign".p(),
        VisitorId::VisitTrustedWeakFixedArray => c"TrustedWeakFixedArray".p(),
        VisitorId::VisitAtomRegExpData => c"AtomRegExpData".p(),
        VisitorId::VisitIrRegExpData => c"IrRegExpData".p(),
        VisitorId::VisitRegExpData => c"RegExpData".p(),
        VisitorId::VisitWasmImportData => c"WasmImportData".p(),
        VisitorId::VisitWasmCapiFunctionData => c"WasmCapiFunctionData".p(),
        VisitorId::VisitWasmDispatchTable => c"WasmDispatchTable".p(),
        VisitorId::VisitWasmDispatchTableForImports => c"WasmDispatchTableForImports".p(),
        VisitorId::VisitWasmExportedFunctionData => c"WasmExportedFunctionData".p(),
        VisitorId::VisitWasmInternalFunction => c"WasmInternalFunction".p(),
        VisitorId::VisitWasmTrustedInstanceData => c"WasmTrustedInstanceData".p(),
        VisitorId::VisitWasmSuspenderObject => c"WasmSuspenderObject".p(),
        VisitorId::DataOnlyVisitorIdCount => c"DataOnlyVisitorIdCount".p(),
        VisitorId::VisitorIdCount => c"VisitorIdCount".p(),
    }
}
