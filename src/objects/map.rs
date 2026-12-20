// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-inl.h, src/objects/map.cc, src/objects/map.h

use std::ptr;
use crate::instance_types;
use crate::include::v8_internal::Internals;
use crate::lib::algorithm::min;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBitsEx, AtomicMapBits1, AtomicMapBits3, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, __atomic_base, atomic,
};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::type_traits::CallWithArgs;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_29, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_20,
    BIT_FIELD_SHIFT_21, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24, BIT_FIELD_SHIFT_25,
    BIT_FIELD_SHIFT_26, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_29, BIT_FIELD_SHIFT_3,
    BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SIZE_10, BitField,
};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{
    check, check_eq, check_implies, check_le_2, check_le_3, check_lt, cmp_le_impl_i32_lhs, cmp_lt_impl,
    cmp_lt_impl_lhs, unreachable, v8_fatal,
};
use crate::src::base::numerics::safe_conversions::checked_cast_u8_i32;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::assert_scope::{AllowJSObjectModification, DisallowDeoptimization, DisallowGarbageCollection};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationType, ConcurrencyMode, ExtendedMapKind, HeapObjectReferenceType, MAX_UINT8,
    RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, StoreOrigin,
    TAGGED_SIZE, TAGGED_SIZE_LOG2, is_concurrent,
};
use crate::src::copies::base::logging::{cmp_eq_impl_object_object, cmp_ge_impl_instance_type};
use crate::src::copies::base::macros::is_aligned_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::AllowFrom;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::objects;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{
    cast, is_union_tagged, try_cast, unchecked_cast_2, unchecked_cast_heap_object, unchecked_cast_ptr,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dependent_code::{DependentCode, DependentCode_2};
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
    CastTraitsMap, HeapObject, eq_tagged_impl, is_accessor_pair, is_dependent_code, is_map, is_map_heap_object,
    is_native_context, is_prototype_info, is_weak_fixed_array_heap_object,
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
use crate::src::objects::slots::SLOT_DATA_SIZE_U32;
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
    pub instance_size_in_words: atomic<u8, AtomicBaseTrue<u8>>,
    pub inobject_properties_start_or_constructor_function_index: atomic<u8, AtomicBaseTrue<u8>>,
    pub used_or_unused_instance_size_in_words: atomic<u8, AtomicBaseTrue<u8>>,
    pub visitor_id: atomic<u8, AtomicBaseTrue<u8>>,
    pub instance_type: atomic<u16, AtomicBaseTrue<u16>>,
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

///
/// Bit field 2.
///
/// Bit positions for |bit_field2|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapBits2 {
    pub base: BitFieldGroup<MapBits2, u8>,
}

impl MapBits2 {
    #[inline]
    pub unsafe fn elements_kind(self) -> ElementsKind { self.base.get::<ElementsKind, 2, 6, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_elements_kind(self, value: ElementsKind) -> Self {
        self.base.with::<_, 2, 6, 0, 0, { BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND }, 0, 0>(value)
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

impl MapBits3 {
    #[inline]
    pub unsafe fn enum_length(self) -> i32 {
        self.base.get::<i32, 0, 10, { <BitField<i32, 0, 10>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_enum_length(self, value: i32) -> Self {
        self.base.with_i32::<0, 10, { <BitField<i32, 0, 10>>::MASK_I32 }, { <BitField<i32, 0, 10>>::MAX }, { BIT_FIELD_SHIFT_0 }>(value)
    }

    #[inline]
    pub unsafe fn number_of_own_descriptors(self) -> i32 {
        self.base.get::<i32, 10, 10, { <BitField<i32, 10, 10>>::MASK_I32 }, { BIT_FIELD_SHIFT_10 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_number_of_own_descriptors(self, value: i32) -> Self {
        self.base.with_i32::<10, 10, { <BitField<i32, 10, 10>>::MASK_I32 }, { <BitField<i32, 10, 10>>::MAX }, { BIT_FIELD_SHIFT_10 }>(value)
    }

    #[inline]
    pub unsafe fn is_dictionary_map(self) -> bool {
        self.base.get::<bool, 21, 1, { <BitField<bool, 21, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_dictionary_map(self, value: bool) -> Self {
        self.base.with::<_, 21, 1, { <BitField<bool, 21, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_21 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_owns_descriptors(self, value: bool) -> Self {
        self.base.with::<_, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_22 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_in_retained_map_list(self, value: bool) -> Self {
        self.base.with::<_, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_23 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_deprecated(self, value: bool) -> Self {
        self.base.with::<_, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_24 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_unstable(self) -> bool {
        self.base.get::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_unstable(self, value: bool) -> Self {
        self.base.with::<_, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_25 }, 0, 0, 0>(value)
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
    pub unsafe fn instance_type(this: *const Self) -> InstanceType {
        // TODO(solanes, v8:7790, v8:11353, v8:11945): Make this and the setter
        // non-atomic when TSAN sees the map's store synchronization.
        __atomic_base::load(&raw const (*this).instance_type.base.base, MEMORY_ORDER_RELAXED)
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
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle<JSPrototype>,
        mode: PropertyNormalizationMode,
        use_cache: bool,
        reason: *const i8,
    ) -> Handle<Self> {
        Self::normalize_instance_type_bool(
            isolate,
            map,
            Self::instance_type(map.arrow().arrow().arrow()),
            new_elements_kind,
            new_prototype,
            mode,
            use_cache,
            reason,
        )
    }

    #[inline]
    pub unsafe fn normalize_instance_type(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        new_instance_type: InstanceType,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle<JSPrototype>,
        mode: PropertyNormalizationMode,
        reason: *const i8,
    ) -> Handle<Self> {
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
    pub instance_size_in_words: atomic<u8, AtomicBaseTrue<u8>>,
    pub inobject_properties_start_or_constructor_function_index: atomic<u8, AtomicBaseTrue<u8>>,
    pub used_or_unused_instance_size_in_words: atomic<u8, AtomicBaseTrue<u8>>,
    pub visitor_id: atomic<u8, AtomicBaseTrue<u8>>,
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

impl BitsEx {
    #[inline]
    pub unsafe fn map_kind(self) -> ExtendedMapKind { self.base.get::<ExtendedMapKind, 0, 3, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_map_kind(self, value: ExtendedMapKind) -> Self {
        self.base.with::<_, 0, 3, 0, 0, { BitField::<ExtendedMapKind, 0, 3, u8>::MASK_EXTENDED_MAP_KIND }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn map_size_in_words(self) -> u8 { self.base.get::<u8, 3, 5, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_map_size_in_words(self, value: u8) -> Self {
        self.base.with::<_, 3, 5, 0, 0, { BitField::<u8, 3, 5, u8>::MASK_U8 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u8(p1: u8) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u8>::new() } }
}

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
    pub unsafe fn instance_descriptors(this: *const Self) -> Tagged<DescriptorArray> {
        let value = cast::<DescriptorArray, Union<DescriptorArray, WasmStruct>, _, Tagged<DescriptorArray>>(
            (*this).instance_descriptors.load_2(),
        );
        // Fetching the instance descriptors of a Wasm map is safe as long as
        // that's the empty descriptor array (and not a Custom Descriptor).
        // DCHECK(!is_wasm_struct_map(this) || HeapLayout::in_read_only_space(value));
        value
    }

    #[inline]
    pub unsafe fn set_custom_descriptor(this: *mut Self, value: Tagged<WasmStruct>, mode: WriteBarrierMode) {
        // DCHECK(is_wasm_struct_map(this));
        TaggedMember::store_heap_object_ptr(
            &raw mut (*this).instance_descriptors,
            this as *mut HeapObject,
            <TaggedUnion<Union<DescriptorArray, WasmStruct>>>::from_tagged(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn instance_descriptors_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> Tagged<DescriptorArray> {
        cast::<DescriptorArray, Union<DescriptorArray, WasmStruct>, _, _>(TaggedMember::acquire_load::<
            TaggedUnion<Union<DescriptorArray, WasmStruct>>,
        >(
            &raw const (*this).instance_descriptors
        ))
    }

    /// Use the high-level instance_descriptors/SetInstanceDescriptors instead.
    #[inline]
    pub unsafe fn set_instance_descriptors(
        this: *mut Self,
        value: Tagged<DescriptorArray>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::release_store(
            &raw mut (*this).instance_descriptors,
            this as *mut HeapObject,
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
        this: *const Self,
    ) -> TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        (*this).transitions_or_prototype_info.load_4()
    }

    #[inline]
    pub unsafe fn set_raw_transitions(
        this: *mut Self,
        value: TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::store_heap_object_ptr_3(
            &raw mut (*this).transitions_or_prototype_info,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_transitions_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedMember::acquire_load(&raw const (*this).transitions_or_prototype_info)
    }

    #[inline]
    pub unsafe fn set_raw_transitions_release_store_tag(
        this: *mut Self,
        value: TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::release_store(
            &raw mut (*this).transitions_or_prototype_info,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [prototype]: implicit prototype object.
    #[inline]
    pub unsafe fn prototype(this: *const Self) -> TaggedUnion<JSPrototype> { (*this).prototype.load_2() }

    /// [prototype]: implicit prototype object.
    #[inline]
    pub unsafe fn set_prototype(this: *mut Self, value: TaggedUnion<JSPrototype>, mode: WriteBarrierMode) {
        // DCHECK(IsNull(value) || is_js_proxy(value) || is_wasm_object(value) || (is_js_object(value) &&
        //     (HeapLayout::in_writable_shared_space(value) || value->map()->is_prototype_map())));
        TaggedMember::store_heap_object_ptr(&raw mut (*this).prototype, this as *mut HeapObject, value, mode);
    }

    /// [prototype_info]: Per-prototype metadata. Aliased with transitions
    /// (which prototype maps don't have).
    #[inline]
    // DCHECK(this->is_prototype_map() || is_any_wasm_object_map(this));
    pub unsafe fn prototype_info(this: *const Self) -> TaggedUnionPrototypeInfo {
        cast::<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, UnionTransitionArray, _, _>(
            (*this).transitions_or_prototype_info.load_4(),
        )
    }

    #[inline]
    pub unsafe fn prototype_info_with_acquire_load_tag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedUnionPrototypeInfo {
        cast::<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, UnionTransitionArray, _, _>(
            TaggedMember::acquire_load::<
                TaggedUnion<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(&raw const (*this).transitions_or_prototype_info),
        )
    }

    #[inline]
    pub unsafe fn set_prototype_info(
        this: *mut Self,
        value: TaggedUnionPrototypeInfo,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::release_store(&raw mut (*this).transitions_or_prototype_info, this as *mut HeapObject, TaggedUnion::<UnionTransitionArray, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union(value), mode);
    }

    /// Sets prototype and constructor fields to null.
    #[inline]
    pub unsafe fn init_prototype_and_constructor_or_back_pointer(this: *mut Self, roots: ReadOnlyRoots) {
        let null = roots.null_value().base.base;
        <TaggedMember<Object>>::store_object(
            &raw mut (*this).constructor_or_back_pointer_or_native_context,
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(null.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        TaggedMember::store_heap_object_ptr(
            &raw mut (*this).prototype,
            this as *mut HeapObject,
            cast::<JSPrototype, HeapObject, _, TaggedUnion<JSPrototype>>(null),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// As above, but safe to call during early RO-heap bootstrapping
    /// where get_read_only_roots (used by Cast's IsNull) is not yet usable.
    #[inline]
    pub unsafe fn init_prototype_and_constructor_or_back_pointer_during_bootstrap(
        this: *mut Self,
        roots: ReadOnlyRoots,
    ) {
        let null = roots.null_value().base.base;
        <TaggedMember<Object>>::store_object(
            &raw mut (*this).constructor_or_back_pointer_or_native_context,
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(null.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // UncheckedCast because Cast<JSPrototype>'s IsNull check goes through
        // get_read_only_roots() which is not yet usable during early RO-heap
        // initialization.
        TaggedMember::store_heap_object_ptr(
            &raw mut (*this).prototype,
            this as *mut HeapObject,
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
    pub unsafe fn is_extended_map(this: *const Self) -> bool {
        // |bit_field| fields.
        // Concurrent access to |is_extended_map| is explicitly allowlisted here.
        // It is never modified after the map is setup but it's being read by concurrent
        // marker when pointer compression is enabled.
        Self::relaxed_bit_field(this).base.get::<bool, 6, 1, 0, 0, { BitField::<bool, 6, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_is_extended_map(this: *mut Self, value: bool) {
        // |bit_field| fields.
        // Concurrent access to |is_extended_map| is explicitly allowlisted here.
        // It is never modified after the map is setup but it's being read by concurrent
        // marker when pointer compression is enabled.
        Self::set_relaxed_bit_field(
            this,
            Self::relaxed_bit_field(this)
                .base
                .with::<_, 6, 1, 0, { BIT_FIELD_SHIFT_6 }, { BitField::<bool, 6, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// Tells whether the instance has a [[Call]] internal method.
    /// This property is implemented according to ES6, section 7.2.3.
    /// These are fine to be written as non-atomic since we don't have data races.
    /// However, they have to be read atomically from the background since the
    /// |bit_field| as a whole can mutate when using the above setters.
    #[inline]
    pub unsafe fn is_callable(this: *const Self) -> bool {
        // These are fine to be written as non-atomic since we don't have data races.
        // However, they have to be read atomically from the background since the
        // |bit_field| as a whole can mutate when using the above setters.
        Self::relaxed_bit_field(this).base.get::<bool, 0, 1, 0, 0, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_is_callable(this: *mut Self, value: bool) {
        // These are fine to be written as non-atomic since we don't have data races.
        // However, they have to be read atomically from the background since the
        // |bit_field| as a whole can mutate when using the above setters.
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<_, 0, 1, 0, { BIT_FIELD_SHIFT_0 }, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// Records and queries whether the instance has a named interceptor.
    #[inline]
    pub unsafe fn has_named_interceptor(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get::<bool, 2, 1, 0, 0, { BitField::<bool, 2, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_has_named_interceptor(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<_, 2, 1, 0, { BIT_FIELD_SHIFT_2 }, { BitField::<bool, 2, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// Records and queries whether the instance has an indexed interceptor.
    #[inline]
    pub unsafe fn has_indexed_interceptor(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get::<bool, 4, 1, 0, 0, { BitField::<bool, 4, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_has_indexed_interceptor(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<_, 4, 1, 0, { BIT_FIELD_SHIFT_4 }, { BitField::<bool, 4, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// Tells whether the instance is undetectable.
    /// An undetectable object is a special class of JSObject: 'typeof' operator
    /// returns undefined, ToBoolean returns false. Otherwise it behaves like
    /// a normal JS object.  It is useful for implementing undetectable
    /// document.all in Firefox & Safari.
    /// See https://bugzilla.mozilla.org/show_bug.cgi?id=248549.
    #[inline]
    pub unsafe fn is_undetectable(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get::<bool, 1, 1, 0, 0, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_is_undetectable(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<_, 1, 1, 0, { BIT_FIELD_SHIFT_1 }, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// Tells whether the instance needs security checks when accessing its
    /// properties.
    #[inline]
    pub unsafe fn is_access_check_needed(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get::<bool, 3, 1, 0, 0, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_is_access_check_needed(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<_, 3, 1, 0, { BIT_FIELD_SHIFT_3 }, { BitField::<bool, 3, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// Tells whether the instance has a [[Construct]] internal method.
    /// This property is implemented according to ES6, section 7.2.4.
    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get::<bool, 5, 1, 0, 0, { BitField::<bool, 5, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_is_constructor(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<_, 5, 1, 0, { BIT_FIELD_SHIFT_5 }, { BitField::<bool, 5, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// |bit_field2| fields.
    #[inline]
    pub unsafe fn new_target_is_base(this: *const Self) -> bool {
        // |bit_field2| fields.
        Self::bit_field2(this).base.get::<bool, 0, 1, 0, 0, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_new_target_is_base(this: *mut Self, value: bool) {
        // |bit_field2| fields.
        Self::set_bit_field2(
            this,
            Self::bit_field2(this)
                .base
                .with::<_, 0, 1, 0, { BIT_FIELD_SHIFT_0 }, { BitField::<bool, 0, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_immutable_proto(this: *const Self) -> bool {
        Self::bit_field2(this).base.get::<bool, 1, 1, 0, 0, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0>()
    }

    #[inline]
    pub unsafe fn set_is_immutable_proto(this: *mut Self, value: bool) {
        Self::set_bit_field2(
            this,
            Self::bit_field2(this)
                .base
                .with::<_, 1, 1, 0, { BIT_FIELD_SHIFT_1 }, { BitField::<bool, 1, 1, u8>::MASK_BOOL }, 0, 0>(value),
        );
    }

    /// |bit_field3| fields.
    #[inline]
    pub unsafe fn owns_descriptors(this: *const Self) -> bool {
        // |bit_field3| fields.
        Self::relaxed_bit_field3(this).base.get::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_owns_descriptors(this: *mut Self, value: bool) {
        // |bit_field3| fields.
        Self::set_relaxed_bit_field3(
            this,
            Self::relaxed_bit_field3(this)
                .base
                .with::<_, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_22 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_deprecated(this: *const Self) -> bool {
        Self::release_acquire_bit_field3(this)
            .base
            .get::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_deprecated(this: *mut Self, value: bool) {
        Self::set_release_acquire_bit_field3(
            this,
            Self::release_acquire_bit_field3(this)
                .base
                .with::<_, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_24 }, 0, 0, 0>(value),
        );
    }

    /// Whether the instance has been added to the retained map list by
    /// Heap::add_retained_map.
    #[inline]
    pub unsafe fn is_in_retained_map_list(this: *const Self) -> bool {
        Self::relaxed_bit_field3(this).base.get::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_in_retained_map_list(this: *mut Self, value: bool) {
        Self::set_relaxed_bit_field3(
            this,
            Self::relaxed_bit_field3(this)
                .base
                .with::<_, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_23 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_prototype_map(this: *const Self) -> bool {
        Self::release_acquire_bit_field3(this)
            .base
            .get::<bool, 20, 1, { <BitField<bool, 20, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_prototype_map(this: *mut Self, value: bool) {
        Self::set_release_acquire_bit_field3(
            this,
            Self::release_acquire_bit_field3(this)
                .base
                .with::<_, 20, 1, { <BitField<bool, 20, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_20 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_migration_target(this: *const Self) -> bool {
        Self::relaxed_bit_field3(this).base.get::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_migration_target(this: *mut Self, value: bool) {
        Self::set_relaxed_bit_field3(
            this,
            Self::relaxed_bit_field3(this)
                .base
                .with::<_, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_26 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_extensible(this: *const Self) -> bool {
        Self::relaxed_bit_field3(this).base.get::<bool, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_extensible(this: *mut Self, value: bool) {
        Self::set_bit_field3(
            this,
            Self::bit_field3(this)
                .base
                .with::<_, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_27 }, 0, 0, 0>(value),
        );
    }

    /// Tells whether the instance with this map may have properties for
    /// interesting symbols on it.
    /// An "interesting symbol" is one for which Name::is_interesting()
    /// returns true, i.e. a well-known symbol like @@toStringTag.
    #[inline]
    pub unsafe fn may_have_interesting_properties(this: *const Self) -> bool {
        Self::bit_field3(this).base.get::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_may_have_interesting_properties(this: *mut Self, value: bool) {
        Self::set_bit_field3(
            this,
            Self::bit_field3(this)
                .base
                .with::<_, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_28 }, 0, 0, 0>(value),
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
    pub unsafe fn construction_counter(this: *const Self) -> i32 {
        Self::relaxed_bit_field3(this).base.get::<i32, 29, 3, { BIT_FIELD_MASK_29 }, { BIT_FIELD_SHIFT_29 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_construction_counter(this: *mut Self, value: i32) {
        Self::set_relaxed_bit_field3(
            this,
            Self::relaxed_bit_field3(this)
                .base
                .with_i32::<29, 3, { BIT_FIELD_MASK_29 }, { <BitField<i32, 29, 3>>::MAX }, { BIT_FIELD_SHIFT_29 }>(
                    value,
                ),
        );
    }
}

#[inline]
pub unsafe fn is_meta_map(map: Tagged<Map>) -> bool {
    HeapObject::map(map.arrow() as *const HeapObject).base.base.eq(map.base.base)
}

#[inline(always)]
pub unsafe fn is_meta_map_heap_object(obj: TaggedHeapObject) -> bool {
    if !is_map_heap_object(obj) {
        return false;
    }
    is_meta_map(unchecked_cast_heap_object(obj))
}

#[inline]
pub unsafe fn is_meta_map_heap_object_ptr(obj: *const HeapObject) -> bool {
    is_meta_map_heap_object(TaggedHeapObject::from_heap_object(obj))
}

#[inline]
// DCHECK_IMPLIES(map->is_extended_map(), !is_meta_map(map));
pub unsafe fn is_extended_map(map: Tagged<Map>) -> bool { Map::is_extended_map(map.arrow()) }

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
        && matches!(
            ExtendedMap::map_kind(unchecked_cast_2::<_, Tagged<ExtendedMap>>(map).arrow()),
            ExtendedMapKind::JSInterceptorMap
        )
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
    pub unsafe fn can_have_fast_transitionable_elements_kind(this: *const Self) -> bool {
        Self::can_have_fast_transitionable_elements_kind_with_instance_type(Self::instance_type(this))
    }

    /// Weakly checks whether a map is detached from all transition trees. If this
    /// returns true, the map is guaranteed to be detached. If it returns false,
    /// there is no guarantee it is attached.
    #[inline]
    pub unsafe fn is_detached(this: *const Self, isolate: *mut Isolate) -> bool {
        if Self::is_prototype_map(this) {
            return true;
        }
        Self::instance_type(this) == instance_types::JS_OBJECT_TYPE
            && Self::number_of_own_descriptors(this) > 0
            && is_undefined(Self::get_back_pointer(this))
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
        isolate: *mut Isolate,
        instance_type: InstanceType,
        representation: *mut Representation,
        field_type: *mut DirectHandle<FieldType>,
    ) {
        if Self::can_have_fast_transitionable_elements_kind_with_instance_type(instance_type) {
            // We don't support propagation of field generalization through elements
            // kind transitions because they are inserted into the transition tree
            // before field transitions. In order to avoid complexity of handling
            // such a case we ensure that all maps with transitionable elements kinds
            // have the most general field representation and type.
            *field_type = FieldType::any_with_isolate(isolate);
            *representation = Representation::tagged();
        }
    }

    #[inline]
    pub unsafe fn normalize(
        isolate: *mut Isolate,
        fast_map: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
        reason: *const i8,
    ) -> Handle<Self> {
        let use_cache = true;
        Self::normalize_elements_kind(
            isolate,
            fast_map,
            Self::elements_kind(fast_map.arrow().arrow().arrow()),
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
    pub unsafe fn too_many_fast_properties(this: *const Self, store_origin: StoreOrigin) -> bool {
        if Self::unused_property_fields(this) != 0 {
            return false;
        }
        if !matches!(store_origin, StoreOrigin::MaybeKeyed) {
            return false;
        }
        if Self::is_prototype_map(this) {
            return false;
        }
        let limit = V8_FLAGS.fast_properties_soft_limit.value().max(Self::get_in_object_properties(this));
        let external = Self::number_of_fields(this, ConcurrencyMode::Synchronous)
            .wrapping_sub(Self::get_in_object_properties(this));
        external > limit
    }

    #[inline]
    pub unsafe fn get_last_descriptor_details(this: *const Self) -> PropertyDetails {
        DescriptorArray::get_details(Self::instance_descriptors(this).arrow(), Self::last_added(this))
    }

    #[inline]
    pub unsafe fn last_added(this: *const Self) -> InternalIndex {
        let number_of_own_descriptors = Self::number_of_own_descriptors(this);
        rt::dcheck!(number_of_own_descriptors > 0);
        InternalIndex::new(number_of_own_descriptors.wrapping_sub(1) as usize)
    }

    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn number_of_own_descriptors(this: *const Self) -> i32 {
        Self::release_acquire_bit_field3(this).number_of_own_descriptors()
    }

    #[inline]
    pub unsafe fn set_number_of_own_descriptors(this: *mut Self, number: i32) {
        // DCHECK_LE(number, instance_descriptors()->number_of_descriptors());
        check_le_3!(
            number as u32,
            MAX_NUMBER_OF_DESCRIPTORS as u32,
            c"static_cast<unsigned>(number) <= static_cast<unsigned>(kMaxNumberOfDescriptors)"
        );
        Self::set_release_acquire_bit_field3(this, Self::bit_field3(this).with_number_of_own_descriptors(number));
    }

    #[inline]
    pub unsafe fn iterate_own_descriptors(this: *const Self) -> InternalIndexRange {
        InternalIndexRange::new(Self::number_of_own_descriptors(this) as usize)
    }

    #[inline]
    pub unsafe fn enum_length(this: *const Self) -> i32 { Self::bit_field3(this).enum_length() }

    #[inline]
    pub unsafe fn set_enum_length(this: *mut Self, length: i32) {
        if length != INVALID_ENUM_CACHE_SENTINEL {
            rt::dcheck!(length <= Self::number_of_own_descriptors(this));
            check_le_3!(
                length as u32,
                MAX_NUMBER_OF_DESCRIPTORS as u32,
                c"static_cast<unsigned>(length) <= static_cast<unsigned>(kMaxNumberOfDescriptors)"
            );
        }
        Self::set_relaxed_bit_field3(this, Self::bit_field3(this).with_enum_length(length));
    }

    #[inline]
    pub unsafe fn get_initial_elements(this: *const Self) -> Tagged<FixedArrayBase> {
        let mut result = <Tagged<FixedArrayBase>>::new();
        if Self::has_fast_elements(this)
            || Self::has_fast_string_wrapper_elements(this)
            || Self::has_any_nonextensible_elements(this)
        {
            <Tagged<FixedArrayBase>>::assign_fixed_array(&raw mut result, get_read_only_roots().empty_fixed_array());
        } else if Self::has_typed_array_or_rab_gsab_typed_array_elements(this) {
            <Tagged<FixedArrayBase>>::assign_byte_array(&raw mut result, get_read_only_roots().empty_byte_array());
        } else if Self::has_dictionary_elements(this) {
            <Tagged<FixedArrayBase>>::assign_number_dictionary(
                &raw mut result,
                get_read_only_roots().empty_slow_element_dictionary(),
            );
        } else {
            unreachable!();
        }
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(result.base));
        result
    }

    #[inline]
    pub unsafe fn visitor_id(this: *const Self) -> VisitorId {
        VisitorId::from_raw(__atomic_base::load(&raw const (*this).visitor_id.base.base, MEMORY_ORDER_RELAXED) as u32)
    }

    #[inline]
    pub unsafe fn set_visitor_id(this: *mut Self, id: VisitorId) {
        let _cmp = cmp_lt_impl_lhs(id as u32, 256);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(id) < 256");
        __atomic_base::store(&raw mut (*this).visitor_id.base.base, id as u8, MEMORY_ORDER_RELAXED);
    }

    /// Size in words or VARIABLE_SIZE_SENTINEL if instances do not have
    /// a fixed size.
    #[inline]
    pub unsafe fn instance_size_in_words(this: *const Self) -> i32 {
        __atomic_base::load(&raw const (*this).instance_size_in_words.base.base, MEMORY_ORDER_RELAXED) as i32
    }

    #[inline]
    pub unsafe fn instance_size_in_words_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        __atomic_base::load(&raw const (*this).instance_size_in_words.base.base, MEMORY_ORDER_ACQUIRE) as i32
    }

    /// Size in words or VARIABLE_SIZE_SENTINEL if instances do not have
    /// a fixed size.
    #[inline]
    pub unsafe fn set_instance_size_in_words(this: *mut Self, value: i32) {
        __atomic_base::store(&raw mut (*this).instance_size_in_words.base.base, value as u8, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn set_instance_size_in_words_with_release_store_tag(this: *mut Self, value: i32, p2: ReleaseStoreTag) {
        __atomic_base::store(&raw mut (*this).instance_size_in_words.base.base, value as u8, MEMORY_ORDER_RELEASE);
    }

    /// Instance size.
    /// Size in bytes or VARIABLE_SIZE_SENTINEL if instances do not have
    /// a fixed size.
    #[inline]
    pub unsafe fn instance_size(this: *const Self) -> i32 { Self::instance_size_in_words(this) << TAGGED_SIZE_LOG2 }

    #[inline]
    pub unsafe fn instance_size_with_tag(this: *const Self, tag: AcquireLoadTag) -> i32 {
        Self::instance_size_in_words_with_acquire_load_tag(this, tag) << TAGGED_SIZE_LOG2
    }

    #[inline(always)]
    pub unsafe fn instance_size_in_words_from_bytes(size_in_bytes: i32) -> i32 {
        check!(is_aligned_i32_i32(size_in_bytes, TAGGED_SIZE), c"IsAligned(size_in_bytes, kTaggedSize)");
        rt::dcheck!(size_in_bytes as u32 <= JSObject::MAX_INSTANCE_SIZE as u32);
        let size_in_words = size_in_bytes >> TAGGED_SIZE_LOG2;
        let _cmp = cmp_le_impl_i32_lhs(size_in_words as u32, MAX_UINT8);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(size_in_words) <= kMaxUInt8");
        size_in_words
    }

    /// Instance size.
    /// Size in bytes or VARIABLE_SIZE_SENTINEL if instances do not have
    /// a fixed size.
    #[inline]
    pub unsafe fn set_instance_size(this: *mut Self, size_in_bytes: i32) {
        Self::set_instance_size_in_words(this, Self::instance_size_in_words_from_bytes(size_in_bytes));
    }

    #[inline]
    pub unsafe fn set_instance_size_with_tag(this: *mut Self, size_in_bytes: i32, tag: ReleaseStoreTag) {
        Self::set_instance_size_in_words_with_release_store_tag(
            this,
            Self::instance_size_in_words_from_bytes(size_in_bytes),
            tag,
        );
    }

    /// [inobject_properties_start_or_constructor_function_index]:
    /// Provides access to the inobject properties start offset in words in case of
    /// JSObject maps, or the constructor function index in case of primitive maps.
    #[inline]
    pub unsafe fn inobject_properties_start_or_constructor_function_index(this: *const Self) -> u8 {
        // TODO(solanes, v8:7790, v8:11353): Make this and the setter non-atomic
        // when TSAN sees the map's store synchronization.
        __atomic_base::load(
            &raw const (*this).inobject_properties_start_or_constructor_function_index.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// [inobject_properties_start_or_constructor_function_index]:
    /// Provides access to the inobject properties start offset in words in case of
    /// JSObject maps, or the constructor function index in case of primitive maps.
    #[inline]
    pub unsafe fn set_inobject_properties_start_or_constructor_function_index(this: *mut Self, value: u8) {
        __atomic_base::store(
            &raw mut (*this).inobject_properties_start_or_constructor_function_index.base.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Get/set the in-object property area start offset in words in the object.
    #[inline]
    // DCHECK(is_js_object_map(this));
    pub unsafe fn get_in_object_properties_start_in_words(this: *const Self) -> u8 {
        Self::inobject_properties_start_or_constructor_function_index(this)
    }

    #[inline]
    pub unsafe fn set_in_object_properties_start_in_words(this: *mut Self, value: u8) {
        check!(is_js_object_map(Tagged::from_ptr(this)), c"IsJSObjectMap(this)");
        Self::set_inobject_properties_start_or_constructor_function_index(this, value);
    }

    #[inline]
    pub unsafe fn set_in_object_properties_start_in_words_i32(this: *mut Self, value: i32) {
        Self::set_in_object_properties_start_in_words(this, checked_cast_u8_i32(value));
    }

    #[inline]
    pub unsafe fn has_out_of_object_properties(this: *const Self) -> bool {
        let ret_ = Self::used_or_unused_instance_size_in_words(this) < JSObject::FIELDS_ADDED;
        rt::dcheck!(
            ret_ == (Self::get_in_object_properties(this) < Self::number_of_fields(this, ConcurrencyMode::Synchronous))
        );
        ret_
    }

    /// Count of properties allocated in the object (JSObject only).
    #[inline]
    // DCHECK(is_js_object_map(this));
    pub unsafe fn get_in_object_properties(this: *const Self) -> i32 {
        Self::instance_size_in_words(this).wrapping_sub(Self::get_in_object_properties_start_in_words(this) as i32)
    }

    #[inline]
    pub unsafe fn get_constructor_function_index(this: *const Self) -> i32 {
        // We allow WasmNull here so builtins can produce error messages when
        // called from Wasm, without having to special-case WasmNull at every
        // caller of such a builtin.
        // DCHECK(is_primitive_map(this) || instance_type() == WASM_NULL_TYPE);
        Self::inobject_properties_start_or_constructor_function_index(this) as i32
    }

    #[inline]
    pub unsafe fn set_constructor_function_index(this: *mut Self, value: i32) {
        check!(is_primitive_map(Tagged::from_ptr(this)), c"IsPrimitiveMap(this)");
        Self::set_inobject_properties_start_or_constructor_function_index(this, value as u8);
    }

    #[inline]
    pub unsafe fn get_in_object_property_offset(this: *const Self, index: i32) -> i32 {
        (Self::get_in_object_properties_start_in_words(this) as i32).wrapping_add(index).wrapping_mul(TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn set_instance_type(this: *mut Self, value: InstanceType) {
        __atomic_base::store(&raw mut (*this).instance_type.base.base, value, MEMORY_ORDER_RELAXED);
    }

    /// Size of this map object.
    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32 {
        if Self::is_extended_map(this) {
            // This is an extended map, figure out its size from the extended map kind.
            let self_ = unchecked_cast_ptr::<ExtendedMap, _, Tagged<Self>>(this);
            // DCHECK_LE(ExtendedMap::MINIMUM_SIZE, self->map_size());
            return ExtendedMap::map_size(self_.arrow());
        }
        // This is either a meta map or a regular map. Currently they have the same
        // size.
        Self::SIZE
    }

    /// Tells how many unused property fields (in-object or out-of object) are
    /// available in the instance (only used for JSObject in fast mode).
    #[inline]
    pub unsafe fn unused_property_fields(this: *const Self) -> i32 {
        // DCHECK(!is_any_wasm_object_map(this));
        let value = Self::used_or_unused_instance_size_in_words(this);
        // DCHECK_IMPLIES(!is_js_object_map(this), value == 0);
        let unused: i32 = if value >= JSObject::FIELDS_ADDED {
            Self::instance_size_in_words(this).wrapping_sub(value)
        } else {
            // For out of object properties "used_or_unused_instance_size_in_words"
            // byte encodes the slack in the property array.
            value
        };
        unused
    }

    /// Tells how many unused in-object property words are present.
    #[inline]
    pub unsafe fn unused_in_object_properties(this: *const Self) -> i32 {
        // Like Map::unused_property_fields(), but returns 0 for out of object
        // properties.

        // DCHECK(!is_any_wasm_object_map(this));
        let value = Self::used_or_unused_instance_size_in_words(this);
        // DCHECK_IMPLIES(!is_js_object_map(this), value == 0);
        if value >= JSObject::FIELDS_ADDED {
            return Self::instance_size_in_words(this).wrapping_sub(value);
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
    pub unsafe fn used_or_unused_instance_size_in_words(this: *const Self) -> i32 {
        __atomic_base::load(&raw const (*this).used_or_unused_instance_size_in_words.base.base, MEMORY_ORDER_RELAXED)
            as i32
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
    pub unsafe fn set_used_or_unused_instance_size_in_words(this: *mut Self, value: i32) {
        let _cmp = cmp_le_impl_i32_lhs(value as u32, 255);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(value) <= 255");
        __atomic_base::store(
            &raw mut (*this).used_or_unused_instance_size_in_words.base.base,
            value as u8,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Returns the size of the used in-object area including object header
    /// (only used for JSObject in fast mode, for the other kinds of objects it
    /// is equal to the instance size).
    #[inline]
    pub unsafe fn used_instance_size(this: *const Self) -> i32 {
        // DCHECK(!is_any_wasm_object_map(this));
        let words = Self::used_or_unused_instance_size_in_words(this);
        if words < JSObject::FIELDS_ADDED {
            // All in-object properties are used and the words is tracking the slack
            // in the property array.
            return Self::instance_size(this);
        }
        words.wrapping_mul(TAGGED_SIZE)
    }

    /// Updates the counters tracking unused fields in the object.
    #[inline]
    pub unsafe fn set_in_object_unused_property_fields(this: *mut Self, value: i32) {
        const { assert!(JSObject::FIELDS_ADDED == JSObject::HEADER_SIZE / TAGGED_SIZE) };
        if !is_js_object_map(Tagged::from_ptr(this)) {
            check_eq!(0, value, c"0 == value");
            Self::set_used_or_unused_instance_size_in_words(this, 0);
            return;
        }
        check_le_2!(0, value, c"0 <= value");
        rt::dcheck!(value <= Self::get_in_object_properties(this));
        let used_inobject_properties = Self::get_in_object_properties(this).wrapping_sub(value);
        Self::set_used_or_unused_instance_size_in_words(
            this,
            Self::get_in_object_property_offset(this, used_inobject_properties) / TAGGED_SIZE,
        );
        rt::dcheck!(value == Self::unused_property_fields(this));
    }

    /// Updates the counters tracking unused fields in the property array.
    #[inline]
    pub unsafe fn set_out_of_object_unused_property_fields(this: *mut Self, value: i32) {
        const { assert!(JSObject::FIELDS_ADDED == JSObject::HEADER_SIZE / TAGGED_SIZE) };
        let _cmp = cmp_lt_impl_lhs(value as u32, JSObject::FIELDS_ADDED);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(value) < JSObject::kFieldsAdded");
        // For out of object properties "used_instance_size_in_words" byte encodes
        // the slack in the property array.
        Self::set_used_or_unused_instance_size_in_words(this, value);
        rt::dcheck!(value == Self::unused_property_fields(this));
    }

    #[inline]
    pub unsafe fn copy_unused_property_fields(this: *mut Self, map: Tagged<Self>) {
        Self::set_used_or_unused_instance_size_in_words(this, Self::used_or_unused_instance_size_in_words(map.arrow()));
        // DCHECK_EQ(unused_property_fields(), map->unused_property_fields());
    }

    #[inline]
    pub unsafe fn account_added_property_field(this: *mut Self) {
        // Update used instance size and unused property fields number.
        const { assert!(JSObject::FIELDS_ADDED == JSObject::HEADER_SIZE / TAGGED_SIZE) };
        let value = Self::used_or_unused_instance_size_in_words(this);
        if value >= JSObject::FIELDS_ADDED {
            if value == Self::instance_size_in_words(this) {
                Self::account_added_out_of_object_property_field(this, 0);
            } else {
                // The property is added in-object, so simply increment the counter.
                Self::set_used_or_unused_instance_size_in_words(this, value.wrapping_add(1));
            }
        } else {
            Self::account_added_out_of_object_property_field(this, value);
        }
        // DCHECK_EQ(new_unused, unused_property_fields());
    }

    #[inline]
    pub unsafe fn account_added_out_of_object_property_field(this: *mut Self, mut unused_in_property_array: i32) {
        unused_in_property_array = unused_in_property_array.wrapping_sub(1);
        if unused_in_property_array < 0 {
            unused_in_property_array += JSObject::FIELDS_ADDED;
        }
        let _cmp = cmp_lt_impl_lhs(unused_in_property_array as u32, JSObject::FIELDS_ADDED);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(unused_in_property_array) < JSObject::kFieldsAdded");
        Self::set_used_or_unused_instance_size_in_words(this, unused_in_property_array);
        rt::dcheck!(unused_in_property_array == Self::unused_property_fields(this));
    }

    /// Maps for Wasm objects can use certain fields for other purposes.
    #[inline]
    // DCHECK(is_any_wasm_object_map(this));
    pub unsafe fn wasm_byte1(this: *const Self) -> u8 {
        Self::inobject_properties_start_or_constructor_function_index(this)
    }

    #[inline]
    // DCHECK(is_any_wasm_object_map(this));
    pub unsafe fn wasm_byte2(this: *const Self) -> u8 { Self::used_or_unused_instance_size_in_words(this) as u8 }

    #[inline]
    pub unsafe fn set_wasm_byte1(this: *mut Self, value: u8) {
        check!(is_any_wasm_object_map(Tagged::from_ptr(this)), c"IsAnyWasmObjectMap(this)");
        Self::set_inobject_properties_start_or_constructor_function_index(this, value);
    }

    #[inline]
    pub unsafe fn set_wasm_byte2(this: *mut Self, value: u8) {
        check!(is_any_wasm_object_map(Tagged::from_ptr(this)), c"IsAnyWasmObjectMap(this)");
        Self::set_used_or_unused_instance_size_in_words(this, value as i32);
    }

    /// Bit field.
    ///
    /// The setter in this pair calls the relaxed setter if concurrent marking is
    /// on, or performs the write non-atomically if it's off. The read is always
    /// non-atomically. This is done to have wider TSAN coverage on the cases where
    /// it's possible.
    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> MapBits1 {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::relaxed_bit_field(this)
    }

    /// Bit field.
    ///
    /// The setter in this pair calls the relaxed setter if concurrent marking is
    /// on, or performs the write non-atomically if it's off. The read is always
    /// non-atomically. This is done to have wider TSAN coverage on the cases where
    /// it's possible.
    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: MapBits1) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::set_relaxed_bit_field(this, value);
    }

    /// Atomic accessors, used for allowlisting legitimate concurrent accesses.
    #[inline]
    pub unsafe fn relaxed_bit_field(this: *const Self) -> MapBits1 {
        __atomic_base::load(&raw const (*this).bit_field.base, MEMORY_ORDER_RELAXED)
    }

    /// Atomic accessors, used for allowlisting legitimate concurrent accesses.
    #[inline]
    pub unsafe fn set_relaxed_bit_field(this: *mut Self, value: MapBits1) {
        __atomic_base::store(&raw mut (*this).bit_field.base, value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn bit_field2(this: *const Self) -> MapBits2 { (*this).bit_field2 }

    #[inline]
    pub unsafe fn set_bit_field2(this: *mut Self, value: MapBits2) { (*this).bit_field2 = value; }

    /// {bit_field3} calls the relaxed accessors if concurrent marking is on, or
    /// performs the read/write non-atomically if it's off. This is done to have
    /// wider TSAN coverage on the cases where it's possible.
    #[inline]
    pub unsafe fn bit_field3(this: *const Self) -> MapBits3 {
        // TODO(solanes, v8:7790, v8:11353): Make this and the setter non-atomic
        // when TSAN sees the map's store synchronization.
        Self::relaxed_bit_field3(this)
    }

    /// {bit_field3} calls the relaxed accessors if concurrent marking is on, or
    /// performs the read/write non-atomically if it's off. This is done to have
    /// wider TSAN coverage on the cases where it's possible.
    #[inline]
    pub unsafe fn set_bit_field3(this: *mut Self, value: MapBits3) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::set_relaxed_bit_field3(this, value);
    }

    #[inline]
    pub unsafe fn relaxed_bit_field3(this: *const Self) -> MapBits3 {
        __atomic_base::load(&raw const (*this).bit_field3.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_relaxed_bit_field3(this: *mut Self, value: MapBits3) {
        __atomic_base::store(&raw mut (*this).bit_field3.base, value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn release_acquire_bit_field3(this: *const Self) -> MapBits3 {
        __atomic_base::load(&raw const (*this).bit_field3.base, MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn set_release_acquire_bit_field3(this: *mut Self, value: MapBits3) {
        __atomic_base::store(&raw mut (*this).bit_field3.base, value, MEMORY_ORDER_RELEASE);
    }

    #[inline]
    pub unsafe fn is_abandoned_prototype_map(this: *const Self) -> bool {
        Self::is_prototype_map(this) && !Self::owns_descriptors(this)
    }

    #[inline]
    pub unsafe fn should_be_fast_prototype_map(this: *const Self) -> bool {
        rt::dcheck!(Self::is_prototype_map(this));
        if !Self::has_prototype_info(this) {
            return false;
        }
        PrototypeInfo::should_be_fast_map(
            cast::<PrototypeInfo, Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, _, Tagged<PrototypeInfo>>(
                Self::prototype_info(this),
            )
            .arrow(),
        )
    }

    #[inline]
    // DCHECK(is_prototype_map());
    pub unsafe fn has_prototype_info(this: *const Self) -> bool { is_prototype_info(Self::prototype_info(this).base) }

    #[inline]
    pub unsafe fn try_get_prototype_info(this: *const Self, result: *mut Tagged<PrototypeInfo>) -> bool {
        // DCHECK(is_prototype_map() || is_any_wasm_object_map(this));
        let maybe_proto_info = Self::prototype_info(this).base;
        if !is_prototype_info(maybe_proto_info) {
            return false;
        }
        *result = cast::<PrototypeInfo, Object, _, _>(maybe_proto_info);
        true
    }

    #[inline]
    pub unsafe fn try_get_prototype_shared_closure_info(
        this: *const Self,
        result: *mut Tagged<PrototypeSharedClosureInfo>,
    ) -> bool {
        if !Self::is_prototype_map(this) {
            return false;
        }
        let mut proto_info = <Tagged<PrototypeInfo>>::new();
        if Self::try_get_prototype_info(this, &raw mut proto_info) {
            let maybe_proto_shared_closure_info = TaggedObject::from_tagged_impl(
                PrototypeInfo::prototype_shared_closure_info(proto_info.arrow()).base.base,
            );
            if try_cast::<PrototypeSharedClosureInfo, _, _, _, _, _, _, _, _, _, _>(
                maybe_proto_shared_closure_info,
                result,
            ) {
                return true;
            }
        } else {
            let maybe_proto_shared_closure_info = Self::prototype_info(this).base;
            if try_cast::<PrototypeSharedClosureInfo, _, _, _, _, _, _, _, _, _, _>(
                maybe_proto_shared_closure_info,
                result,
            ) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn set_prototype_shared_closure_info(
        this: *mut Self,
        closure_infos: Tagged<PrototypeSharedClosureInfo>,
    ) {
        rt::dcheck!(Self::is_prototype_map(this));
        let mut proto_info = <Tagged<PrototypeInfo>>::new();
        if Self::try_get_prototype_info(this, &raw mut proto_info) {
            PrototypeInfo::set_prototype_shared_closure_info(
                proto_info.arrow(),
                TaggedUnion::from_tagged(closure_infos),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_prototype_info(
                this,
                TaggedUnionPrototypeInfo::from_tagged(closure_infos),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    #[inline]
    pub unsafe fn try_get_validity_cell_holder_map(
        map: Tagged<Self>,
        isolate: *mut Isolate,
        out_validity_cell_holder_map: *mut Tagged<Self>,
    ) -> bool {
        if Self::is_prototype_map(map.arrow()) {
            // For prototype maps we can use their validity cell for guarding changes.
            *out_validity_cell_holder_map = map;
            return true;
        }
        // For non-prototype maps we use prototype's map's validity cell.
        let maybe_prototype = TaggedObject::from_tagged_impl(
            Self::prototype(Self::get_prototype_chain_root_map(map.arrow(), isolate).arrow()).base.base,
        );
        if !is_any_object_that_can_be_tracked_as_prototype(maybe_prototype) {
            return false;
        }
        *out_validity_cell_holder_map = HeapObject::map(
            cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(maybe_prototype).arrow() as *const HeapObject,
        );
        true
    }

    #[inline]
    pub unsafe fn set_elements_kind(this: *mut Self, elements_kind: ElementsKind) {
        let _cmp = cmp_lt_impl(elements_kind as i32, ELEMENTS_KIND_COUNT);
        rt::check!(_cmp, v8_fatal, c"static_cast<int>(elements_kind) < kElementsKindCount");
        Self::set_bit_field2(this, Self::bit_field2(this).with_elements_kind(elements_kind));
    }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { Self::bit_field2(this).elements_kind() }

    #[inline]
    pub unsafe fn has_fast_elements(this: *const Self) -> bool { is_fast_elements_kind(Self::elements_kind(this)) }

    #[inline]
    pub unsafe fn has_fast_packed_elements(this: *const Self) -> bool {
        is_fast_packed_elements_kind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_sloppy_arguments_elements(this: *const Self) -> bool {
        is_sloppy_arguments_elements_kind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_fast_string_wrapper_elements(this: *const Self) -> bool {
        matches!(Self::elements_kind(this), ElementsKind::FAST_STRING_WRAPPER_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_typed_array_or_rab_gsab_typed_array_elements(this: *const Self) -> bool {
        is_typed_array_or_rab_gsab_typed_array_elements_kind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_any_typed_array_or_wasm_array_elements(this: *const Self) -> bool {
        let kind = Self::elements_kind(this);
        // V8_ENABLE_WEBASSEMBLY
        is_typed_array_or_rab_gsab_typed_array_elements_kind(kind) || is_wasm_array_elements_kind(kind)
    }

    #[inline]
    pub unsafe fn has_dictionary_elements(this: *const Self) -> bool {
        is_dictionary_elements_kind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_any_nonextensible_elements(this: *const Self) -> bool {
        is_any_nonextensible_elements_kind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_nonextensible_elements(this: *const Self) -> bool {
        is_nonextensible_elements_kind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_sealed_elements(this: *const Self) -> bool { is_sealed_elements_kind(Self::elements_kind(this)) }

    #[inline]
    pub unsafe fn has_frozen_elements(this: *const Self) -> bool { is_frozen_elements_kind(Self::elements_kind(this)) }

    /// Tells whether the map is used for JSObjects in dictionary mode (ie
    /// normalized objects, ie objects for which has_fast_properties returns false).
    /// A map can never be used for both dictionary mode and fast mode JSObjects.
    /// False by default and for HeapObjects that are not JSObjects.
    #[inline]
    pub unsafe fn set_is_dictionary_map(this: *mut Self, value: bool) {
        Self::set_bit_field3(this, Self::bit_field3(this).with_is_dictionary_map(value).with_is_unstable(value));
    }

    /// Tells whether the map is used for JSObjects in dictionary mode (ie
    /// normalized objects, ie objects for which has_fast_properties returns false).
    /// A map can never be used for both dictionary mode and fast mode JSObjects.
    /// False by default and for HeapObjects that are not JSObjects.
    #[inline]
    pub unsafe fn is_dictionary_map(this: *const Self) -> bool { Self::relaxed_bit_field3(this).is_dictionary_map() }

    #[inline]
    pub unsafe fn mark_unstable(this: *mut Self) {
        Self::set_release_acquire_bit_field3(this, Self::bit_field3(this).with_is_unstable(true));
    }

    #[inline]
    pub unsafe fn is_stable(this: *const Self) -> bool { !Self::release_acquire_bit_field3(this).is_unstable() }

    #[inline]
    pub unsafe fn can_be_deprecated(this: *const Self) -> bool {
        let mut range = Self::iterate_own_descriptors(this);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let details = DescriptorArray::get_details(
                Self::instance_descriptors_with_acquire_load_tag(this, ACQUIRE_LOAD).arrow(),
                i,
            );
            if details.representation().might_cause_map_deprecation() {
                return true;
            }
            if matches!(details.kind(), PropertyKind::Data)
                && matches!(details.location(), PropertyLocation::Descriptor)
            {
                return true;
            }
            InternalIndex::inc(&raw mut begin);
        }
        false
    }

    /// Fires when the layout of an object with a leaf map changes.
    /// This includes adding transitions to the leaf map or changing
    /// the descriptor array.
    #[inline]
    pub unsafe fn notify_leaf_map_layout_change(this: *mut Self, isolate: *mut Isolate) {
        if Self::is_stable(this) {
            Self::mark_unstable(this);
            DependentCode::deoptimize_dependency_groups_tagged(
                isolate,
                Tagged::from_ptr(this),
                Flags::from_flag(DependentCode::PROTOTYPE_CHECK_GROUP),
            );
        }
    }

    #[inline]
    pub unsafe fn can_transition(this: *const Self) -> bool {
        // Only JSObject and subtypes have map transitions and back pointers.
        let type_ = Self::instance_type(this);
        // JSExternalObjects are non-extensible and thus the map is allocated in
        // read only sapce.
        rt::dcheck!(
            !is_maybe_read_only_js_object(type_)
                || HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(this as *const HeapObject))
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
    Map::instance_type(map.arrow()) <= instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn is_primitive(obj: TaggedObject) -> bool {
    if obj.base.is_smi() {
        return true;
    }
    is_primitive_map(HeapObject::map(cast::<HeapObject, Object, _, TaggedHeapObject>(obj).arrow()))
}

impl Map {
    #[inline]
    pub unsafe fn update_descriptors(
        this: *mut Self,
        descriptors: Tagged<DescriptorArray>,
        number_of_own_descriptors: i32,
    ) {
        Self::set_instance_descriptors_i32(
            this,
            descriptors,
            number_of_own_descriptors,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn initialize_descriptors(this: *mut Self, descriptors: Tagged<DescriptorArray>) {
        Self::set_instance_descriptors_i32(
            this,
            descriptors,
            DescriptorArray::number_of_descriptors(descriptors.arrow()) as i32,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn append_descriptor(this: *mut Self, isolate: *mut Isolate, desc: *mut Descriptor) {
        rt::dcheck!(AllowJSObjectModification::is_allowed(isolate));
        let descriptors = Self::instance_descriptors(this);
        let number_of_own_descriptors = Self::number_of_own_descriptors(this);
        // DCHECK(descriptors->number_of_descriptors() == number_of_own_descriptors);
        // The following two operations need to happen before the marking write
        // barrier.
        DescriptorArray::append(descriptors.arrow(), desc);
        Self::set_number_of_own_descriptors(this, number_of_own_descriptors.wrapping_add(1));
        // Properly mark the map if the {desc} is an "interesting symbol".
        if Name::is_interesting(Descriptor::get_key(desc).arrow().arrow().arrow(), isolate) {
            Self::set_may_have_interesting_properties(this, true);
        }
        let details = Descriptor::get_details(desc);
        if matches!(details.location(), PropertyLocation::Field) {
            rt::dcheck!(Self::unused_property_fields(this) > 0);
            Self::account_added_property_field(this);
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
        HeapObject::map(heap_object.arrow()).base.base.eq(meta_map.base.base)
    }

    /// [back pointer]: points back to the parent map from which a transition
    /// leads to this map. The field overlaps with the constructor (see above).
    #[inline]
    pub unsafe fn get_back_pointer(this: *const Self) -> TaggedHeapObject {
        let mut back_pointer = <Tagged<Self>>::new();
        if Self::try_get_back_pointer(this, &raw mut back_pointer) {
            return back_pointer.base;
        }
        get_read_only_roots().undefined_value().base.base
    }

    #[inline]
    pub unsafe fn try_get_back_pointer(this: *const Self, back_pointer: *mut Tagged<Self>) -> bool {
        let object = Self::constructor_or_back_pointer_with_relaxed_load_tag(this, RELAXED_LOAD);
        // We don't expect maps from another native context in the transition tree,
        // so just compare object's map against current map's meta map.
        let meta_map = HeapObject::map(this as *const HeapObject);
        if Self::concurrent_is_heap_object_with_map(object, meta_map) {
            rt::dcheck!(is_map(object));
            // Sanity check - only contextful maps can transition.
            // DCHECK(IsNativeContext(meta_map->native_context_or_null()));
            *back_pointer = cast::<Self, Object, _, _>(object);
            return true;
        }
        // If it was a map that'd mean that there are maps from different native
        // contexts in the transition tree.
        rt::dcheck!(!is_map(object));
        false
    }

    #[inline]
    pub unsafe fn set_back_pointer(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) {
        let _cmp = cmp_ge_impl_instance_type(Self::instance_type(this), instance_types::FIRST_JS_RECEIVER_TYPE);
        rt::check!(_cmp, v8_fatal, c"instance_type() >= FIRST_JS_RECEIVER_TYPE");
        check!(is_map_heap_object(value), c"IsMap(value)");
        check!(is_undefined(Self::get_back_pointer(this)), c"IsUndefined(GetBackPointer())");
        let _cmp = cmp_eq_impl_object_object(
            Self::get_constructor_raw(cast::<Self, HeapObject, _, Tagged<Self>>(value).arrow()),
            Self::constructor_or_back_pointer(this),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Map>(value)->GetConstructorRaw() == constructor_or_back_pointer()");
        Self::set_constructor_or_back_pointer(this, TaggedObject::from_tagged_impl(value.base), mode);
    }

    #[inline]
    pub unsafe fn elements_transition_map(
        this: *mut Self,
        isolate: *mut Isolate,
        cmode: ConcurrencyMode,
    ) -> Tagged<Self> {
        TransitionsAccessor::search_special(
            &mut TransitionsAccessor::new(isolate, Tagged::from_ptr(this), is_concurrent(cmode)),
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).elements_transition_symbol()),
        )
    }

    /// [dependent code]: list of optimized codes that weakly embed this map.
    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> Tagged<DependentCode> {
        let value = TaggedObject::from_tagged_impl((*this).dependent_code.load_2().base.base);
        if !is_dependent_code(value) {
            // DCHECK(is_wasm_struct_map(this) || is_wasm_custom_map(Tagged<Map>(this)));
            return DependentCode::empty_dependent_code(&get_read_only_roots());
        }
        cast::<DependentCode, Object, _, _>(value)
    }
}

rt::forward!(Map as DependentCode_2: dependent_code(this: *const Self) -> Tagged<DependentCode> = Self::dependent_code);

impl Map {
    /// [dependent code]: list of optimized codes that weakly embed this map.
    #[inline]
    pub unsafe fn set_dependent_code(this: *mut Self, value: Tagged<DependentCode>, mode: WriteBarrierMode) {
        // Only the Factory may call this for Wasm object maps, when default-
        // initializing them. Use the WB mode as a sentinel for that situation.
        // DCHECK(mode == SKIP_WRITE_BARRIER || !is_any_wasm_object_map(this));
        TaggedMember::store_heap_object_ptr(
            &raw mut (*this).dependent_code,
            this as *mut HeapObject,
            <TaggedUnion<Union<DependentCode, Self>>>::from_tagged(value),
            mode,
        );
    }

    /// [immediate_supertype_map]: overlaid onto the "dependent_code" field,
    /// Wasm maps with custom descriptors store their immediate supertype map
    /// (i.e. the canonical RTT for their static type) here, for fast access
    /// from type checks in generated code.
    #[inline]
    pub unsafe fn immediate_supertype_map(this: *const Self) -> Tagged<Self> {
        // DCHECK(is_any_wasm_object_map(this));
        // dependent_code slot is reused for the supertype map on Wasm maps.
        cast::<Self, Union<DependentCode, Self>, _, _>((*this).dependent_code.load_2())
    }

    #[inline]
    // DCHECK(is_any_wasm_object_map(this));
    pub unsafe fn has_immediate_supertype_map(this: *const Self) -> bool {
        is_union_tagged::<Self, _, _, CastTraitsMap, _>((*this).dependent_code.load_2())
    }

    /// [immediate_supertype_map]: overlaid onto the "dependent_code" field,
    /// Wasm maps with custom descriptors store their immediate supertype map
    /// (i.e. the canonical RTT for their static type) here, for fast access
    /// from type checks in generated code.
    #[inline]
    pub unsafe fn set_immediate_supertype_map(this: *mut Self, value: Tagged<Self>, mode: WriteBarrierMode) {
        // DCHECK(is_any_wasm_object_map(this));
        TaggedMember::store_heap_object_ptr(
            &raw mut (*this).dependent_code,
            this as *mut HeapObject,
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
    pub unsafe fn prototype_validity_cell(
        this: *const Self,
        p1: RelaxedLoadTag,
    ) -> TaggedUnion<Union<Smi, Cell>, TaggedObject> {
        TaggedMember::relaxed_load(&raw const (*this).prototype_validity_cell)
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
        this: *mut Self,
        value: TaggedUnion<Union<Smi, Cell>, TaggedObject>,
        p2: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::relaxed_store(&raw mut (*this).prototype_validity_cell, this as *mut HeapObject, value, mode);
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
    pub unsafe fn constructor_or_back_pointer(this: *const Self) -> TaggedObject {
        let value = (*this).constructor_or_back_pointer_or_native_context.load_object();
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
    pub unsafe fn set_constructor_or_back_pointer(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(IsNull(value) || !is_context_map(this));
        <TaggedMember<Object>>::store_object(
            &raw mut (*this).constructor_or_back_pointer_or_native_context,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn constructor_or_back_pointer_with_relaxed_load_tag(
        this: *const Self,
        p1: RelaxedLoadTag,
    ) -> TaggedObject {
        let value = TaggedMember::relaxed_load::<TaggedObject>(
            &raw const (*this).constructor_or_back_pointer_or_native_context,
        );
        // DCHECK(!is_context_map(this));
        value
    }

    #[inline]
    // DCHECK(is_context_map(this) || is_meta_map(this));
    pub unsafe fn native_context(this: *const Self) -> Tagged<NativeContext> {
        cast::<NativeContext, Object, _, _>((*this).constructor_or_back_pointer_or_native_context.load_object())
    }

    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged<NativeContext>, mode: WriteBarrierMode) {
        // DCHECK(is_context_map(this) || is_meta_map(this));
        <TaggedMember<Object>>::store_object(
            &raw mut (*this).constructor_or_back_pointer_or_native_context,
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context_or_null(this: *const Self) -> TaggedObject {
        let value = (*this).constructor_or_back_pointer_or_native_context.load_object();
        // DCHECK((IsNull(value) || IsNativeContext(value)) && (is_context_map(this) || is_meta_map(this)));
        value
    }

    /// Unlike native_context_or_null() this getter allows the value to be
    /// equal to Smi::uninitialized_deserialization_value().
    #[inline]
    pub unsafe fn raw_native_context_or_null(this: *const Self) -> TaggedObject {
        let value = (*this).constructor_or_back_pointer_or_native_context.load_object();
        // DCHECK(IsNull(value) || IsNativeContext(value) || value == Smi::uninitialized_deserialization_value());
        // DCHECK(is_context_map(this) || is_meta_map(this));
        value
    }

    #[inline]
    // DCHECK(is_wasm_struct_map(this) || is_wasm_array_map(this) || is_wasm_func_ref_map(this) ||
    //     is_wasm_continuation_object_map(this) || is_wasm_custom_map_map(this));
    pub unsafe fn wasm_type_info(this: *const Self) -> Tagged<WasmTypeInfo> {
        cast::<WasmTypeInfo, Object, _, _>((*this).constructor_or_back_pointer_or_native_context.load_object())
    }

    #[inline]
    pub unsafe fn set_wasm_type_info(this: *mut Self, value: Tagged<WasmTypeInfo>, mode: WriteBarrierMode) {
        // DCHECK(is_wasm_struct_map(this) || is_wasm_array_map(this) || is_wasm_func_ref_map(this) ||
        //     is_wasm_continuation_object_map(this) || is_wasm_custom_map_map(this));
        <TaggedMember<Object>>::store_object(
            &raw mut (*this).constructor_or_back_pointer_or_native_context,
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    /// Returns true if prototype validity cell value represents "valid" prototype
    /// chain state.
    #[inline]
    pub unsafe fn is_prototype_validity_cell_valid(this: *const Self) -> bool {
        let validity_cell = Self::prototype_validity_cell(this, RELAXED_LOAD).base;
        if validity_cell.base.eq(Self::NO_VALIDITY_CELL_SENTINEL.base) {
            // Smi validity cells should always be considered valid.
            return true;
        }
        Cell::maybe_value(cast::<Cell, Object, _, Tagged<Cell>>(validity_cell).arrow())
            .base
            .ne(Self::PROTOTYPE_CHAIN_INVALID.base)
    }

    #[inline]
    pub unsafe fn belongs_to_same_native_context_as(this: *const Self, context: Tagged<Context>) -> bool {
        let context_meta_map =
            HeapObject::map(HeapObject::map(context.arrow() as *const HeapObject).arrow() as *const HeapObject);
        let this_meta_map = HeapObject::map(this as *const HeapObject);
        // DCHECK_NE(context_meta_map, get_read_only_roots().meta_map());
        this_meta_map.base.base.eq(context_meta_map.base.base)
    }

    /// Gets |constructor_or_back_pointer| field value from the root map.
    /// The result might be null, JSFunction, FunctionTemplateInfo or a Tuple2
    /// for JSFunctions with non-instance prototypes.
    #[inline]
    pub unsafe fn get_constructor_raw(this: *const Self) -> TaggedObject {
        let mut maybe_constructor = Self::constructor_or_back_pointer(this);
        // Follow any back pointers.
        // We don't expect maps from another native context in the transition tree,
        // so just compare object's map against current map's meta map.
        let meta_map = HeapObject::map(this as *const HeapObject);
        while Self::concurrent_is_heap_object_with_map(maybe_constructor, meta_map) {
            rt::dcheck!(is_map(maybe_constructor));
            // Sanity check - only contextful maps can transition.
            // DCHECK(IsNativeContext(meta_map->native_context_or_null()));
            maybe_constructor =
                Self::constructor_or_back_pointer(cast::<Self, Object, _, Tagged<Self>>(maybe_constructor).arrow());
        }
        // If it was a map that'd mean that there are maps from different native
        // contexts in the transition tree.
        rt::dcheck!(!is_map(maybe_constructor));
        maybe_constructor
    }

    /// Gets constructor value from the root map.
    /// The result returned might be null, JSFunction or FunctionTemplateInfo.
    #[inline]
    pub unsafe fn get_constructor(this: *const Self) -> TaggedObject { Self::get_constructor_raw(this) }

    #[inline]
    pub unsafe fn set_constructor(this: *mut Self, constructor: TaggedObject, mode: WriteBarrierMode) {
        // Never overwrite a back pointer with a constructor.
        check!(!is_map(Self::constructor_or_back_pointer(this)), c"!IsMap(constructor_or_back_pointer())");
        Self::set_constructor_or_back_pointer(this, constructor, mode);
    }

    #[inline]
    pub unsafe fn copy_initial_map(isolate: *mut Isolate, map: DirectHandle<Self>) -> Handle<Self> {
        Self::copy_initial_map_with_instance_size(
            isolate,
            map,
            Self::instance_size(map.arrow().arrow().arrow()),
            Self::get_in_object_properties(map.arrow().arrow().arrow()),
            Self::unused_property_fields(map.arrow().arrow().arrow()),
        )
    }

    /// True if the object constructions countdown counter is a range
    /// [SLACK_TRACKING_COUNTER_END, SLACK_TRACKING_COUNTER_START].
    #[inline]
    pub unsafe fn is_inobject_slack_tracking_in_progress(this: *const Self) -> bool {
        Self::construction_counter(this) != Self::NO_SLACK_TRACKING
    }

    /// Does the tracking step.
    #[inline]
    pub unsafe fn inobject_slack_tracking_step(this: *mut Self, isolate: *mut Isolate) {
        // Slack tracking should only be performed on an initial map.
        rt::dcheck!(is_undefined(Self::get_back_pointer(this)));
        if !Self::is_inobject_slack_tracking_in_progress(this) {
            return;
        }
        let counter = Self::construction_counter(this);
        if counter == Self::SLACK_TRACKING_COUNTER_END {
            // The last decrement must happen under the map_updater_access mutex,
            // together with the instance size changes.
            MapUpdater::complete_inobject_slack_tracking(isolate, Tagged::from_ptr(this));
        } else {
            Self::set_construction_counter(this, counter.wrapping_sub(1));
        }
    }

    #[inline]
    pub unsafe fn slack_for_array_size(old_size: i32, size_limit: i32) -> i32 {
        let max_slack = size_limit.wrapping_sub(old_size);
        check_le_2!(0, max_slack, c"0 <= max_slack");
        if old_size < 4 {
            rt::dcheck!(1 <= max_slack);
            return 1;
        }
        max_slack.min(old_size / 4)
    }

    #[inline]
    pub unsafe fn instance_size_from_slack(this: *const Self, slack: i32) -> i32 {
        Self::instance_size(this).wrapping_sub(slack.wrapping_mul(TAGGED_SIZE))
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
    pub unsafe fn relaxed_bit_field_ex(this: *const Self) -> BitsEx {
        __atomic_base::load(&raw const (*this).bit_field_ex.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_relaxed_bit_field_ex(this: *mut Self, value: BitsEx) {
        __atomic_base::store(&raw mut (*this).bit_field_ex.base, value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn bit_field_ex(this: *const Self) -> BitsEx {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::relaxed_bit_field_ex(this)
    }

    #[inline]
    pub unsafe fn set_bit_field_ex(this: *mut Self, value: BitsEx) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::set_relaxed_bit_field_ex(this, value);
    }

    #[inline]
    pub unsafe fn map_kind(this: *const Self) -> ExtendedMapKind { Self::relaxed_bit_field_ex(this).map_kind() }

    #[inline]
    pub unsafe fn map_size_in_words(this: *const Self) -> u8 { Self::relaxed_bit_field_ex(this).map_size_in_words() }

    #[inline]
    pub unsafe fn map_size(this: *const Self) -> i32 { (Self::map_size_in_words(this) as i32) << TAGGED_SIZE_LOG2 }

    #[inline]
    pub unsafe fn set_map_kind_and_size(this: *mut Self, kind: ExtendedMapKind, size_in_bytes: i32) {
        rt::dcheck!(is_aligned_i32_i32(size_in_bytes, TAGGED_SIZE));
        let size_in_words = size_in_bytes >> TAGGED_SIZE_LOG2;
        let _cmp = cmp_le_impl_i32_lhs(size_in_words as u32, MAX_UINT8);
        rt::check!(_cmp, v8_fatal, c"static_cast<unsigned>(size_in_words) <= kMaxUInt8");
        Self::set_relaxed_bit_field_ex(
            this,
            BitsEx::new().with_map_kind(kind).with_map_size_in_words(size_in_words as u8),
        );
    }
}

impl NormalizedMapCache {
    #[inline]
    pub unsafe fn get_index(isolate: *mut Isolate, map: Tagged<Map>, prototype: TaggedHeapObject) -> i32 {
        (Map::hash(map.arrow(), isolate, prototype) as u32 % Self::ENTRIES) as i32
    }
}

#[inline(always)]
pub unsafe fn is_normalized_map_cache(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<HeapObject, Object, _, _, _, _, _, _, _, _, _>(obj, &raw mut ho)
        && is_normalized_map_cache_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_normalized_map_cache_heap_object(obj: TaggedHeapObject) -> bool {
    if !is_weak_fixed_array_heap_object(obj) {
        return false;
    }
    if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        cast::<WeakFixedArray, HeapObject, _, Tagged<WeakFixedArray>>(obj).arrow() as *const FixedArrayBase,
    )) != NormalizedMapCache::ENTRIES
    {
        return false;
    }
    true
}

impl Map {
    /// Return the map of the root of object's prototype chain.
    pub unsafe fn get_prototype_chain_root_map(this: *const Self, isolate: *mut Isolate) -> Tagged<Self> {
        if is_js_receiver_map(Tagged::from_ptr(this)) {
            return Tagged::from_ptr(this);
        }
        let constructor_function_index = Self::get_constructor_function_index(this);
        if constructor_function_index != Self::NO_CONSTRUCTOR_FUNCTION_INDEX {
            let native_context =
                <Tagged<Context>>::from_tagged(Context::native_context(Isolate::context(isolate).arrow()));
            let constructor_function = cast::<JSFunction, Object, _, Tagged<JSFunction>>(Context::get_no_cell(
                native_context.arrow(),
                constructor_function_index,
            ));
            return JSFunction::initial_map(constructor_function.arrow());
        }
        HeapObject::map(ReadOnlyRoots::from_isolate(isolate).null_value().base.arrow() as *const HeapObject)
    }

    pub unsafe fn get_constructor_function(
        map: Tagged<Self>,
        native_context: Tagged<Context>,
    ) -> optional<Tagged<JSFunction>> {
        if is_primitive_map(map) {
            let constructor_function_index = Self::get_constructor_function_index(map.arrow());
            if constructor_function_index != Self::NO_CONSTRUCTOR_FUNCTION_INDEX {
                return optional::from_value(cast::<JSFunction, Object, _, Tagged<JSFunction>>(Context::get_no_cell(
                    native_context.arrow(),
                    constructor_function_index,
                )));
            }
        }
        optional::new()
    }

    /// LINT.IfChange(get_visitor_id)
    pub unsafe fn get_visitor_id(map: Tagged<Self>) -> VisitorId {
        const { assert!(VisitorId::VisitorIdCount as i32 <= 256) };
        let instance_type = Self::instance_type(map.arrow()) as i32;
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
        if is_js_api_object(Self::instance_type(map.arrow())) {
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
        rt::object!(string, name = objects::to_string(Self::instance_type(map.arrow())));
        v8_fatal(
            c"Instance type %s (code %d) not mapped to VisitorId.".as_ptr(),
            rt::va!(string::c_str_i8(name), instance_type),
        )
    }

    // LINT.ThenChange()

    pub unsafe fn wrap_field_type(type_: DirectHandle<FieldType>) -> MaybeObjectDirectHandle {
        if is_class(type_.deref_field_type()) {
            return MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_map(
                FieldType::as_class_direct_handle(type_),
            ));
        }
        MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle_field_type(type_))
    }

    pub unsafe fn unwrap_field_type(
        wrapped_type: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> Tagged<FieldType, TaggedObject> {
        rt::dcheck!(!wrapped_type.base.is_cleared_weak());
        let mut heap_object = TaggedHeapObject::new();
        if wrapped_type.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
            return cast::<FieldType, HeapObject, _, _>(heap_object);
        }
        cast::<FieldType, MaybeObject, _, _>(wrapped_type)
    }

    pub unsafe fn copy_with_field(
        isolate: *mut Isolate,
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
        if Self::number_of_own_descriptors(map.arrow().arrow().arrow()) >= MAX_NUMBER_OF_DESCRIPTORS {
            return MaybeHandle::new();
        }
        // Compute the new offset for new field.
        let offset = Self::next_free_field_storage_location(map.arrow().arrow().arrow());
        if Self::instance_type(map.arrow().arrow().arrow()) == instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE {
            constness = PropertyConstness::Mutable;
            representation = Representation::tagged();
            type_ = FieldType::any_with_isolate(isolate);
        } else {
            Self::generalize_if_can_have_transitionable_fast_elements_kind(
                isolate,
                Self::instance_type(map.arrow().arrow().arrow()),
                &raw mut representation,
                &raw mut type_,
            );
        }
        let wrapped_type = Self::wrap_field_type(type_);
        let mut d =
            Descriptor::data_field(name, offset, attributes, constness, representation, &raw const wrapped_type);
        MaybeHandle::from_handle(Self::copy_add_descriptor(isolate, map, &raw mut d, flag))
    }

    pub unsafe fn copy_with_constant(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        name: DirectHandle<Name>,
        constant: DirectHandle<Object>,
        attributes: PropertyAttributes,
        flag: TransitionFlag,
    ) -> MaybeHandle<Self> {
        // Ensure the descriptor array does not get too big.
        if Self::number_of_own_descriptors(map.arrow().arrow().arrow()) >= MAX_NUMBER_OF_DESCRIPTORS {
            return MaybeHandle::new();
        }
        let representation = Object::optimal_representation(constant.deref_object());
        let type_ = Object::optimal_type(constant.deref_object(), isolate, representation);
        Self::copy_with_field(isolate, map, name, type_, attributes, PropertyConstness::Const, representation, flag)
    }

    /// TODO(ishell): candidate with JSObject::migrate_to_map().
    pub unsafe fn instances_need_rewriting(this: *const Self, target: Tagged<Self>, cmode: ConcurrencyMode) -> bool {
        let target_number_of_fields = Self::number_of_fields(target.arrow(), cmode);
        let target_inobject = Self::get_in_object_properties(target.arrow());
        let target_unused = Self::unused_property_fields(target.arrow());
        let mut old_number_of_fields: i32 = 0;
        Self::instances_need_rewriting_i32(
            this,
            target,
            target_number_of_fields,
            target_inobject,
            target_unused,
            &raw mut old_number_of_fields,
            cmode,
        )
    }

    pub unsafe fn instances_need_rewriting_i32(
        this: *const Self,
        target: Tagged<Self>,
        target_number_of_fields: i32,
        target_inobject: i32,
        target_unused: i32,
        old_number_of_fields: *mut i32,
        cmode: ConcurrencyMode,
    ) -> bool {
        // If fields were added (or removed), rewrite the instance.
        *old_number_of_fields = Self::number_of_fields(this, cmode);
        rt::dcheck!(target_number_of_fields >= *old_number_of_fields);
        if target_number_of_fields != *old_number_of_fields {
            return true;
        }
        // If smi descriptors were replaced by double descriptors, rewrite.
        let old_desc: Tagged<DescriptorArray> = if is_concurrent(cmode) {
            Self::instance_descriptors_with_acquire_load_tag(this, ACQUIRE_LOAD)
        } else {
            Self::instance_descriptors(this)
        };
        let new_desc: Tagged<DescriptorArray> = if is_concurrent(cmode) {
            Self::instance_descriptors_with_acquire_load_tag(target.arrow(), ACQUIRE_LOAD)
        } else {
            Self::instance_descriptors(target.arrow())
        };
        let mut range = Self::iterate_own_descriptors(this);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            if DescriptorArray::get_details(new_desc.arrow(), i).representation().is_double()
                != DescriptorArray::get_details(old_desc.arrow(), i).representation().is_double()
            {
                return true;
            }
            InternalIndex::inc(&raw mut begin);
        }
        // If no fields were added, and no inobject properties were removed, setting
        // the map is sufficient.
        if target_inobject == Self::get_in_object_properties(this) {
            return false;
        }
        // In-object slack tracking may have reduced the object size of the new map.
        // In that case, succeed if all existing fields were inobject, and they still
        // fit within the new inobject size.
        rt::dcheck!(target_inobject < Self::get_in_object_properties(this));
        if target_number_of_fields <= target_inobject {
            rt::dcheck!(target_number_of_fields.wrapping_add(target_unused) == target_inobject);
            return false;
        }
        // Otherwise, properties will need to be moved to the backing store.
        true
    }

    pub unsafe fn number_of_fields(this: *const Self, cmode: ConcurrencyMode) -> i32 {
        let descriptors: Tagged<DescriptorArray> = if is_concurrent(cmode) {
            Self::instance_descriptors_with_acquire_load_tag(this, ACQUIRE_LOAD)
        } else {
            Self::instance_descriptors(this)
        };
        let mut result: i32 = 0;
        let mut range = Self::iterate_own_descriptors(this);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            if matches!(DescriptorArray::get_details(descriptors.arrow(), i).location(), PropertyLocation::Field) {
                result = result.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        result
    }

    pub unsafe fn get_field_counts(this: *const Self) -> FieldCounts {
        let descriptors = Self::instance_descriptors(this);
        let mut mutable_count: i32 = 0;
        let mut const_count: i32 = 0;
        let mut range = Self::iterate_own_descriptors(this);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let details = DescriptorArray::get_details(descriptors.arrow(), i);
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
            InternalIndex::inc(&raw mut begin);
        }
        FieldCounts::new(mutable_count, const_count)
    }

    pub unsafe fn deprecate_transition_tree(this: *mut Self, isolate: *mut Isolate) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        rt::dcheck!(Self::can_be_deprecated(this));
        Self::deprecate_transition_tree_impl(this, isolate);
    }

    pub unsafe fn deprecate_transition_tree_impl(this: *mut Self, isolate: *mut Isolate) {
        if Self::is_deprecated(this) {
            return;
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut transitions = TransitionsAccessor::new(isolate, Tagged::from_ptr(this), false);
        TransitionsAccessor::for_each_transition_mutrtcvoid(
            &raw mut transitions,
            &raw mut no_gc,
            move |map: Tagged<Self>| {
                Self::deprecate_transition_tree_impl(map.arrow(), isolate);
            },
            ptr::null_mut(),
        );
        rt::dcheck!(!is_function_template_info(Self::constructor_or_back_pointer(this)));
        Self::set_is_deprecated(this, true);
        if V8_FLAGS.log_maps.to_value() {
            if V8_FLAGS.log.to_value() {
                V8FileLogger::map_event_disallow_garbage_collection(
                    Isolate::v8_file_logger(isolate),
                    &raw mut no_gc,
                    c"Deprecate".as_ptr(),
                    Tagged::from_ptr(this),
                    <Tagged<Self>>::new(),
                    ptr::null(),
                    TaggedHeapObject::new(),
                );
            }
        }
        DependentCode::deoptimize_dependency_groups_tagged(
            isolate,
            Tagged::from_ptr(this),
            Flags::from_flag(DependentCode::TRANSITION_GROUP),
        );
        Self::notify_leaf_map_layout_change(this, isolate);
    }

    /// Installs |new_descriptors| over the current instance_descriptors to ensure
    /// proper sharing of descriptor arrays.
    pub unsafe fn replace_descriptors(
        this: *mut Self,
        isolate: *mut Isolate,
        new_descriptors: Tagged<DescriptorArray>,
    ) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // Don't overwrite the empty descriptor array, initial map's descriptors, or
        // special transition map's descriptors (such as an elements kind transition
        // or integrity level transition).
        let nof = Self::number_of_own_descriptors(this);
        let back_pointer = TaggedObject::from_tagged_impl(Self::get_back_pointer(this).base);
        if nof == 0
            || is_undefined_object(back_pointer)
            || Self::number_of_own_descriptors(cast::<Self, Object, _, Tagged<Self>>(back_pointer).arrow()) == nof
        {
            return;
        }
        let to_replace = Self::instance_descriptors(this);
        // Replace descriptors by new_descriptors in all maps that share it. The old
        // descriptors will not be trimmed in the mark-compactor, we need to mark
        // all its elements.
        let mut current = Tagged::from_ptr(this);
        while Self::instance_descriptors(current.arrow()).base.base.eq(to_replace.base.base) {
            let mut next = <Tagged<Self>>::new();
            if !Self::try_get_back_pointer(current.arrow(), &raw mut next) {
                // Stop overwriting at initial map.
                break;
            }
            Self::set_enum_length(current.arrow(), INVALID_ENUM_CACHE_SENTINEL);
            Self::update_descriptors(
                current.arrow(),
                new_descriptors,
                Self::number_of_own_descriptors(current.arrow()),
            );
            current = next;
        }
        Self::set_owns_descriptors(this, false);
    }

    pub unsafe fn find_root_map(this: *const Self) -> Tagged<Self> {
        let mut result = Tagged::from_ptr(this);
        loop {
            let mut parent = <Tagged<Self>>::new();
            if !Self::try_get_back_pointer(result.arrow(), &raw mut parent) {
                return result;
            }
            result = parent;
        }
    }

    pub unsafe fn find_field_owner(this: *const Self, descriptor: InternalIndex) -> Tagged<Self> {
        // DCHECK_EQ(PropertyLocation::kField, instance_descriptors(ACQUIRE_LOAD)->get_details(descriptor).location());
        let mut result = Tagged::from_ptr(this);
        loop {
            let mut parent = <Tagged<Self>>::new();
            if !Self::try_get_back_pointer(result.arrow(), &raw mut parent) {
                break;
            }
            if Self::number_of_own_descriptors(parent.arrow()) <= descriptor.as_int() {
                break;
            }
            result = parent;
        }
        result
    }
}

pub unsafe fn search_migration_target(isolate: *mut Isolate, old_map: Tagged<Map>) -> Tagged<Map> {
    let mut target = old_map;
    loop {
        target = TransitionsAccessor::get_migration_target(&mut TransitionsAccessor::new(isolate, target, false));
        if !(!target.base.is_null() && Map::is_deprecated(target.arrow())) {
            break;
        }
    }
    if target.base.is_null() {
        return Tagged::new();
    }
    target
}

impl Map {
    pub unsafe fn try_update(isolate: *mut Isolate, old_map: Handle<Self>) -> MaybeHandle<Self> {
        rt::object!(no_deoptimization = DisallowDeoptimization::construct_with_isolate(isolate));
        if !Self::is_deprecated(old_map.arrow().arrow()) {
            return MaybeHandle::from_handle(old_map);
        }
        if FlagValues::FAST_MAP_UPDATE.to_value() {
            let target_map = search_migration_target(isolate, old_map.deref());
            if !target_map.base.is_null() {
                return MaybeHandle::from_handle(handle::<Self, Tagged<Self>>(target_map, isolate));
            }
        }
        let mut new_map = MapUpdater::try_update_no_lock(isolate, old_map.deref(), ConcurrencyMode::Synchronous);
        if !new_map.base.base.base.base.base.has_value() {
            return MaybeHandle::new();
        }
        if FlagValues::FAST_MAP_UPDATE.to_value() {
            TransitionsAccessor::set_migration_target(
                isolate,
                DirectHandle::from_handle(old_map),
                *optional::deref_mut(&raw mut new_map),
            );
        }
        MaybeHandle::from_handle(handle::<Self, Tagged<Self>>(*optional::deref_mut(&raw mut new_map), isolate))
    }

    /// Tries to replay property transitions starting from this (root) map using
    /// the descriptor array of the |map|. The |root_map| is expected to have
    /// proper elements kind and therefore elements kinds transitions are not
    /// taken by this function. Returns |nullptr| if matching transition map is
    /// not found.
    pub unsafe fn try_replay_property_transitions(
        this: *mut Self,
        isolate: *mut Isolate,
        old_map: Tagged<Self>,
        cmode: ConcurrencyMode,
    ) -> Tagged<Self> {
        let root_nof = Self::number_of_own_descriptors(this);
        let old_nof = Self::number_of_own_descriptors(old_map.arrow());
        // TODO(jgruber,chromium:1239009): The main thread should use non-atomic
        // reads, but this currently leads to odd behavior (see the linked bug).
        // Investigate and fix this properly. Also below and in called functions.
        let old_descriptors = Self::instance_descriptors_with_acquire_load_tag(old_map.arrow(), ACQUIRE_LOAD);
        let mut new_map = Tagged::from_ptr(this);
        let mut range = InternalIndexRange::with_max(root_nof as usize, old_nof as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let old_details = DescriptorArray::get_details(old_descriptors.arrow(), i);
            let transition = TransitionsAccessor::search_transition(
                &mut TransitionsAccessor::new(isolate, new_map, is_concurrent(cmode)),
                DescriptorArray::get_key(old_descriptors.arrow(), i),
                old_details.kind(),
                old_details.attributes(),
            );
            if transition.base.is_null() {
                return Tagged::new();
            }
            new_map = transition;
            let new_descriptors = Self::instance_descriptors_with_acquire_load_tag(new_map.arrow(), ACQUIRE_LOAD);
            let new_details = DescriptorArray::get_details(new_descriptors.arrow(), i);
            rt::dcheck!(old_details.kind() == new_details.kind());
            rt::dcheck!(old_details.attributes() == new_details.attributes());
            if !is_generalizable_to_property_constness(old_details.constness(), new_details.constness()) {
                return Tagged::new();
            }
            rt::dcheck!(is_generalizable_to(old_details.location(), new_details.location()));
            if !Representation::fits_into(&old_details.representation(), new_details.representation()) {
                return Tagged::new();
            }
            if matches!(new_details.location(), PropertyLocation::Field) {
                if matches!(new_details.kind(), PropertyKind::Data) {
                    let new_type = DescriptorArray::get_field_type(new_descriptors.arrow(), i);
                    rt::dcheck!(matches!(old_details.kind(), PropertyKind::Data));
                    rt::dcheck!(matches!(old_details.location(), PropertyLocation::Field));
                    let old_type = DescriptorArray::get_field_type(old_descriptors.arrow(), i);
                    if !FieldType::now_is(old_type, new_type) {
                        return Tagged::new();
                    }
                } else {
                    rt::dcheck!(matches!(new_details.kind(), PropertyKind::Accessor));
                    unreachable!();
                }
            } else if matches!(old_details.location(), PropertyLocation::Field)
                || DescriptorArray::get_strong_value(old_descriptors.arrow(), i)
                    .base
                    .ne(DescriptorArray::get_strong_value(new_descriptors.arrow(), i).base)
            {
                return Tagged::new();
            }
            InternalIndex::inc(&raw mut begin);
        }
        if Self::number_of_own_descriptors(new_map.arrow()) != old_nof {
            return Tagged::new();
        }
        new_map
    }

    pub unsafe fn update(isolate: *mut Isolate, map: DirectHandle<Self>) -> DirectHandle<Self> {
        if !Self::is_deprecated(map.arrow().arrow().arrow()) {
            return map;
        }
        if FlagValues::FAST_MAP_UPDATE.to_value() {
            let target_map = search_migration_target(isolate, map.deref());
            if !target_map.base.is_null() {
                return DirectHandle::with_object(target_map, isolate);
            }
        }
        {
            rt::local!(t = MapUpdater::construct(isolate, map));
            DirectHandle::from_handle(MapUpdater::update(t))
        }
    }

    pub unsafe fn ensure_descriptor_slack(isolate: *mut Isolate, map: DirectHandle<Self>, slack: i32) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // Only supports adding slack to owned descriptors.
        check!(Self::owns_descriptors(map.arrow().arrow().arrow()), c"map->owns_descriptors()");
        let descriptors = DirectHandle::with_object(Self::instance_descriptors(map.arrow().arrow().arrow()), isolate);
        let old_size = Self::number_of_own_descriptors(map.arrow().arrow().arrow());
        if slack <= DescriptorArray::number_of_slack_descriptors(descriptors.arrow().arrow().arrow()) as i32 {
            return;
        }
        // Since this map owns the descriptor array and we are going to replace the
        // old descriptor array with a new one, we can reuse the previous lookup
        // table and remove it from the old descriptor array.
        let new_descriptors =
            DescriptorArray::copy_up_to(isolate, descriptors, old_size, slack, /* replace_source= */ true);
        if old_size == 0 {
            Self::update_descriptors(
                map.arrow().arrow().arrow(),
                new_descriptors.deref(),
                Self::number_of_own_descriptors(map.arrow().arrow().arrow()),
            );
            return;
        }
        // If the source descriptors had an enum cache we copy it. This ensures
        // that the maps to which we push the new descriptor array back can rely
        // on a cache always being available once it is set. If the map has more
        // enumerated descriptors than available in the original cache, the cache
        // will be lazily replaced by the extended cache when needed.
        DescriptorArray::copy_enum_cache_from(new_descriptors.arrow().arrow().arrow(), descriptors.deref());
        // Update the descriptors from {map} (inclusive) until the initial map
        // (exclusive). In the case that {map} is the initial map, update it.
        Self::update_descriptors(
            map.arrow().arrow().arrow(),
            new_descriptors.deref(),
            Self::number_of_own_descriptors(map.arrow().arrow().arrow()),
        );
        let mut next = TaggedObject::from_tagged_impl(Self::get_back_pointer(map.arrow().arrow().arrow()).base);
        if is_undefined_object(next) {
            return;
        }
        let mut current = cast::<Self, Object, _, Tagged<Self>>(next);
        while Self::instance_descriptors(current.arrow()).base.base.eq(descriptors.deref().base.base) {
            TaggedObject::assign(&raw mut next, Self::get_back_pointer(current.arrow()).base);
            // Initial maps and special transition maps never share their descriptors
            // with child property transitions, so {current} must be a property
            // transition map and cannot be an initial map or a special transition map.
            check!(!is_undefined_object(next), c"!IsUndefined(next)");
            // DCHECK_NE(Cast<Map>(next)->number_of_own_descriptors(), current->number_of_own_descriptors());
            Self::update_descriptors(
                current.arrow(),
                new_descriptors.deref(),
                Self::number_of_own_descriptors(current.arrow()),
            );
            current = cast::<Self, Object, _, Tagged<Self>>(next);
        }
    }

    /// Returns the map to be used for instances when the given {prototype} is
    /// passed to an Object.create call. Might transition the given {prototype}.
    pub unsafe fn get_object_create_map(
        isolate: *mut Isolate,
        prototype: DirectHandle<JSPrototype>,
    ) -> DirectHandle<Self> {
        let mut map = DirectHandle::with_object(
            JSFunction::initial_map(
                Context::object_function(Isolate::native_context(isolate).arrow().arrow() as *const Context).arrow(),
            ),
            isolate,
        );
        if Self::prototype(map.arrow().arrow().arrow()).base.base.eq(prototype.deref_3().base.base) {
            return map;
        }
        if is_null(prototype.deref_3().base) {
            return DirectHandle::from_handle(Isolate::slow_object_with_null_prototype_map(isolate));
        }
        if is_js_object_that_can_be_tracked_as_prototype_heap_object(prototype.deref_3().base) {
            let js_prototype = cast::<JSObject, JSPrototype, _, DirectHandle<JSObject>>(prototype);
            if !Self::is_prototype_map(
                HeapObject::map(js_prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            ) {
                JSObject::optimize_as_prototype(js_prototype, true);
            }
            if Self::belongs_to_same_native_context_as(
                HeapObject::map(js_prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
                Isolate::context(isolate),
            ) {
                let info = Self::get_or_create_prototype_info(
                    DirectHandle::from_direct_handle_js_object(js_prototype),
                    isolate,
                );
                // TODO(verwaest): Use inobject slack tracking for this map.
                let mut map_obj = TaggedHeapObject::new();
                if PrototypeInfo::object_create_map(info.arrow().arrow().arrow(), Isolate::context(isolate))
                    .base
                    .get_heap_object_if_weak_weak(&raw mut map_obj)
                {
                    map = direct_handle_tagged::<Self, Tagged<Self>>(
                        cast::<Self, HeapObject, _, Tagged<Self>>(map_obj),
                        isolate,
                    );
                } else {
                    map = DirectHandle::from_handle(Self::copy_initial_map(isolate, map));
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
        isolate: *mut Isolate,
        from: DirectHandle<Self>,
        prototype: DirectHandle<JSReceiver>,
    ) -> Handle<Self> {
        // DCHECK(IsUndefined(from->get_back_pointer()));
        if is_js_object_that_can_be_tracked_as_prototype_heap_object(prototype.deref().base) {
            let js_prototype = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(prototype);
            if !Self::is_prototype_map(
                HeapObject::map(js_prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            ) {
                JSObject::optimize_as_prototype(js_prototype, true);
            }
            let info =
                Self::get_or_create_prototype_info(DirectHandle::from_direct_handle_js_object(js_prototype), isolate);
            let mut map_obj = TaggedHeapObject::new();
            let map: Handle<Self>;
            if PrototypeInfo::get_derived_map(info.arrow().arrow().arrow(), from)
                .base
                .get_heap_object_if_weak_weak(&raw mut map_obj)
            {
                map = handle::<Self, Tagged<Self>>(cast::<Self, HeapObject, _, Tagged<Self>>(map_obj), isolate);
            } else {
                map = Self::copy_initial_map(isolate, from);
                Self::set_new_target_is_base(map.arrow().arrow(), false);
                if Self::prototype(map.arrow().arrow()).base.base.ne(prototype.deref().base.base) {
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
        if Self::prototype(from.arrow().arrow().arrow()).base.base.eq(prototype.deref().base.base) {
            return handle::<Self, Tagged<Self>>(from.deref(), isolate);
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
        if !current.is_null() && Map::elements_kind(current.arrow().arrow().arrow()) == elements_kind {
            return true;
        }
    }
    false
}

impl Map {
    pub unsafe fn find_elements_kind_transitioned_map(
        this: *mut Self,
        isolate: *mut Isolate,
        candidates: span<DirectHandle<Self>>,
        cmode: ConcurrencyMode,
    ) -> Tagged<Self> {
        if Self::is_detached(this, isolate) {
            return Tagged::new();
        }
        let kind = Self::elements_kind(this);
        let mut is_packed = is_fast_packed_elements_kind(kind);
        let mut transition = <Tagged<Self>>::new();
        if is_transitionable_fast_elements_kind(kind) {
            // Check the state of the root map.
            let mut root_map = Self::find_root_map(this);
            if !Self::equivalent_to_for_elements_kind_transition(this, root_map, cmode) {
                return Tagged::new();
            }
            root_map = Self::lookup_elements_transition_map(root_map.arrow(), isolate, kind, cmode);
            rt::dcheck!(!root_map.base.is_null());
            // Starting from the next existing elements kind transition try to
            // replay the property transitions that does not involve instance rewriting
            // (ElementsTransitionAndStoreStub does not support that).
            root_map = Self::elements_transition_map(root_map.arrow(), isolate, cmode);
            while !root_map.base.is_null() && Self::has_fast_elements(root_map.arrow()) {
                'next: {
                    // If root_map's elements kind doesn't match any of the elements kind in
                    // the candidates there is no need to do any additional work.
                    if !has_elements_kind(candidates, Self::elements_kind(root_map.arrow())) {
                        break 'next;
                    }
                    let current =
                        Self::try_replay_property_transitions(root_map.arrow(), isolate, Tagged::from_ptr(this), cmode);
                    if current.base.is_null() {
                        break 'next;
                    }
                    if Self::instances_need_rewriting(this, current, cmode) {
                        break 'next;
                    }
                    let current_is_packed = is_fast_packed_elements_kind(Self::elements_kind(current.arrow()));
                    if contains_map(candidates, current) && (is_packed || !current_is_packed) {
                        transition = current;
                        is_packed = is_packed && current_is_packed;
                    }
                }
                root_map = Self::elements_transition_map(root_map.arrow(), isolate, cmode);
            }
        }
        transition
    }
}

pub unsafe fn find_closest_elements_transition(
    isolate: *mut Isolate,
    map: Tagged<Map>,
    to_kind: ElementsKind,
    cmode: ConcurrencyMode,
) -> Tagged<Map> {
    // Ensure we are requested to search elements kind transition "near the root".
    // DCHECK_EQ(map->find_root_map()->number_of_own_descriptors(), map->number_of_own_descriptors());
    let mut current_map = map;
    let mut kind = Map::elements_kind(map.arrow());
    while kind != to_kind {
        let next_map = Map::elements_transition_map(current_map.arrow(), isolate, cmode);
        if next_map.base.is_null() {
            return current_map;
        }
        kind = Map::elements_kind(next_map.arrow());
        current_map = next_map;
    }
    // DCHECK_EQ(to_kind, current_map->elements_kind());
    current_map
}

impl Map {
    /// Returns the map that this (root) map transitions to if its elements_kind
    /// is changed to |elements_kind|, or |nullptr| if no such map is cached yet.
    pub unsafe fn lookup_elements_transition_map(
        this: *mut Self,
        isolate: *mut Isolate,
        to_kind: ElementsKind,
        cmode: ConcurrencyMode,
    ) -> Tagged<Self> {
        let to_map = find_closest_elements_transition(isolate, Tagged::from_ptr(this), to_kind, cmode);
        if Self::elements_kind(to_map.arrow()) == to_kind {
            return to_map;
        }
        Tagged::new()
    }

    /// Returns true if this map belongs to the initial Array.prototype or
    /// Object.prototype of any native context (i.e. objects guarded by the
    /// isolate-wide "no elements" protector).
    pub unsafe fn is_map_in_array_prototype_chain(this: *const Self, isolate: *mut Isolate) -> bool {
        let type_ = Self::instance_type(this);
        if type_ == instance_types::JS_OBJECT_PROTOTYPE_TYPE {
            return true;
        }
        if type_ == instance_types::JS_ARRAY_TYPE {
            // Keep in sync with Isolate::is_in_creation_context.
            let metamap = HeapObject::map(this as *const HeapObject);
            // Filter out native-context independent objects.
            if metamap.base.base.eq(ReadOnlyRoots::from_isolate(isolate).meta_map().base.base.base) {
                return false;
            }
            let native_context = Self::native_context(metamap.arrow());
            return eq_tagged_impl(
                HeapObject::map(Context::initial_array_prototype(native_context.arrow() as *const Context).arrow()
                    as *const HeapObject)
                .base
                .base,
                this as *const HeapObject,
            );
        }
        false
    }

    /// Returns a new map with all transitions dropped from the given map and
    /// the ElementsKind set.
    pub unsafe fn transition_elements_to(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        to_kind: ElementsKind,
    ) -> DirectHandle<Self> {
        let from_kind = Self::elements_kind(map.arrow().arrow().arrow());
        if from_kind == to_kind {
            return map;
        }
        // We should never be trying to go backwards in the elements kind manifold.
        rt::dcheck!(!is_holey_elements_kind(from_kind) || to_kind != get_packed_elements_kind(from_kind));
        let native_context = <Tagged<Context>>::from_tagged(Context::native_context(Isolate::context(isolate).arrow()));
        if matches!(from_kind, ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS) {
            if map.deref().base.base.eq(Context::fast_aliased_arguments_map(native_context.arrow()).base.base) {
                rt::dcheck!(matches!(to_kind, ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS));
                return direct_handle_tagged::<Self, Tagged<Self>>(
                    Context::slow_aliased_arguments_map(native_context.arrow()),
                    isolate,
                );
            }
        } else if matches!(from_kind, ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS) {
            if map.deref().base.base.eq(Context::slow_aliased_arguments_map(native_context.arrow()).base.base) {
                rt::dcheck!(matches!(to_kind, ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS));
                return direct_handle_tagged::<Self, Tagged<Self>>(
                    Context::fast_aliased_arguments_map(native_context.arrow()),
                    isolate,
                );
            }
        } else if is_fast_elements_kind(from_kind) && is_fast_elements_kind(to_kind) {
            // Reuse map transitions for JSArrays.
            if Context::get_initial_js_array_map(native_context.arrow(), from_kind).base.base.eq(map.deref().base.base)
            {
                let maybe_transitioned_map =
                    Context::get_no_cell(native_context.arrow(), Context::array_map_index(to_kind));
                if is_map(maybe_transitioned_map) {
                    return direct_handle_tagged::<Self, Tagged<Self>>(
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
        {
            rt::local!(t = MapUpdater::construct(isolate, map));
            MapUpdater::reconfigure_elements_kind(t, to_kind)
        }
    }
}

pub unsafe fn add_missing_elements_transitions(
    isolate: *mut Isolate,
    map: Handle<Map>,
    to_kind: ElementsKind,
) -> Handle<Map> {
    // DCHECK(is_transition_elements_kind(map->elements_kind()));
    let mut current_map = map;
    let mut kind = Map::elements_kind(map.arrow().arrow());
    let mut flag = TransitionFlag::INSERT_TRANSITION;
    if Map::is_detached(map.arrow().arrow(), isolate) {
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
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        kind: ElementsKind,
        cmode: ConcurrencyMode,
    ) -> optional<Tagged<Self>> {
        let closest_map = find_closest_elements_transition(isolate, map.deref(), kind, cmode);
        if Self::elements_kind(closest_map.arrow()) != kind {
            return optional::new();
        }
        optional::from_value(closest_map)
    }

    pub unsafe fn as_elements_kind(isolate: *mut Isolate, map: DirectHandle<Self>, kind: ElementsKind) -> Handle<Self> {
        let closest_map = Handle::with_object(
            find_closest_elements_transition(isolate, map.deref(), kind, ConcurrencyMode::Synchronous),
            isolate,
        );
        if Self::elements_kind(closest_map.arrow().arrow()) == kind {
            return closest_map;
        }
        add_missing_elements_transitions(isolate, closest_map, kind)
    }

    /// Returns the number of enumerable properties.
    pub unsafe fn number_of_enumerable_properties(this: *const Self) -> i32 {
        let mut result: i32 = 0;
        let descs = Self::instance_descriptors_with_acquire_load_tag(this, ACQUIRE_LOAD);
        let mut range = Self::iterate_own_descriptors(this);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            if (DescriptorArray::get_details(descs.arrow(), i).attributes() & ONLY_ENUMERABLE) == 0
                && !Object::filter_key(
                    TaggedObject::from_tagged_impl(DescriptorArray::get_key(descs.arrow(), i).base.base),
                    ENUMERABLE_STRINGS,
                )
            {
                result = result.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        result
    }

    /// Returns the next free property offset (only valid for FAST MODE).
    pub unsafe fn next_free_field_storage_location(this: *const Self) -> FieldStorageLocation {
        let number_of_own_descriptors = Self::number_of_own_descriptors(this);
        let descs = Self::instance_descriptors_with_acquire_load_tag(this, ACQUIRE_LOAD);
        // Search properties backwards to find the last field.
        let mut i = number_of_own_descriptors.wrapping_sub(1);
        while i >= 0 {
            let details = DescriptorArray::get_details(descs.arrow(), InternalIndex::new(i as usize));
            if matches!(details.location(), PropertyLocation::Field) {
                return details
                    .storage_location()
                    .next(Self::instance_size_in_words(this), details.field_width_in_words());
            }
            i -= 1;
        }
        // We didn't find a field, so this must be the first field in the object.
        FieldStorageLocation::first(
            Self::get_in_object_properties_start_in_words(this),
            Self::instance_size_in_words(this),
        )
    }

    /// Checks whether all properties are stored either in the map or on the object
    /// (inobject, properties, or elements backing store), requiring no special
    /// checks.
    pub unsafe fn only_has_simple_properties(this: *const Self) -> bool {
        // Wrapped string elements aren't explicitly stored in the elements backing
        // store, but are loaded indirectly from the underlying string.
        !is_string_wrapper_elements_kind(Self::elements_kind(this))
            && !is_special_receiver_map(Tagged::from_ptr(this))
            && !Self::is_dictionary_map(this)
    }

    /// Returns true if there is an object with potentially read-only elements
    /// in the prototype chain. It could be a Proxy, a string wrapper,
    /// an object with DICTIONARY_ELEMENTS potentially containing read-only
    /// elements or an object with any frozen elements, or a slow arguments object.
    pub unsafe fn should_check_for_read_only_elements_in_prototype_chain(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> bool {
        // If this map has TypedArray elements kind, we won't look at the prototype
        // chain, so we can return early.
        if is_typed_array_elements_kind(Self::elements_kind(this)) {
            return false;
        }
        let mut iter = PrototypeIterator::new(isolate, Tagged::from_ptr(this), WhereToEnd::END_AT_NULL);
        while !PrototypeIterator::is_at_end(&raw const iter) {
            // Be conservative, don't look into any JSReceivers that may have custom
            // elements. For example, into JSProxies, String wrappers (which have have
            // non-configurable, non-writable elements), API objects, etc.
            if is_custom_elements_receiver_map(HeapObject::map(
                PrototypeIterator::get_current::<JSPrototype, TaggedUnion<JSPrototype>>(&raw const iter).base.arrow(),
            )) {
                return true;
            }
            let current = PrototypeIterator::get_current::<JSObject, Tagged<JSObject>>(&raw const iter);
            let elements_kind = JSObject::get_elements_kind(current.arrow());
            // If this prototype has TypedArray elements kind, we won't look any further
            // in the prototype chain, so we can return early.
            if is_typed_array_elements_kind(elements_kind) {
                return false;
            }
            if is_frozen_elements_kind(elements_kind) {
                return true;
            }
            if is_dictionary_elements_kind(elements_kind)
                && NumberDictionary::requires_slow_elements(JSObject::element_dictionary(current.arrow()).arrow())
            {
                return true;
            }
            if is_slow_arguments_elements_kind(elements_kind) {
                let elements = cast::<SloppyArgumentsElements, FixedArrayBase, _, Tagged<SloppyArgumentsElements>>(
                    JSObject::elements(current.arrow()),
                );
                let arguments =
                    TaggedObject::from_tagged_impl(SloppyArgumentsElements::arguments(elements.arrow()).base.base);
                if NumberDictionary::requires_slow_elements(
                    cast::<NumberDictionary, Object, _, Tagged<NumberDictionary>>(arguments).arrow(),
                ) {
                    return true;
                }
            }
            PrototypeIterator::advance(&raw mut iter);
        }
        false
    }

    pub unsafe fn raw_copy(
        isolate: *mut Isolate,
        src_handle: DirectHandle<Self>,
        instance_size: i32,
        inobject_properties: i32,
    ) -> Handle<Self> {
        let map_size = Self::allocated_size(src_handle.arrow().arrow().arrow());
        let result = Factory::new_map(
            Isolate::factory(isolate),
            DirectHandle::from_direct_handle_map(src_handle),
            map_size,
            Self::instance_type(src_handle.arrow().arrow().arrow()),
            instance_size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            AllocationType::Map,
        );
        // We have to set the bitfields before any potential GCs could happen because
        // heap verification might fail otherwise.
        let src = src_handle.deref();
        let raw = result.deref();
        Self::set_constructor_or_back_pointer(
            raw.arrow(),
            Self::get_constructor_raw(src.arrow()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_bit_field(raw.arrow(), Self::bit_field(src.arrow()));
        Self::set_bit_field2(raw.arrow(), Self::bit_field2(src.arrow()));
        let mut bits3 = Self::bit_field3(src.arrow())
            .with_owns_descriptors(true)
            .with_number_of_own_descriptors(0)
            .with_enum_length(INVALID_ENUM_CACHE_SENTINEL)
            .with_is_deprecated(false)
            .with_is_in_retained_map_list(false);
        if !bits3.is_dictionary_map() {
            bits3 = bits3.with_is_unstable(false);
        }
        // Same as bit_field comment above.
        Self::set_bit_field3(raw.arrow(), bits3);
        if V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
            let mut infos = <Tagged<PrototypeSharedClosureInfo>>::new();
            if Self::try_get_prototype_shared_closure_info(src_handle.arrow().arrow().arrow(), &raw mut infos) {
                Self::set_prototype_shared_closure_info(raw.arrow(), infos);
            }
        }
        if Self::is_extended_map(raw.arrow()) {
            rt::dcheck!(ExtendedMap::MINIMUM_SIZE <= map_size);
            let src_addr = HeapObject::address(src.arrow() as *const HeapObject).wrapping_add(Self::SIZE as usize);
            let raw_addr = HeapObject::address(raw.arrow() as *const HeapObject).wrapping_add(Self::SIZE as usize);
            let mut count = map_size.wrapping_sub(Self::SIZE) / TAGGED_SIZE;
            rt::dcheck!(0 < count);
            // Copy bit_field_ex along with other raw bitfields and padding
            // (within one TAGGED_SIZE), followed by other tagged fields.
            copy_tagged(raw_addr, src_addr, count as u32);
            count = count.wrapping_sub(1);
            if count != 0 {
                // Trigger write barrier for the remaining tagged fields.
                let slot = CompressedObjectSlot::new(raw_addr.wrapping_add(TAGGED_SIZE as usize));
                WriteBarrier::for_range(
                    Isolate::heap_mut(isolate),
                    raw.base,
                    slot,
                    slot.base.add::<{ SLOT_DATA_SIZE_U32 }>(count as u32),
                );
            }
        }
        let prototype =
            DirectHandle::with_object_tagged_2(Self::prototype(src_handle.arrow().arrow().arrow()), isolate);
        Self::set_prototype_isolate(isolate, DirectHandle::from_handle(result), prototype, true);
        result
    }

    pub unsafe fn normalize_instance_type_bool(
        isolate: *mut Isolate,
        fast_map: DirectHandle<Self>,
        new_instance_type: InstanceType,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle<JSPrototype>,
        mode: PropertyNormalizationMode,
        mut use_cache: bool,
        reason: *const i8,
    ) -> Handle<Self> {
        // DCHECK(!fast_map->is_dictionary_map());
        let meta_map = HeapObject::map(fast_map.arrow().arrow().arrow() as *const HeapObject);
        if Self::is_prototype_map(fast_map.arrow().arrow().arrow()) {
            use_cache = false;
        }
        if Self::instance_type(fast_map.arrow().arrow().arrow()) != new_instance_type {
            use_cache = false;
        }
        let mut cache = DirectHandle::<NormalizedMapCache>::new();
        if use_cache {
            let maybe_native_context = Self::native_context_or_null(meta_map.arrow());
            rt::dcheck!(!is_null_object(maybe_native_context));
            let normalized_map_cache = Context::normalized_map_cache(
                cast::<NativeContext, Object, _, Tagged<NativeContext>>(maybe_native_context).arrow() as *const Context,
            );
            use_cache = !is_undefined_object(normalized_map_cache);
            if use_cache {
                cache =
                    cast::<NormalizedMapCache, Object, _, DirectHandle<NormalizedMapCache>>(direct_handle_tagged::<
                        Object,
                        TaggedObject,
                    >(
                        normalized_map_cache,
                        isolate,
                    ));
            }
        }
        let mut new_map = Handle::<Self>::new();
        if use_cache
            && NormalizedMapCache::get(
                cache.arrow().arrow().arrow(),
                isolate,
                fast_map,
                new_elements_kind,
                (if new_prototype.is_null() {
                    Self::prototype(fast_map.arrow().arrow().arrow())
                } else {
                    new_prototype.deref_3()
                })
                .base,
                mode,
            )
            .to_handle(&raw mut new_map)
        {
            if V8_FLAGS.log_maps.to_value() {
                if V8_FLAGS.log.to_value() {
                    V8FileLogger::map_event(
                        Isolate::v8_file_logger(isolate),
                        c"NormalizeCached".as_ptr(),
                        fast_map,
                        DirectHandle::from_handle(new_map),
                        reason,
                        DirectHandle::<HeapObject>::new(),
                    );
                }
            }
        } else {
            new_map = Self::copy_normalized(isolate, fast_map, mode);
            Self::set_instance_type(new_map.arrow().arrow(), new_instance_type);
            Self::set_elements_kind(new_map.arrow().arrow(), new_elements_kind);
            if !new_prototype.is_null() {
                Self::set_prototype_isolate(isolate, DirectHandle::from_handle(new_map), new_prototype, true);
                // DCHECK(new_map->is_dictionary_map() && !new_map->is_deprecated());
            }
            if use_cache {
                NormalizedMapCache::set(
                    cache.arrow().arrow().arrow(),
                    isolate,
                    fast_map,
                    DirectHandle::from_handle(new_map),
                );
            }
            if V8_FLAGS.log_maps.to_value() {
                if V8_FLAGS.log.to_value() {
                    V8FileLogger::map_event(
                        Isolate::v8_file_logger(isolate),
                        c"Normalize".as_ptr(),
                        fast_map,
                        DirectHandle::from_handle(new_map),
                        reason,
                        DirectHandle::<HeapObject>::new(),
                    );
                }
            }
        }
        Self::notify_leaf_map_layout_change(fast_map.arrow().arrow().arrow(), isolate);
        new_map
    }

    pub unsafe fn copy_normalized(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
    ) -> Handle<Self> {
        let mut new_instance_size = Self::instance_size(map.arrow().arrow().arrow());
        if matches!(mode, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES) {
            new_instance_size = new_instance_size
                .wrapping_sub(Self::get_in_object_properties(map.arrow().arrow().arrow()).wrapping_mul(TAGGED_SIZE));
        }
        let result = Self::raw_copy(
            isolate,
            map,
            new_instance_size,
            if matches!(mode, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES) {
                0
            } else {
                Self::get_in_object_properties(map.arrow().arrow().arrow())
            },
        );
        let raw = result.deref();
        // Clear the unused_property_fields explicitly as this field should not
        // be accessed for normalized maps.
        Self::set_in_object_unused_property_fields(raw.arrow(), 0);
        Self::set_is_dictionary_map(raw.arrow(), true);
        Self::set_is_migration_target(raw.arrow(), false);
        Self::set_may_have_interesting_properties(raw.arrow(), true);
        Self::set_construction_counter(raw.arrow(), Self::NO_SLACK_TRACKING);
        result
    }

    // Return an immutable prototype exotic object version of the input map.
    // Never even try to cache it in the transition tree, as it is intended
    // for the global object and its prototype chain, and excluding it saves
    // memory on the map transition tree.

    pub unsafe fn transition_to_immutable_proto(isolate: *mut Isolate, map: DirectHandle<Self>) -> DirectHandle<Self> {
        let new_map = DirectHandle::from_handle(Self::copy(
            isolate,
            map,
            c"ImmutablePrototype".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Self::set_is_immutable_proto(new_map.arrow().arrow().arrow(), true);
        new_map
    }

    pub unsafe fn copy_initial_map_normalized(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
    ) -> DirectHandle<Self> {
        DirectHandle::from_handle(Self::copy_normalized(isolate, map, mode))
    }

    pub unsafe fn copy_initial_map_with_instance_size(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        instance_size: i32,
        inobject_properties: i32,
        unused_property_fields: i32,
    ) -> Handle<Self> {
        let result = Self::raw_copy(isolate, map, instance_size, inobject_properties);
        // Please note instance_type and instance_size are set when allocated.
        Self::set_in_object_unused_property_fields(result.arrow().arrow(), unused_property_fields);
        let number_of_own_descriptors = Self::number_of_own_descriptors(map.arrow().arrow().arrow());
        if number_of_own_descriptors > 0 {
            // The copy will use the same descriptors array without ownership.
            let descriptors = Self::instance_descriptors(map.arrow().arrow().arrow());
            Self::set_owns_descriptors(result.arrow().arrow(), false);
            Self::update_descriptors(result.arrow().arrow(), descriptors, number_of_own_descriptors);
            // DCHECK_EQ(result->number_of_fields(ConcurrencyMode::Synchronous), result->get_in_object_properties() -
            //     result->unused_property_fields());
        }
        result
    }

    pub unsafe fn copy_drop_descriptors(isolate: *mut Isolate, map: DirectHandle<Self>) -> Handle<Self> {
        let result = Self::raw_copy(
            isolate,
            map,
            Self::instance_size(map.arrow().arrow().arrow()),
            if is_js_object_map(map.deref()) { Self::get_in_object_properties(map.arrow().arrow().arrow()) } else { 0 },
        );
        // Please note instance_type and instance_size are set when allocated.
        if is_js_object_map(map.deref()) {
            Self::copy_unused_property_fields(result.arrow().arrow(), map.deref());
        }
        Self::notify_leaf_map_layout_change(map.arrow().arrow().arrow(), isolate);
        result
    }

    pub unsafe fn share_descriptor(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        mut descriptors: DirectHandle<DescriptorArray>,
        descriptor: *mut Descriptor,
    ) -> Handle<Self> {
        // Sanity check. This path is only to be taken if the map owns its descriptor
        // array, implying that its number_of_own_descriptors equals the number of
        // descriptors in the descriptor array.
        // DCHECK_EQ(map->number_of_own_descriptors(), map->instance_descriptors()->number_of_descriptors());
        let result = Self::copy_drop_descriptors(isolate, map);
        let name = Descriptor::get_key(descriptor);
        // Properly mark the {result} if the {name} is an "interesting symbol".
        if Name::is_interesting(name.arrow().arrow().arrow(), isolate) {
            Self::set_may_have_interesting_properties(result.arrow().arrow(), true);
        }
        // Ensure there's space for the new descriptor in the shared descriptor array.
        if DescriptorArray::number_of_slack_descriptors(descriptors.arrow().arrow().arrow()) == 0 {
            let old_size = DescriptorArray::number_of_descriptors(descriptors.arrow().arrow().arrow()) as i32;
            if old_size == 0 {
                descriptors = DirectHandle::from_handle(DescriptorArray::allocate::<Isolate, Factory>(
                    isolate,
                    0,
                    1,
                    AllocationType::Young,
                ));
            } else {
                let slack = Self::slack_for_array_size(old_size, MAX_NUMBER_OF_DESCRIPTORS);
                Self::ensure_descriptor_slack(isolate, map, slack);
                descriptors = direct_handle_tagged::<DescriptorArray, Tagged<DescriptorArray>>(
                    Self::instance_descriptors(map.arrow().arrow().arrow()),
                    isolate,
                );
            }
        }
        DescriptorArray::append(descriptors.arrow().arrow().arrow(), descriptor);
        Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        // Account for the field before publishing the transition.
        if matches!(Descriptor::get_details(descriptor).location(), PropertyLocation::Field) {
            Self::account_added_property_field(result.arrow().arrow());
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
        isolate: *mut Isolate,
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
        if !is_undefined(Self::get_back_pointer(parent.arrow().arrow().arrow())) {
            Self::set_owns_descriptors(parent.arrow().arrow().arrow(), false);
        } else if !Self::is_detached(parent.arrow().arrow().arrow(), isolate) {
            // |parent| is initial map and it must not contain descriptors in the
            // descriptors array that do not belong to the map.
            // DCHECK_EQ(parent->number_of_own_descriptors(), parent->instance_descriptors()->number_of_descriptors());
        }
        if Self::is_detached(parent.arrow().arrow().arrow(), isolate) && !force_connect {
            // DCHECK(child->is_detached(isolate));
            if V8_FLAGS.log_maps.to_value() {
                if V8_FLAGS.log.to_value() {
                    V8FileLogger::map_event(
                        Isolate::v8_file_logger(isolate),
                        c"Transition".as_ptr(),
                        parent,
                        child,
                        c"prototype".as_ptr(),
                        DirectHandle::<HeapObject>::from_direct_handle_name(name),
                    );
                }
            }
        } else {
            TransitionsAccessor::insert(isolate, parent, name, child, transition_kind);
            if V8_FLAGS.log_maps.to_value() {
                if V8_FLAGS.log.to_value() {
                    V8FileLogger::map_event(
                        Isolate::v8_file_logger(isolate),
                        c"Transition".as_ptr(),
                        parent,
                        child,
                        rt::EMPTY.as_ptr(),
                        DirectHandle::<HeapObject>::from_direct_handle_name(name),
                    );
                }
            }
        }
    }

    pub unsafe fn copy_replace_descriptors(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        flag: TransitionFlag,
        maybe_name: MaybeDirectHandle<Name>,
        reason: *const i8,
        transition_kind: TransitionKindFlag,
    ) -> Handle<Self> {
        // Special transitions need to pass an init_map function to initialize the map
        // before inserting it into the transition tree.
        check_implies!(matches!(flag, TransitionFlag::INSERT_TRANSITION), matches!(transition_kind, TransitionKindFlag::PROPERTY_TRANSITION | TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION), c"flag == INSERT_TRANSITION implies transition_kind == PROPERTY_TRANSITION || transition_kind == SIMPLE_PROPERTY_TRANSITION");
        Self::copy_replace_descriptors_closure(
            isolate,
            map,
            descriptors,
            flag,
            |_: Handle<Self>| {},
            maybe_name,
            reason,
            transition_kind,
        )
    }

    pub unsafe fn copy_replace_descriptors_closure(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        flag: TransitionFlag,
        init_map: impl Fn(Handle<Self>) + Copy,
        maybe_name: MaybeDirectHandle<Name>,
        reason: *const i8,
        transition_kind: TransitionKindFlag,
    ) -> Handle<Self> {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        let result = Self::copy_drop_descriptors(isolate, map);
        let mut is_connected = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = DirectHandle::<Name>::new();
        if maybe_name.to_handle(&raw mut name) && Name::is_interesting(name.arrow().arrow().arrow(), isolate) {
            Self::set_may_have_interesting_properties(result.arrow().arrow(), true);
        }
        let mut insert_transition = false;
        if Self::is_prototype_map(map.arrow().arrow().arrow()) {
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        } else if matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
        {
            insert_transition = true;
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
            // DCHECK(!maybe_name.is_null());
            is_connected = true;
        } else if matches!(transition_kind, TransitionKindFlag::PROTOTYPE_TRANSITION)
            || Bootstrapper::is_active(Isolate::bootstrapper(isolate))
        {
            // Prototype transitions are always between root maps. UpdatePrototype
            // uses the MapUpdater and instance migration. Thus, field generalization
            // is allowed to happen lazily.
            // DCHECK_IMPLIES(transition_kind == PROTOTYPE_TRANSITION, IsUndefined(map->get_back_pointer()));
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        } else {
            DescriptorArray::generalize_all_fields(descriptors.arrow().arrow().arrow());
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        }
        if insert_transition {
            Self::connect_transition(isolate, map, DirectHandle::from_handle(result), name, transition_kind, false);
        }
        if V8_FLAGS.log_maps.to_value() && !is_connected {
            if V8_FLAGS.log.to_value() {
                V8FileLogger::map_event(
                    Isolate::v8_file_logger(isolate),
                    c"ReplaceDescriptors".as_ptr(),
                    map,
                    DirectHandle::from_handle(result),
                    reason,
                    if maybe_name.is_null() {
                        DirectHandle::<HeapObject>::new()
                    } else {
                        DirectHandle::<HeapObject>::from_direct_handle_name(name)
                    },
                );
            }
        }
        result
    }

    pub unsafe fn copy_replace_descriptors_closure_2(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        flag: TransitionFlag,
        init_map: impl Fn(Handle<Self>) + Copy,
        maybe_name: MaybeDirectHandle<Name>,
        reason: *const i8,
        transition_kind: TransitionKindFlag,
    ) -> Handle<Self> {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        let result = Self::copy_drop_descriptors(isolate, map);
        let mut is_connected = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = DirectHandle::<Name>::new();
        if maybe_name.to_handle(&raw mut name) && Name::is_interesting(name.arrow().arrow().arrow(), isolate) {
            Self::set_may_have_interesting_properties(result.arrow().arrow(), true);
        }
        let mut insert_transition = false;
        if Self::is_prototype_map(map.arrow().arrow().arrow()) {
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        } else if matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
        {
            insert_transition = true;
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
            // DCHECK(!maybe_name.is_null());
            is_connected = true;
        } else if matches!(transition_kind, TransitionKindFlag::PROTOTYPE_TRANSITION)
            || Bootstrapper::is_active(Isolate::bootstrapper(isolate))
        {
            // Prototype transitions are always between root maps. UpdatePrototype
            // uses the MapUpdater and instance migration. Thus, field generalization
            // is allowed to happen lazily.
            // DCHECK_IMPLIES(transition_kind == PROTOTYPE_TRANSITION, IsUndefined(map->get_back_pointer()));
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        } else {
            DescriptorArray::generalize_all_fields(descriptors.arrow().arrow().arrow());
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        }
        init_map(result);
        if insert_transition {
            Self::connect_transition(isolate, map, DirectHandle::from_handle(result), name, transition_kind, false);
        }
        if V8_FLAGS.log_maps.to_value() && !is_connected {
            if V8_FLAGS.log.to_value() {
                V8FileLogger::map_event(
                    Isolate::v8_file_logger(isolate),
                    c"ReplaceDescriptors".as_ptr(),
                    map,
                    DirectHandle::from_handle(result),
                    reason,
                    if maybe_name.is_null() {
                        DirectHandle::<HeapObject>::new()
                    } else {
                        DirectHandle::<HeapObject>::from_direct_handle_name(name)
                    },
                );
            }
        }
        result
    }

    pub unsafe fn copy_replace_descriptors_closure_3(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        flag: TransitionFlag,
        init_map: impl Fn(DirectHandle<Self>) + Copy,
        maybe_name: MaybeDirectHandle<Name>,
        reason: *const i8,
        transition_kind: TransitionKindFlag,
    ) -> Handle<Self> {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        let result = Self::copy_drop_descriptors(isolate, map);
        let mut is_connected = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = DirectHandle::<Name>::new();
        if maybe_name.to_handle(&raw mut name) && Name::is_interesting(name.arrow().arrow().arrow(), isolate) {
            Self::set_may_have_interesting_properties(result.arrow().arrow(), true);
        }
        let mut insert_transition = false;
        if Self::is_prototype_map(map.arrow().arrow().arrow()) {
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        } else if matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
        {
            insert_transition = true;
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
            // DCHECK(!maybe_name.is_null());
            is_connected = true;
        } else if matches!(transition_kind, TransitionKindFlag::PROTOTYPE_TRANSITION)
            || Bootstrapper::is_active(Isolate::bootstrapper(isolate))
        {
            // Prototype transitions are always between root maps. UpdatePrototype
            // uses the MapUpdater and instance migration. Thus, field generalization
            // is allowed to happen lazily.
            // DCHECK_IMPLIES(transition_kind == PROTOTYPE_TRANSITION, IsUndefined(map->get_back_pointer()));
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        } else {
            DescriptorArray::generalize_all_fields(descriptors.arrow().arrow().arrow());
            Self::initialize_descriptors(result.arrow().arrow(), descriptors.deref());
        }
        init_map(DirectHandle::from_handle(result));
        if insert_transition {
            Self::connect_transition(isolate, map, DirectHandle::from_handle(result), name, transition_kind, false);
        }
        if V8_FLAGS.log_maps.to_value() && !is_connected {
            if V8_FLAGS.log.to_value() {
                V8FileLogger::map_event(
                    Isolate::v8_file_logger(isolate),
                    c"ReplaceDescriptors".as_ptr(),
                    map,
                    DirectHandle::from_handle(result),
                    reason,
                    if maybe_name.is_null() {
                        DirectHandle::<HeapObject>::new()
                    } else {
                        DirectHandle::<HeapObject>::from_direct_handle_name(name)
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
        isolate: *mut Isolate,
        split_map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
    ) -> Handle<Self> {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        let split_nof = Self::number_of_own_descriptors(split_map.arrow().arrow().arrow());
        let nof_descriptors = DescriptorArray::number_of_descriptors(descriptors.arrow().arrow().arrow()) as i32;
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
        Self::set_in_object_unused_property_fields(last_map.arrow().arrow(), 0);
        Self::initialize_descriptors(last_map.arrow().arrow(), descriptors.deref());
        Self::set_may_have_interesting_properties(last_map.arrow().arrow(), true);
        // During creation of intermediate maps we violate descriptors sharing
        // invariant since the last map is not yet connected to the transition tree
        // we create here. But it is safe because GC never trims map's descriptors
        // if there are no dead transitions from that map and this is exactly the
        // case for all the intermediate maps we create here.
        let mut map = split_map;
        let mut range = InternalIndexRange::with_max(split_nof as usize, (nof_descriptors - 1) as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let new_map = DirectHandle::from_handle(Self::copy_drop_descriptors(isolate, map));
            // Force connection of these maps to prevent split_map being a root map to
            // be treated as detached.
            Self::install_descriptors(isolate, map, new_map, i, descriptors, /* force_connect */ true);
            // DCHECK_EQ(new_map->get_back_pointer(), *map);
            map = new_map;
            InternalIndex::inc(&raw mut begin);
        }
        Self::notify_leaf_map_layout_change(map.arrow().arrow().arrow(), isolate);
        Self::set_may_have_interesting_properties(last_map.arrow().arrow(), false);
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
        isolate: *mut Isolate,
        parent: DirectHandle<Self>,
        child: DirectHandle<Self>,
        new_descriptor: InternalIndex,
        descriptors: DirectHandle<DescriptorArray>,
        force_connect: bool,
    ) {
        // DCHECK(descriptors->IsSortedNoDuplicates());
        Self::set_instance_descriptors_i32(
            child.arrow().arrow().arrow(),
            descriptors.deref(),
            new_descriptor.as_int().wrapping_add(1),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::copy_unused_property_fields(child.arrow().arrow().arrow(), parent.deref());
        let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), new_descriptor);
        if matches!(details.location(), PropertyLocation::Field) {
            Self::account_added_property_field(child.arrow().arrow().arrow());
        }
        let name = DirectHandle::with_object(
            DescriptorArray::get_key(descriptors.arrow().arrow().arrow(), new_descriptor),
            isolate,
        );
        if Self::may_have_interesting_properties(parent.arrow().arrow().arrow())
            || Name::is_interesting(name.arrow().arrow().arrow(), isolate)
        {
            Self::set_may_have_interesting_properties(child.arrow().arrow().arrow(), true);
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

    pub unsafe fn as_detached_typed_array(isolate: *mut Isolate, map: DirectHandle<Self>) -> Handle<Self> {
        // DCHECK(InstanceTypeChecker::is_js_typed_array(map->instance_type()));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let mut new_map = Handle::<Self>::new();
        if !TransitionsAccessor::search_special_isolate(
            isolate,
            map,
            Tagged::from_tagged_read_only(roots.detached_symbol()),
        )
        .to_handle(&raw mut new_map)
        {
            new_map = Self::copy(isolate, map, c"detached TypedArray".as_ptr(), TransitionKindFlag::SPECIAL_TRANSITION);
            Self::set_instance_type(new_map.arrow().arrow(), instance_types::JS_DETACHED_TYPED_ARRAY_TYPE);
            if TransitionsAccessor::can_have_more_transitions(isolate, map) {
                let name = DirectHandle::<Name>::from_handle_symbol(FactoryBase::detached_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
                Self::connect_transition(
                    isolate,
                    map,
                    DirectHandle::from_handle(new_map),
                    name,
                    TransitionKindFlag::SPECIAL_TRANSITION,
                    false,
                );
            }
            Self::notify_leaf_map_layout_change(map.arrow().arrow().arrow(), isolate);
        }
        new_map
    }

    pub unsafe fn copy_as_elements_kind(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        kind: ElementsKind,
        flag: TransitionFlag,
    ) -> Handle<Self> {
        // Only certain objects are allowed to have non-terminal fast transitional
        // elements kinds.
        // DCHECK(is_js_object_map(*map));
        // DCHECK_IMPLIES(!map->can_have_fast_transitionable_elements_kind(), is_dictionary_elements_kind(kind) ||
        //     is_terminal_elements_kind(kind));
        let mut maybe_elements_transition_map = <Tagged<Self>>::new();
        if matches!(flag, TransitionFlag::INSERT_TRANSITION) {
            // Ensure we are requested to add elements kind transition "near the root".
            // DCHECK_EQ(map->find_root_map()->number_of_own_descriptors(), map->number_of_own_descriptors());
            maybe_elements_transition_map =
                Self::elements_transition_map(map.arrow().arrow().arrow(), isolate, ConcurrencyMode::Synchronous);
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
            Self::set_elements_kind(new_map.arrow().arrow(), kind);
            let name = DirectHandle::<Name>::from_handle_symbol(FactoryBase::elements_transition_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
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
        let new_map = Self::copy(isolate, map, c"CopyAsElementsKind".as_ptr(), TransitionKindFlag::SPECIAL_TRANSITION);
        Self::set_elements_kind(new_map.arrow().arrow(), kind);
        new_map
    }

    /// Returns a copy of the map, prepared for inserting into the transition
    /// tree (if the |map| owns descriptors then the new one will share
    /// descriptors with |map|).
    pub unsafe fn copy_for_elements_transition(isolate: *mut Isolate, map: DirectHandle<Self>) -> Handle<Self> {
        // DCHECK(!map->is_detached(isolate));
        // DCHECK(!map->is_dictionary_map());
        let new_map = Self::copy_drop_descriptors(isolate, map);
        if Self::owns_descriptors(map.arrow().arrow().arrow()) {
            // In case the map owned its own descriptors, share the descriptors and
            // transfer ownership to the new map.
            // The properties did not change, so reuse descriptors.
            Self::set_owns_descriptors(map.arrow().arrow().arrow(), false);
            Self::initialize_descriptors(
                new_map.arrow().arrow(),
                Self::instance_descriptors(map.arrow().arrow().arrow()),
            );
        } else {
            // In case the map did not own its own descriptors, a split is forced by
            // copying the map; creating a new descriptor array cell.
            let descriptors =
                DirectHandle::with_object(Self::instance_descriptors(map.arrow().arrow().arrow()), isolate);
            let number_of_own_descriptors = Self::number_of_own_descriptors(map.arrow().arrow().arrow());
            let new_descriptors =
                DescriptorArray::copy_up_to(isolate, descriptors, number_of_own_descriptors, 0, false);
            Self::initialize_descriptors(new_map.arrow().arrow(), new_descriptors.deref());
        }
        new_map
    }

    /// Returns a copy of the map, prepared for inserting into the transition
    /// tree as a prototype transition.
    pub unsafe fn copy_for_prototype_transition(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype>,
    ) -> Handle<Self> {
        // For simplicity we always copy descriptors although it would be possible to
        // share them in some situations.
        let new_map =
            Self::copy(isolate, map, c"TransitionToPrototype".as_ptr(), TransitionKindFlag::PROTOTYPE_TRANSITION);
        Self::set_prototype_isolate(isolate, DirectHandle::from_handle(new_map), prototype, true);
        new_map
    }

    /// Returns a copy of the map, with all transitions dropped from the
    /// instance descriptors.
    pub unsafe fn copy(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        reason: *const i8,
        kind: TransitionKindFlag,
    ) -> Handle<Self> {
        let descriptors = DirectHandle::with_object(Self::instance_descriptors(map.arrow().arrow().arrow()), isolate);
        let number_of_own_descriptors = Self::number_of_own_descriptors(map.arrow().arrow().arrow());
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

    pub unsafe fn create(isolate: *mut Isolate, mut inobject_properties: i32) -> Handle<Self> {
        let copy_handle = Self::copy(
            isolate,
            direct_handle_tagged::<Self, Tagged<Self>>(
                JSFunction::initial_map(Isolate::object_function(isolate).arrow().arrow()),
                isolate,
            ),
            c"MapCreate".as_ptr(),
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
        Self::set_instance_size(copy.arrow(), new_instance_size);
        Self::set_in_object_properties_start_in_words_i32(copy.arrow(), JSObject::HEADER_SIZE / TAGGED_SIZE);
        // DCHECK_EQ(copy->get_in_object_properties(), inobject_properties);
        Self::set_in_object_unused_property_fields(copy.arrow(), inobject_properties);
        Self::set_visitor_id(copy.arrow(), Self::get_visitor_id(copy));
        copy_handle
    }

    pub unsafe fn copy_for_prevent_extensions(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        attrs_to_add: PropertyAttributes,
        transition_marker: DirectHandle<Symbol>,
        reason: *const i8,
        old_map_is_dictionary_elements_kind: bool,
    ) -> Handle<Self> {
        let num_descriptors = Self::number_of_own_descriptors(map.arrow().arrow().arrow());
        let new_desc = DescriptorArray::copy_up_to_add_attributes(
            isolate,
            direct_handle_tagged::<DescriptorArray, Tagged<DescriptorArray>>(
                Self::instance_descriptors(map.arrow().arrow().arrow()),
                isolate,
            ),
            num_descriptors,
            attrs_to_add,
            0,
            false,
        );
        let init_map = move |new_map: Handle<Self>| {
            Self::set_is_extensible(new_map.arrow().arrow(), false);
            if !is_typed_array_or_rab_gsab_typed_array_elements_kind(Self::elements_kind(map.arrow().arrow().arrow())) {
                let mut new_kind: ElementsKind =
                    if is_string_wrapper_elements_kind(Self::elements_kind(map.arrow().arrow().arrow())) {
                        ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
                    } else {
                        ElementsKind::DICTIONARY_ELEMENTS
                    };
                if !old_map_is_dictionary_elements_kind {
                    match Self::elements_kind(map.arrow().arrow().arrow()) {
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
                Self::set_elements_kind(new_map.arrow().arrow(), new_kind);
            }
        };
        // Do not track transitions during bootstrapping.
        let flag: TransitionFlag = if Bootstrapper::is_active(Isolate::bootstrapper(isolate)) {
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
    let details = DescriptorArray::get_details(descriptors.arrow(), descriptor);
    if matches!(details.location(), PropertyLocation::Field) {
        if matches!(details.kind(), PropertyKind::Data) {
            if !is_generalizable_to_property_constness(constness, details.constness()) {
                return false;
            }
            if is_uninitialized_hole_object(value) {
                return true;
            }
            Object::fits_representation(value, details.representation(), true)
                && FieldType::now_contains_tagged(
                    DescriptorArray::get_field_type(descriptors.arrow(), descriptor),
                    value,
                )
        } else {
            false
        }
    } else {
        false
    }
}

pub unsafe fn update_descriptor_for_value(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    descriptor: InternalIndex,
    constness: PropertyConstness,
    value: DirectHandle<Object>,
) -> DirectHandle<Map> {
    if can_hold_value(
        Map::instance_descriptors(map.arrow().arrow().arrow()),
        descriptor,
        constness,
        value.deref_object(),
    ) {
        return map;
    }
    let attributes =
        DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), descriptor)
            .attributes();
    let representation = Object::optimal_representation(value.deref_object());
    let type_ = Object::optimal_type(value.deref_object(), isolate, representation);
    rt::local!(mu = MapUpdater::construct(isolate, map));
    DirectHandle::from_handle(MapUpdater::reconfigure_to_data_field(
        mu,
        descriptor,
        attributes,
        constness,
        representation,
        type_,
    ))
}

impl Map {
    pub unsafe fn prepare_for_data_property(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        descriptor: InternalIndex,
        constness: PropertyConstness,
        value: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        // The map should already be fully updated before storing the property.
        // DCHECK(!map->is_deprecated());
        // Dictionaries can store any property value.
        // DCHECK(!map->is_dictionary_map());
        update_descriptor_for_value(isolate, map, descriptor, constness, value)
    }

    pub unsafe fn transition_to_data_property(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        store_origin: StoreOrigin,
    ) -> DirectHandle<Self> {
        // DCHECK(is_unique_name(*name));
        // DCHECK(!map->is_dictionary_map());
        check!(!Self::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        let maybe_transition =
            TransitionsAccessor::search_transition_isolate(isolate, map, name.deref(), PropertyKind::Data, attributes);
        let mut transition = Handle::<Self>::new();
        if maybe_transition.to_handle(&raw mut transition) {
            let descriptor = Self::last_added(transition.arrow().arrow());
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
        let flag: TransitionFlag = if Bootstrapper::is_active(Isolate::bootstrapper(isolate)) {
            TransitionFlag::OMIT_TRANSITION
        } else {
            TransitionFlag::INSERT_TRANSITION
        };
        let mut maybe_map = MaybeDirectHandle::<Self>::new();
        if !Self::too_many_fast_properties(map.arrow().arrow().arrow(), store_origin) {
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
        let mut result = DirectHandle::<Self>::new();
        if !maybe_map.to_handle(&raw mut result) {
            let reason: *const i8 = c"TooManyFastProperties".as_ptr();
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
        isolate: *mut Isolate,
        mut map: DirectHandle<Self>,
        name: DirectHandle<Name>,
        descriptor: InternalIndex,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> DirectHandle<Self> {
        // At least one of the accessors needs to be a new value.
        rt::dcheck!(!is_null_object(getter.deref_object()) || !is_null_object(setter.deref_object()));
        // DCHECK(is_unique_name(*name));
        // Migrate to the newest map before transitioning to the new property.
        map = Self::update(isolate, map);
        // Dictionary maps can always have additional data properties.
        if Self::is_dictionary_map(map.arrow().arrow().arrow()) {
            return map;
        }
        let mode: PropertyNormalizationMode = if Self::is_prototype_map(map.arrow().arrow().arrow()) {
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
        let mut transition = DirectHandle::<Self>::new();
        if maybe_transition.to_handle(&raw mut transition) {
            let descriptors = Self::instance_descriptors(transition.arrow().arrow().arrow());
            let last_descriptor = Self::last_added(transition.arrow().arrow().arrow());
            // DCHECK(descriptors->GetKey(last_descriptor)->Equals(*name));
            // DCHECK_EQ(PropertyKind::Accessor, descriptors->get_details(last_descriptor).kind());
            // DCHECK_EQ(attributes, descriptors->get_details(last_descriptor).attributes());
            let maybe_pair = DirectHandle::<Object>::with_object_object(
                DescriptorArray::get_strong_value(descriptors.arrow(), last_descriptor),
                isolate,
            );
            if !is_accessor_pair(maybe_pair.deref_object()) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"TransitionToAccessorFromNonPair".as_ptr(),
                ));
            }
            let pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(maybe_pair);
            if !AccessorPair::equals(pair.arrow().arrow().arrow(), getter.deref_object(), setter.deref_object()) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"TransitionToDifferentAccessor".as_ptr(),
                ));
            }
            return transition;
        }
        let old_descriptors = Self::instance_descriptors(map.arrow().arrow().arrow());
        let pair: DirectHandle<AccessorPair> = if descriptor.is_found() {
            if descriptor.ne(Self::last_added(map.arrow().arrow().arrow())) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonLast".as_ptr(),
                ));
            }
            let old_details = DescriptorArray::get_details(old_descriptors.arrow(), descriptor);
            if !matches!(old_details.kind(), PropertyKind::Accessor) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonAccessors".as_ptr(),
                ));
            }
            if old_details.attributes() != attributes {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsWithAttributes".as_ptr(),
                ));
            }
            let maybe_pair = DirectHandle::<Object>::with_object_object(
                DescriptorArray::get_strong_value(old_descriptors.arrow(), descriptor),
                isolate,
            );
            if !is_accessor_pair(maybe_pair.deref_object()) {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonPair".as_ptr(),
                ));
            }
            let current_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(maybe_pair);
            if AccessorPair::equals(current_pair.arrow().arrow().arrow(), getter.deref_object(), setter.deref_object())
            {
                return map;
            }
            let mut overwriting_accessor = false;
            if !is_null_object(getter.deref_object())
                && !is_null_object(AccessorPair::get(
                    current_pair.arrow().arrow().arrow(),
                    AccessorComponent::ACCESSOR_GETTER,
                ))
                && AccessorPair::get(current_pair.arrow().arrow().arrow(), AccessorComponent::ACCESSOR_GETTER)
                    .base
                    .ne(getter.deref_object().base)
            {
                overwriting_accessor = true;
            }
            if !is_null_object(setter.deref_object())
                && !is_null_object(AccessorPair::get(
                    current_pair.arrow().arrow().arrow(),
                    AccessorComponent::ACCESSOR_SETTER,
                ))
                && AccessorPair::get(current_pair.arrow().arrow().arrow(), AccessorComponent::ACCESSOR_SETTER)
                    .base
                    .ne(setter.deref_object().base)
            {
                overwriting_accessor = true;
            }
            if overwriting_accessor {
                return DirectHandle::from_handle(Self::normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingAccessors".as_ptr(),
                ));
            }
            AccessorPair::copy(isolate, cast::<AccessorPair, Object, _, _>(maybe_pair))
        } else if Self::number_of_own_descriptors(map.arrow().arrow().arrow()) >= MAX_NUMBER_OF_DESCRIPTORS
            || Self::too_many_fast_properties(map.arrow().arrow().arrow(), StoreOrigin::Named)
        {
            return DirectHandle::from_handle(Self::normalize(
                isolate,
                map,
                PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                c"TooManyAccessors".as_ptr(),
            ));
        } else {
            DirectHandle::from_handle(FactoryBase::<Factory>::new_accessor_pair(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        };
        AccessorPair::set_components(pair.arrow().arrow().arrow(), getter.deref_object(), setter.deref_object());
        // Do not track transitions during bootstrapping.
        let flag: TransitionFlag = if Bootstrapper::is_active(Isolate::bootstrapper(isolate)) {
            TransitionFlag::OMIT_TRANSITION
        } else {
            TransitionFlag::INSERT_TRANSITION
        };
        let mut d = Descriptor::accessor_constant(
            name,
            DirectHandle::<Object>::from_direct_handle_accessor_pair(pair),
            attributes,
        );
        DirectHandle::from_handle(Self::copy_insert_descriptor(isolate, map, &raw mut d, flag))
    }

    pub unsafe fn copy_add_descriptor(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        descriptor: *mut Descriptor,
        flag: TransitionFlag,
    ) -> Handle<Self> {
        let descriptors = DirectHandle::with_object(Self::instance_descriptors(map.arrow().arrow().arrow()), isolate);
        let nof = Self::number_of_own_descriptors(map.arrow().arrow().arrow());
        // Share descriptors only if map owns descriptors and is not an initial map
        // or a special transition (such as an elements kind transition or integrity
        // level transition).
        if matches!(flag, TransitionFlag::INSERT_TRANSITION)
            && Self::owns_descriptors(map.arrow().arrow().arrow())
            && !is_undefined(Self::get_back_pointer(map.arrow().arrow().arrow()))
            && Self::number_of_own_descriptors(
                cast::<Self, HeapObject, _, Tagged<Self>>(Self::get_back_pointer(map.arrow().arrow().arrow())).arrow(),
            ) != nof
            && TransitionsAccessor::can_have_more_transitions(isolate, map)
        {
            return Self::share_descriptor(isolate, map, descriptors, descriptor);
        }
        let new_descriptors = DescriptorArray::copy_up_to(isolate, descriptors, nof, 1, false);
        DescriptorArray::append(new_descriptors.arrow().arrow().arrow(), descriptor);
        let init_map = move |new_map: DirectHandle<Self>| {
            if matches!(Descriptor::get_details(descriptor).location(), PropertyLocation::Field) {
                Self::account_added_property_field(new_map.arrow().arrow().arrow());
            }
        };
        Self::copy_replace_descriptors_closure_3(
            isolate,
            map,
            new_descriptors,
            flag,
            init_map,
            MaybeDirectHandle::from_direct_handle(Descriptor::get_key(descriptor)),
            c"CopyAddDescriptor".as_ptr(),
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
        )
    }

    pub unsafe fn copy_insert_descriptor(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        descriptor: *mut Descriptor,
        flag: TransitionFlag,
    ) -> Handle<Self> {
        let old_descriptors =
            DirectHandle::with_object(Self::instance_descriptors(map.arrow().arrow().arrow()), isolate);
        // We replace the key if it is already present.
        let index = DescriptorArray::search_with_cache(
            old_descriptors.arrow().arrow().arrow(),
            isolate,
            Descriptor::get_key(descriptor).deref(),
            map.deref(),
        );
        if index.is_found() {
            return Self::copy_replace_descriptor(isolate, map, old_descriptors, descriptor, index, flag);
        }
        Self::copy_add_descriptor(isolate, map, descriptor, flag)
    }

    pub unsafe fn copy_replace_descriptor(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        descriptors: DirectHandle<DescriptorArray>,
        descriptor: *mut Descriptor,
        insertion_index: InternalIndex,
        flag: TransitionFlag,
    ) -> Handle<Self> {
        let key = Descriptor::get_key(descriptor);
        // DCHECK_EQ(*key, descriptors->GetKey(insertion_index));
        // This function does not support replacing property fields as
        // that would break property field counters.
        rt::dcheck!(!matches!(Descriptor::get_details(descriptor).location(), PropertyLocation::Field));
        // DCHECK_NE(PropertyLocation::kField, descriptors->get_details(insertion_index).location());
        let new_descriptors = DescriptorArray::copy_up_to(
            isolate,
            descriptors,
            Self::number_of_own_descriptors(map.arrow().arrow().arrow()),
            0,
            false,
        );
        DescriptorArray::replace(new_descriptors.arrow().arrow().arrow(), insertion_index, descriptor);
        let simple_flag: TransitionKindFlag = if insertion_index.as_int()
            == DescriptorArray::number_of_descriptors(descriptors.arrow().arrow().arrow()) as i32 - 1
        {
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
            c"CopyReplaceDescriptor".as_ptr(),
            simple_flag,
        )
    }

    /// Computes a hash value for this map, to be used e.g. in HashTables. The
    /// prototype value should be either the Map's prototype or another prototype
    /// in case the hash is supposed to be computed for a copy of this map with a
    /// changed prototype value.
    pub unsafe fn hash(this: *mut Self, isolate: *mut Isolate, prototype: TaggedHeapObject) -> i32 {
        // Hash the prototype, instance type and bit_field2, mixing their bits before
        // NormalizedMapCache reduces the hash to a cache index.

        let prototype_hash: i32 = if is_null(prototype) {
            // No identity hash for null, so just pick a random number.
            1
        } else {
            let receiver = cast::<JSReceiver, HeapObject, _, Tagged<JSReceiver>>(prototype);
            JSReceiver::get_or_create_identity_hash(receiver.arrow(), isolate).value()
        };
        let hash = Hasher::combine_with_3_args_2(
            prototype_hash,
            &(Self::bit_field2(this).base.to_value() as i32),
            &(Self::instance_type(this) as i32),
        );
        (hash & 0x7FFFFFFF) as i32
    }
}

pub unsafe fn check_equivalent_modulo_proto(first: Tagged<Map>, second: Tagged<Map>) -> bool {
    Map::get_constructor_raw(first.arrow()).base.eq(Map::get_constructor_raw(second.arrow()).base)
        && Map::instance_type(first.arrow()) == Map::instance_type(second.arrow())
        && Map::bit_field(first.arrow()).base.to_value() == Map::bit_field(second.arrow()).base.to_value()
        && Map::is_extensible(first.arrow()) == Map::is_extensible(second.arrow())
        && Map::new_target_is_base(first.arrow()) == Map::new_target_is_base(second.arrow())
}

impl Map {
    pub unsafe fn equivalent_to_for_transition(
        this: *const Self,
        other: Tagged<Self>,
        cmode: ConcurrencyMode,
        new_prototype: DirectHandle<HeapObject>,
        mut new_instance_type: optional<u16>,
    ) -> bool {
        let _cmp = cmp_eq_impl_object_object(Self::get_constructor(this), Self::get_constructor(other.arrow()));
        rt::check!(_cmp, v8_fatal, c"GetConstructor() == other->GetConstructor()");
        if new_instance_type.to_bool() {
            if *optional::deref_mut(&raw mut new_instance_type) != Self::instance_type(other.arrow()) {
                return false;
            }
        } else if Self::instance_type(this) != Self::instance_type(other.arrow()) {
            return false;
        }
        if Self::bit_field(this).base.to_value() != Self::bit_field(other.arrow()).base.to_value() {
            return false;
        }
        if new_prototype.is_null() {
            if Self::prototype(this).base.base.ne(Self::prototype(other.arrow()).base.base) {
                return false;
            }
        } else if new_prototype.deref_heap_object().base.ne(Self::prototype(other.arrow()).base.base) {
            return false;
        }
        if Self::new_target_is_base(this) != Self::new_target_is_base(other.arrow()) {
            return false;
        }
        true
    }

    pub unsafe fn equivalent_to_for_elements_kind_transition(
        this: *const Self,
        other: Tagged<Self>,
        cmode: ConcurrencyMode,
    ) -> bool {
        if !Self::equivalent_to_for_transition(this, other, cmode, DirectHandle::new(), optional::<u16>::new_2()) {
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
        this: *const Self,
        other: Tagged<Self>,
        elements_kind: ElementsKind,
        other_prototype: TaggedHeapObject,
        mode: PropertyNormalizationMode,
    ) -> bool {
        let properties: i32 = if matches!(mode, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES) {
            0
        } else {
            Self::get_in_object_properties(other.arrow())
        };
        // Make sure the elements_kind bits are in bit_field2.
        rt::dcheck!(Self::elements_kind(this) == Self::bit_field2(this).elements_kind());
        let adjusted_other_bit_field2 = Self::bit_field2(other.arrow()).with_elements_kind(elements_kind);
        check_equivalent_modulo_proto(Tagged::from_ptr(this), other)
            && Self::prototype(this).base.base.eq(other_prototype.base)
            && Self::bit_field2(this).base.to_value() == adjusted_other_bit_field2.base.to_value()
            && Self::get_in_object_properties(this) == properties
            && JSObject::get_embedder_field_count_with_map(Tagged::from_ptr(this))
                == JSObject::get_embedder_field_count_with_map(other)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Computes inobject slack for the transition tree starting at this initial
    /// map.
    pub unsafe fn compute_min_object_slack(this: *mut Self, isolate: *mut Isolate) -> i32 {
        // Has to be an initial map.
        rt::dcheck!(is_undefined(Self::get_back_pointer(this)));
        let mut slack = Self::unused_property_fields(this);
        let mut transitions = TransitionsAccessor::new(isolate, Tagged::from_ptr(this), false);
        rt::object!(
            function<*const __policy_storage, *mut Tagged<Self>>,
            callback = function::<*const __policy_storage, *mut Tagged<Self>>::construct::<ComputeMinObjectSlackClosure>(
                ComputeMinObjectSlackClosure { slack: &raw mut slack }
            )
        );
        TransitionsAccessor::traverse_transition_tree(&raw mut transitions, callback);
        slack
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeMinObjectSlackClosure {
    pub slack: *mut i32,
}

impl ComputeMinObjectSlackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged<Map>) {
        *(*this).slack = *min((*this).slack, &Map::unused_property_fields(map.arrow()));
    }
}

rt::forward!(ComputeMinObjectSlackClosure as CallWithArgs<Tagged<Map>, ()>: call(this: *const Self, map: Tagged<Map>) = Self::call);

impl Map {
    pub unsafe fn set_instance_descriptors_i32(
        this: *mut Self,
        descriptors: Tagged<DescriptorArray>,
        number_of_own_descriptors: i32,
        barrier_mode: WriteBarrierMode,
    ) {
        rt::dcheck!(
            !matches!(barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER)
                || HeapLayout::in_read_only_space(descriptors.base)
        );
        Self::set_instance_descriptors(this, descriptors, RELEASE_STORE, barrier_mode);
        Self::set_number_of_own_descriptors(this, number_of_own_descriptors);
    }

    /// PrototypeInfo is created lazily using this helper (which installs it on
    /// the given prototype's map).
    pub unsafe fn get_or_create_prototype_info(
        prototype: DirectHandle<JSReceiver>,
        isolate: *mut Isolate,
    ) -> DirectHandle<PrototypeInfo> {
        // DCHECK(is_any_object_that_can_be_tracked_as_prototype(*prototype));
        let mut prototype_info = <Tagged<PrototypeInfo>>::new();
        if Self::try_get_prototype_info(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            &raw mut prototype_info,
        ) {
            return direct_handle_tagged::<PrototypeInfo, Tagged<PrototypeInfo>>(prototype_info, isolate);
        }
        let proto_info = Factory::new_prototype_info(Isolate::factory(isolate));
        if V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
            let mut closure_infos = <Tagged<PrototypeSharedClosureInfo>>::new();
            if Self::try_get_prototype_shared_closure_info(
                HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
                &raw mut closure_infos,
            ) {
                PrototypeInfo::set_prototype_shared_closure_info(
                    proto_info.arrow().arrow().arrow(),
                    TaggedUnion::from_tagged(closure_infos),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        Self::set_prototype_info(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            TaggedUnionPrototypeInfo::from_tagged(proto_info.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        proto_info
    }

    pub unsafe fn get_or_create_prototype_info_map(
        prototype_map: DirectHandle<Self>,
        isolate: *mut Isolate,
    ) -> DirectHandle<PrototypeInfo> {
        let maybe_proto_info = Self::prototype_info(prototype_map.arrow().arrow().arrow()).base;
        if is_prototype_info(maybe_proto_info) {
            return direct_handle_tagged::<PrototypeInfo, Tagged<PrototypeInfo>>(
                cast::<PrototypeInfo, Object, _, Tagged<PrototypeInfo>>(maybe_proto_info),
                isolate,
            );
        }
        let proto_info = Factory::new_prototype_info(Isolate::factory(isolate));
        if V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
            let mut closure_infos = <Tagged<PrototypeSharedClosureInfo>>::new();
            if Self::try_get_prototype_shared_closure_info(
                prototype_map.arrow().arrow().arrow(),
                &raw mut closure_infos,
            ) {
                PrototypeInfo::set_prototype_shared_closure_info(
                    proto_info.arrow().arrow().arrow(),
                    TaggedUnion::from_tagged(closure_infos),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        Self::set_prototype_info(
            prototype_map.arrow().arrow().arrow(),
            TaggedUnionPrototypeInfo::from_tagged(proto_info.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        proto_info
    }

    pub unsafe fn set_should_be_fast_prototype_map(map: DirectHandle<Self>, value: bool, isolate: *mut Isolate) {
        // DCHECK(map->is_prototype_map());
        if value == false && !Self::has_prototype_info(map.arrow().arrow().arrow()) {
            // "False" is the implicit default value, so there's nothing to do.
            return;
        }
        PrototypeInfo::set_should_be_fast_map(
            Self::get_or_create_prototype_info_map(map, isolate).arrow().arrow().arrow(),
            value,
        );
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
        isolate: *mut Isolate,
        out_prototype_info: *mut DirectHandle<PrototypeInfo>,
    ) -> Handle<Union<Smi, Cell>> {
        let mut holder_map = <Tagged<Self>>::new();
        if !Self::try_get_validity_cell_holder_map(map.deref(), isolate, &raw mut holder_map) {
            // Prototype value is not a JSObject.
            return Handle::from_handle(handle::<Smi, TaggedSmi>(Self::NO_VALIDITY_CELL_SENTINEL, isolate));
        }
        let validity_cell_holder_map = direct_handle_tagged::<Self, Tagged<Self>>(holder_map, isolate);
        // Ensure the prototype is registered with its own prototypes so its cell
        // will be invalidated when necessary.
        JSObject::lazy_register_prototype_user(validity_cell_holder_map, isolate);
        if !out_prototype_info.is_null() {
            *out_prototype_info = Self::get_or_create_prototype_info_map(validity_cell_holder_map, isolate);
        }
        let maybe_cell =
            Self::prototype_validity_cell(validity_cell_holder_map.arrow().arrow().arrow(), RELAXED_LOAD).base;
        // Return existing cell if it's still valid.
        if maybe_cell.base.ne(Self::NO_VALIDITY_CELL_SENTINEL.base) {
            let cell = cast::<Cell, Object, _, Tagged<Cell>>(maybe_cell);
            if Cell::maybe_value(cell.arrow()).base.ne(Self::PROTOTYPE_CHAIN_INVALID.base) {
                return Handle::from_handle(handle::<Cell, Tagged<Cell>>(cell, isolate));
            }
        }
        // Otherwise create a new cell.
        let cell = Factory::new_cell(Isolate::factory(isolate));
        'once: {
            let meta_map = HeapObject::map(validity_cell_holder_map.arrow().arrow().arrow() as *const HeapObject);
            if !is_meta_map(meta_map) {
                // DCHECK(is_wasm_custom_map(*validity_cell_holder_map));
                Cell::set_maybe_value(
                    cell.arrow().arrow(),
                    TaggedUnion::from_tagged_weak(make_weak(WasmCustomMap::native_context_for_wrapper(
                        cast::<WasmCustomMap, Self, _, DirectHandle<WasmCustomMap>>(validity_cell_holder_map)
                            .arrow()
                            .arrow()
                            .arrow(),
                    ))),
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
            let maybe_context = Self::raw_native_context_or_null(meta_map.arrow());
            if is_native_context(maybe_context) {
                Cell::set_maybe_value(
                    cell.arrow().arrow(),
                    TaggedUnion::from_tagged_weak(make_weak(cast::<NativeContext, Object, _, Tagged<NativeContext>>(
                        maybe_context,
                    ))),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                rt::dcheck!(is_null_object(maybe_context));
                Cell::set_maybe_value(
                    cell.arrow().arrow(),
                    TaggedUnion::from_tagged_object(maybe_context),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        Self::set_prototype_validity_cell(
            validity_cell_holder_map.arrow().arrow().arrow(),
            TaggedUnion::from_tagged(cell.deref()),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Handle::from_handle(cell)
    }

    pub unsafe fn set_prototype_isolate(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype>,
        enable_prototype_setup_mode: bool,
    ) {
        if is_js_object_that_can_be_tracked_as_prototype_heap_object(prototype.deref_3().base) {
            let prototype_jsobj = cast::<JSObject, JSPrototype, _, DirectHandle<JSObject>>(prototype);
            JSObject::optimize_as_prototype(prototype_jsobj, enable_prototype_setup_mode);
            // DCHECK(IsNull(*prototype) || is_js_proxy(*prototype) || is_wasm_object(*prototype) ||
            //     HeapLayout::in_writable_shared_space(*prototype));
        }
        if is_js_interceptor_map(map.deref())
            && Self::prototype(map.arrow().arrow().arrow()).base.base.ne(prototype.deref_3().base.base)
        {
            JSInterceptorMap::set_fast_case_validity_cell(
                cast::<JSInterceptorMap, Self, _, Tagged<JSInterceptorMap>>(map.deref()).arrow(),
                Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).invalid_prototype_validity_cell()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let wb_mode: WriteBarrierMode = if is_null(prototype.deref_3().base) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        Self::set_prototype(map.arrow().arrow().arrow(), prototype.deref_3(), wb_mode);
    }

    /// Starts the tracking by initializing object constructions countdown counter.
    pub unsafe fn start_inobject_slack_tracking(this: *mut Self) {
        rt::dcheck!(!Self::is_inobject_slack_tracking_in_progress(this));
        if Self::unused_property_fields(this) == 0 {
            return;
        }
        Self::set_construction_counter(this, Self::SLACK_TRACKING_COUNTER_START);
    }

    pub unsafe fn transition_root_map_to_prototype_for_new_object(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype>,
    ) -> Handle<Self> {
        // DCHECK(IsUndefined(map->get_back_pointer()));
        // DCHECK_NE(map->prototype(), *prototype);
        let new_map = Self::transition_to_update_prototype(isolate, map, prototype);
        if Self::get_back_pointer(new_map.arrow().arrow()).base.ne(map.deref().base.base)
            && Self::is_inobject_slack_tracking_in_progress(map.arrow().arrow().arrow())
        {
            // Advance the construction count on the base map to keep it in sync with
            // the transitioned map.
            Self::inobject_slack_tracking_step(map.arrow().arrow().arrow(), isolate);
        }
        new_map
    }

    pub unsafe fn transition_to_update_prototype(
        isolate: *mut Isolate,
        map: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype>,
    ) -> Handle<Self> {
        // DCHECK(IsUndefined(map->get_back_pointer()));
        // DCHECK_NE(map->prototype(), *prototype);
        let mut maybe_map = TransitionsAccessor::get_prototype_transition_isolate(
            isolate,
            map.deref(),
            TaggedObject::from_tagged_impl(prototype.deref_3().base.base),
        );
        let new_map: Handle<Self>;
        if maybe_map.to_bool() {
            new_map = handle::<Self, Tagged<Self>>(*optional::deref_mut(&raw mut maybe_map), isolate);
        } else {
            new_map = Self::copy_for_prototype_transition(isolate, map, prototype);
            if !Self::is_detached(map.arrow().arrow().arrow(), isolate) {
                TransitionsAccessor::put_prototype_transition(
                    isolate,
                    map,
                    DirectHandle::from_direct_handle_js_prototype(prototype),
                    DirectHandle::from_handle(new_map),
                );
            }
        }
        // DCHECK_IMPLIES(map->is_inobject_slack_tracking_in_progress(), new_map->is_inobject_slack_tracking_in_progress());
        check_implies!(Self::is_inobject_slack_tracking_in_progress(map.arrow().arrow().arrow()), Self::construction_counter(map.arrow().arrow().arrow()) <= Self::construction_counter(new_map.arrow().arrow()), c"map->IsInobjectSlackTrackingInProgress() implies map->construction_counter() <= new_map->construction_counter()");
        new_map
    }
}

impl NormalizedMapCache {
    pub unsafe fn make(isolate: *mut Isolate) -> DirectHandle<Self> {
        let array = DirectHandle::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Self::ENTRIES,
            AllocationType::Old,
        ));
        cast::<Self, WeakFixedArray, _, _>(array)
    }

    pub unsafe fn get(
        this: *mut Self,
        isolate: *mut Isolate,
        fast_map: DirectHandle<Map>,
        elements_kind: ElementsKind,
        prototype: TaggedHeapObject,
        mode: PropertyNormalizationMode,
    ) -> MaybeHandle<Map> {
        let value = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            this as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::get_index(isolate, fast_map.deref(), prototype) as u32,
        );
        let mut heap_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
            return MaybeHandle::new();
        }
        let normalized_map = cast::<Map, HeapObject, _, Tagged<Map>>(heap_object);
        check!(Map::is_dictionary_map(normalized_map.arrow()), c"normalized_map->is_dictionary_map()");
        if !Map::equivalent_to_for_normalization(
            normalized_map.arrow(),
            fast_map.deref(),
            elements_kind,
            prototype,
            mode,
        ) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(handle::<Map, Tagged<Map>>(normalized_map, isolate))
    }

    pub unsafe fn set(
        this: *mut Self,
        isolate: *mut Isolate,
        fast_map: DirectHandle<Map>,
        normalized_map: DirectHandle<Map>,
    ) {
        // DCHECK(normalized_map->is_dictionary_map());
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            this as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::get_index(isolate, fast_map.deref(), Map::prototype(normalized_map.arrow().arrow().arrow()).base)
                as u32,
            TaggedUnion::from_tagged_weak(make_weak(normalized_map.deref())),
            DEFAULT_MODE,
        );
    }
}

pub unsafe fn to_string(visitor_id: VisitorId) -> *const i8 {
    match visitor_id {
        VisitorId::VisitBigInt => c"BigInt".as_ptr(),
        VisitorId::VisitCoverageInfo => c"CoverageInfo".as_ptr(),
        VisitorId::VisitFeedbackMetadata => c"FeedbackMetadata".as_ptr(),
        VisitorId::VisitFiller => c"Filler".as_ptr(),
        VisitorId::VisitHeapNumber => c"HeapNumber".as_ptr(),
        VisitorId::VisitHashSeedWrapper => c"HashSeedWrapper".as_ptr(),
        VisitorId::VisitUninitializedHeapNumber => c"UninitializedHeapNumber".as_ptr(),
        VisitorId::VisitHole => c"Hole".as_ptr(),
        VisitorId::VisitSeqOneByteString => c"SeqOneByteString".as_ptr(),
        VisitorId::VisitSeqTwoByteString => c"SeqTwoByteString".as_ptr(),
        VisitorId::VisitTurbofanBitsetType => c"TurbofanBitsetType".as_ptr(),
        VisitorId::VisitTurbofanOtherNumberConstantType => c"TurbofanOtherNumberConstantType".as_ptr(),
        VisitorId::VisitTurbofanRangeType => c"TurbofanRangeType".as_ptr(),
        VisitorId::VisitTurboshaftFloat64RangeType => c"TurboshaftFloat64RangeType".as_ptr(),
        VisitorId::VisitTurboshaftFloat64SetType => c"TurboshaftFloat64SetType".as_ptr(),
        VisitorId::VisitTurboshaftWord32RangeType => c"TurboshaftWord32RangeType".as_ptr(),
        VisitorId::VisitTurboshaftWord32SetType => c"TurboshaftWord32SetType".as_ptr(),
        VisitorId::VisitTurboshaftWord64RangeType => c"TurboshaftWord64RangeType".as_ptr(),
        VisitorId::VisitTurboshaftWord64SetType => c"TurboshaftWord64SetType".as_ptr(),
        VisitorId::VisitWasmNull => c"WasmNull".as_ptr(),
        VisitorId::VisitAccessorInfo => c"AccessorInfo".as_ptr(),
        VisitorId::VisitAllocationSite => c"AllocationSite".as_ptr(),
        VisitorId::VisitBytecodeWrapper => c"BytecodeWrapper".as_ptr(),
        VisitorId::VisitCallSiteInfo => c"CallSiteInfo".as_ptr(),
        VisitorId::VisitCell => c"Cell".as_ptr(),
        VisitorId::VisitCodeWrapper => c"CodeWrapper".as_ptr(),
        VisitorId::VisitConsString => c"ConsString".as_ptr(),
        VisitorId::VisitContext => c"Context".as_ptr(),
        VisitorId::VisitContextCell => c"ContextCell".as_ptr(),
        VisitorId::VisitCppHeapExternalObject => c"CppHeapExternalObject".as_ptr(),
        VisitorId::VisitCppGCManagedBase => c"CppGCManagedBase".as_ptr(),
        VisitorId::VisitDataHandler => c"DataHandler".as_ptr(),
        VisitorId::VisitDescriptorArray => c"DescriptorArray".as_ptr(),
        VisitorId::VisitDoubleStringCache => c"DoubleStringCache".as_ptr(),
        VisitorId::VisitEmbedderDataArray => c"EmbedderDataArray".as_ptr(),
        VisitorId::VisitEphemeronHashTable => c"EphemeronHashTable".as_ptr(),
        VisitorId::VisitExternalString => c"ExternalString".as_ptr(),
        VisitorId::VisitFeedbackCell => c"FeedbackCell".as_ptr(),
        VisitorId::VisitFeedbackVector => c"FeedbackVector".as_ptr(),
        VisitorId::VisitForeign => c"Foreign".as_ptr(),
        VisitorId::VisitFreeSpace => c"FreeSpace".as_ptr(),
        VisitorId::VisitFunctionTemplateInfo => c"FunctionTemplateInfo".as_ptr(),
        VisitorId::VisitInterceptorInfo => c"InterceptorInfo".as_ptr(),
        VisitorId::VisitJSApiObject => c"JSApiObject".as_ptr(),
        VisitorId::VisitJSArrayBuffer => c"JSArrayBuffer".as_ptr(),
        VisitorId::VisitJSDataViewOrRabGsabDataView => c"JSDataViewOrRabGsabDataView".as_ptr(),
        VisitorId::VisitJSDate => c"JSDate".as_ptr(),
        VisitorId::VisitJSExternalObject => c"JSExternalObject".as_ptr(),
        VisitorId::VisitJSFinalizationRegistry => c"JSFinalizationRegistry".as_ptr(),
        VisitorId::VisitJSFunction => c"JSFunction".as_ptr(),
        VisitorId::VisitJSGlobalProxy => c"JSGlobalProxy".as_ptr(),
        VisitorId::VisitJSObject => c"JSObject".as_ptr(),
        VisitorId::VisitJSObjectFast => c"JSObjectFast".as_ptr(),
        VisitorId::VisitJSProxy => c"JSProxy".as_ptr(),
        VisitorId::VisitJSRegExp => c"JSRegExp".as_ptr(),
        VisitorId::VisitJSTypedArray => c"JSTypedArray".as_ptr(),
        VisitorId::VisitJSWeakCollection => c"JSWeakCollection".as_ptr(),
        VisitorId::VisitJSWeakRef => c"JSWeakRef".as_ptr(),
        VisitorId::VisitMap => c"Map".as_ptr(),
        VisitorId::VisitMegaDomHandler => c"MegaDomHandler".as_ptr(),
        VisitorId::VisitNativeContext => c"NativeContext".as_ptr(),
        VisitorId::VisitOddball => c"Oddball".as_ptr(),
        VisitorId::VisitOnHeapBasicBlockProfilerData => c"OnHeapBasicBlockProfilerData".as_ptr(),
        VisitorId::VisitPreparseData => c"PreparseData".as_ptr(),
        VisitorId::VisitPropertyArray => c"PropertyArray".as_ptr(),
        VisitorId::VisitPropertyCell => c"PropertyCell".as_ptr(),
        VisitorId::VisitPrototypeInfo => c"PrototypeInfo".as_ptr(),
        VisitorId::VisitPrototypeSharedClosureInfo => c"PrototypeSharedClosureInfo".as_ptr(),
        VisitorId::VisitRegExpBoilerplateDescription => c"RegExpBoilerplateDescription".as_ptr(),
        VisitorId::VisitRegExpDataWrapper => c"RegExpDataWrapper".as_ptr(),
        VisitorId::VisitScopeInfo => c"ScopeInfo".as_ptr(),
        VisitorId::VisitSharedFunctionInfo => c"SharedFunctionInfo".as_ptr(),
        VisitorId::VisitShortcutCandidate => c"ShortcutCandidate".as_ptr(),
        VisitorId::VisitSlicedString => c"SlicedString".as_ptr(),
        VisitorId::VisitSmallOrderedHashMap => c"SmallOrderedHashMap".as_ptr(),
        VisitorId::VisitSmallOrderedHashSet => c"SmallOrderedHashSet".as_ptr(),
        VisitorId::VisitSmallOrderedNameDictionary => c"SmallOrderedNameDictionary".as_ptr(),
        VisitorId::VisitSortState => c"SortState".as_ptr(),
        VisitorId::VisitSourceTextModule => c"SourceTextModule".as_ptr(),
        VisitorId::VisitStruct => c"Struct".as_ptr(),
        VisitorId::VisitSwissNameDictionary => c"SwissNameDictionary".as_ptr(),
        VisitorId::VisitSymbol => c"Symbol".as_ptr(),
        VisitorId::VisitTurbofanHeapConstantType => c"TurbofanHeapConstantType".as_ptr(),
        VisitorId::VisitTurbofanUnionType => c"TurbofanUnionType".as_ptr(),
        VisitorId::VisitSyntheticModule => c"SyntheticModule".as_ptr(),
        VisitorId::VisitThinString => c"ThinString".as_ptr(),
        VisitorId::VisitTransitionArray => c"TransitionArray".as_ptr(),
        VisitorId::VisitWasmArray => c"WasmArray".as_ptr(),
        VisitorId::VisitWasmCustomMap => c"WasmCustomMap".as_ptr(),
        VisitorId::VisitWasmFuncRef => c"WasmFuncRef".as_ptr(),
        VisitorId::VisitWasmGlobalObject => c"WasmGlobalObject".as_ptr(),
        VisitorId::VisitWasmInstanceObject => c"WasmInstanceObject".as_ptr(),
        VisitorId::VisitWasmMemoryObject => c"WasmMemoryObject".as_ptr(),
        VisitorId::VisitWasmResumeData => c"WasmResumeData".as_ptr(),
        VisitorId::VisitWasmStruct => c"WasmStruct".as_ptr(),
        VisitorId::VisitWasmSuspendingObject => c"WasmSuspendingObject".as_ptr(),
        VisitorId::VisitWasmContinuationObject => c"WasmContinuationObject".as_ptr(),
        VisitorId::VisitWasmFastApiCallData => c"WasmFastApiCallData".as_ptr(),
        VisitorId::VisitWasmStackObject => c"WasmStackObject".as_ptr(),
        VisitorId::VisitWasmStringViewIter => c"WasmStringViewIter".as_ptr(),
        VisitorId::VisitWasmTableObject => c"WasmTableObject".as_ptr(),
        VisitorId::VisitWasmTagObject => c"WasmTagObject".as_ptr(),
        VisitorId::VisitWasmTypeInfo => c"WasmTypeInfo".as_ptr(),
        VisitorId::VisitWeakCell => c"WeakCell".as_ptr(),
        VisitorId::VisitArrayList => c"ArrayList".as_ptr(),
        VisitorId::VisitByteArray => c"ByteArray".as_ptr(),
        VisitorId::VisitClosureFeedbackCellArray => c"ClosureFeedbackCellArray".as_ptr(),
        VisitorId::VisitFixedArray => c"FixedArray".as_ptr(),
        VisitorId::VisitFixedDoubleArray => c"FixedDoubleArray".as_ptr(),
        VisitorId::VisitObjectBoilerplateDescription => c"ObjectBoilerplateDescription".as_ptr(),
        VisitorId::VisitRegExpMatchInfo => c"RegExpMatchInfo".as_ptr(),
        VisitorId::VisitScriptContextTable => c"ScriptContextTable".as_ptr(),
        VisitorId::VisitSloppyArgumentsElements => c"SloppyArgumentsElements".as_ptr(),
        VisitorId::VisitWeakArrayList => c"WeakArrayList".as_ptr(),
        VisitorId::VisitWeakFixedArray => c"WeakFixedArray".as_ptr(),
        VisitorId::VisitWeakHomomorphicFixedArray => c"WeakHomomorphicFixedArray".as_ptr(),
        VisitorId::VisitBytecodeArray => c"BytecodeArray".as_ptr(),
        VisitorId::VisitCode => c"Code".as_ptr(),
        VisitorId::VisitDebugInfo => c"DebugInfo".as_ptr(),
        VisitorId::VisitInstructionStream => c"InstructionStream".as_ptr(),
        VisitorId::VisitInterpreterData => c"InterpreterData".as_ptr(),
        VisitorId::VisitUncompiledDataWithPreparseData => c"UncompiledDataWithPreparseData".as_ptr(),
        VisitorId::VisitUncompiledDataWithoutPreparseData => c"UncompiledDataWithoutPreparseData".as_ptr(),
        VisitorId::VisitUncompiledDataWithPreparseDataAndJob => c"UncompiledDataWithPreparseDataAndJob".as_ptr(),
        VisitorId::VisitUncompiledDataWithoutPreparseDataWithJob => {
            c"UncompiledDataWithoutPreparseDataWithJob".as_ptr()
        }
        VisitorId::VisitSharedFunctionInfoWrapper => c"SharedFunctionInfoWrapper".as_ptr(),
        VisitorId::VisitProtectedFixedArray => c"ProtectedFixedArray".as_ptr(),
        VisitorId::VisitProtectedWeakFixedArray => c"ProtectedWeakFixedArray".as_ptr(),
        VisitorId::VisitTrustedByteArray => c"TrustedByteArray".as_ptr(),
        VisitorId::VisitTrustedFixedArray => c"TrustedFixedArray".as_ptr(),
        VisitorId::VisitTrustedForeign => c"TrustedForeign".as_ptr(),
        VisitorId::VisitTrustedWeakFixedArray => c"TrustedWeakFixedArray".as_ptr(),
        VisitorId::VisitAtomRegExpData => c"AtomRegExpData".as_ptr(),
        VisitorId::VisitIrRegExpData => c"IrRegExpData".as_ptr(),
        VisitorId::VisitRegExpData => c"RegExpData".as_ptr(),
        VisitorId::VisitWasmImportData => c"WasmImportData".as_ptr(),
        VisitorId::VisitWasmCapiFunctionData => c"WasmCapiFunctionData".as_ptr(),
        VisitorId::VisitWasmDispatchTable => c"WasmDispatchTable".as_ptr(),
        VisitorId::VisitWasmDispatchTableForImports => c"WasmDispatchTableForImports".as_ptr(),
        VisitorId::VisitWasmExportedFunctionData => c"WasmExportedFunctionData".as_ptr(),
        VisitorId::VisitWasmInternalFunction => c"WasmInternalFunction".as_ptr(),
        VisitorId::VisitWasmTrustedInstanceData => c"WasmTrustedInstanceData".as_ptr(),
        VisitorId::VisitWasmSuspenderObject => c"WasmSuspenderObject".as_ptr(),
        VisitorId::DataOnlyVisitorIdCount => c"DataOnlyVisitorIdCount".as_ptr(),
        VisitorId::VisitorIdCount => c"VisitorIdCount".as_ptr(),
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/map.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
