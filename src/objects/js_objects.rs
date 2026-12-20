// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-objects-inl.h, src/objects/js-objects.cc, src/objects/js-objects.h

use crate::instance_types;
use crate::imports::stdout;
use crate::include::{v8_isolate, v8_object};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{
    ExternalPointerTag, FIRST_EXTERNAL_TYPE_TAG, HEAP_OBJECT_TAG, Internals, LAST_EXTERNAL_TYPE_TAG, TagRange,
};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_move, nothing_6, nothing_bool, nothing_should_throw};
use crate::include::v8_message::Message;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_platform::Platform;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::Intercepted;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{UniquePtrI8Array, UniquePtrPropertyDescriptor};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{PairJSFunctionMaybeDirectHandle, make_pair};
use crate::lib::vector::VectorPropertyDescriptorAllocator;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{AllowAllocationTag, ClearRecordedSlotsTag, CreateSourcePositionsTag, HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomicops::relaxed_store_i32;
use crate::src::base::bit_field::BitFieldI32_10_20;
use crate::src::base::logging::{check, check_implies, fatal, unimplemented, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::common::assert_scope::{
    AllowJSObjectModification, AllowSideEffectsInInterruptHandler, DisallowDeoptimization, DisallowJavascriptExecution,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationSiteUpdateMode, AllocationType, ArgumentsType,
    CPP_HEAP_POINTER_SLOT_SIZE, ConcurrencyMode, EMBEDDER_DATA_SLOT_SIZE, EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS,
    HeapObjectReferenceType, InterceptorResult, LanguageMode, MAX_UINT32, MAX_UINT8, NewJSObjectType,
    OrdinaryToPrimitiveHint, PropertiesEnumerationMode, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag,
    RelaxedStoreTag, ReleaseStoreTag, ShouldThrow, StoreOrigin, TAGGED_SIZE, TAGGED_SIZE_LOG2, ToPrimitiveHint,
    WhereToStart, is_sloppy,
};
use crate::src::common::message_template::{MessageTemplate, message_template_from_int};
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::base::logging::{
    cmp_eq_impl_lookup_iterator_state, cmp_eq_impl_property_location, cmp_ne_impl_lookup_iterator_state,
};
use crate::src::date::date::DateCache;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::JavaScriptFrame;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_on_exception, assign_return_on_exception_2,
    assign_return_on_exception_3, maybe_return, maybe_return_null, return_failure, return_failure_2,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleHeapNumber, DirectHandleNullFunctionTemplateInfo, DirectHandleNullJSPrototype, Handle,
    HandleScope, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeDirectHandleJSPrototype, MaybeHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE_STATIC,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::{dictionary, heap_object, instance_type};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::{AllocationSite, AllocationSiteCache};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::{JSArgumentsObject, SloppyArgumentsElements};
use crate::src::objects::casting::{
    CastTraitsImpl, cast, cast_ptr, is_heap_object, try_cast, try_cast_object_direct_handle, try_cast_tagged_union,
    unchecked_cast,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, DetailsAt, Dictionary, GlobalDictionary,
    GlobalDictionaryShape, HAS_DETAILS, NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryShape,
};
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessorVtable};
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_string, get_holey_elements_kind, get_more_general_elements_kind,
    is_dictionary_elements_kind, is_double_elements_kind, is_fast_elements_kind, is_frozen_elements_kind,
    is_holey_elements_kind, is_nonextensible_elements_kind, is_object_elements_kind, is_sealed_elements_kind,
    is_sloppy_arguments_elements_kind, is_slow_arguments_elements_kind, is_smi_elements_kind,
    is_smi_or_object_elements_kind, is_string_wrapper_elements_kind, is_transitionable_fast_elements_kind,
    is_typed_array_or_rab_gsab_typed_array_elements_kind,
};
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, IsTheHole, TaggedArrayBase, WeakArrayList};
use crate::src::objects::fixed_array_base::{FixedArrayBase, MAX_FIXED_ARRAY_CAPACITY};
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{BaseShape, EntryToIndex, HashTable, HashTableBase};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    CastTraitsJSProxy, CastTraitsPrototypeInfo, HeapObject, is_accessor_info, is_accessor_pair, is_bigint,
    is_function_template_info, is_global_dictionary, is_js_arguments_object_heap_object, is_js_array_heap_object,
    is_js_bound_function_heap_object, is_js_deferred_module_namespace_heap_object, is_js_error_heap_object_ptr,
    is_js_function, is_js_function_heap_object, is_js_global_object_heap_object, is_js_global_proxy_heap_object,
    is_js_module_namespace, is_js_module_namespace_heap_object, is_js_object_heap_object, is_js_object_prototype,
    is_js_proxy_heap_object, is_js_receiver, is_js_typed_array_heap_object, is_map_heap_object,
    is_number_dictionary_heap_object, is_property_array_heap_object, is_property_dictionary,
    is_property_dictionary_heap_object, is_script, is_shared_function_info, is_string, is_string_heap_object,
    is_symbol, is_symbol_heap_object, is_uninitialized_heap_number, is_uninitialized_heap_number_heap_object,
    is_wasm_object, is_wasm_object_heap_object, is_weak_array_list,
};
use crate::src::objects::hole::UninitializedHole;
use crate::src::objects::instance_type::{
    InstanceType, is_js_api_object, is_js_bound_function, is_js_global_proxy, is_js_object, is_js_object_map,
    is_js_object_map_, is_js_object_with_embedder_slots, is_js_proxy, is_js_special_api_object, is_js_special_object,
    is_js_wrapped_function, is_jsapi_object_with_embedder_slots,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakMap, JSWeakSet};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_display_names::JSDisplayNames;
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSFunctionWithPrototype,
    JSFunctionWithoutPrototype, JSWrappedFunction,
};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject};
use crate::src::objects::js_iterator_helpers::{
    JSIteratorConcatHelper, JSIteratorDropHelper, JSIteratorFilterHelper, JSIteratorFlatMapHelper, JSIteratorMapHelper,
    JSIteratorTakeHelper, JSIteratorZipHelper, JSIteratorZipKeyedHelper,
};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segment_iterator::JSSegmentIterator;
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay,
    JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::{Map, is_meta_map, is_primitive};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::{Name, Symbol, is_unique_name_name};
use crate::src::objects::object_predicates::{
    is_any_object_that_can_be_tracked_as_prototype, is_any_object_that_can_be_tracked_as_prototype_heap_object,
    is_js_object_that_can_be_tracked_as_prototype, is_number, is_shared, is_smi_object,
};
use crate::src::objects::objects::{
    AccessorComponent, CastTraitsJSArgumentsObject, CastTraitsJSArray, CastTraitsJSArrayBuffer,
    CastTraitsJSArrayIterator, CastTraitsJSDate, CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction,
    CastTraitsJSGeneratorObject, CastTraitsJSGlobalObject, CastTraitsJSGlobalProxy, CastTraitsJSMap,
    CastTraitsJSMapIterator, CastTraitsJSPrimitiveWrapper, CastTraitsJSReceiver, CastTraitsJSRegExp, CastTraitsJSSet,
    CastTraitsJSSetIterator, CastTraitsJSTypedArray, CastTraitsJSWeakMap, CastTraitsJSWeakSet, CastTraitsWasmObject,
    EnforceDefineSemantics, EnsureElementsMode, Object, PropertyNormalizationMode, TransitionKindFlag,
    VARIABLE_SIZE_SENTINEL, WriteBarrierMode, get_should_throw, is_access_check_needed_heap_object, is_callable,
    is_custom_elements_receiver_map, is_special_receiver_map, make_entry_pair_object, short_print_string_stream,
};
use crate::src::objects::objects_body_descriptors::JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor;
use crate::src::objects::oddball::{CastTraitsNull, Null, Undefined, is_boolean};
use crate::src::objects::oddball_predicates::{
    is_null, is_null_object, is_null_or_undefined, is_undefined, is_undefined_object, is_uninitialized_hole_object,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, ALL_PROPERTIES, DONT_DELETE, DONT_ENUM, ENUMERABLE_STRINGS, FIRST_INOBJECT_PROPERTY_OFFSET_BIT_COUNT,
    FROZEN, FieldStorageLocation, MAX_NUMBER_OF_DESCRIPTORS, NONE, ONLY_ENUMERABLE, PropertyAttributes,
    PropertyCellType, PropertyConstness, PropertyDetails, PropertyFilter, PropertyKind, PropertyLocation, READ_ONLY,
    Representation, SEALED, property_attributes_from_int,
};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::prototype_info::{CachedHandlerIndex, PrototypeInfo, PrototypeUsers};
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::{FullObjectSlot, SlotBaseCompressedObjectSlot, SlotBaseFullObjectSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedFixedArrayUnionNumberDictionary, TaggedHeapNumberUnion, TaggedHeapObject,
    TaggedJSPrototype, TaggedMaybeObject, TaggedNumber, TaggedObject, TaggedPrototypeSharedClosureInfo, TaggedSmi,
    TaggedSmiUnionLoadHandler, TaggedSmiUnionSharedFunctionInfo, TaggedSmiUnionWeakArrayList, TaggedStackTraceInfo,
    TaggedStringUnion, TaggedUnion, TaggedWeakArrayListReadOnly,
};
use crate::src::objects::tagged_field::{
    TaggedField, TaggedMember, TaggedMemberNumber, TaggedMemberSmiSharedFunctionInfo, TaggedMemberStackTraceInfo,
    UnalignedDoubleMember,
};
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{
    Union, UnionFixedArrayBaseSwissNameDictionary, UnionFixedArraySmiUndefined, UnionHeapNumberBigInt,
    UnionHeapNumberFunctionTemplateInfo, UnionHeapNumberHoleUninitializedHeapNumber, UnionJSFunctionJSBoundFunction,
    UnionPrototypeInfoSmi, UnionSwissNameDictionary,
};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::{
    ExternalPointerMember, init_external_pointer_field_external_pointer_tag, read_external_pointer_field_with_tag_range,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{print_f, print_f_io_file};
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmCustomMapWrapper, WasmGlobalObject, WasmInstanceObject, WasmMemoryObject, WasmModuleObject,
    WasmObject, WasmStackObject, WasmSuspendingObject, WasmTableObject, WasmTagObject,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiver {
    pub base: HeapObject,
    pub properties_or_hash: TaggedMember<UnionSwissNameDictionary>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObject {
    pub base: JSReceiver,
    pub elements: TaggedMember<FixedArrayBase>,
}
// MAX_INSTANCE_SIZE in words must fit in one byte.
const _: () = assert!(JSObject::MAX_INSTANCE_SIZE >> TAGGED_SIZE_LOG2 <= MAX_UINT8);

/// The API currently still wants define_own_property_ignore_attributes to convert
/// AccessorInfo objects to data fields. We allow FORCE_FIELD as an exception
/// to the default behavior that calls the setter.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessorInfoHandling {
    FORCE_FIELD,
    DONT_FORCE_FIELD,
}

impl JSObject {
    pub const MAP_OFFSET: i32 = offset_of!(HeapObject, map) as i32;

    pub unsafe fn prototype_registry_compaction_callback_plain(p0: usize, p1: i32, p2: i32) {
        Self::prototype_registry_compaction_callback(rt::same_bytes(p0), p1, p2)
    }

    pub const MIN_ADDED_ELEMENTS_CAPACITY: u32 = 16;

    /// Computes the new capacity when expanding the elements of a JSObject.
    #[inline]
    pub unsafe fn new_elements_capacity(old_capacity: u32) -> u32 {
        // (old_capacity + 50%) + MIN_ADDED_ELEMENTS_CAPACITY
        let new_capacity = old_capacity.wrapping_add(old_capacity >> 1).wrapping_add(Self::MIN_ADDED_ELEMENTS_CAPACITY);
        // If we go past MAX_FIXED_ARRAY_CAPACITY, but MAX_FIXED_ARRAY_CAPACITY is still
        // more than the old_capacity plus the minimum growth amount, limit the
        // capacity to MIN_ADDED_ELEMENTS_CAPACITY.
        if new_capacity > MAX_FIXED_ARRAY_CAPACITY
            && old_capacity.wrapping_add(Self::MIN_ADDED_ELEMENTS_CAPACITY) <= MAX_FIXED_ARRAY_CAPACITY
        {
            return MAX_FIXED_ARRAY_CAPACITY;
        }
        new_capacity
    }

    #[inline]
    pub unsafe fn normalize_properties(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
        expected_additional_properties: i32,
        reason: *const i8,
    ) {
        let use_cache = true;
        Self::normalize_properties_bool(isolate, object, mode, expected_additional_properties, use_cache, reason);
    }

    /// Maximal number of elements (numbered 0 .. MAX_ELEMENT_COUNT - 1).
    /// Also maximal value of JSArray's length property.
    pub const MAX_ELEMENT_COUNT: u32 = MAX_UINT32;

    pub const MAX_ELEMENT_INDEX: u32 = Self::MAX_ELEMENT_COUNT - 1;

    // Constants for heuristics controlling conversion of fast elements
    // to slow elements.

    /// Maximal gap that can be introduced by adding an element beyond
    /// the current elements length.
    pub const MAX_GAP: u32 = 1024;

    /// Maximal length of fast elements array that won't be checked for
    /// being dense enough on expansion.
    pub const MAX_UNCHECKED_FAST_ELEMENTS_LENGTH: i32 = 5000;

    /// Same as above but for old arrays. This limit is more strict. We
    /// don't want to be wasteful with long lived objects.
    pub const MAX_UNCHECKED_OLD_FAST_ELEMENTS_LENGTH: i32 = 500;

    /// This constant applies only to the initial map of "global.Object" and
    /// not to arbitrary other JSObject maps.
    pub const INITIAL_GLOBAL_OBJECT_UNUSED_PROPERTIES_COUNT: i32 = 4;

    pub const MAX_INSTANCE_SIZE: i32 = 255 * TAGGED_SIZE;

    pub const MAP_CACHE_SIZE: i32 = 128;

    /// When extending the backing storage for property values, we increase
    /// its size by more than the 1 entry necessary, so sequentially adding fields
    /// to the same object requires fewer allocations and copies.
    pub const FIELDS_ADDED: i32 = 3;

    pub const MAX_FIRST_INOBJECT_PROPERTY_OFFSET: i32 = (1 << FIRST_INOBJECT_PROPERTY_OFFSET_BIT_COUNT) - 1;

    pub const END_OF_STRONG_FIELDS_OFFSET: i32 = (offset_of!(Self, elements) as i32).wrapping_add(TAGGED_SIZE);

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const MAX_IN_OBJECT_PROPERTIES: i32 = (Self::MAX_INSTANCE_SIZE - Self::HEADER_SIZE) >> TAGGED_SIZE_LOG2;

    pub const MAX_JS_API_OBJECT_IN_OBJECT_PROPERTIES: i32 =
        (Self::MAX_INSTANCE_SIZE - Self::HEADER_SIZE - CPP_HEAP_POINTER_SLOT_SIZE) >> TAGGED_SIZE_LOG2;

    pub const MAX_JS_API_OBJECT_EMBEDDER_FIELDS: i32 =
        (Self::MAX_FIRST_INOBJECT_PROPERTY_OFFSET - Self::HEADER_SIZE - CPP_HEAP_POINTER_SLOT_SIZE)
            / EMBEDDER_DATA_SLOT_SIZE;
}

const _: () = assert!(offset_of!(JSObject, elements) == size_of::<JSReceiver>());

const _: () = assert!(JSObject::HEADER_SIZE == Internals::JS_OBJECT_HEADER_SIZE);

const _: () = assert!(JSObject::MAX_IN_OBJECT_PROPERTIES <= MAX_NUMBER_OF_DESCRIPTORS);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectExact {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectWithEmbedderSlots {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAPIObjectWithEmbedderSlots {
    pub base: JSObject,
    pub cpp_heap_wrappable: CppHeapPointerMember,
}

impl JSAPIObjectWithEmbedderSlots {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCustomElementsObject {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpecialObject {
    pub base: JSCustomElementsObject,
    pub cpp_heap_wrappable: CppHeapPointerMember,
}

impl JSSpecialObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

/// The set of tags that a JSExternalObject's value may carry. Any user-
/// facing v8::External pointer maps to a tag in [FIRST_EXTERNAL_TYPE_TAG,
/// LAST_EXTERNAL_TYPE_TAG]. Defined here so the ExternalPointerMember field
/// below can reference it at template-argument position.
pub const EXTERNAL_OBJECT_VALUE_TAG_RANGE: TagRange =
    TagRange { first: FIRST_EXTERNAL_TYPE_TAG, last: LAST_EXTERNAL_TYPE_TAG };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSExternalObject {
    pub base: JSObject,
    pub value: ExternalPointerMember,
}

/// JSAccessorPropertyDescriptor is just a JSObject with a specific initial
/// map. This initial map adds in-object properties for "get", "set",
/// "enumerable" and "configurable" properties, as assigned by the
/// FromPropertyDescriptor function for regular accessor properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAccessorPropertyDescriptor {
    pub base: JSObject,
}

pub type JSAccessorPropertyDescriptorEnum = u32;
impl JSAccessorPropertyDescriptor {
    pub const JS_ACCESSOR_PROPERTY_DESCRIPTOR_FIELDS_START_OFFSET: JSAccessorPropertyDescriptorEnum =
        (JSObject::HEADER_SIZE - 1) as u32;
    pub const GET_OFFSET: JSAccessorPropertyDescriptorEnum =
        Self::JS_ACCESSOR_PROPERTY_DESCRIPTOR_FIELDS_START_OFFSET + 1;
    pub const GET_OFFSET_END: JSAccessorPropertyDescriptorEnum =
        Self::GET_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const SET_OFFSET: JSAccessorPropertyDescriptorEnum = Self::GET_OFFSET_END + 1;
    pub const SET_OFFSET_END: JSAccessorPropertyDescriptorEnum =
        Self::SET_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const ENUMERABLE_OFFSET: JSAccessorPropertyDescriptorEnum = Self::SET_OFFSET_END + 1;
    pub const ENUMERABLE_OFFSET_END: JSAccessorPropertyDescriptorEnum =
        Self::ENUMERABLE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const CONFIGURABLE_OFFSET: JSAccessorPropertyDescriptorEnum = Self::ENUMERABLE_OFFSET_END + 1;
    pub const CONFIGURABLE_OFFSET_END: JSAccessorPropertyDescriptorEnum =
        Self::CONFIGURABLE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const SIZE: JSAccessorPropertyDescriptorEnum = Self::CONFIGURABLE_OFFSET_END + 1;
    pub const SIZE_END: JSAccessorPropertyDescriptorEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);
}

/// JSDataPropertyDescriptor is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "value", "writable",
/// "enumerable" and "configurable" properties, as assigned by the
/// FromPropertyDescriptor function for regular data properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataPropertyDescriptor {
    pub base: JSObject,
}

pub type JSDataPropertyDescriptorEnum = u32;
impl JSDataPropertyDescriptor {
    pub const JS_DATA_PROPERTY_DESCRIPTOR_FIELDS_START_OFFSET: JSDataPropertyDescriptorEnum =
        (JSObject::HEADER_SIZE - 1) as u32;
    pub const VALUE_OFFSET: JSDataPropertyDescriptorEnum = Self::JS_DATA_PROPERTY_DESCRIPTOR_FIELDS_START_OFFSET + 1;
    pub const VALUE_OFFSET_END: JSDataPropertyDescriptorEnum =
        Self::VALUE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const WRITABLE_OFFSET: JSDataPropertyDescriptorEnum = Self::VALUE_OFFSET_END + 1;
    pub const WRITABLE_OFFSET_END: JSDataPropertyDescriptorEnum =
        Self::WRITABLE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const ENUMERABLE_OFFSET: JSDataPropertyDescriptorEnum = Self::WRITABLE_OFFSET_END + 1;
    pub const ENUMERABLE_OFFSET_END: JSDataPropertyDescriptorEnum =
        Self::ENUMERABLE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const CONFIGURABLE_OFFSET: JSDataPropertyDescriptorEnum = Self::ENUMERABLE_OFFSET_END + 1;
    pub const CONFIGURABLE_OFFSET_END: JSDataPropertyDescriptorEnum =
        Self::CONFIGURABLE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const SIZE: JSDataPropertyDescriptorEnum = Self::CONFIGURABLE_OFFSET_END + 1;
    pub const SIZE_END: JSDataPropertyDescriptorEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);
}

/// JSIteratorResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "done" and "value",
/// as specified by ES6 section 25.1.1.3 The IteratorResult Interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorResult {
    pub base: JSObject,
}

pub type JSIteratorResultEnum = u32;
impl JSIteratorResult {
    pub const JS_ITERATOR_RESULT_FIELDS_START_OFFSET: JSIteratorResultEnum = (JSObject::HEADER_SIZE - 1) as u32;
    pub const VALUE_OFFSET: JSIteratorResultEnum = Self::JS_ITERATOR_RESULT_FIELDS_START_OFFSET + 1;
    pub const VALUE_OFFSET_END: JSIteratorResultEnum =
        Self::VALUE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const DONE_OFFSET: JSIteratorResultEnum = Self::VALUE_OFFSET_END + 1;
    pub const DONE_OFFSET_END: JSIteratorResultEnum =
        Self::DONE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const SIZE: JSIteratorResultEnum = Self::DONE_OFFSET_END + 1;
    pub const SIZE_END: JSIteratorResultEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxy {
    pub base: JSSpecialObject,
}

impl JSGlobalProxy {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObject {
    pub base: JSSpecialObject,
    pub global_proxy: TaggedMember<JSGlobalProxy>,
    pub global_proxy_for_api: TaggedMember<JSGlobalProxy>,
}

impl JSGlobalObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapper {
    pub base: JSCustomElementsObject,
    pub value: TaggedMember<UnionHeapNumberBigInt>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDate {
    pub base: JSObject,
    pub value: UnalignedDoubleMember,
    pub year: TaggedMemberNumber,
    pub month: TaggedMemberNumber,
    pub day: TaggedMemberNumber,
    pub weekday: TaggedMemberNumber,
    pub hour: TaggedMemberNumber,
    pub min: TaggedMemberNumber,
    pub sec: TaggedMemberNumber,
    pub cache_stamp: TaggedMemberNumber,
}

/// The order is important. It must be kept in sync with date macros
/// in macros.py.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSDateFieldIndex {
    Year,
    Month,
    Day,
    Weekday,
    Hour,
    Minute,
    Second,
    Millisecond,
    Days,
    TimeInDay,
    YearUTC,
    MonthUTC,
    DayUTC,
    WeekdayUTC,
    HourUTC,
    MinuteUTC,
    SecondUTC,
    MillisecondUTC,
    DaysUTC,
    TimeInDayUTC,
    /// In milliseconds, see JSDate::get_utc_field.
    TimezoneOffset,
}

impl JSDateFieldIndex {
    pub const FirstUncachedField: Self = Self::Millisecond;

    pub const FirstUTCField: Self = Self::YearUTC;
}

impl JSDateFieldIndex {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn field_index(number: u32) -> Self {
        if !matches!(number, 0..=20) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMessageObject {
    pub base: JSObject,
    pub message_type: TaggedMember<Smi>,
    pub argument: TaggedMember<Object>,
    pub script: TaggedMember<Script>,
    pub stack_trace: TaggedMemberStackTraceInfo,
    pub shared_info: TaggedMemberSmiSharedFunctionInfo,
    /// Raw data fields below (treated as non-pointers by BodyDescriptor).
    pub bytecode_offset: TaggedMember<Smi>,
    pub start_position: TaggedMember<Smi>,
    pub end_position: TaggedMember<Smi>,
    pub error_level: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncFromSyncIterator {
    pub base: JSObject,
    pub sync_iterator: TaggedMember<JSReceiver>,
    pub next: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStringIterator {
    pub base: JSObject,
    pub string: TaggedMember<String>,
    pub index: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSValidIteratorWrapper {
    pub base: JSObject,
    pub underlying: JSValidIteratorWrapperIteratorRecord,
}

/// Match iterator::IteratorRecord as one struct-typed field. Keep it nested
/// because the CSA record already uses v8::internal::IteratorRecord.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSValidIteratorWrapperIteratorRecord {
    pub object: TaggedMember<JSReceiver>,
    pub next: TaggedMember<UnionHeapNumberBigInt>,
}

/// JSPromiseWithResolversResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "promise", "resolve", and
/// "reject", in that order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromiseWithResolversResult {
    pub base: JSObject,
}

pub type JSPromiseWithResolversResultEnum = u32;
impl JSPromiseWithResolversResult {
    pub const JS_PROMISE_WITHRESOLVERS_RESULT_FIELDS_START_OFFSET: JSPromiseWithResolversResultEnum =
        (JSObject::HEADER_SIZE - 1) as u32;
    pub const PROMISE_OFFSET: JSPromiseWithResolversResultEnum =
        Self::JS_PROMISE_WITHRESOLVERS_RESULT_FIELDS_START_OFFSET + 1;
    pub const PROMISE_OFFSET_END: JSPromiseWithResolversResultEnum =
        Self::PROMISE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const RESOLVE_OFFSET: JSPromiseWithResolversResultEnum = Self::PROMISE_OFFSET_END + 1;
    pub const RESOLVE_OFFSET_END: JSPromiseWithResolversResultEnum =
        Self::RESOLVE_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const REJECT_OFFSET: JSPromiseWithResolversResultEnum = Self::RESOLVE_OFFSET_END + 1;
    pub const REJECT_OFFSET_END: JSPromiseWithResolversResultEnum =
        Self::REJECT_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const SIZE: JSPromiseWithResolversResultEnum = Self::REJECT_OFFSET_END + 1;
    pub const SIZE_END: JSPromiseWithResolversResultEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);
}

/// JSUint8ArraySetFromResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "read" and "written",
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSUint8ArraySetFromResult {
    pub base: JSObject,
}

pub type JSUint8ArraySetFromResultEnum = u32;
impl JSUint8ArraySetFromResult {
    pub const JS_UINT8_ARRAY_SET_FROM_RESULT_FIELDS_START_OFFSET: JSUint8ArraySetFromResultEnum =
        (JSObject::HEADER_SIZE - 1) as u32;
    pub const READ_OFFSET: JSUint8ArraySetFromResultEnum = Self::JS_UINT8_ARRAY_SET_FROM_RESULT_FIELDS_START_OFFSET + 1;
    pub const READ_OFFSET_END: JSUint8ArraySetFromResultEnum =
        Self::READ_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const WRITTEN_OFFSET: JSUint8ArraySetFromResultEnum = Self::READ_OFFSET_END + 1;
    pub const WRITTEN_OFFSET_END: JSUint8ArraySetFromResultEnum =
        Self::WRITTEN_OFFSET.wrapping_add(TAGGED_SIZE as u32).wrapping_sub(1);
    pub const SIZE: JSUint8ArraySetFromResultEnum = Self::WRITTEN_OFFSET_END + 1;
    pub const SIZE_END: JSUint8ArraySetFromResultEnum = Self::SIZE.wrapping_add(0).wrapping_sub(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInternalPrototypeBase {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromisePrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStringIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSApiObject {
    pub base: JSAPIObjectWithEmbedderSlots,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLastDummyApiObject {
    pub base: JSApiObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpecialApiObject {
    pub base: JSSpecialObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextExtensionObject {
    pub base: JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSError {
    pub base: JSObject,
}

impl JSObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn elements(this: *const Self) -> Tagged<FixedArrayBase> { (*this).elements.load() }

    #[inline]
    pub unsafe fn elements_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> Tagged<FixedArrayBase> {
        <TaggedMember<FixedArrayBase>>::relaxed_load::<Tagged<FixedArrayBase>>(&raw const (*this).elements)
    }

    #[inline]
    pub unsafe fn set_elements(this: *mut Self, value: Tagged<FixedArrayBase>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArrayBase>>::relaxed_store::<Tagged<FixedArrayBase>>(
            &raw mut (*this).elements,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn get_property(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> MaybeHandle<Object> {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                name,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if !LookupIterator::is_found(it) {
            return MaybeHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        Object::get_property(it, false)
    }

    #[inline]
    pub unsafe fn get_element(isolate: *mut Isolate, receiver: DirectHandle<Self>, index: u32) -> MaybeHandle<Object> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                index as usize,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if !LookupIterator::is_found(it) {
            return MaybeHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        Object::get_property(it, false)
    }

    #[inline]
    pub unsafe fn get_data_property_isolate(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> Handle<Object> {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                name,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
            )
        );
        if !LookupIterator::is_found(it) {
            return Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        Self::get_data_property(it, allow_allocation)
    }

    /// Get the first non-hidden prototype.
    #[inline]
    pub unsafe fn get_prototype(isolate: *mut Isolate, receiver: DirectHandle<Self>) -> MaybeDirectHandleJSPrototype {
        // We don't expect access checks to be needed on JSProxy objects.
        rt::local!(
            iter = PrototypeIterator::construct(
                isolate,
                receiver,
                WhereToStart::StartAtReceiver,
                WhereToEnd::END_AT_NON_HIDDEN
            )
        );
        loop {
            if !PrototypeIterator::advance_following_proxies(iter) {
                return MaybeDirectHandleJSPrototype::new();
            }
            if PrototypeIterator::is_at_end(iter) {
                break;
            }
        }
        MaybeDirectHandleJSPrototype::from_direct_handle(PrototypeIterator::get_current_with_iterator::<
            Union<Self, Null>,
        >(iter))
    }

    #[inline]
    pub unsafe fn get_property_str(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        name: *const i8,
    ) -> MaybeHandle<Object> {
        let str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
        ));
        Self::get_property(isolate, receiver, DirectHandle::<Name>::from_direct_handle(str_))
    }

    /// ES6 [[OwnPropertyKeys]] (modulo return type)
    #[inline]
    pub unsafe fn own_property_keys(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
    ) -> MaybeDirectHandle<FixedArray> {
        MaybeDirectHandle::from_maybe_handle(KeyAccumulator::get_keys_isolate(
            isolate,
            object,
            KeyCollectionMode::OwnOnly,
            ALL_PROPERTIES,
            GetKeysConversion::ConvertToString,
            false,
            false,
        ))
    }
}

impl JSObject {
    /// Utility used by many Array builtins and runtime functions
    #[inline]
    pub unsafe fn prototype_has_no_elements(isolate: *mut Isolate, object: Tagged<Self>) -> bool {
        let mut prototype = cast::<TaggedJSPrototype, TaggedHeapObject, HeapObject, Union<JSReceiver, Null>>(
            Map::prototype(HeapObject::map(object.arrow() as *const HeapObject).arrow()),
        );
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let null = roots.null_value().base.base;
        let empty_fixed_array = <Tagged<FixedArrayBase>>::from_tagged_fixed_array(roots.empty_fixed_array());
        let empty_slow_element_dictionary =
            <Tagged<FixedArrayBase>>::from_tagged_number_dictionary(roots.empty_slow_element_dictionary());
        while prototype.base.ne(null.base) {
            let map = HeapObject::map(prototype.arrow());
            if is_custom_elements_receiver_map(map) {
                return false;
            }
            let elements = Self::elements(cast::<TaggedHeapObject, Tagged<Self>, Self, HeapObject>(prototype).arrow());
            if elements.base.base.ne(empty_fixed_array.base.base)
                && elements.base.base.ne(empty_slow_element_dictionary.base.base)
            {
                return false;
            }
            prototype = cast::<TaggedJSPrototype, TaggedHeapObject, HeapObject, Union<JSReceiver, Null>>(
                Map::prototype(map.arrow()),
            );
        }
        true
    }
}

impl JSReceiver {
    /// There are five possible values for the properties offset.
    /// 1) EmptyFixedArray/EmptyPropertyDictionary - This is the standard
    /// placeholder.
    ///
    /// 2) Smi - This is the hash code of the object.
    ///
    /// 3) PropertyArray - This is similar to a FixedArray but stores
    /// the hash code of the object in its length field. This is a fast
    /// backing store.
    ///
    /// 4) NameDictionary - This is the dictionary-mode backing store.
    ///
    /// 4) GlobalDictionary - This is the backing store for the
    /// GlobalObject.
    ///
    /// This is used only in the deoptimizer and heap. Please use the
    /// above typed getters and setters to access the properties.
    #[inline]
    pub unsafe fn raw_properties_or_hash(this: *const Self) -> TaggedUnion<UnionSwissNameDictionary, TaggedObject> {
        (*this).properties_or_hash.load_3()
    }

    #[inline]
    pub unsafe fn set_raw_properties_or_hash(
        this: *mut Self,
        value: TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionSwissNameDictionary>>::store_heap_object_ptr_2(
            &raw mut (*this).properties_or_hash,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_properties_or_hash_with_tag(
        this: *const Self,
        tag: RelaxedLoadTag,
    ) -> TaggedUnion<UnionSwissNameDictionary, TaggedObject> {
        <TaggedMember<UnionSwissNameDictionary>>::relaxed_load::<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
            &raw const (*this).properties_or_hash,
        )
    }

    #[inline]
    pub unsafe fn set_raw_properties_or_hash_relaxed_store_tag(
        this: *mut Self,
        value: TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
        p2: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionSwissNameDictionary>>::relaxed_store::<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
            &raw mut (*this).properties_or_hash,
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

pub trait GetTransitionedElementsKind<TSlot>: Sized {
    unsafe fn get_transitioned_elements_kind(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        elements: TSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind;
}

impl JSObject {
    #[inline]
    pub unsafe fn get_transitioned_elements_kind_compressed_object_slot(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        mut elements: CompressedObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        if matches!(current_kind, ElementsKind::HOLEY_ELEMENTS) {
            return current_kind;
        }
        let mut target_kind = current_kind;
        let mut is_holey = is_holey_elements_kind(current_kind);
        let the_hole = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        let end = elements.base.add(count);
        while elements.base.lt(end.base) {
            let current = elements.deref();
            if current.base.eq(the_hole.base) {
                is_holey = true;
                target_kind = get_holey_elements_kind(target_kind);
            } else if is_undefined_object(current) {
                if matches!(mode, EnsureElementsMode::ALLOW_CONVERTED_DOUBLE_ELEMENTS) {
                    if is_smi_elements_kind(target_kind) {
                        target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                    } else if matches!(target_kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                        target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                    }
                } else if is_holey {
                    if is_smi_elements_kind(target_kind) {
                        return ElementsKind::HOLEY_ELEMENTS;
                    }
                } else {
                    target_kind = ElementsKind::PACKED_ELEMENTS;
                }
            } else if !HeapObject::is_smi_object(current) {
                if matches!(mode, EnsureElementsMode::ALLOW_CONVERTED_DOUBLE_ELEMENTS) && is_number(current) {
                    if is_smi_elements_kind(target_kind) {
                        if is_holey {
                            target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                        } else {
                            target_kind = ElementsKind::PACKED_DOUBLE_ELEMENTS;
                        }
                    }
                } else if is_holey {
                    return ElementsKind::HOLEY_ELEMENTS;
                } else {
                    target_kind = ElementsKind::PACKED_ELEMENTS;
                }
            }
            SlotBaseCompressedObjectSlot::inc(&raw mut elements as *mut SlotBaseCompressedObjectSlot);
        }
        target_kind
    }

    #[inline]
    pub unsafe fn get_transitioned_elements_kind_full_object_slot(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        mut elements: FullObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        if matches!(current_kind, ElementsKind::HOLEY_ELEMENTS) {
            return current_kind;
        }
        let mut target_kind = current_kind;
        let mut is_holey = is_holey_elements_kind(current_kind);
        let the_hole = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        let end = elements.base.add_u32(count);
        while elements.base.lt(end.base) {
            let current = elements.deref();
            if current.base.eq(the_hole.base) {
                is_holey = true;
                target_kind = get_holey_elements_kind(target_kind);
            } else if is_undefined_object(current) {
                if matches!(mode, EnsureElementsMode::ALLOW_CONVERTED_DOUBLE_ELEMENTS) {
                    if is_smi_elements_kind(target_kind) {
                        target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                    } else if matches!(target_kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                        target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                    }
                } else if is_holey {
                    if is_smi_elements_kind(target_kind) {
                        return ElementsKind::HOLEY_ELEMENTS;
                    }
                } else {
                    target_kind = ElementsKind::PACKED_ELEMENTS;
                }
            } else if !HeapObject::is_smi_object(current) {
                if matches!(mode, EnsureElementsMode::ALLOW_CONVERTED_DOUBLE_ELEMENTS) && is_number(current) {
                    if is_smi_elements_kind(target_kind) {
                        if is_holey {
                            target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                        } else {
                            target_kind = ElementsKind::PACKED_DOUBLE_ELEMENTS;
                        }
                    }
                } else if is_holey {
                    return ElementsKind::HOLEY_ELEMENTS;
                } else {
                    target_kind = ElementsKind::PACKED_ELEMENTS;
                }
            }
            SlotBaseFullObjectSlot::inc_2(&raw mut elements as *mut SlotBaseFullObjectSlot);
        }
        target_kind
    }
}

impl GetTransitionedElementsKind<CompressedObjectSlot> for JSObject {
    #[inline(always)]
    unsafe fn get_transitioned_elements_kind(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        elements: CompressedObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        JSObject::get_transitioned_elements_kind_compressed_object_slot(isolate, current_kind, elements, count, mode)
    }
}

impl GetTransitionedElementsKind<FullObjectSlot> for JSObject {
    #[inline(always)]
    unsafe fn get_transitioned_elements_kind(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        elements: FullObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        JSObject::get_transitioned_elements_kind_full_object_slot(isolate, current_kind, elements, count, mode)
    }
}

impl JSObject {
    /// Makes sure that this object can contain the specified elements.
    /// TSlot here is either ObjectSlot or FullObjectSlot.
    #[inline]
    pub unsafe fn ensure_can_contain_elements<TSlot: Copy>(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        objects: TSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) where
        Self: GetTransitionedElementsKind<TSlot>,
    {
        let current_kind = Self::get_elements_kind(object.arrow().arrow().arrow());
        let target_kind = <Self as GetTransitionedElementsKind<TSlot>>::get_transitioned_elements_kind(
            isolate,
            current_kind,
            objects,
            count,
            mode,
        );
        if target_kind != current_kind {
            Self::transition_elements_kind(isolate, object, target_kind);
        }
    }

    pub unsafe fn apply_attributes_to_dictionary<
        Dictionary: Copy,
        T: Copy,
        U: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        isolate: *mut Isolate,
        roots: ReadOnlyRoots,
        dictionary: DirectHandle<Dictionary>,
        attributes: PropertyAttributes,
    ) where
        HashTable<Dictionary, T>: EntryToIndex,
        dictionary::Dictionary<Dictionary, T>: DetailsAt,
    {
        let mut range = HashTableBase::iterate_entries(dictionary.arrow().arrow().arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut k = TaggedObject::new();
                if !HashTable::<Dictionary, T>::to_key_read_only_roots::<BaseShape<U>>(
                    dictionary.arrow().arrow().arrow() as *mut HashTable<Dictionary, T>,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                if Object::filter_key(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details = <dictionary::Dictionary<Dictionary, T> as DetailsAt>::details_at(
                    dictionary.arrow().arrow().arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                    i,
                );
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes & READ_ONLY) as i32 != 0 && matches!(details.kind(), PropertyKind::Accessor) {
                    let v = dictionary::Dictionary::<Dictionary, T>::value_at::<N>(
                        dictionary.arrow().arrow().arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                        i,
                    );
                    if is_accessor_pair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.copy_add_attributes(property_attributes_from_int(attrs));
                dictionary::Dictionary::<Dictionary, T>::details_at_put::<BaseDictionaryShape<U>, T, M, K, L>(
                    dictionary.arrow().arrow().arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                    i,
                    details,
                );
            }
            InternalIndex::inc(&raw mut begin);
        }
    }

    /// Helper for fast versions of preventExtensions, seal, and freeze.
    /// attrs is one of NONE, SEALED, or FROZEN (depending on the operation).
    pub unsafe fn prevent_extensions_with_transition<const ATTRS: u32>(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        // Sealing/freezing sloppy arguments or namespace objects should be handled
        // elsewhere.
        if is_access_check_needed_heap_object(object.deref().base)
            && !Isolate::may_access(
                isolate,
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                object,
            )
        {
            if Isolate::report_failed_access_check(isolate, object).is_empty() {
                return nothing_bool();
            }
            unreachable!();
        }
        if ATTRS == NONE
            && !Map::is_extensible(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow())
        {
            return just_move::<bool>(true);
        }
        let old_elements_kind =
            Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow());
        if is_frozen_elements_kind(old_elements_kind) {
            return just_move::<bool>(true);
        }
        if ATTRS != FROZEN && is_sealed_elements_kind(old_elements_kind) {
            return just_move::<bool>(true);
        }
        if is_js_global_proxy_heap_object(object.deref().base) {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(object),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NULL
                )
            );
            if PrototypeIterator::is_at_end(iter) {
                return just_move::<bool>(true);
            }
            return Self::prevent_extensions_with_transition::<ATTRS>(
                isolate,
                PrototypeIterator::get_current_with_iterator::<Self>(iter),
                should_throw,
            );
        }
        if Map::has_named_interceptor(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow())
            || Map::has_indexed_interceptor(
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow(),
            )
            || (Self::has_typed_array_or_rab_gsab_typed_array_elements(object.arrow().arrow().arrow())
                && JSArrayBufferView::is_variable_length(
                    cast::<Tagged<Self>, Tagged<JSTypedArray>, JSTypedArray, Self>(object.deref()).arrow()
                        as *const JSArrayBufferView,
                ))
        {
            let mut message = MessageTemplate::None;
            match ATTRS as PropertyAttributes {
                NONE => {
                    message = MessageTemplate::CannotPreventExt;
                }
                SEALED => {
                    message = MessageTemplate::CannotSeal;
                }
                FROZEN => {
                    message = MessageTemplate::CannotFreeze;
                }
                _ => {}
            }
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), message).deref().base.base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return nothing_bool();
            }
        }
        let transition_marker: DirectHandle<Symbol> = if ATTRS == NONE {
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::nonextensible_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        } else if ATTRS == SEALED {
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::sealed_symbol::<Isolate>(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<Factory>))
        } else {
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::frozen_symbol::<Isolate>(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<Factory>))
        };
        // Currently, there are only have sealed/frozen Object element kinds and
        // Map::migrate_to_map doesn't handle properties' attributes reconfiguring and
        // elements kind change in one go. If seal or freeze with Smi or Double
        // elements kind, we will transition to Object elements kind first to make
        // sure of valid element access.
        match Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                Self::transition_elements_kind(isolate, object, ElementsKind::PACKED_ELEMENTS);
            }
            ElementsKind::HOLEY_SMI_ELEMENTS | ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                Self::transition_elements_kind(isolate, object, ElementsKind::HOLEY_ELEMENTS);
            }
            _ => {}
        }
        // Make sure we only use this element dictionary in case we can't transition
        // to sealed, frozen elements kind.
        let mut new_element_dictionary = DirectHandle::<NumberDictionary>::new();
        let mut old_map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        old_map = Map::update(isolate, old_map);
        let mut transition_map = DirectHandle::<Map>::new();
        let maybe_transition_map = MaybeDirectHandle::<Map>::from_maybe_handle(
            TransitionsAccessor::search_special_isolate(isolate, old_map, transition_marker.deref()),
        );
        if maybe_transition_map.to_handle(&raw mut transition_map) {
            if !Map::has_any_nonextensible_elements(transition_map.arrow().arrow().arrow()) {
                new_element_dictionary = create_element_dictionary(isolate, object);
            }
            Self::migrate_to_map(isolate, object, transition_map, 0);
        } else if TransitionsAccessor::can_have_more_transitions(isolate, old_map) {
            // Create a new descriptor array with the appropriate property attributes
            let new_map = DirectHandle::<Map>::from_handle(Map::copy_for_prevent_extensions(
                isolate,
                old_map,
                ATTRS,
                transition_marker,
                c"CopyForPreventExtensions".as_ptr(),
                false,
            ));
            if !Map::has_any_nonextensible_elements(new_map.arrow().arrow().arrow()) {
                new_element_dictionary = create_element_dictionary(isolate, object);
            }
            Self::migrate_to_map(isolate, object, new_map, 0);
        } else {
            // Slow path: need to normalize properties for safety
            Self::normalize_properties(
                isolate,
                object,
                PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                0,
                c"SlowPreventExtensions".as_ptr(),
            );
            // Create a new map, since other objects with this map may be extensible.
            // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
            let new_map = DirectHandle::<Map>::from_handle(Map::copy(
                isolate,
                direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
                    isolate,
                ),
                c"SlowCopyForPreventExtensions".as_ptr(),
                TransitionKindFlag::SPECIAL_TRANSITION,
            ));
            Map::set_is_extensible(new_map.arrow().arrow().arrow(), false);
            new_element_dictionary = create_element_dictionary(isolate, object);
            if !new_element_dictionary.is_null() {
                let new_kind: ElementsKind =
                    if is_string_wrapper_elements_kind(Map::elements_kind(old_map.arrow().arrow().arrow())) {
                        ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
                    } else {
                        ElementsKind::DICTIONARY_ELEMENTS
                    };
                Map::set_elements_kind(new_map.arrow().arrow().arrow(), new_kind);
            }
            Self::migrate_to_map(isolate, object, new_map, 0);
            if ATTRS != NONE {
                let roots = ReadOnlyRoots::from_isolate(isolate);
                if is_js_global_object_heap_object(object.deref().base) {
                    let dictionary = DirectHandle::<GlobalDictionary>::with_object(
                        JSGlobalObject::global_dictionary(
                            cast::<Tagged<Self>, Tagged<JSGlobalObject>, JSGlobalObject, Self>(object.deref()).arrow(),
                            ACQUIRE_LOAD,
                        ),
                        isolate,
                    );
                    Self::apply_attributes_to_dictionary_global_dictionary(isolate, roots, dictionary, ATTRS);
                } else {
                    let dictionary = DirectHandle::<NameDictionary>::with_object(
                        JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
                        isolate,
                    );
                    Self::apply_attributes_to_dictionary::<
                        NameDictionary,
                        NameDictionaryShape,
                        DirectHandle<Name>,
                        { NameDictionary::ENTRY_VALUE_INDEX },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        { NameDictionary::ENTRY_DETAILS_INDEX },
                    >(isolate, roots, dictionary, ATTRS);
                }
            }
        }
        if Map::has_any_nonextensible_elements(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow(),
        ) {
            return just_move::<bool>(true);
        }
        // prevent_extensions works without modifications to typed array elements if
        // the typed array is fixed length; see
        // https://tc39.es/ecma262/#sec-typedarray-preventextensions. Seal and freeze
        // work only if there are no actual elements, because TypedArray elements
        // cannot be reconfigured; see
        // https://tc39.es/ecma262/#sec-typedarray-defineownproperty.
        if Self::has_typed_array_or_rab_gsab_typed_array_elements(object.arrow().arrow().arrow()) {
            if ATTRS != NONE
                && JSTypedArray::get_length(
                    cast::<Tagged<Self>, Tagged<JSTypedArray>, JSTypedArray, Self>(object.deref()).arrow(),
                ) > 0
            {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(
                            Isolate::factory(isolate),
                            if ATTRS == SEALED {
                                MessageTemplate::CannotSealArrayBufferView
                            } else {
                                MessageTemplate::CannotFreezeArrayBufferView
                            },
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return nothing_bool();
            }
            return just_move::<bool>(true);
        }
        if !new_element_dictionary.is_null() {
            Self::set_elements(
                object.arrow().arrow().arrow(),
                <Tagged<FixedArrayBase>>::from_tagged::<NumberDictionary>(new_element_dictionary.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if Self::elements(object.arrow().arrow().arrow()).base.base.ne(ReadOnlyRoots::from_isolate(isolate)
            .empty_slow_element_dictionary()
            .base
            .base
            .base)
        {
            let dictionary = DirectHandle::<NumberDictionary>::with_object(
                Self::element_dictionary(object.arrow().arrow().arrow()),
                isolate,
            );
            // Make sure we never go back to the fast case
            Self::require_slow_elements(object.arrow().arrow().arrow(), dictionary.deref());
            if ATTRS != NONE {
                Self::apply_attributes_to_dictionary::<
                    NumberDictionary,
                    NumberDictionaryShape,
                    u32,
                    { NumberDictionary::ENTRY_VALUE_INDEX },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                    { NumberDictionary::ENTRY_DETAILS_INDEX },
                >(isolate, ReadOnlyRoots::from_isolate(isolate), dictionary, ATTRS);
            }
        }
        just_move::<bool>(true)
    }

    /// These methods do not perform access checks!
    pub unsafe fn update_allocation_site<const UPDATE_OR_CHECK: i32>(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        to_kind: ElementsKind,
    ) -> bool {
        if !is_js_array_heap_object(object.deref().base) {
            return false;
        }
        let mut raw_site = <Tagged<AllocationSite>>::new();
        if !AllocationSiteCache::lookup(
            Isolate::allocation_site_cache(isolate),
            cast::<Tagged<Self>, Tagged<JSArray>, JSArray, Self>(object.deref()),
            &raw mut raw_site,
        ) {
            return false;
        }
        let site = direct_handle_tagged::<Tagged<AllocationSite>, AllocationSite>(raw_site, isolate);
        AllocationSite::digest_transition_feedback::<UPDATE_OR_CHECK>(isolate, site, to_kind)
    }

    #[inline]
    pub unsafe fn ensure_can_contain_elements_fixed_array_base(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        elements: DirectHandle<FixedArrayBase>,
        length: u32,
        mut mode: EnsureElementsMode,
    ) {
        let roots = get_read_only_roots();
        if HeapObject::map(elements.arrow().arrow().arrow() as *const HeapObject).base.base.ne(roots
            .fixed_double_array_map()
            .base
            .base
            .base)
        {
            if matches!(mode, EnsureElementsMode::ALLOW_COPIED_DOUBLE_ELEMENTS) {
                mode = EnsureElementsMode::DONT_ALLOW_DOUBLE_ELEMENTS;
            }
            let objects =
                <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                    cast::<DirectHandle<FixedArrayBase>, DirectHandle<FixedArray>, FixedArray, FixedArrayBase>(elements)
                        .arrow()
                        .arrow()
                        .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                );
            Self::ensure_can_contain_elements::<CompressedObjectSlot>(isolate, object, objects, length, mode);
            return;
        }
        if matches!(Self::get_elements_kind(object.arrow().arrow().arrow()), ElementsKind::HOLEY_SMI_ELEMENTS) {
            Self::transition_elements_kind(isolate, object, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        } else if matches!(Self::get_elements_kind(object.arrow().arrow().arrow()), ElementsKind::PACKED_SMI_ELEMENTS) {
            let double_array =
                cast::<DirectHandle<FixedArrayBase>, DirectHandle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    elements,
                );
            for i in 0..length {
                if FixedDoubleArray::is_the_hole(double_array.arrow().arrow().arrow(), i) {
                    Self::transition_elements_kind(isolate, object, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
                    return;
                }
            }
            Self::transition_elements_kind(isolate, object, ElementsKind::PACKED_DOUBLE_ELEMENTS);
        }
    }

    #[inline]
    pub unsafe fn set_map_and_elements(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        new_map: DirectHandle<Map>,
        value: DirectHandle<FixedArrayBase>,
    ) {
        Self::migrate_to_map(isolate, object, new_map, 0);
        Self::set_elements(object.arrow().arrow().arrow(), value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn initialize_elements(this: *mut Self) {
        let elements = Map::get_initial_elements(HeapObject::map(&raw const (*this).base.base).arrow());
        Self::set_elements(this, elements, WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn get_indexed_interceptor(this: *const Self) -> Tagged<InterceptorInfo> {
        Map::get_indexed_interceptor(HeapObject::map(&raw const (*this).base.base).arrow())
    }

    /// Retrieve interceptors.
    #[inline]
    pub unsafe fn get_named_interceptor(this: *const Self) -> Tagged<InterceptorInfo> {
        Map::get_named_interceptor(HeapObject::map(&raw const (*this).base.base).arrow())
    }

    #[inline]
    pub unsafe fn get_header_size(map: Tagged<Map>) -> i32 {
        // Check for the most common kind of JavaScript object before
        // falling into the generic switch. This speeds up the internal
        // field operations considerably on average.
        let instance_type = Map::instance_type(map.arrow());
        if instance_type == instance_types::JS_OBJECT_TYPE {
            Self::HEADER_SIZE
        } else {
            Self::get_header_size_instance_type(instance_type)
        }
    }

    #[inline]
    pub unsafe fn get_embedder_fields_start_offset_with_map(map: Tagged<Map>) -> i32 {
        // Embedder fields are located after the object header.
        Self::get_header_size(map)
    }

    #[inline]
    pub unsafe fn get_embedder_fields_start_offset(this: *mut Self) -> i32 {
        Self::get_embedder_fields_start_offset_with_map(HeapObject::map(&raw const (*this).base.base))
    }

    #[inline]
    pub unsafe fn may_have_embedder_fields_with_map(map: Tagged<Map>) -> bool {
        let instance_type = Map::instance_type(map.arrow());
        // TODO(v8) It'd be nice if all objects with embedder data slots inherited
        // from JSObjectJSAPIObjectWithEmbedderSlotsWithEmbedderSlots, but this is
        // currently not possible due to instance_type constraints.
        is_js_object_with_embedder_slots(instance_type)
            || is_jsapi_object_with_embedder_slots(instance_type)
            || is_js_special_object(instance_type)
    }

    #[inline]
    pub unsafe fn may_have_embedder_fields(this: *const Self) -> bool {
        Self::may_have_embedder_fields_with_map(HeapObject::map(&raw const (*this).base.base))
    }

    #[inline]
    pub unsafe fn get_embedder_field_count_with_map(map: Tagged<Map>) -> i32 {
        // We inline some code from Map::instance_size and Map::get_in_object_properties
        // here, to avoid reading the map's instance size field twice.
        // See https://crbug.com/355120682.
        let instance_size_in_words = Map::instance_size_in_words(map.arrow());
        let instance_size = instance_size_in_words << TAGGED_SIZE_LOG2;
        if instance_size == VARIABLE_SIZE_SENTINEL {
            return 0;
        }
        // Embedder fields are located after the object header, whereas in-object
        // properties are located at the end of the object. We don't have to round up
        // the header size here because division by EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS
        // will swallow potential padding in case of (TAGGED_SIZE !=
        // SYSTEM_POINTER_SIZE) anyway.
        let in_object_properties =
            instance_size_in_words.wrapping_sub(Map::get_in_object_properties_start_in_words(map.arrow()) as i32);
        (instance_size.wrapping_sub(Self::get_embedder_fields_start_offset_with_map(map)) >> TAGGED_SIZE_LOG2)
            .wrapping_sub(in_object_properties)
            / EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS
    }

    #[inline]
    pub unsafe fn get_embedder_field_count(this: *const Self) -> i32 {
        Self::get_embedder_field_count_with_map(HeapObject::map(&raw const (*this).base.base))
    }

    #[inline]
    pub unsafe fn get_embedder_field_offset(this: *mut Self, index: i32) -> i32 {
        Self::get_embedder_fields_start_offset(this).wrapping_add(EMBEDDER_DATA_SLOT_SIZE.wrapping_mul(index))
    }

    #[inline]
    pub unsafe fn get_embedder_field(this: *mut Self, index: i32) -> TaggedObject {
        EmbedderDataSlot::with_object(<Tagged<Self>>::from_ptr(this), index).load_tagged()
    }

    #[inline]
    pub unsafe fn set_embedder_field(this: *mut Self, index: i32, value: TaggedObject) {
        EmbedderDataSlot::store_tagged_js_object(<Tagged<Self>>::from_ptr(this), index, value);
    }

    #[inline]
    pub unsafe fn set_embedder_field_smi(this: *mut Self, index: i32, value: TaggedSmi) {
        EmbedderDataSlot::store_smi(&mut EmbedderDataSlot::with_object(<Tagged<Self>>::from_ptr(this), index), value);
    }

    /// Returns true if this object is an Api object which can, if unmodified, be
    /// dropped during minor GC because the embedder can recreate it again later.
    #[inline]
    pub unsafe fn is_droppable_api_object(map: Tagged<Map>) -> bool {
        let instance_type = Map::instance_type(map.arrow());
        is_js_api_object(instance_type) || instance_type == instance_types::JS_SPECIAL_API_OBJECT_TYPE
    }

    // Access fast-case object properties at index. The use of these routines
    // is needed to correctly distinguish between properties stored in-object and
    // properties stored in the properties array.

    /// Type system violation: the declared return type Tagged<JSAny> is incorrect.
    /// Property slots can also hold non-JSAny values such as the Hole sentinel
    /// (`uninitialized_value` during migrate_fast_to_fast) and class metadata Structs
    /// (e.g. ClassPositions, AccessorPair, AccessorInfo). The legacy code
    /// reinterpret-loaded the slot as JSAny without validation; callers dispatch
    /// on the descriptor's PropertyKind to know what they actually got.
    /// TODO(jgruber): Change this to return
    /// Tagged<UnionOf<JSAny, Hole, ClassPositions, AccessorPair, AccessorInfo>>
    /// (or Tagged<Object>) and update the ~50 callers to Cast<JSAny> (or
    /// whatever narrower type they actually expect) at the use site.
    #[inline]
    pub unsafe fn raw_fast_property_at(
        this: *const Self,
        index: FieldIndex,
    ) -> TaggedUnion<UnionHeapNumberBigInt, TaggedObject> {
        if index.is_inobject() {
            <TaggedField<UnionHeapNumberBigInt>>::relaxed_load::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>>(
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
                index.offset(),
            )
        } else {
            unchecked_cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>>(PropertyArray::get(
                JSReceiver::property_array(this as *const JSReceiver).arrow(),
                index.outobject_array_index(),
            ))
        }
    }

    /// See comment in the body of the method to understand the conditions
    /// in which this method is meant to be used, and what guarantees it
    /// provides against invalid reads from another thread during object
    /// mutation.
    #[inline]
    pub unsafe fn raw_inobject_property_at(
        this: *const Self,
        original_map: Tagged<Map>,
        index: FieldIndex,
    ) -> optional<TaggedObject> {
        check!(index.is_inobject(), c"index.is_inobject()");
        // This method implements a "snapshot" protocol to protect against reading out
        // of bounds of an object. It's used to access a fast in-object property from
        // a background thread with no locking. That caller does have the guarantee
        // that a garbage collection cannot happen during its query. However, it must
        // contend with the main thread altering the object in heavy ways through
        // object migration. Specifically, the object can get smaller. Initially, this
        // may seem benign, because object migration fills the freed-up space with
        // FillerMap words which, even though they offer wrong values, are at
        // least tagged values.

        // However, there is an additional danger. Sweeper threads may discover the
        // filler words and offer that space to the main thread for allocation. Should
        // a HeapNumber be allocated into that space while we're reading a property at
        // that location (from our out-of-date information), we risk interpreting a
        // double value as a pointer. This must be prevented.
        //
        // We do this by:
        //
        // a) Reading the map first
        // b) Reading the property with acquire semantics (but do not inspect it!)
        // c) Re-read the map with acquire semantics.
        //
        // Only if the maps match can the property be inspected. It may have a "wrong"
        // value, but it will be within the bounds of the objects instance size as
        // given by the map and it will be a valid Smi or object pointer.
        let maybe_tagged_object = <TaggedField<Object>>::acquire_load(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            index.offset(),
        );
        if original_map.base.base.ne(HeapObject::map_with_tag(&raw const (*this).base.base, ACQUIRE_LOAD).base.base) {
            return optional::new();
        }
        optional::from_v(maybe_tagged_object)
    }

    #[inline]
    pub unsafe fn raw_fast_inobject_property_at_put(
        this: *mut Self,
        index: FieldIndex,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        let offset = index.offset();
        <TaggedField<Object>>::relaxed_store_i32(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            offset,
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base, offset),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn fast_property_at_put(
        this: *mut Self,
        index: FieldIndex,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        if index.is_inobject() {
            Self::raw_fast_inobject_property_at_put(this, index, value, mode);
        } else {
            PropertyArray::set(
                JSReceiver::property_array(this as *const JSReceiver).arrow(),
                index.outobject_array_index(),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn write_to_field(
        this: *mut Self,
        descriptor: InternalIndex,
        details: PropertyDetails,
        value: TaggedObject,
    ) {
        let index = FieldIndex::for_details(HeapObject::map(&raw const (*this).base.base), details);
        if details.representation().is_double() {
            let box_ = cast::<
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                TaggedHeapNumberUnion,
                Union<HeapNumber, UninitializedHeapNumber>,
                UnionHeapNumberBigInt,
            >(Self::raw_fast_property_at(this, index));
            if is_uninitialized_hole_object(value) {
                // Leave the uninitialized heap number box intact.
                return;
            }
            // Manipulating the signaling NaN used for the hole and uninitialized
            // double field sentinel in C++, e.g. with base::bit_cast or
            // value()/set_value(), will change its value on ia32 (the x87 stack is used
            // to return values and stores to the stack silently clear the signalling
            // bit).
            let bits: usize = if HeapObject::is_smi_object(value) {
                bit_cast::<f64, usize>(&(Smi::to_int(value) as f64))
            } else {
                HeapNumber::value_as_bits(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(value).arrow())
            };
            if is_uninitialized_heap_number_heap_object(box_.base) {
                UninitializedHeapNumber::set_value_as_bits(
                    cast::<
                        TaggedHeapNumberUnion,
                        Tagged<UninitializedHeapNumber>,
                        UninitializedHeapNumber,
                        Union<HeapNumber, UninitializedHeapNumber>,
                    >(box_)
                    .arrow(),
                    bits,
                );
                let isolate = Isolate::Current();
                HeapObject::set_map_safe_transition_no_write_barrier(
                    box_.base.arrow(),
                    isolate,
                    <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).heap_number_map()),
                );
            } else {
                HeapNumber::set_value_as_bits(
                    cast::<
                        TaggedHeapNumberUnion,
                        Tagged<HeapNumber>,
                        HeapNumber,
                        Union<HeapNumber, UninitializedHeapNumber>,
                    >(box_)
                    .arrow(),
                    bits,
                );
            }
        } else {
            Self::fast_property_at_put(this, index, value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    /// Access to in object properties.
    #[inline]
    pub unsafe fn get_in_object_property_offset(this: *mut Self, index: i32) -> i32 {
        Map::get_in_object_property_offset(HeapObject::map(&raw const (*this).base.base).arrow(), index)
    }

    #[inline]
    pub unsafe fn in_object_property_at_offset(this: *mut Self, offset: i32) -> TaggedObject {
        <TaggedField<Object>>::load_2::<TaggedObject>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            offset,
        )
    }

    #[inline]
    pub unsafe fn in_object_property_put_at_index(
        this: *mut Self,
        index: i32,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) -> TaggedObject {
        // Adjust for the number of properties stored in the object.
        Self::in_object_property_put_at_offset(this, Self::get_in_object_property_offset(this, index), value, mode)
    }

    #[inline]
    pub unsafe fn in_object_property_put_at_offset(
        this: *mut Self,
        offset: i32,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) -> TaggedObject {
        <TaggedField<Object>>::store_i32::<TaggedObject>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            offset,
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base, offset),
            value,
            mode,
        );
        value
    }

    /// Initializes the body starting at |start_offset|. It is responsibility of
    /// the caller to initialize object header. Fill the pre-allocated fields with
    /// undefined_value and the rest with filler_map.
    /// Note: this call does not update write barrier, the caller is responsible
    /// to ensure that |filler_map| can be collected without WB here.
    #[inline]
    pub unsafe fn initialize_body(
        this: *mut Self,
        map: Tagged<Map>,
        start_offset: i32,
        is_slack_tracking_in_progress: bool,
        new_js_object_type: NewJSObjectType,
    ) {
        let size = Map::instance_size(map.arrow()) as u32;
        let mut current_offset = start_offset as u32;
        let undefined_filler = crate::static_roots::UndefinedValue;
        let filler_map = crate::static_roots::OnePointerFillerMap;
        // Fills memory at current offset and moves forward the offset.
        let fill_memory_tagged_until =
            InitializeBodyClosure { this_: this, current_offset: &raw mut current_offset, size };
        if !matches!(new_js_object_type, NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper)
            && Self::may_have_embedder_fields_with_map(map)
        {
            let embedder_field_start = Self::get_embedder_fields_start_offset_with_map(map) as u32;
            // Fill start with references to the undefined value object.
            InitializeBodyClosure::call(&raw const fill_memory_tagged_until, embedder_field_start, undefined_filler);
            // Initialize embedder data slots.
            let mut i: i32 = 0;
            while i < Self::get_embedder_field_count_with_map(map) {
                // TODO(v8): consider initializing embedded data slots with Smi::zero().
                EmbedderDataSlot::initialize(
                    &mut EmbedderDataSlot::with_object(<Tagged<Self>>::from_ptr(this), i),
                    TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base),
                );
                current_offset = current_offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE as u32);
                i += 1;
            }
        }
        if is_slack_tracking_in_progress {
            let end_of_pre_allocated_offset =
                size.wrapping_sub(Map::unused_property_fields(map.arrow()).wrapping_mul(TAGGED_SIZE) as u32);
            // Fill pre allocated slots with references to the undefined value object.
            InitializeBodyClosure::call(
                &raw const fill_memory_tagged_until,
                end_of_pre_allocated_offset,
                undefined_filler,
            );
            // Fill the remainder with one word filler objects (ie just a map word)
            InitializeBodyClosure::call(&raw const fill_memory_tagged_until, size, filler_map);
        } else {
            InitializeBodyClosure::call(&raw const fill_memory_tagged_until, size, undefined_filler);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeBodyClosure {
    pub this_: *mut JSObject,
    pub current_offset: *mut u32,
    pub size: u32,
}

impl InitializeBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, end_offset: u32, filler: u32) {
        // TODO(442989225): This loop should ideally be just a memset_tagged().
        // Unfortunately, this currently results in performance regressions.
        while *(*this).current_offset < end_offset {
            relaxed_store_i32(
                HeapObject::ptr(&raw const (*(*this).this_).base.base)
                    .wrapping_add(*(*this).current_offset as usize)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32,
                filler as i32,
            );
            *(*this).current_offset = (*(*this).current_offset).wrapping_add(TAGGED_SIZE as u32);
        }
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn define_own_property_ignore_attributes_object_direct_handle(
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
        handling: AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeDirectHandle<Object> {
        maybe_return_null!(Self::define_own_property_ignore_attributes_object(
            it,
            value,
            attributes,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            handling,
            semantics,
            StoreOrigin::Named,
            MaybeDirectHandle::<Object>::new()
        ));
        MaybeDirectHandle::from_direct_handle(value)
    }

    #[inline]
    pub unsafe fn define_own_property_ignore_attributes_object_handle(
        it: *mut LookupIterator,
        value: Handle<Object>,
        attributes: PropertyAttributes,
        handling: AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeHandle<Object> {
        if Self::define_own_property_ignore_attributes_object(
            it,
            DirectHandle::<Object>::from_handle(value),
            attributes,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            handling,
            semantics,
            StoreOrigin::Named,
            MaybeDirectHandle::<Object>::new(),
        )
        .is_empty()
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<Object>(value)
    }

    #[inline]
    pub unsafe fn define_own_property_ignore_attributes_string(
        it: *mut LookupIterator,
        value: DirectHandle<String>,
        attributes: PropertyAttributes,
        handling: AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeDirectHandle<Object> {
        maybe_return_null!(Self::define_own_property_ignore_attributes_object(
            it,
            DirectHandle::<Object>::from_direct_handle(value),
            attributes,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            handling,
            semantics,
            StoreOrigin::Named,
            MaybeDirectHandle::<Object>::new()
        ));
        MaybeDirectHandle::from_direct_handle_string(value)
    }
}

impl JSExternalObject {
    #[inline]
    pub unsafe fn value(this: *const Self, isolate: IsolateForSandbox, tag_range: TagRange) -> *mut rt::c_void {
        // Accessors take a runtime tag / tag_range (callers pick it dynamically
        // based on v8::External tag values); ExternalPointerMember's template
        // member variants require compile-time tags, so route through the
        // field_address-based free functions instead.
        let result = read_external_pointer_field_with_tag_range(
            ExternalPointerMember::storage_address(&raw const (*this).value),
            isolate,
            tag_range,
        );
        result as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn init_value(
        this: *mut Self,
        isolate: IsolateForSandbox,
        tag: ExternalPointerTag,
        initial_value: *mut rt::c_void,
    ) {
        init_external_pointer_field_external_pointer_tag(
            this as usize,
            ExternalPointerMember::storage_address(&raw const (*this).value),
            isolate,
            tag,
            initial_value as usize,
        );
    }
}

impl JSStringIterator {
    #[inline]
    pub unsafe fn set_string(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).string, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).index,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn set_sync_iterator(this: *mut Self, value: Tagged<JSReceiver>, mode: WriteBarrierMode) {
        <TaggedMember<JSReceiver>>::store(&raw mut (*this).sync_iterator, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).next, &raw mut (*this).base.base.base, value, mode);
    }
}

impl JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn value(this: *const Self) -> TaggedUnion<UnionHeapNumberBigInt, TaggedObject> {
        (*this).value.load_3()
    }

    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        value: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionHeapNumberBigInt>>::store_heap_object_ptr_2(
            &raw mut (*this).value,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSDate {
    #[inline]
    pub unsafe fn value(this: *const Self) -> f64 { UnalignedDoubleMember::value(&raw const (*this).value) }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, v: f64) { UnalignedDoubleMember::set_value(&raw mut (*this).value, v); }

    #[inline]
    pub unsafe fn set_year(this: *mut Self, value: TaggedNumber, mode: WriteBarrierMode) {
        TaggedMemberNumber::store_heap_object_ptr_2(
            &raw mut (*this).year,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn year(this: *const Self) -> TaggedNumber { (*this).year.load_3() }

    #[inline]
    pub unsafe fn month(this: *const Self) -> TaggedNumber { (*this).month.load_3() }

    #[inline]
    pub unsafe fn set_month(this: *mut Self, value: TaggedNumber, mode: WriteBarrierMode) {
        TaggedMemberNumber::store_heap_object_ptr_2(
            &raw mut (*this).month,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> TaggedNumber { (*this).day.load_3() }

    #[inline]
    pub unsafe fn set_day(this: *mut Self, value: TaggedNumber, mode: WriteBarrierMode) {
        TaggedMemberNumber::store_heap_object_ptr_2(&raw mut (*this).day, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_weekday(this: *mut Self, value: TaggedNumber, mode: WriteBarrierMode) {
        TaggedMemberNumber::store_heap_object_ptr_2(
            &raw mut (*this).weekday,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn weekday(this: *const Self) -> TaggedNumber { (*this).weekday.load_3() }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> TaggedNumber { (*this).hour.load_3() }

    #[inline]
    pub unsafe fn set_hour(this: *mut Self, value: TaggedNumber, mode: WriteBarrierMode) {
        TaggedMemberNumber::store_heap_object_ptr_2(
            &raw mut (*this).hour,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn min(this: *const Self) -> TaggedNumber { (*this).min.load_3() }

    #[inline]
    pub unsafe fn set_min(this: *mut Self, value: TaggedNumber, mode: WriteBarrierMode) {
        TaggedMemberNumber::store_heap_object_ptr_2(&raw mut (*this).min, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn sec(this: *const Self) -> TaggedNumber { (*this).sec.load_3() }

    #[inline]
    pub unsafe fn set_sec(this: *mut Self, value: TaggedNumber, mode: WriteBarrierMode) {
        TaggedMemberNumber::store_heap_object_ptr_2(&raw mut (*this).sec, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn cache_stamp(this: *const Self) -> TaggedNumber { (*this).cache_stamp.load_3() }

    #[inline]
    pub unsafe fn set_cache_stamp(this: *mut Self, value: TaggedNumber, mode: WriteBarrierMode) {
        TaggedMemberNumber::store_heap_object_ptr_2(
            &raw mut (*this).cache_stamp,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSMessageObject {
    #[inline]
    pub unsafe fn did_ensure_source_positions_available(this: *const Self) -> bool {
        Self::shared_info(this).base.eq(Smi::zero().base)
    }

    /// Initializes the source positions in the object if possible. Does nothing if
    /// called more than once. If called when stack space is exhausted, then the
    /// source positions will be not be set and calling it again when there is more
    /// stack space will not have any effect.
    #[inline]
    pub unsafe fn ensure_source_positions_available(isolate: *mut Isolate, message: DirectHandle<Self>) {
        if !Self::did_ensure_source_positions_available(message.arrow().arrow().arrow()) {
            Self::initialize_source_positions(isolate, message);
        }
    }

    /// Gets the start and end positions for the message.
    /// ensure_source_positions_available must have been called before calling these.
    #[inline]
    pub unsafe fn get_start_position(this: *const Self) -> i32 {
        // TODO(cbruni): make this DCHECK stricter (>= 0).
        Self::start_position(this)
    }

    #[inline]
    pub unsafe fn get_end_position(this: *const Self) -> i32 {
        // TODO(cbruni): make this DCHECK stricter (>= 0).
        Self::end_position(this)
    }

    /// [type]: the type of error message.
    #[inline]
    pub unsafe fn type_(this: *const Self) -> MessageTemplate { message_template_from_int(Self::raw_type(this)) }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: MessageTemplate) { Self::set_raw_type(this, value as i32); }

    /// [shared]: optional SharedFunctionInfo that can be used to reconstruct the
    /// source position if not available when the message was generated.
    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> TaggedObject { (*this).shared_info.load_3().base }

    #[inline]
    pub unsafe fn set_shared_info(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        TaggedMemberSmiSharedFunctionInfo::store_heap_object_ptr_2(
            &raw mut (*this).shared_info,
            &raw mut (*this).base.base.base,
            cast::<TaggedObject, TaggedSmiUnionSharedFunctionInfo, Union<Smi, SharedFunctionInfo>, Object>(value),
            mode,
        );
    }

    /// [bytecode_offset]: optional offset using along with |shared| to generation
    /// source positions.
    #[inline]
    pub unsafe fn bytecode_offset(this: *const Self) -> TaggedSmi { (*this).bytecode_offset.load_smi() }

    #[inline]
    pub unsafe fn set_bytecode_offset(this: *mut Self, value: TaggedSmi) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).bytecode_offset,
            &raw mut (*this).base.base.base,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [start_position]: the start position in the script for the error message.
    #[inline]
    pub unsafe fn start_position(this: *const Self) -> i32 { (*this).start_position.load_smi().value() }

    #[inline]
    pub unsafe fn set_start_position(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).start_position,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [end_position]: the end position in the script for the error message.
    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position.load_smi().value() }

    #[inline]
    pub unsafe fn set_end_position(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).end_position,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn error_level(this: *const Self) -> i32 { (*this).error_level.load_smi().value() }

    #[inline]
    pub unsafe fn set_error_level(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).error_level,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).message_type.load_smi().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).message_type,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn argument(this: *const Self) -> TaggedObject { (*this).argument.load_object() }

    #[inline]
    pub unsafe fn set_argument(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).argument, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> Tagged<Script> { (*this).script.load() }

    #[inline]
    pub unsafe fn set_script(this: *mut Self, value: Tagged<Script>, mode: WriteBarrierMode) {
        <TaggedMember<Script>>::store(&raw mut (*this).script, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn stack_trace(this: *const Self) -> TaggedStackTraceInfo { (*this).stack_trace.load_2() }

    #[inline]
    pub unsafe fn set_stack_trace(this: *mut Self, value: TaggedStackTraceInfo, mode: WriteBarrierMode) {
        TaggedMemberStackTraceInfo::store_heap_object_ptr(
            &raw mut (*this).stack_trace,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn get_elements_kind(this: *const Self) -> ElementsKind {
        let kind = Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow());
        kind
    }

    #[inline]
    pub unsafe fn get_elements_accessor(this: *const Self) -> *mut ElementsAccessor {
        ElementsAccessor::for_kind(Self::get_elements_kind(this))
    }

    /// Returns true if an object has elements of PACKED_ELEMENTS or
    /// HOLEY_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn has_object_elements(this: *const Self) -> bool {
        is_object_elements_kind(Self::get_elements_kind(this))
    }

    /// Returns true if an object has elements of PACKED_SMI_ELEMENTS or
    /// HOLEY_SMI_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn has_smi_elements(this: *const Self) -> bool { is_smi_elements_kind(Self::get_elements_kind(this)) }

    /// Returns true if an object has elements of PACKED_SMI_ELEMENTS,
    /// HOLEY_SMI_ELEMENTS, PACKED_ELEMENTS, or HOLEY_ELEMENTS.
    #[inline]
    pub unsafe fn has_smi_or_object_elements(this: *const Self) -> bool {
        is_smi_or_object_elements_kind(Self::get_elements_kind(this))
    }

    /// Returns true if an object has elements of PACKED_DOUBLE_ELEMENTS or
    /// HOLEY_DOUBLE_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn has_double_elements(this: *const Self) -> bool {
        is_double_elements_kind(Self::get_elements_kind(this))
    }

    /// Returns true if an object has elements of HOLEY_SMI_ELEMENTS,
    /// HOLEY_DOUBLE_ELEMENTS, or HOLEY_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn has_holey_elements(this: *const Self) -> bool {
        is_holey_elements_kind(Self::get_elements_kind(this))
    }

    /// Returns true if an object has any of the "fast" elements kinds.
    #[inline]
    pub unsafe fn has_fast_elements(this: *const Self) -> bool { is_fast_elements_kind(Self::get_elements_kind(this)) }

    #[inline]
    pub unsafe fn has_dictionary_elements(this: *const Self) -> bool {
        is_dictionary_elements_kind(Self::get_elements_kind(this))
    }

    /// Returns true if an object has elements of PACKED_ELEMENTS
    #[inline]
    pub unsafe fn has_packed_elements(this: *const Self) -> bool {
        matches!(Self::get_elements_kind(this), ElementsKind::PACKED_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_slow_arguments_elements(this: *const Self) -> bool {
        is_slow_arguments_elements_kind(Self::get_elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_sloppy_arguments_elements(this: *const Self) -> bool {
        is_sloppy_arguments_elements_kind(Self::get_elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_string_wrapper_elements(this: *const Self) -> bool {
        is_string_wrapper_elements_kind(Self::get_elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_fast_string_wrapper_elements(this: *const Self) -> bool {
        matches!(Self::get_elements_kind(this), ElementsKind::FAST_STRING_WRAPPER_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_slow_string_wrapper_elements(this: *const Self) -> bool {
        matches!(Self::get_elements_kind(this), ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_typed_array_or_rab_gsab_typed_array_elements(this: *const Self) -> bool {
        Map::has_typed_array_or_rab_gsab_typed_array_elements(HeapObject::map(&raw const (*this).base.base).arrow())
    }

    #[inline]
    pub unsafe fn has_fixed_bigint64_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::BIGINT64_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_big_uint64_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::BIGUINT64_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_float16_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::FLOAT16_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_float32_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::FLOAT32_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_float64_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::FLOAT64_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_int16_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::INT16_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_int32_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::INT32_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_int8_elements(this: *const Self) -> bool {
        matches!(Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()), ElementsKind::INT8_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_uint16_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::UINT16_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_uint32_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::UINT32_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_uint8_clamped_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::UINT8_CLAMPED_ELEMENTS
        )
    }

    #[inline]
    pub unsafe fn has_fixed_uint8_elements(this: *const Self) -> bool {
        matches!(
            Map::elements_kind(HeapObject::map(&raw const (*this).base.base).arrow()),
            ElementsKind::UINT8_ELEMENTS
        )
    }

    /// Lookup interceptors are used for handling properties controlled by host
    /// objects.
    #[inline]
    pub unsafe fn has_named_interceptor(this: *const Self) -> bool {
        Map::has_named_interceptor(HeapObject::map(&raw const (*this).base.base).arrow())
    }

    #[inline]
    pub unsafe fn has_indexed_interceptor(this: *const Self) -> bool {
        Map::has_indexed_interceptor(HeapObject::map(&raw const (*this).base.base).arrow())
    }
}

impl JSGlobalObject {
    #[inline]
    pub unsafe fn global_proxy(this: *const Self) -> Tagged<JSGlobalProxy> { (*this).global_proxy.load() }

    #[inline]
    pub unsafe fn set_global_proxy(this: *mut Self, value: Tagged<JSGlobalProxy>, mode: WriteBarrierMode) {
        <TaggedMember<JSGlobalProxy>>::store(
            &raw mut (*this).global_proxy,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn global_proxy_for_api(this: *const Self) -> Tagged<JSGlobalProxy> {
        (*this).global_proxy_for_api.load()
    }

    #[inline]
    pub unsafe fn set_global_proxy_for_api(this: *mut Self, value: Tagged<JSGlobalProxy>, mode: WriteBarrierMode) {
        <TaggedMember<JSGlobalProxy>>::store(
            &raw mut (*this).global_proxy_for_api,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn global_dictionary(this: *const Self, p1: AcquireLoadTag) -> Tagged<GlobalDictionary> {
        cast::<
            TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
            Tagged<GlobalDictionary>,
            GlobalDictionary,
            UnionSwissNameDictionary,
        >(<TaggedMember<UnionSwissNameDictionary>>::acquire_load::<
            TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
        >(&raw const (*this).base.base.base.base.properties_or_hash))
    }

    #[inline]
    pub unsafe fn set_global_dictionary(
        this: *mut Self,
        value: Tagged<GlobalDictionary>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionSwissNameDictionary>>::release_store::<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
            &raw mut (*this).base.base.base.base.properties_or_hash,
            &raw mut (*this).base.base.base.base.base,
            TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged::<FixedArrayBase>(cast::<
                Tagged<GlobalDictionary>,
                Tagged<FixedArrayBase>,
                FixedArrayBase,
                GlobalDictionary,
            >(value)),
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_global_proxy(this: *const Self) -> TaggedHeapObject {
        cast::<Tagged<JSGlobalProxy>, TaggedHeapObject, HeapObject, JSGlobalProxy>((*this).global_proxy.load())
    }
}

impl JSObject {
    /// Gets slow elements.
    #[inline]
    pub unsafe fn element_dictionary(this: *const Self) -> Tagged<NumberDictionary> {
        cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(Self::elements(this))
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn initialize_properties(this: *mut Self, isolate: *mut Isolate) {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        if Map::is_dictionary_map(HeapObject::map(this as *const HeapObject).arrow()) {
            <TaggedMember<UnionSwissNameDictionary>>::store_no_write_barrier::<
                TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
            >(
                &raw mut (*this).properties_or_hash,
                TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged_read_only::<NameDictionary>(
                    roots.empty_property_dictionary(),
                ),
            );
        } else {
            <TaggedMember<UnionSwissNameDictionary>>::store_no_write_barrier::<
                TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
            >(
                &raw mut (*this).properties_or_hash,
                TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged_read_only::<FixedArray>(
                    roots.empty_fixed_array(),
                ),
            );
        }
    }

    /// Returns true if there is no slow (ie, dictionary) backing store.
    #[inline]
    pub unsafe fn has_fast_properties(this: *const Self) -> bool {
        Self::raw_properties_or_hash_with_tag(this, RELAXED_LOAD);
        !Map::is_dictionary_map(HeapObject::map(this as *const HeapObject).arrow())
    }

    /// Gets slow properties for non-global objects (if
    /// v8_enable_swiss_name_dictionary is not set).
    #[inline]
    pub unsafe fn property_dictionary(this: *const Self) -> Tagged<NameDictionary> {
        let prop = Self::raw_properties_or_hash(this);
        if HeapObject::is_smi::<UnionSwissNameDictionary>(prop) {
            return <Tagged<NameDictionary>>::from_tagged_read_only(get_read_only_roots().empty_property_dictionary());
        }
        cast::<
            TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
            Tagged<NameDictionary>,
            NameDictionary,
            UnionSwissNameDictionary,
        >(prop)
    }

    /// Returns the properties array backing store if it
    /// exists. Otherwise, returns an empty_property_array when there's a
    /// Smi (hash code) or an empty_fixed_array for a fast properties
    /// map.
    #[inline]
    pub unsafe fn property_array(this: *const Self) -> Tagged<PropertyArray> {
        let prop = Self::raw_properties_or_hash(this);
        if HeapObject::is_smi::<UnionSwissNameDictionary>(prop)
            || prop.base.base.eq(get_read_only_roots().empty_fixed_array().base.base.base)
        {
            return <Tagged<PropertyArray>>::from_tagged_read_only(get_read_only_roots().empty_property_array());
        }
        cast::<
            TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
            Tagged<PropertyArray>,
            PropertyArray,
            UnionSwissNameDictionary,
        >(prop)
    }
}

impl JSObject {
    /// Requires: has_fast_elements().
    #[inline]
    pub unsafe fn ensure_writable_fast_elements(isolate: *mut Isolate, object: DirectHandle<Self>) {
        let raw_elems = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(Self::elements(
            object.arrow().arrow().arrow(),
        ));
        if HeapObject::map(raw_elems.arrow() as *const HeapObject).base.base.eq(ReadOnlyRoots::from_isolate(isolate)
            .fixed_cow_array_map()
            .base
            .base
            .base)
        {
            Self::make_elements_writable(isolate, object);
        }
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn get_creation_context(this: *const Self) -> optional<Tagged<NativeContext>> {
        let meta_map = HeapObject::map(HeapObject::map(this as *const HeapObject).arrow() as *const HeapObject);
        if !is_meta_map(meta_map) {
            return optional::from_v(Self::get_creation_context_slow(HeapObject::map(this as *const HeapObject)));
        }
        let maybe_native_context = Map::native_context_or_null(meta_map.arrow());
        if is_null_object(maybe_native_context) {
            return optional::new();
        }
        optional::from_v(cast::<TaggedObject, Tagged<NativeContext>, NativeContext, Object>(maybe_native_context))
    }

    #[inline]
    pub unsafe fn get_creation_context_with_isolate(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> MaybeDirectHandle<NativeContext> {
        let mut maybe_context = Self::get_creation_context(this);
        if !maybe_context.base.base.base.base.base.has_value() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
            *optional::<Tagged<NativeContext>>::value_mut(&raw mut maybe_context),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn has_property_isolate(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        Self::has_property_or_element(isolate, object, {
            rt::local!(v = PropertyKey::construct_direct_handle(isolate, name));
            *v
        })
    }

    #[inline]
    pub unsafe fn has_element(isolate: *mut Isolate, object: DirectHandle<Self>, index: u32) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                index as usize,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        Self::has_property(it)
    }

    #[inline]
    pub unsafe fn has_property_or_element(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: PropertyKey,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                key,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        Self::has_property(it)
    }

    #[inline]
    pub unsafe fn has_own_property(isolate: *mut Isolate, object: DirectHandle<Self>, index: usize) -> Maybe<bool> {
        if is_js_object_heap_object(object.deref().base) {
            // Shortcut.
            rt::local!(
                it = LookupIterator::construct_with_index_and_lookup_start_object(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                    index,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                    LookupIteratorConfiguration::OWN
                )
            );
            return Self::has_property(it);
        }
        let attributes = Self::get_own_property_attributes_usize(isolate, object, index);
        maybe_return!(attributes, nothing_bool());
        just_move::<bool>(Maybe::<u32>::from_just(&raw const attributes) != ABSENT)
    }

    #[inline]
    pub unsafe fn get_property_attributes_isolate(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<u32> {
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                *key,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        Self::get_property_attributes(it)
    }

    #[inline]
    pub unsafe fn get_own_property_attributes(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<u32> {
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                *key,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::get_property_attributes(it)
    }

    #[inline]
    pub unsafe fn get_own_property_attributes_usize(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        index: usize,
    ) -> Maybe<u32> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                index,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::get_property_attributes(it)
    }
}

impl JSGlobalObject {
    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> Tagged<NativeContext> {
        *optional::<Tagged<NativeContext>>::deref_mut_3(&mut JSReceiver::get_creation_context(
            &raw const (*this).base.base.base.base,
        ))
    }

    #[inline]
    pub unsafe fn is_detached(this: *mut Self) -> bool {
        JSGlobalProxy::is_detached_from(Self::global_proxy(this).arrow(), <Tagged<Self>>::from_ptr(this))
    }
}

impl JSGlobalProxy {
    #[inline]
    pub unsafe fn is_detached_from(this: *const Self, global: Tagged<JSGlobalObject>) -> bool {
        Map::prototype(HeapObject::map(&raw const (*this).base.base.base.base.base).arrow())
            .base
            .base
            .ne(global.base.base)
    }

    #[inline]
    pub unsafe fn is_detached(this: *const Self) -> bool {
        // Currently we expect a non-detached global proxy to have a non-null
        // hidden prototype.
        let is_detached =
            is_null(Map::prototype(HeapObject::map(&raw const (*this).base.base.base.base.base).arrow()).base);
        is_detached
    }

    #[inline]
    pub unsafe fn size_with_embedder_fields(embedder_field_count: i32) -> i32 {
        Self::HEADER_SIZE.wrapping_add(embedder_field_count.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE))
    }
}

impl JSIteratorResult {
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedField<Object, 12>>::store_object::<12>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base.base, Self::VALUE_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> TaggedObject {
        let value = <TaggedField<Object, 12>>::load::<TaggedObject, 12>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        );
        value
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> TaggedObject {
        let value = <TaggedField<Object, 16>>::load::<TaggedObject, 16>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        );
        value
    }

    #[inline]
    pub unsafe fn set_done(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedField<Object, 16>>::store_object::<16>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base.base, Self::DONE_OFFSET as i32),
            value,
            mode,
        );
    }
}

impl JSUint8ArraySetFromResult {
    #[inline]
    pub unsafe fn set_read(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedField<Object, 12>>::store_object::<12>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base.base, Self::READ_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_written(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedField<Object, 16>>::store_object::<16>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base.base, Self::WRITTEN_OFFSET as i32),
            value,
            mode,
        );
    }
}

/// If the fast-case backing storage takes up much more memory than a dictionary
/// backing storage would, the object should have slow elements.
/// static
#[inline]
pub unsafe fn should_convert_to_slow_elements(used_elements: u32, new_capacity: u32) -> bool {
    let size_threshold = NumberDictionary::PREFER_FAST_ELEMENTS_SIZE_FACTOR
        .wrapping_mul(HashTableBase::compute_capacity(used_elements))
        .wrapping_mul(HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE as u32);
    size_threshold <= new_capacity
}

#[inline]
pub unsafe fn should_convert_to_slow_elements_js_object(
    object: Tagged<JSObject>,
    capacity: u32,
    index: u32,
    new_capacity: *mut u32,
) -> bool {
    const { assert!(JSObject::MAX_UNCHECKED_OLD_FAST_ELEMENTS_LENGTH <= JSObject::MAX_UNCHECKED_FAST_ELEMENTS_LENGTH) };
    if index < capacity {
        *new_capacity = capacity;
        return false;
    }
    if index.wrapping_sub(capacity) >= JSObject::MAX_GAP {
        return true;
    }
    *new_capacity = JSObject::new_elements_capacity(index.wrapping_add(1));
    if *new_capacity <= JSObject::MAX_UNCHECKED_OLD_FAST_ELEMENTS_LENGTH as u32
        || (*new_capacity <= JSObject::MAX_UNCHECKED_FAST_ELEMENTS_LENGTH as u32
            && HeapLayout::in_young_generation_heap_object(object.base))
    {
        return false;
    }
    should_convert_to_slow_elements(JSObject::get_fast_elements_usage(object.arrow()), *new_capacity)
}

impl JSReceiver {
    pub unsafe fn has_property(it: *mut LookupIterator) -> Maybe<bool> {
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIteratorState::TRANSITION | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::JSPROXY => {
                        return JSProxy::has_property(
                            LookupIterator::isolate(it),
                            LookupIterator::get_holder::<JSProxy>(it),
                            LookupIterator::get_name(it),
                        );
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::INTERCEPTOR => {
                        let result = JSObject::get_property_attributes_with_interceptor(it);
                        if result.is_nothing() {
                            return nothing_bool();
                        }
                        if Maybe::<u32>::from_just(&raw const result) != ABSENT {
                            return just_move::<bool>(true);
                        }
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if LookupIterator::has_access(it) {
                            break 'next;
                        }
                        let result = JSObject::get_property_attributes_with_failed_access_check(it);
                        if result.is_nothing() {
                            return nothing_bool();
                        }
                        return just_move::<bool>(Maybe::<u32>::from_just(&raw const result) != ABSENT);
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        // TypedArray out-of-bounds access.
                        return just_move::<bool>(false);
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            let holder = LookupIterator::get_holder::<JSDeferredModuleNamespace>(it);
                            JSDeferredModuleNamespace::evaluate_module_sync(LookupIterator::isolate(it), holder);
                            let isolate = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate) {
                                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                            }
                        }
                        JSModuleNamespace::maybe_count_missing_default_with_star_export(it);
                    }
                    LookupIteratorState::ACCESSOR | LookupIteratorState::DATA => return just_move::<bool>(true),
                    LookupIteratorState::NOT_FOUND => return just_move::<bool>(false),
                }
            }
            LookupIterator::next(it);
        }
    }

    pub unsafe fn has_own_property_name(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        if is_js_module_namespace_heap_object(object.deref().base) {
            let mut desc = PropertyDescriptor::new();
            return Self::get_own_property_descriptor_isolate(
                isolate,
                object,
                DirectHandle::<Object>::from_direct_handle_name(name),
                &raw mut desc,
            );
        }
        if is_js_object_heap_object(object.deref().base) {
            // Shortcut.
            rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                    *key,
                    LookupIteratorConfiguration::OWN
                )
            );
            return Self::has_property(it);
        }
        let attributes = Self::get_own_property_attributes(isolate, object, name);
        maybe_return!(attributes, nothing_bool());
        just_move::<bool>(Maybe::<u32>::from_just(&raw const attributes) != ABSENT)
    }

    pub unsafe fn get_data_property(
        it: *mut LookupIterator,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> Handle<Object> {
        loop {
            'next: {
                let on = LookupIterator::state(it);
                match on {
                    LookupIteratorState::INTERCEPTOR
                    | LookupIteratorState::TRANSITION
                    | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::ACCESS_CHECK | LookupIteratorState::JSPROXY => {
                        if on == LookupIteratorState::ACCESS_CHECK {
                            // Support calling this method without an active context, but refuse
                            // access to access-checked objects in that case.
                            if !Isolate::context(LookupIterator::isolate(it)).base.is_null()
                                && LookupIterator::has_access(it)
                            {
                                break 'next;
                            }
                        }
                        LookupIterator::not_found(it);
                        return Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(LookupIterator::isolate(it)) as *mut FactoryBase<Factory>,
                        ));
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::ACCESSOR => {
                        let accessors = LookupIterator::get_accessors(it);
                        // Special handling for AccessorInfo, which behaves like a data
                        // property. Skip it when interrupt-handler side effects are disallowed
                        // (during non-kAnyEffect interrupts, where optimized code assumes no
                        // heap writes): even HasNoSideEffect getters (JS-observable
                        // side-effect free) can mutate V8-internal object/map state — such as
                        // lazy function_prototype_getter, replace_on_access reconfiguring the
                        // holder, or error construction migrating slow Error prototypes when a
                        // getter throws (e.g. TDZ module_namespace_entry_getter).
                        if *StrongAlias::<AllowAllocationTag, bool>::to_bool(&raw const allow_allocation)
                            && AllowSideEffectsInInterruptHandler::is_allowed(LookupIterator::isolate(it))
                            && is_accessor_info(accessors.deref_object())
                        {
                            let info = cast::<DirectHandle<Object>, DirectHandle<AccessorInfo>, AccessorInfo, Object>(
                                accessors,
                            );
                            if matches!(
                                AccessorInfo::getter_side_effect_type(info.arrow().arrow().arrow()),
                                SideEffectType::HasNoSideEffect
                            ) {
                                rt::object!(
                                    try_catch =
                                        TryCatch::construct(LookupIterator::isolate(it) as *mut v8_isolate::Isolate)
                                );
                                TryCatch::set_verbose(try_catch, false);
                                TryCatch::set_capture_message(try_catch, false);
                                let mut result = Handle::<Object>::new();
                                if Object::get_property_with_accessor_with_info(it, info)
                                    .to_handle_2::<Object>(&raw mut result)
                                {
                                    return result;
                                }
                            }
                        }
                        LookupIterator::not_found(it);
                        return Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(LookupIterator::isolate(it)) as *mut FactoryBase<Factory>,
                        ));
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(LookupIterator::isolate(it)) as *mut FactoryBase<Factory>,
                        ));
                    }
                    LookupIteratorState::DATA => return LookupIterator::get_data_value(it, allow_allocation),
                    LookupIteratorState::NOT_FOUND => {
                        return Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(LookupIterator::isolate(it)) as *mut FactoryBase<Factory>,
                        ));
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        let ns = LookupIterator::get_holder::<JSModuleNamespace>(it);
                        if is_js_deferred_module_namespace_heap_object(ns.deref().base)
                            && JSDeferredModuleNamespace::triggers_evaluation(it)
                        {
                            LookupIterator::not_found(it);
                            return Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                                Isolate::factory(LookupIterator::isolate(it)) as *mut FactoryBase<Factory>,
                            ));
                        }
                    }
                }
            }
            LookupIterator::next(it);
        }
    }

    /// Like get_data_property, but returns an empty handle (without throwing) if
    /// the lookup doesn't end at a data property, or if completing it would
    /// require calling an interceptor, a proxy trap or any getter other than a
    /// side-effect free AccessorInfo getter.
    pub unsafe fn try_get_data_property(it: *mut LookupIterator) -> MaybeHandle<Object> {
        let isolate = LookupIterator::isolate(it);
        let allow_side_effects = AllowSideEffectsInInterruptHandler::is_allowed(isolate);
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIteratorState::TRANSITION | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if LookupIterator::has_access(it) {
                            break 'next;
                        }
                        return MaybeHandle::new();
                    }
                    LookupIteratorState::INTERCEPTOR | LookupIteratorState::JSPROXY => {
                        return MaybeHandle::<Object>::new();
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            return MaybeHandle::new();
                        }
                    }
                    LookupIteratorState::ACCESSOR => {
                        if !allow_side_effects {
                            return MaybeHandle::new();
                        }
                        // Only AccessorInfos can behave like data properties. Getters of
                        // AccessorPairs are never called, not even API functions declared
                        // side-effect free, as script can install them on arbitrary objects.
                        let accessors = LookupIterator::get_accessors(it);
                        if !is_accessor_info(accessors.deref_object()) {
                            return MaybeHandle::new();
                        }
                        let info =
                            cast::<DirectHandle<Object>, DirectHandle<AccessorInfo>, AccessorInfo, Object>(accessors);
                        if !matches!(
                            AccessorInfo::getter_side_effect_type(info.arrow().arrow().arrow()),
                            SideEffectType::HasNoSideEffect
                        ) {
                            return MaybeHandle::new();
                        }
                        rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
                        TryCatch::set_verbose(try_catch, false);
                        TryCatch::set_capture_message(try_catch, false);
                        let mut result = Handle::<Object>::new();
                        if !Object::get_property_with_accessor_with_info(it, info)
                            .to_handle_2::<Object>(&raw mut result)
                        {
                            return MaybeHandle::new();
                        }
                        return MaybeHandle::from_handle::<Object>(result);
                    }
                    LookupIteratorState::DATA => {
                        if !allow_side_effects {
                            let value = LookupIterator::get_data_value(
                                it,
                                StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                            );
                            if is_shared_function_info(value.deref_object()) {
                                return MaybeHandle::new();
                            }
                            return MaybeHandle::from_handle::<Object>(value);
                        }
                        // Unlike get_data_value(), this also instantiates lazy closures.
                        return Object::get_property(it, false);
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND | LookupIteratorState::NOT_FOUND => {
                        return MaybeHandle::<Object>::new();
                    }
                }
            }
            LookupIterator::next(it);
        }
    }

    pub unsafe fn has_in_prototype_chain(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        proto: DirectHandle<Object>,
    ) -> Maybe<bool> {
        rt::local!(
            iter =
                PrototypeIterator::construct(isolate, object, WhereToStart::StartAtReceiver, WhereToEnd::END_AT_NULL)
        );
        loop {
            if !PrototypeIterator::advance_following_proxies(iter) {
                return nothing_bool();
            }
            if PrototypeIterator::is_at_end(iter) {
                return just_move::<bool>(false);
            }
            if PrototypeIterator::get_current_with_iterator::<Union<Self, Null>>(iter)
                .is_identical_to_direct_handle::<Object>(proto)
            {
                return just_move::<bool>(true);
            }
        }
    }
}

pub unsafe fn check_is_extensible_with_private(
    it: *mut LookupIterator,
    should_throw: Maybe<ShouldThrow>,
) -> Maybe<bool> {
    let receiver = LookupIterator::get_store_target::<JSReceiver>(it);
    let isolate = LookupIterator::isolate(it);
    let disallowed_message: MessageTemplate =
        if Name::is_private_brand(LookupIterator::get_name(it).arrow().arrow().arrow()) {
            MessageTemplate::DefineDisallowedPrivateMethod
        } else {
            MessageTemplate::DefineDisallowed
        };
    if is_js_proxy_heap_object(receiver.deref().base) {
        let proxy = cast::<DirectHandle<JSReceiver>, DirectHandle<JSProxy>, JSProxy, JSReceiver>(receiver);
        if !JSProxy::is_revoked(proxy.arrow().arrow().arrow()) {
            let handler = DirectHandle::<JSReceiver>::with_object(
                cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(JSProxy::handler(
                    proxy.arrow().arrow().arrow(),
                )),
                isolate,
            );
            let trap = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                handler,
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::is_extensible_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                StrongAlias::<AllowAllocationTag, bool>::from_move(false),
            ));
            if !is_null_or_undefined(trap.deref_object()) {
                Isolate::count_usage(isolate, UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap);
            }
        }
        if (*V8_FLAGS.p()).js_nonextensible_applies_to_private.to_bool() {
            // PrivateFieldAdd / InitializeInstanceElements:
            // If ? IsExtensible(O) is false, throw a TypeError exception.
            let is_extensible = JSProxy::is_extensible(proxy);
            maybe_return!(is_extensible, nothing_bool());
            if !Maybe::<bool>::from_just(&raw const is_extensible) {
                if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                    return just_move::<bool>(false);
                } else {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                                Isolate::factory(isolate),
                                disallowed_message,
                                LookupIterator::get_name(it),
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return nothing_bool();
                }
            }
            // Calling JSProxy::is_extensible invokes user JavaScript (the
            // isExtensible trap), which can re-entrantly install private fields
            // or mutate the proxy. Restart the iterator to verify that the
            // private field was not added during the trap.
            LookupIterator::restart(it);
        }
        return just_move::<bool>(true);
    }
    let receiver_map = HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject);
    if Map::is_extensible(receiver_map.arrow()) {
        return just_move::<bool>(true);
    }
    if matches!(LookupIterator::state(it), LookupIteratorState::NOT_FOUND) {
        Isolate::count_usage(isolate, UseCounterFeature::ExtendingNonExtensibleWithPrivate);
    }
    if (*V8_FLAGS.p()).js_nonextensible_applies_to_private.to_bool() {
        if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
            return just_move::<bool>(false);
        } else {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                        Isolate::factory(isolate),
                        disallowed_message,
                        LookupIterator::get_name(it),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return nothing_bool();
        }
    }
    just_move::<bool>(true)
}

impl JSReceiver {
    /// Check if private name property can be store on the object. It will return
    /// false with an error when it cannot but didn't throw, or a Nothing if
    /// it throws.
    pub unsafe fn check_private_name_store(it: *mut LookupIterator, is_define: bool) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        let name_string = DirectHandle::<String>::with_object(
            cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Symbol::description(
                cast::<DirectHandle<Name>, DirectHandle<Symbol>, Symbol, Name>(LookupIterator::get_name(it))
                    .arrow()
                    .arrow()
                    .arrow(),
            )),
            isolate,
        );
        loop {
            match LookupIterator::state(it) {
                LookupIteratorState::MODULE_NAMESPACE
                | LookupIteratorState::TRANSITION
                | LookupIteratorState::INTERCEPTOR
                | LookupIteratorState::JSPROXY
                | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                | LookupIteratorState::ACCESSOR
                | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                    unreachable!();
                }
                LookupIteratorState::ACCESS_CHECK => {
                    if !LookupIterator::has_access(it) {
                        if Isolate::report_failed_access_check(
                            isolate,
                            cast::<
                                DirectHandle<UnionHeapNumberBigInt>,
                                DirectHandle<JSObject>,
                                JSObject,
                                UnionHeapNumberBigInt,
                            >(LookupIterator::get_receiver(it)),
                        )
                        .is_empty()
                        {
                            return nothing_bool();
                        }
                        unreachable!();
                    }
                }
                LookupIteratorState::WASM_OBJECT => {
                    return_failure!(isolate, ShouldThrow::ThrowOnError);
                }
                LookupIteratorState::DATA | LookupIteratorState::NOT_FOUND => {
                    if is_define {
                        maybe_return!(check_is_extensible_with_private(it, nothing_should_throw()), nothing_bool());
                        if matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
                            let reinit_message: MessageTemplate =
                                if Name::is_private_brand(LookupIterator::get_name(it).arrow().arrow().arrow()) {
                                    MessageTemplate::InvalidPrivateBrandReinitialization
                                } else {
                                    MessageTemplate::InvalidPrivateFieldReinitialization
                                };
                            if matches!(get_should_throw(isolate, nothing_should_throw()), ShouldThrow::DontThrow) {
                                return just_move::<bool>(false);
                            } else {
                                Isolate::throw(
                                    isolate,
                                    TaggedObject::from_tagged_impl(
                                        Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                                            Isolate::factory(isolate),
                                            reinit_message,
                                            LookupIterator::get_name(it),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                    ),
                                    std::ptr::null_mut::<MessageLocation>(),
                                    false,
                                );
                                return nothing_bool();
                            }
                        }
                        return just_move::<bool>(true);
                    }
                    if matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
                        return just_move::<bool>(true);
                    }
                    if matches!(get_should_throw(isolate, nothing_should_throw()), ShouldThrow::DontThrow) {
                        return just_move::<bool>(false);
                    } else {
                        Isolate::throw(
                            isolate,
                            TaggedObject::from_tagged_impl(
                                Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                                    Isolate::factory(isolate),
                                    MessageTemplate::InvalidPrivateMemberWrite,
                                    name_string,
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return nothing_bool();
                    }
                }
            }
            LookupIterator::next(it);
        }
    }
}

pub unsafe fn has_excluded_property(
    excluded_properties: Vector<DirectHandle<Object>>,
    search_element: DirectHandle<Object>,
) -> bool {
    // TODO(gsathya): Change this to be a hashtable.
    for object in rt::values(excluded_properties.begin(), excluded_properties.end()) {
        if Object::same_value(search_element.deref_object(), object.deref_object()) {
            return true;
        }
    }
    false
}

/// If direct handles are enabled, it is the responsibility of the caller to
/// ensure that the memory pointed to by `excluded_properties` is scanned
/// during CSS, e.g., it comes from a `DirectHandleVector<Object>`.
pub unsafe fn fast_assign(
    isolate: *mut Isolate,
    target: DirectHandle<JSReceiver>,
    source: DirectHandle<Object>,
    mode: PropertiesEnumerationMode,
    excluded_properties: Vector<DirectHandle<Object>>,
    use_set: bool,
) -> Maybe<bool> {
    // Non-empty strings are the only non-JSReceivers that need to be handled
    // explicitly by Object.assign.
    if !is_js_receiver(source.deref_object()) {
        return just_move::<bool>(
            !is_string(source.deref_object())
                || String::length(cast::<TaggedObject, Tagged<String>, String, Object>(source.deref_object()).arrow())
                    == 0,
        );
    }
    // If the target is deprecated, the object will be updated on first store. If
    // the source for that store equals the target, this will invalidate the
    // cached representation of the source. Preventively upgrade the target.
    // Do this on each iteration since any property load could cause deprecation.
    if Map::is_deprecated(HeapObject::map(target.arrow().arrow().arrow() as *const HeapObject).arrow()) {
        JSObject::migrate_instance(
            isolate,
            cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(target),
        );
    }
    let map = DirectHandle::<Map>::with_object(
        HeapObject::map(cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(source.deref_object()).arrow()
            as *const HeapObject),
        isolate,
    );
    if !is_js_object_map(map.deref()) {
        return just_move::<bool>(false);
    }
    if !Map::only_has_simple_properties(map.arrow().arrow().arrow()) {
        return just_move::<bool>(false);
    }
    let from = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(source);
    if JSObject::elements(from.arrow().arrow().arrow()).base.base.ne(ReadOnlyRoots::from_isolate(isolate)
        .empty_fixed_array()
        .base
        .base
        .base)
    {
        return just_move::<bool>(false);
    }
    // We should never try to copy properties from an object itself.
    check_implies!(
        !use_set,
        !target.is_identical_to_direct_handle::<JSObject>(from),
        c"!use_set implies !target.is_identical_to(from)"
    );
    let mut stable = true;
    // Process symbols last and only do that if we found symbols.
    let mut has_symbol = false;
    let mut process_symbol_only = false;
    loop {
        let mut range = Map::iterate_own_descriptors(map.arrow().arrow().arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let _inner_scope = rt::scoped(HandleScope::new(isolate));
                // The descriptor array is not cached on purpose since it has to stay in
                // sync with map->instance_descriptors to avoid it from being pruned.
                let next_key = DirectHandle::<Name>::with_object(
                    DescriptorArray::get_key(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), i),
                    isolate,
                );
                if matches!(mode, PropertiesEnumerationMode::EnumerationOrder) {
                    if is_symbol_heap_object(next_key.deref().base) {
                        has_symbol = true;
                        if !process_symbol_only {
                            break 'next;
                        }
                    } else if process_symbol_only {
                        break 'next;
                    }
                }
                let mut prop_value = DirectHandle::<Object>::new();
                // Directly decode from the descriptor array if |from| did not change
                // shape.
                if stable {
                    let details =
                        DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), i);
                    if !details.is_enumerable() {
                        break 'next;
                    }
                    if matches!(details.kind(), PropertyKind::Data) {
                        let _cmp = cmp_eq_impl_property_location(details.location(), PropertyLocation::Field);
                        rt::check!(_cmp, v8_fatal, c"details.location() == PropertyLocation::kField");
                        let representation = details.representation();
                        let index = FieldIndex::for_details(map.deref(), details);
                        prop_value = DirectHandle::<Object>::from_handle_js_any(JSObject::fast_property_at(
                            isolate,
                            from,
                            representation,
                            index,
                        ));
                    } else {
                        rt::local!(
                            it = LookupIterator::construct(
                                isolate,
                                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(from),
                                next_key,
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                            )
                        );
                        assign_return_on_exception_2!(&raw mut prop_value, Object::get_property(it, false));
                        stable = HeapObject::map(from.arrow().arrow().arrow() as *const HeapObject)
                            .base
                            .base
                            .eq(map.deref().base.base);
                    }
                } else {
                    // If the map did change, do a slower lookup. We are still guaranteed
                    // that the object has a simple shape, and that the key is a name.
                    rt::local!(
                        it = LookupIterator::construct_with_lookup_start_object(
                            isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(from),
                            next_key,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(from),
                            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                        )
                    );
                    if !LookupIterator::is_found(it) {
                        break 'next;
                    }
                    if !LookupIterator::is_enumerable(it) {
                        break 'next;
                    }
                    assign_return_on_exception_2!(&raw mut prop_value, Object::get_property(it, false));
                }
                if use_set {
                    // The lookup will walk the prototype chain, so we have to be careful
                    // to treat any key correctly for any receiver/holder.
                    rt::local!(key = PropertyKey::construct_direct_handle(isolate, next_key));
                    rt::local!(
                        it = LookupIterator::construct_with_key(
                            isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
                            *key,
                            LookupIteratorConfiguration::DEFAULT
                        )
                    );
                    let result = Object::set_property(
                        it,
                        prop_value,
                        StoreOrigin::Named,
                        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
                    );
                    if result.is_nothing() {
                        return result;
                    }
                    if stable {
                        stable = HeapObject::map(from.arrow().arrow().arrow() as *const HeapObject)
                            .base
                            .base
                            .eq(map.deref().base.base);
                    }
                } else {
                    // No element indexes should get here or the exclusion check may
                    // yield false negatives for type mismatch.
                    if !excluded_properties.empty()
                        && has_excluded_property(
                            excluded_properties,
                            DirectHandle::<Object>::from_direct_handle_name(next_key),
                        )
                    {
                        break 'next;
                    }
                    // 4a ii 2. Perform ? CreateDataProperty(target, nextKey, propValue).
                    // This is an OWN lookup, so constructing a named-mode LookupIterator
                    // from {next_key} is safe.
                    check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, target, next_key, prop_value, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, target, next_key, prop_value, Just(kThrowOnError)) .FromJust()");
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        if matches!(mode, PropertiesEnumerationMode::EnumerationOrder) {
            if process_symbol_only || !has_symbol {
                return just_move::<bool>(true);
            }
            if has_symbol {
                process_symbol_only = true;
            }
        } else {
            return just_move::<bool>(true);
        }
    }
}

impl JSReceiver {
    /// Reads all enumerable own properties of source and adds them to
    /// target, using either Set or create_data_property depending on the
    /// use_set argument. This only copies values not present in the
    /// maybe_excluded_properties list.
    /// If direct handles are enabled, it is the responsibility of the caller to
    /// ensure that the memory pointed to by `excluded_properties` is scanned
    /// during CSS, e.g., it comes from a `DirectHandleVector<Object>`.
    pub unsafe fn set_or_copy_data_properties(
        isolate: *mut Isolate,
        target: DirectHandle<Self>,
        source: DirectHandle<Object>,
        mode: PropertiesEnumerationMode,
        excluded_properties: Vector<DirectHandle<Object>>,
        use_set: bool,
    ) -> Maybe<bool> {
        let fast_assign = self::fast_assign(isolate, target, source, mode, excluded_properties, use_set);
        if fast_assign.is_nothing() {
            return nothing_bool();
        }
        if Maybe::<bool>::from_just(&raw const fast_assign) {
            return just_move::<bool>(true);
        }
        let from = Object::to_object_object_direct_handle(isolate, source, std::ptr::null::<i8>()).to_handle_checked();
        // 3b. Let keys be ? from.[[OwnPropertyKeys]]().
        let mut keys = DirectHandle::<FixedArray>::new();
        assign_return_on_exception_2!(
            &raw mut keys,
            KeyAccumulator::get_keys_isolate(
                isolate,
                from,
                KeyCollectionMode::OwnOnly,
                ALL_PROPERTIES,
                GetKeysConversion::KeepNumbers,
                false,
                false
            )
        );
        if !Self::has_fast_properties(from.arrow().arrow().arrow())
            && Self::has_fast_properties(target.arrow().arrow().arrow())
        {
            let target_instance_type =
                Map::instance_type(HeapObject::map(target.arrow().arrow().arrow() as *const HeapObject).arrow());
            // Exclude remote objects (they don't have local properties anyway).
            if is_js_object(target_instance_type)
                && !is_js_global_proxy(target_instance_type)
                && !(is_js_special_api_object(target_instance_type)
                    && !Self::get_creation_context(target.arrow().arrow().arrow()).base.base.base.base.base.has_value())
            {
                // Convert to slow properties if we're guaranteed to overflow the number
                // of descriptors.
                let source_length: i32 = if is_js_global_object_heap_object(from.deref().base) {
                    Dictionary::<GlobalDictionary, GlobalDictionaryShape>::number_of_enumerable_properties::<
                        GlobalDictionaryShape,
                    >(
                        JSGlobalObject::global_dictionary(
                            cast::<Tagged<Self>, Tagged<JSGlobalObject>, JSGlobalObject, Self>(from.deref()).arrow(),
                            ACQUIRE_LOAD,
                        )
                        .arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                    )
                } else {
                    Dictionary::<NameDictionary, NameDictionaryShape>::number_of_enumerable_properties::<
                        BaseShape<DirectHandle<Name>>,
                    >(Self::property_dictionary(from.arrow().arrow().arrow()).arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>)
                };
                if source_length > MAX_NUMBER_OF_DESCRIPTORS {
                    JSObject::normalize_properties(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(target),
                        PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                        source_length,
                        c"Copying data properties".as_ptr(),
                    );
                }
            }
        }
        // 4. Repeat for each element nextKey of keys in List order,
        let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            keys.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..keys_len {
            let next_key = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                isolate,
            );
            if !excluded_properties.empty() && has_excluded_property(excluded_properties, next_key) {
                continue;
            }
            // 4a i. Let desc be ? from.[[GetOwnProperty]](nextKey).
            let mut desc = PropertyDescriptor::new();
            let found = Self::get_own_property_descriptor_isolate(isolate, from, next_key, &raw mut desc);
            if found.is_nothing() {
                return nothing_bool();
            }
            // 4a ii. If desc is not undefined and desc.[[Enumerable]] is true, then
            if Maybe::<bool>::from_just(&raw const found) && PropertyDescriptor::enumerable(&raw const desc) {
                // 4a ii 1. Let propValue be ? Get(from, nextKey).
                let mut prop_value = DirectHandle::<Object>::new();
                assign_return_on_exception_3!(
                    &raw mut prop_value,
                    Runtime::get_object_property(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(from),
                        next_key,
                        DirectHandle::<UnionHeapNumberBigInt>::new(),
                        std::ptr::null_mut::<bool>()
                    )
                );
                if use_set {
                    // 4c ii 2. Let status be ? Set(to, nextKey, propValue, true).
                    let mut status = DirectHandle::<Object>::new();
                    assign_return_on_exception_3!(
                        &raw mut status,
                        Runtime::set_object_property(
                            isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
                            next_key,
                            prop_value,
                            StoreOrigin::MaybeKeyed,
                            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)
                        )
                    );
                } else {
                    // 4a ii 2. Perform ! CreateDataProperty(target, nextKey, propValue).
                    rt::local!(PropertyKey, key = PropertyKey::construct::<Object>(isolate, next_key));
                    check!(Maybe::<bool>::from_just_mut(&mut Self::create_data_property_property_key(isolate, target, *key, prop_value, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, target, key, prop_value, Just(kThrowOnError)) .FromJust()");
                }
            }
        }
        just_move::<bool>(true)
    }

    pub unsafe fn class_name(this: *mut Self) -> Tagged<String> {
        let roots = get_read_only_roots();
        if is_heap_object::<
            JSFunctionOrBoundFunctionOrWrappedFunction,
            CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction,
        >(this as *const HeapObject)
        {
            return <Tagged<String>>::from_tagged_internalized_string(roots.function_string());
        }
        if is_heap_object::<JSArgumentsObject, CastTraitsJSArgumentsObject>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.arguments_string());
        }
        if is_heap_object::<JSArray, CastTraitsJSArray>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.array_string());
        }
        if is_heap_object::<JSArrayBuffer, CastTraitsJSArrayBuffer>(this as *const HeapObject) {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
                cast_ptr::<Self, JSArrayBuffer, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
            )) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.shared_array_buffer_string());
            }
            return <Tagged<String>>::from_tagged_internalized_string(roots.array_buffer_string());
        }
        if is_heap_object::<JSArrayIterator, CastTraitsJSArrayIterator>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.array_iterator_string());
        }
        if is_heap_object::<JSDate, CastTraitsJSDate>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.date_string());
        }
        if is_js_error_heap_object_ptr(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.error_string());
        }
        if is_heap_object::<JSGeneratorObject, CastTraitsJSGeneratorObject>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.generator_string());
        }
        if is_heap_object::<JSMap, CastTraitsJSMap>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.map_string());
        }
        if is_heap_object::<JSMapIterator, CastTraitsJSMapIterator>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.map_iterator_string());
        }
        if is_heap_object::<JSProxy, CastTraitsJSProxy>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(
                if Map::is_callable(HeapObject::map(this as *const HeapObject).arrow()) {
                    roots.function_string()
                } else {
                    roots.object_string()
                },
            );
        }
        if is_heap_object::<JSRegExp, CastTraitsJSRegExp>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.regexp_string());
        }
        if is_heap_object::<JSSet, CastTraitsJSSet>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.set_string());
        }
        if is_heap_object::<JSSetIterator, CastTraitsJSSetIterator>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.set_iterator_string());
        }
        if is_heap_object::<JSTypedArray, CastTraitsJSTypedArray>(this as *const HeapObject) {
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::UINT8_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.uint8_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::INT8_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.int8_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::UINT16_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.uint16_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::INT16_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.int16_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::UINT32_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.uint32_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::INT32_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.int32_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::BIGUINT64_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.big_uint64_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::BIGINT64_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.bigint64_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::UINT8_CLAMPED_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.uint8_clamped_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::FLOAT32_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.float32_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::FLOAT64_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.float64_array_string());
            }
            if matches!(
                Map::elements_kind(HeapObject::map(this as *const HeapObject).arrow()),
                ElementsKind::FLOAT16_ELEMENTS
            ) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.float16_array_string());
            }
        }
        if is_heap_object::<JSPrimitiveWrapper, CastTraitsJSPrimitiveWrapper>(this as *const HeapObject) {
            let value = JSPrimitiveWrapper::value(
                cast_ptr::<Self, JSPrimitiveWrapper, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
            )
            .base;
            if is_boolean(value) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.boolean_string());
            }
            if is_string(value) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.string_string());
            }
            if is_number(value) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.number_string());
            }
            if is_bigint(value) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.bigint_string());
            }
            if is_symbol(value) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.symbol_string());
            }
            if is_script(value) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.script_string());
            }
            unreachable!();
        }
        if is_heap_object::<JSWeakMap, CastTraitsJSWeakMap>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.weak_map_string());
        }
        if is_heap_object::<JSWeakSet, CastTraitsJSWeakSet>(this as *const HeapObject) {
            return <Tagged<String>>::from_tagged_internalized_string(roots.weak_set_string());
        }
        if is_shared(TaggedObject::from_heap_object(this as *const HeapObject)) {
            if is_heap_object::<WasmObject, CastTraitsWasmObject>(this as *const HeapObject) {
                return <Tagged<String>>::from_tagged_internalized_string(roots.object_string());
            }
            // Other shared values are primitives.
            unreachable!();
        }
        <Tagged<String>>::from_tagged_internalized_string(roots.object_string())
    }
}

pub unsafe fn get_constructor_helper(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
) -> PairJSFunctionMaybeDirectHandle {
    // If the object was instantiated simply with base == new.target, the
    // constructor on the map provides the most accurate name.
    // Don't provide the info for prototypes, since their constructors are
    // reclaimed and replaced by Object in optimize_as_prototype.
    if !is_js_proxy_heap_object(receiver.deref().base)
        && Map::new_target_is_base(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject).arrow())
        && !Map::is_prototype_map(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject).arrow())
    {
        let maybe_constructor = DirectHandle::<Object>::with_object_object(
            Map::get_constructor(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject).arrow()),
            isolate,
        );
        if is_js_function(maybe_constructor.deref_object()) {
            let constructor =
                cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(maybe_constructor);
            let name = JSFunction::get_debug_name(
                isolate,
                constructor,
                StrongAlias::<AllowAllocationTag, bool>::from_move(false),
            );
            if String::length(name.arrow().arrow().arrow()) != 0
                && !String::equals(
                    name.arrow().arrow().arrow(),
                    <Tagged<String>>::from_tagged_internalized_string(
                        ReadOnlyRoots::from_isolate(isolate).object_string(),
                    ),
                )
            {
                return PairJSFunctionMaybeDirectHandle::from_pair_move_string_direct_handle(make_pair::<
                    Handle<JSFunction>,
                    DirectHandle<String>,
                >(
                    indirect_handle_with_isolate::<JSFunction>(constructor, isolate),
                    name,
                ));
            }
        } else if is_function_template_info(maybe_constructor.deref_object()) {
            let function_template =
                cast::<DirectHandle<Object>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(
                    maybe_constructor,
                );
            if !is_undefined(FunctionTemplateInfo::class_name(function_template.arrow().arrow().arrow()).base) {
                return PairJSFunctionMaybeDirectHandle::from_pair_move_6::<
                    MaybeHandle<JSFunction>,
                    Handle<String>,
                    JSFunction,
                >(make_pair::<MaybeHandle<JSFunction>, Handle<String>>(
                    MaybeHandle::<JSFunction>::new(),
                    handle::<Tagged<String>, String>(
                        cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(
                            FunctionTemplateInfo::class_name(function_template.arrow().arrow().arrow()),
                        ),
                        isolate,
                    ),
                ));
            }
        }
    }
    let mut is_hidden_prototype = false;
    {
        rt::local!(
            it =
                PrototypeIterator::construct(isolate, receiver, WhereToStart::StartAtReceiver, WhereToEnd::END_AT_NULL)
        );
        while !PrototypeIterator::is_at_end(it) {
            {
                let current = PrototypeIterator::get_current_with_iterator::<JSReceiver>(it);
                rt::local!(
                    it_to_string_tag = LookupIterator::construct_with_lookup_start_object(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        )),
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(current),
                        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                    )
                );
                let maybe_to_string_tag = JSReceiver::get_data_property(
                    it_to_string_tag,
                    StrongAlias::<AllowAllocationTag, bool>::from_move(false),
                );
                if is_string(maybe_to_string_tag.deref_object()) {
                    return PairJSFunctionMaybeDirectHandle::from_pair_move_6::<
                        MaybeHandle<JSFunction>,
                        Handle<String>,
                        JSFunction,
                    >(make_pair::<MaybeHandle<JSFunction>, Handle<String>>(
                        MaybeHandle::<JSFunction>::new(),
                        cast::<Handle<Object>, Handle<String>, String, Object>(maybe_to_string_tag),
                    ));
                }
                // If current object is a hidden prototype then the most accurate name
                // is the class name of its constructor's template.
                if is_hidden_prototype {
                    let maybe_constructor = DirectHandle::<Object>::with_object_object(
                        Map::get_constructor(
                            HeapObject::map(current.arrow().arrow().arrow() as *const HeapObject).arrow(),
                        ),
                        isolate,
                    );
                    if is_function_template_info(maybe_constructor.deref_object()) {
                        let function_template = cast::<
                            DirectHandle<Object>,
                            DirectHandle<FunctionTemplateInfo>,
                            FunctionTemplateInfo,
                            Object,
                        >(maybe_constructor);
                        if !is_undefined(
                            FunctionTemplateInfo::class_name(function_template.arrow().arrow().arrow()).base,
                        ) {
                            return PairJSFunctionMaybeDirectHandle::from_pair_move_6::<
                                MaybeHandle<JSFunction>,
                                Handle<String>,
                                JSFunction,
                            >(make_pair::<MaybeHandle<JSFunction>, Handle<String>>(
                                MaybeHandle::<JSFunction>::new(),
                                handle::<Tagged<String>, String>(
                                    cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(
                                        FunctionTemplateInfo::class_name(function_template.arrow().arrow().arrow()),
                                    ),
                                    isolate,
                                ),
                            ));
                        }
                    }
                }
                // Consider the following example:
                //
                //   function A() {}
                //   function B() {}
                //   B.prototype = new A();
                //   B.prototype.constructor = B;
                //
                // The constructor name for `B.prototype` must yield "A", so we don't take
                // "constructor" into account for the receiver itself, but only starting
                // on the prototype chain.
                if !receiver.is_identical_to_direct_handle::<JSReceiver>(current) {
                    rt::local!(
                        it_constructor = LookupIterator::construct_with_lookup_start_object(
                            isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                            DirectHandle::<Name>::from_handle_internalized_string(
                                FactoryBase::<Factory>::constructor_string(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                )
                            ),
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(current),
                            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                        )
                    );
                    let maybe_constructor = JSReceiver::get_data_property(
                        it_constructor,
                        StrongAlias::<AllowAllocationTag, bool>::from_move(false),
                    );
                    if is_js_function(maybe_constructor.deref_object()) {
                        let constructor =
                            cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(maybe_constructor);
                        let name = SharedFunctionInfo::debug_name(
                            isolate,
                            direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                                JSFunction::shared(constructor.arrow().arrow()),
                                isolate,
                            ),
                            StrongAlias::<AllowAllocationTag, bool>::from_move(false),
                        );
                        if String::length(name.arrow().arrow()) != 0
                            && !String::equals(
                                name.arrow().arrow(),
                                <Tagged<String>>::from_tagged_internalized_string(
                                    ReadOnlyRoots::from_isolate(isolate).object_string(),
                                ),
                            )
                        {
                            return PairJSFunctionMaybeDirectHandle::from_pair_move_6::<
                                Handle<JSFunction>,
                                Handle<String>,
                                JSFunction,
                            >(make_pair::<Handle<JSFunction>, Handle<String>>(
                                constructor,
                                name,
                            ));
                        }
                    }
                }
                is_hidden_prototype = is_js_global_proxy_heap_object(current.deref().base);
            }
            PrototypeIterator::advance_ignoring_proxies(it);
        }
    }
    PairJSFunctionMaybeDirectHandle::from_pair_move_6::<MaybeHandle<JSFunction>, Handle<String>, JSFunction>(
        make_pair::<MaybeHandle<JSFunction>, Handle<String>>(
            MaybeHandle::<JSFunction>::new(),
            handle::<Tagged<String>, String>(JSReceiver::class_name(receiver.arrow().arrow().arrow()), isolate),
        ),
    )
}

impl JSReceiver {
    /// Returns the constructor (the function that was used to instantiate the
    /// object).
    pub unsafe fn get_constructor(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSFunction> {
        get_constructor_helper(isolate, receiver).first
    }

    /// Returns the constructor name (the (possibly inferred) name of the function
    /// that was used to instantiate the object), if any. If a FunctionTemplate is
    /// used to instantiate the object, the class_name of the FunctionTemplate is
    /// returned instead.
    pub unsafe fn get_constructor_name(isolate: *mut Isolate, receiver: DirectHandle<Self>) -> DirectHandle<String> {
        get_constructor_helper(isolate, receiver).second
    }

    pub unsafe fn get_creation_context_slow(map: Tagged<Map>) -> Tagged<NativeContext> {
        // Currently only WasmCustomMaps use this slow path.

        WasmCustomMap::native_context_for_wrapper(
            cast::<Tagged<Map>, Tagged<WasmCustomMap>, WasmCustomMap, Map>(map).arrow(),
        )
    }

    /// Unwraps the chain of potential function wrappers or JSProxy objects and
    /// return the leaf function's creation context.
    /// Throws type_error in case there's a revoked JSProxy on the way.
    /// https://tc39.es/ecma262/#sec-getfunctionrealm
    pub unsafe fn get_function_realm(receiver: DirectHandle<Self>) -> MaybeDirectHandle<NativeContext> {
        let isolate = Isolate::Current();
        // This is implemented as a loop because it's possible to construct very
        // long chains of bound functions or proxies where a recursive implementation
        // would run out of stack space.
        let mut current = receiver.deref();
        loop {
            'next: {
                let instance_type = Map::instance_type(HeapObject::map(current.arrow() as *const HeapObject).arrow());
                if is_js_proxy(instance_type) {
                    let proxy = cast::<Tagged<Self>, Tagged<JSProxy>, JSProxy, Self>(current);
                    if JSProxy::is_revoked(proxy.arrow()) {
                        Isolate::throw(
                            isolate,
                            TaggedObject::from_tagged_impl(
                                Factory::new_type_error_with_args_string(
                                    Isolate::factory(isolate),
                                    MessageTemplate::ProxyRevoked,
                                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                        c"GetFunctionRealm".as_ptr(),
                                        AllocationType::Young,
                                    ),
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                    }
                    current = cast::<TaggedJSPrototype, Tagged<Self>, Self, Union<Self, Null>>(JSProxy::target(
                        proxy.arrow(),
                    ));
                    break 'next;
                }
                if instance_type::is_js_function(instance_type) {
                    let function = cast::<Tagged<Self>, Tagged<JSFunction>, JSFunction, Self>(current);
                    return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                        Tagged<NativeContext>,
                        NativeContext,
                    >(
                        JSFunction::native_context(function.arrow()),
                        isolate,
                    ));
                }
                if is_js_bound_function(instance_type) {
                    let function = cast::<Tagged<Self>, Tagged<JSBoundFunction>, JSBoundFunction, Self>(current);
                    <Tagged<Self>>::assign::<TaggedUnion<UnionJSFunctionJSBoundFunction>, UnionJSFunctionJSBoundFunction>(
                        &raw mut current,
                        JSBoundFunction::bound_target_function(function.arrow()),
                    );
                    break 'next;
                }
                if is_js_wrapped_function(instance_type) {
                    let function = cast::<Tagged<Self>, Tagged<JSWrappedFunction>, JSWrappedFunction, Self>(current);
                    <Tagged<Self>>::assign::<TaggedUnion<UnionJSFunctionJSBoundFunction>, UnionJSFunctionJSBoundFunction>(
                        &raw mut current,
                        JSWrappedFunction::wrapped_target_function(function.arrow()),
                    );
                    break 'next;
                }
                let object = cast::<Tagged<Self>, Tagged<JSObject>, JSObject, Self>(current);
                return Self::get_creation_context_with_isolate(object.arrow() as *const Self, isolate);
            }
        }
    }

    pub unsafe fn get_context_for_microtask(mut receiver: DirectHandle<Self>) -> MaybeHandle<NativeContext> {
        let isolate = Isolate::Current();
        while is_js_bound_function_heap_object(receiver.deref().base) || is_js_proxy_heap_object(receiver.deref().base)
        {
            if is_js_bound_function_heap_object(receiver.deref().base) {
                receiver = DirectHandle::<Self>::from_direct_handle_js_callable(direct_handle_tagged::<
                    TaggedUnion<UnionJSFunctionJSBoundFunction>,
                    UnionJSFunctionJSBoundFunction,
                >(
                    JSBoundFunction::bound_target_function(
                        cast::<DirectHandle<Self>, DirectHandle<JSBoundFunction>, JSBoundFunction, Self>(receiver)
                            .arrow()
                            .arrow()
                            .arrow(),
                    ),
                    isolate,
                ));
            } else if is_js_proxy_heap_object(receiver.deref().base) {
                let target = DirectHandle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(
                        JSProxy::target(
                            cast::<DirectHandle<Self>, DirectHandle<JSProxy>, JSProxy, Self>(receiver)
                                .arrow()
                                .arrow()
                                .arrow(),
                        )
                        .base
                        .base,
                    ),
                    isolate,
                );
                if !is_js_receiver(target.deref_object()) {
                    return MaybeHandle::new();
                }
                receiver = cast::<DirectHandle<Object>, DirectHandle<Self>, Self, Object>(target);
            } else {
                return MaybeHandle::from_handle::<NativeContext>(handle::<Tagged<NativeContext>, NativeContext>(
                    Context::native_context(
                        JSGeneratorObject::context(
                            cast::<DirectHandle<Self>, DirectHandle<JSGeneratorObject>, JSGeneratorObject, Self>(
                                receiver,
                            )
                            .arrow()
                            .arrow()
                            .arrow(),
                        )
                        .arrow(),
                    ),
                    isolate,
                ));
            }
        }
        if !is_js_function_heap_object(receiver.deref().base) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<NativeContext>(handle::<Tagged<NativeContext>, NativeContext>(
            JSFunction::native_context(
                cast::<DirectHandle<Self>, DirectHandle<JSFunction>, JSFunction, Self>(receiver)
                    .arrow()
                    .arrow()
                    .arrow(),
            ),
            isolate,
        ))
    }

    pub unsafe fn get_property_attributes(it: *mut LookupIterator) -> Maybe<u32> {
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIteratorState::TRANSITION | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::JSPROXY => return JSProxy::get_property_attributes(it),
                    LookupIteratorState::WASM_OBJECT => return just_move::<PropertyAttributes>(ABSENT),
                    LookupIteratorState::INTERCEPTOR => {
                        let result = JSObject::get_property_attributes_with_interceptor(it);
                        if result.is_nothing() {
                            return result;
                        }
                        if Maybe::<u32>::from_just(&raw const result) != ABSENT {
                            return result;
                        }
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if LookupIterator::has_access(it) {
                            break 'next;
                        }
                        return JSObject::get_property_attributes_with_failed_access_check(it);
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => return just_move::<PropertyAttributes>(ABSENT),
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            let holder = LookupIterator::get_holder::<JSDeferredModuleNamespace>(it);
                            JSDeferredModuleNamespace::evaluate_module_sync(LookupIterator::isolate(it), holder);
                            let isolate = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate) {
                                return Maybe::from_null_maybe_type_null_maybe_type_3(NULL_MAYBE);
                            }
                        }
                    }
                    LookupIteratorState::ACCESSOR => {
                        if is_js_module_namespace(LookupIterator::get_holder::<Object>(it).deref_object()) {
                            return JSModuleNamespace::get_property_attributes(it);
                        } else {
                            return just_move::<PropertyAttributes>(LookupIterator::property_attributes(it));
                        }
                    }
                    LookupIteratorState::DATA => {
                        return just_move::<PropertyAttributes>(LookupIterator::property_attributes(it));
                    }
                    LookupIteratorState::NOT_FOUND => return just_move::<PropertyAttributes>(ABSENT),
                }
            }
            LookupIterator::next(it);
        }
    }
}

pub unsafe fn set_hash_and_update_properties(
    properties: TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>,
    hash: i32,
) -> TaggedUnion<UnionSwissNameDictionary, TaggedObject> {
    let roots = get_read_only_roots();
    if properties.base.base.eq(roots.empty_fixed_array().base.base.base)
        || properties.base.base.eq(roots.empty_property_array().base.base.base)
        || properties.base.base.eq(roots.empty_property_dictionary().base.base.base)
        || properties.base.base.eq(roots.empty_swiss_property_dictionary().base.base.base)
    {
        return TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged_smi(Smi::from_int(hash));
    }
    if is_property_array_heap_object(properties.base) {
        PropertyArray::set_hash(
            cast::<
                TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>,
                Tagged<PropertyArray>,
                PropertyArray,
                UnionFixedArrayBaseSwissNameDictionary,
            >(properties)
            .arrow(),
            hash,
        );
        return TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged_union::<
            UnionFixedArrayBaseSwissNameDictionary,
        >(properties);
    }
    if is_global_dictionary(properties.base) {
        BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::set_hash::<
            { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::OBJECT_HASH_INDEX },
        >(
            cast::<
                TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>,
                Tagged<GlobalDictionary>,
                GlobalDictionary,
                UnionFixedArrayBaseSwissNameDictionary,
            >(properties)
            .arrow() as *mut BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
            hash,
        );
        return TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged_union::<
            UnionFixedArrayBaseSwissNameDictionary,
        >(properties);
    }
    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::set_hash::<
        { BaseNameDictionary::<NameDictionary, NameDictionaryShape>::OBJECT_HASH_INDEX },
    >(
        cast::<
            TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>,
            Tagged<NameDictionary>,
            NameDictionary,
            UnionFixedArrayBaseSwissNameDictionary,
        >(properties)
        .arrow() as *mut BaseNameDictionary<NameDictionary, NameDictionaryShape>,
        hash,
    );
    TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged_union::<UnionFixedArrayBaseSwissNameDictionary>(
        properties,
    )
}

pub unsafe fn get_identity_hash_helper(object: Tagged<JSReceiver>) -> i32 {
    let properties = JSReceiver::raw_properties_or_hash(object.arrow());
    if is_smi_object(properties.base) {
        return Smi::to_int(properties.base);
    }
    let mut properties_object = cast::<
        TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
        TaggedHeapObject,
        HeapObject,
        UnionSwissNameDictionary,
    >(properties);
    let properties_object_map = HeapObject::map_word(properties_object.arrow(), RELAXED_LOAD);
    if properties_object_map.is_forwarding_address() {
        properties_object = properties_object_map.to_forwarding_address(properties_object);
    }
    if is_property_array_heap_object(properties_object) {
        return PropertyArray::hash(
            cast::<TaggedHeapObject, Tagged<PropertyArray>, PropertyArray, HeapObject>(properties_object).arrow(),
        );
    }
    if is_property_dictionary_heap_object(properties_object) {
        return BaseNameDictionary::<NameDictionary, NameDictionaryShape>::hash::<
            { BaseNameDictionary::<NameDictionary, NameDictionaryShape>::OBJECT_HASH_INDEX },
        >(
            cast::<TaggedHeapObject, Tagged<NameDictionary>, NameDictionary, HeapObject>(properties_object).arrow()
                as *const BaseNameDictionary<NameDictionary, NameDictionaryShape>,
        );
    }
    if is_global_dictionary(properties_object) {
        return BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::hash::<
            { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::OBJECT_HASH_INDEX },
        >(
            cast::<TaggedHeapObject, Tagged<GlobalDictionary>, GlobalDictionary, HeapObject>(properties_object).arrow()
                as *const BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
        );
    }
    PropertyArray::NO_HASH_SENTINEL
}

impl JSReceiver {
    pub unsafe fn set_identity_hash(this: *mut Self, hash: i32) {
        let existing_properties = cast::<
            TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
            TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>,
            UnionFixedArrayBaseSwissNameDictionary,
            UnionSwissNameDictionary,
        >(Self::raw_properties_or_hash(this));
        let new_properties = set_hash_and_update_properties(existing_properties, hash);
        Self::set_raw_properties_or_hash_relaxed_store_tag(
            this,
            new_properties,
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Sets the properties backing store and makes sure any existing hash is moved
    /// to the new properties store. To clear out the properties store, pass in the
    /// empty_fixed_array(), the hash will be maintained in this case as well.
    pub unsafe fn set_properties(this: *mut Self, properties: TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>) {
        let hash = get_identity_hash_helper(<Tagged<Self>>::from_ptr(this));
        let mut new_properties = TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged_union::<
            UnionFixedArrayBaseSwissNameDictionary,
        >(properties);
        // TODO(cbruni): Make get_identity_hash_helper return a bool so that we
        // don't have to manually compare against NO_HASH_SENTINEL.
        if hash != PropertyArray::NO_HASH_SENTINEL {
            new_properties = set_hash_and_update_properties(properties, hash);
        }
        Self::set_raw_properties_or_hash_relaxed_store_tag(
            this,
            new_properties,
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn get_identity_hash(this: *mut Self) -> TaggedObject {
        let hash = get_identity_hash_helper(<Tagged<Self>>::from_ptr(this));
        if hash == PropertyArray::NO_HASH_SENTINEL {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        }
        TaggedObject::from_tagged_impl(Smi::from_int(hash).base)
    }

    /// Retrieves a permanent object identity hash code. May create and store a
    /// hash code if needed and none exists.
    pub unsafe fn create_identity_hash(isolate: *mut Isolate, key: Tagged<Self>) -> TaggedSmi {
        let hash = Isolate::generate_identity_hash(isolate, BitFieldI32_10_20::MAX);
        Self::set_identity_hash(key.arrow(), hash);
        Smi::from_int(hash)
    }

    pub unsafe fn get_or_create_identity_hash(this: *mut Self, isolate: *mut Isolate) -> TaggedSmi {
        let hash = get_identity_hash_helper(<Tagged<Self>>::from_ptr(this));
        if hash != PropertyArray::NO_HASH_SENTINEL {
            return Smi::from_int(hash);
        }
        Self::create_identity_hash(isolate, <Tagged<Self>>::from_ptr(this))
    }

    /// Deletes an existing named property in a normalized object.
    pub unsafe fn delete_normalized_property(object: DirectHandle<Self>, entry: InternalIndex) {
        let isolate = Isolate::Current();
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        if is_js_global_object_heap_object(object.deref().base) {
            // If we have a global object, invalidate the cell and remove it from the
            // global object's dictionary.
            let mut dictionary = DirectHandle::<GlobalDictionary>::with_object(
                JSGlobalObject::global_dictionary(
                    cast::<Tagged<Self>, Tagged<JSGlobalObject>, JSGlobalObject, Self>(object.deref()).arrow(),
                    ACQUIRE_LOAD,
                ),
                isolate,
            );
            let cell = DirectHandle::<PropertyCell>::with_object(
                GlobalDictionary::cell_at(dictionary.arrow().arrow().arrow(), entry),
                isolate,
            );
            let original_details = PropertyCell::property_details(cell.arrow().arrow().arrow());
            let original_value =
                DirectHandle::<Object>::with_object_object(PropertyCell::value(cell.arrow().arrow().arrow()), isolate);
            let new_dictionary = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::delete_entry_global_dictionary_shape_direct_handle(isolate, dictionary, entry);
            JSGlobalObject::set_global_dictionary(
                cast::<Tagged<Self>, Tagged<JSGlobalObject>, JSGlobalObject, Self>(object.deref()).arrow(),
                new_dictionary.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            PropertyCell::clear_and_invalidate(cell.arrow().arrow().arrow(), isolate);
            PropertyCell::invalidate_cached_property_if_needed(
                isolate,
                new_dictionary,
                original_details,
                original_value,
            );
        } else {
            let mut dictionary = DirectHandle::<NameDictionary>::with_object(
                Self::property_dictionary(object.arrow().arrow().arrow()),
                isolate,
            );
            dictionary = Dictionary::<NameDictionary, NameDictionaryShape>::delete_entry::<
                { NameDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >(isolate, dictionary, entry);
            Self::set_properties(
                object.arrow().arrow().arrow(),
                <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<NameDictionary>(
                    dictionary.deref(),
                ),
            );
        }
        if Map::is_prototype_map(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            // Invalidate prototype validity cell as this may invalidate transitioning
            // store IC handlers.
            JSObject::invalidate_prototype_chains(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject));
        }
    }

    pub unsafe fn delete_property(it: *mut LookupIterator, language_mode: LanguageMode) -> Maybe<bool> {
        LookupIterator::update_protector(it, MaybeDirectHandle::<Object>::new(), MaybeDirectHandle::<Object>::new());
        let isolate = LookupIterator::isolate(it);
        if matches!(LookupIterator::state(it), LookupIteratorState::JSPROXY) {
            return JSProxy::delete_property_or_element(
                LookupIterator::get_holder::<JSProxy>(it),
                LookupIterator::get_name(it),
                language_mode,
            );
        }
        if heap_object::is_js_proxy(LookupIterator::get_receiver(it).deref_3().base) {
            if !matches!(LookupIterator::state(it), LookupIteratorState::NOT_FOUND) {
                LookupIterator::delete(it);
            }
            return just_move::<bool>(true);
        }
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIteratorState::JSPROXY
                    | LookupIteratorState::TRANSITION
                    | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        return_failure!(isolate, ShouldThrow::ThrowOnError);
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if LookupIterator::has_access(it) {
                            break 'next;
                        }
                        if Isolate::report_failed_access_check(isolate, LookupIterator::get_holder::<JSObject>(it))
                            .is_empty()
                        {
                            return nothing_bool();
                        }
                        unreachable!();
                    }
                    LookupIteratorState::INTERCEPTOR => {
                        // TODO(https://crbug.com/348660658): replace language mode
                        // parameter with Maybe<ShouldThrow> and use get_should_throw() here.
                        let should_throw: ShouldThrow =
                            if is_sloppy(language_mode) { ShouldThrow::DontThrow } else { ShouldThrow::ThrowOnError };
                        let mut result = InterceptorResult::False;
                        if !Maybe::<InterceptorResult>::to(
                            &JSObject::delete_property_with_interceptor(it, should_throw),
                            &raw mut result,
                        ) {
                            // An exception was thrown in the interceptor. Propagate.
                            return nothing_bool();
                        }
                        match result {
                            InterceptorResult::False => {
                                // Throw type_error if necessary in case the callback failed
                                // to delete the property.
                                if matches!(should_throw, ShouldThrow::DontThrow) {
                                    return just_move::<bool>(false);
                                } else {
                                    Isolate::throw(
                                        isolate,
                                        TaggedObject::from_tagged_impl(
                                            Factory::new_type_error_with_args_and_args::<
                                                DirectHandle<Name>,
                                                DirectHandle<UnionHeapNumberBigInt>,
                                                Name,
                                                UnionHeapNumberBigInt,
                                            >(
                                                Isolate::factory(isolate),
                                                MessageTemplate::StrictCannotDeleteProperty,
                                                LookupIterator::get_name(it),
                                                LookupIterator::get_receiver(it),
                                            )
                                            .deref()
                                            .base
                                            .base,
                                        ),
                                        std::ptr::null_mut::<MessageLocation>(),
                                        false,
                                    );
                                    return nothing_bool();
                                }
                            }
                            InterceptorResult::True => return just_move::<bool>(true),
                            InterceptorResult::NotIntercepted => {
                                // Proceed lookup.
                            }
                        }
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => return just_move::<bool>(true),
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            let holder = LookupIterator::get_holder::<JSDeferredModuleNamespace>(it);
                            JSDeferredModuleNamespace::evaluate_module_sync(LookupIterator::isolate(it), holder);
                            let isolate_2 = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate_2) {
                                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                            }
                        }
                    }
                    LookupIteratorState::DATA | LookupIteratorState::ACCESSOR => {
                        let holder = LookupIterator::get_holder::<JSObject>(it);
                        if !LookupIterator::is_configurable(it)
                            || (is_js_typed_array_heap_object(holder.deref().base)
                                && LookupIterator::is_element_with_object(
                                    it,
                                    <Tagged<Self>>::from_tagged::<JSObject>(holder.deref()),
                                ))
                        {
                            // TODO(https://crbug.com/348660658): replace language mode
                            // parameter with Maybe<ShouldThrow> and use get_should_throw() here.
                            let should_throw: ShouldThrow = if is_sloppy(language_mode) {
                                ShouldThrow::DontThrow
                            } else {
                                ShouldThrow::ThrowOnError
                            };
                            // Fail if the property is not configurable or if the property is a
                            // TypedArray element.
                            if matches!(should_throw, ShouldThrow::DontThrow) {
                                return just_move::<bool>(false);
                            } else {
                                Isolate::throw(
                                    isolate,
                                    TaggedObject::from_tagged_impl(
                                        Factory::new_type_error_with_args_and_args::<
                                            DirectHandle<Name>,
                                            DirectHandle<UnionHeapNumberBigInt>,
                                            Name,
                                            UnionHeapNumberBigInt,
                                        >(
                                            Isolate::factory(isolate),
                                            MessageTemplate::StrictCannotDeleteProperty,
                                            LookupIterator::get_name(it),
                                            LookupIterator::get_receiver(it),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                    ),
                                    std::ptr::null_mut::<MessageLocation>(),
                                    false,
                                );
                                return nothing_bool();
                            }
                        }
                        LookupIterator::delete(it);
                        return just_move::<bool>(true);
                    }
                    LookupIteratorState::NOT_FOUND => return just_move::<bool>(true),
                }
            }
            LookupIterator::next(it);
        }
    }

    pub unsafe fn delete_element(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        index: u32,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                index as usize,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::delete_property(it, language_mode)
    }

    pub unsafe fn delete_property_isolate(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                name,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::delete_property(it, language_mode)
    }

    pub unsafe fn delete_property_or_element(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        Self::delete_property_or_element_property_key(
            isolate,
            object,
            {
                rt::local!(v = PropertyKey::construct_direct_handle(isolate, name));
                *v
            },
            language_mode,
        )
    }

    pub unsafe fn delete_property_or_element_property_key(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: PropertyKey,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                key,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::delete_property(it, language_mode)
    }

    /// ES6 19.1.2.4
    /// static
    pub unsafe fn define_property(
        isolate: *mut Isolate,
        object: DirectHandle<Object>,
        mut key: DirectHandle<Object>,
        attributes: Handle<Object>,
    ) -> TaggedObject {
        // 1. If Type(O) is not Object, throw a TypeError exception.
        if !is_js_receiver(object.deref_object()) {
            let fun_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Object.defineProperty".as_ptr(),
                    __size: 21,
                    _of: std::marker::PhantomData,
                },
            ));
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        MessageTemplate::CalledOnNonObject,
                        fun_name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // 2. Let key be ToPropertyKey(P).
        // 3. ReturnIfAbrupt(key).
        assign_return_failure_on_exception!(&raw mut key, Object::to_property_key(isolate, key), isolate);
        // 4. Let desc be ToPropertyDescriptor(Attributes).
        // 5. ReturnIfAbrupt(desc).
        let mut desc = PropertyDescriptor::new();
        if !PropertyDescriptor::to_property_descriptor(
            isolate,
            cast::<Handle<Object>, Handle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(attributes),
            &raw mut desc,
        ) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // 6. Let success be DefinePropertyOrThrow(O,key, desc).
        let success = Self::define_own_property(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<Self>, Self, Object>(object),
            key,
            &raw mut desc,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        );
        // 7. ReturnIfAbrupt(success).
        maybe_return!(
            success,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        check!(Maybe::<bool>::from_just(&raw const success), c"success.FromJust()");
        // 8. Return O.
        object.deref_object()
    }

    /// ES6 19.1.2.3.1
    /// static
    pub unsafe fn define_properties(
        isolate: *mut Isolate,
        object: DirectHandle<Object>,
        properties: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // 1. If Type(O) is not Object, throw a TypeError exception.
        if !is_js_receiver(object.deref_object()) {
            let fun_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Object.defineProperties".as_ptr(),
                    __size: 23,
                    _of: std::marker::PhantomData,
                },
            ));
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        MessageTemplate::CalledOnNonObject,
                        fun_name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 2. Let props be ToObject(Properties).
        // 3. ReturnIfAbrupt(props).
        let mut props = DirectHandle::<Self>::new();
        if !Object::to_object_object_direct_handle(isolate, properties, std::ptr::null::<i8>()).to(&raw mut props) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Let keys be props.[[OwnPropertyKeys]]().
        // 5. ReturnIfAbrupt(keys).
        let mut keys = DirectHandle::<FixedArray>::new();
        assign_return_on_exception!(
            &raw mut keys,
            KeyAccumulator::get_keys_isolate(
                isolate,
                props,
                KeyCollectionMode::OwnOnly,
                ALL_PROPERTIES,
                GetKeysConversion::KeepNumbers,
                false,
                false
            )
        );
        // 6. Let descriptors be an empty List.s
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            keys.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        rt::object!(descriptors = VectorPropertyDescriptorAllocator::construct(capacity as usize));
        let mut descriptors_index: usize = 0;
        // 7. Repeat for each element nextKey of keys in List order,
        for i in 0..capacity {
            let next_key = DirectHandle::<UnionHeapNumberBigInt>::with_object_tagged_2(
                cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            // 7a. Let propDesc be props.[[GetOwnProperty]](nextKey).
            // 7b. ReturnIfAbrupt(propDesc).
            rt::local!(PropertyKey, key = PropertyKey::construct::<UnionHeapNumberBigInt>(isolate, next_key));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(props),
                    *key,
                    LookupIteratorConfiguration::OWN
                )
            );
            let maybe = Self::get_property_attributes(it);
            if maybe.is_nothing() {
                return MaybeDirectHandle::new();
            }
            let attrs = Maybe::<u32>::from_just(&raw const maybe);
            // 7c. If propDesc is not undefined and propDesc.[[Enumerable]] is true:
            if attrs == ABSENT {
                continue;
            }
            if (attrs & DONT_ENUM) as i32 != 0 {
                continue;
            }
            // 7c i. Let descObj be Get(props, nextKey).
            // 7c ii. ReturnIfAbrupt(descObj).
            let mut desc_obj = Handle::<UnionHeapNumberBigInt>::new();
            if !cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                Object::get_property(it, false),
            )
            .to(&raw mut desc_obj)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // 7c iii. Let desc be ToPropertyDescriptor(descObj).
            let success = PropertyDescriptor::to_property_descriptor(
                isolate,
                desc_obj,
                VectorPropertyDescriptorAllocator::index(descriptors, descriptors_index),
            );
            // 7c iv. ReturnIfAbrupt(desc).
            if !success {
                return MaybeDirectHandle::new();
            }
            // 7c v. Append the pair (a two element List) consisting of nextKey and
            //       desc to the end of descriptors.
            PropertyDescriptor::set_name(
                VectorPropertyDescriptorAllocator::index(descriptors, descriptors_index),
                next_key,
            );
            descriptors_index = descriptors_index.wrapping_add(1);
        }
        // 8. For each pair from descriptors in list order,
        for i in 0..descriptors_index {
            let desc = VectorPropertyDescriptorAllocator::index(descriptors, i);
            // 8a. Let P be the first element of pair.
            // 8b. Let desc be the second element of pair.
            // 8c. Let status be DefinePropertyOrThrow(O, P, desc).
            let status = Self::define_own_property(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<Self>, Self, Object>(object),
                DirectHandle::<Object>::from_direct_handle_js_any(PropertyDescriptor::name(desc)),
                desc,
                just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            );
            // 8d. ReturnIfAbrupt(status).
            if status.is_nothing() {
                return MaybeDirectHandle::new();
            }
            check!(Maybe::<bool>::from_just(&raw const status), c"status.FromJust()");
        }
        // 9. Return o.
        MaybeDirectHandle::from_direct_handle(object)
    }

    /// "virtual" dispatcher to the correct [[define_own_property]] implementation.
    pub unsafe fn define_own_property(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if is_js_array_heap_object(object.deref().base) {
            return JSArray::define_own_property(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSArray>, JSArray, Self>(object),
                key,
                desc,
                should_throw,
            );
        }
        if is_js_proxy_heap_object(object.deref().base) {
            return JSProxy::define_own_property(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSProxy>, JSProxy, Self>(object),
                key,
                desc,
                should_throw,
            );
        }
        if is_js_typed_array_heap_object(object.deref().base) {
            return JSTypedArray::define_own_property(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSTypedArray>, JSTypedArray, Self>(object),
                key,
                desc,
                should_throw,
            );
        }
        if is_js_module_namespace_heap_object(object.deref().base) {
            return JSModuleNamespace::define_own_property(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSModuleNamespace>, JSModuleNamespace, Self>(object),
                key,
                desc,
                should_throw,
            );
        }
        if is_wasm_object_heap_object(object.deref().base) {
            return_failure!(isolate, ShouldThrow::ThrowOnError);
        }
        // ordinary_define_own_property, by virtue of calling
        // define_own_property_ignore_attributes, can handle arguments
        // (https://tc39.es/ecma262/#sec-arguments-exotic-objects-defineownproperty-p-desc).
        Self::ordinary_define_own_property(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(object),
            key,
            desc,
            should_throw,
        )
    }

    /// ES6 9.1.6.1
    pub unsafe fn ordinary_define_own_property(
        isolate: *mut Isolate,
        object: DirectHandle<JSObject>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>(isolate, key));
        Self::ordinary_define_own_property_property_key(isolate, object, lookup_key, desc, should_throw)
    }
}

pub unsafe fn get_property_with_interceptor_internal(
    it: *mut LookupIterator,
    interceptor: DirectHandle<InterceptorInfo>,
    done: *mut bool,
) -> MaybeHandle<UnionHeapNumberBigInt> {
    *done = false;
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_getter(interceptor.arrow().arrow().arrow()) {
        return MaybeHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    let holder = LookupIterator::get_holder::<JSObject>(it);
    rt::object!(args = PropertyCallbackArguments::construct(isolate, LookupIterator::get_holder_for_api(it)));
    let result: DirectHandle<UnionHeapNumberBigInt> =
        if LookupIterator::is_element_with_object(it, <Tagged<JSReceiver>>::from_tagged::<JSObject>(holder.deref())) {
            PropertyCallbackArguments::call_indexed_getter(args, isolate, interceptor, LookupIterator::array_index(it))
        } else {
            PropertyCallbackArguments::call_named_getter(args, isolate, interceptor, LookupIterator::name(it))
        };
    // An exception was thrown in the interceptor. Propagate.
    if Isolate::has_exception(isolate) {
        return MaybeHandle::from_null_maybe_handle_type(*NULL_MAYBE_HANDLE_STATIC.p());
    }
    if result.is_null() {
        return MaybeHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    *done = true;
    // Rebox handle before return
    MaybeHandle::from_handle::<UnionHeapNumberBigInt>(handle::<
        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
        UnionHeapNumberBigInt,
    >(result.deref_3(), isolate))
}

pub unsafe fn get_property_attributes_with_interceptor_internal(
    it: *mut LookupIterator,
    interceptor: DirectHandle<InterceptorInfo>,
) -> Maybe<u32> {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing
    // callbacks or interceptor calls.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = LookupIterator::get_holder::<JSObject>(it);
    rt::object!(args = PropertyCallbackArguments::construct(isolate, LookupIterator::get_holder_for_api(it)));
    if InterceptorInfo::has_query(interceptor.arrow().arrow().arrow()) {
        let result: DirectHandle<Object> = if LookupIterator::is_element_with_object(
            it,
            <Tagged<JSReceiver>>::from_tagged::<JSObject>(holder.deref()),
        ) {
            PropertyCallbackArguments::call_indexed_query(args, isolate, interceptor, LookupIterator::array_index(it))
        } else {
            PropertyCallbackArguments::call_named_query(args, isolate, interceptor, LookupIterator::name(it))
        };
        // An exception was thrown in the interceptor. Propagate.
        if Isolate::has_exception(isolate) {
            return nothing_6();
        }
        if !result.is_null() {
            let mut value: i32 = 0;
            check!(Object::to_int32_object(result.deref_object(), &raw mut value), c"Object::ToInt32(*result, &value)");
            // In case of absent property side effects are not allowed.
            // TODO(ishell): PropertyAttributes::ABSENT is not exposed in the Api,
            // so it can't be officially returned. We should fix the tests instead.
            return just_move::<PropertyAttributes>(value as PropertyAttributes);
        }
    } else if InterceptorInfo::has_getter(interceptor.arrow().arrow().arrow()) {
        // TODO(verwaest): Use get_property_with_interceptor?
        let result: DirectHandle<Object> = if LookupIterator::is_element_with_object(
            it,
            <Tagged<JSReceiver>>::from_tagged::<JSObject>(holder.deref()),
        ) {
            DirectHandle::<Object>::from_direct_handle_js_any(PropertyCallbackArguments::call_indexed_getter(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
            ))
        } else {
            DirectHandle::<Object>::from_direct_handle_js_any(PropertyCallbackArguments::call_named_getter(
                args,
                isolate,
                interceptor,
                LookupIterator::name(it),
            ))
        };
        // An exception was thrown in the interceptor. Propagate.
        if Isolate::has_exception(isolate) {
            return nothing_6();
        }
        if !result.is_null() {
            return just_move::<PropertyAttributes>(DONT_ENUM);
        }
    }
    just_move::<PropertyAttributes>(ABSENT)
}

pub unsafe fn set_property_with_interceptor_internal(
    it: *mut LookupIterator,
    interceptor: DirectHandle<InterceptorInfo>,
    should_throw: Maybe<ShouldThrow>,
    value: DirectHandle<Object>,
) -> Maybe<InterceptorResult> {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_setter(interceptor.arrow().arrow().arrow()) {
        return just_move::<InterceptorResult>(InterceptorResult::NotIntercepted);
    }
    let holder = LookupIterator::get_holder::<JSObject>(it);
    rt::object!(
        args = PropertyCallbackArguments::construct_with_should_throw(
            isolate,
            LookupIterator::get_holder_for_api(it),
            should_throw
        )
    );
    let intercepted: Intercepted =
        if LookupIterator::is_element_with_object(it, <Tagged<JSReceiver>>::from_tagged::<JSObject>(holder.deref())) {
            PropertyCallbackArguments::call_indexed_setter(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
                value,
            )
        } else {
            PropertyCallbackArguments::call_named_setter(args, isolate, interceptor, LookupIterator::name(it), value)
        };
    PropertyCallbackArguments::get_boolean_return_value(args, isolate, intercepted, c"Setter".as_ptr(), false)
}

pub unsafe fn define_property_with_interceptor_internal(
    it: *mut LookupIterator,
    interceptor: DirectHandle<InterceptorInfo>,
    should_throw: Maybe<ShouldThrow>,
    desc: *mut PropertyDescriptor,
) -> Maybe<InterceptorResult> {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_definer(interceptor.arrow().arrow().arrow()) {
        return just_move::<InterceptorResult>(InterceptorResult::NotIntercepted);
    }
    let holder = LookupIterator::get_holder::<JSObject>(it);
    let p = rt::operator_new(size_of::<v8_object::PropertyDescriptor>()) as *mut v8_object::PropertyDescriptor;
    v8_object::PropertyDescriptor::construct(p);
    rt::scoped!(UniquePtrPropertyDescriptor, descriptor = UniquePtrPropertyDescriptor::with_p(p));
    if PropertyDescriptor::is_accessor_descriptor(desc) {
        let mut getter = DirectHandle::<Object>::from_handle_smi_union_2(PropertyDescriptor::get(desc));
        if !getter.is_null() && is_function_template_info(getter.deref_object()) {
            if !ApiNatives::instantiate_function(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(getter),
                MaybeDirectHandle::<Name>::new(),
            )
            .to_direct_handle_2::<Object>(&raw mut getter)
            {
                return Maybe::<InterceptorResult>::from_null_maybe_type_interceptor_result(NULL_MAYBE);
            }
        }
        let mut setter = DirectHandle::<Object>::from_handle_smi_union_2(PropertyDescriptor::set(desc));
        if !setter.is_null() && is_function_template_info(setter.deref_object()) {
            if !ApiNatives::instantiate_function(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(setter),
                MaybeDirectHandle::<Name>::new(),
            )
            .to_direct_handle_2::<Object>(&raw mut setter)
            {
                return Maybe::<InterceptorResult>::from_null_maybe_type_interceptor_result(NULL_MAYBE);
            }
        }
        let p_2 = rt::operator_new(size_of::<v8_object::PropertyDescriptor>()) as *mut v8_object::PropertyDescriptor;
        v8_object::PropertyDescriptor::construct_with_get(
            p_2,
            Utils::to_local_object(getter),
            Utils::to_local_object(setter),
        );
        UniquePtrPropertyDescriptor::reset::<()>(&raw mut descriptor, p_2);
    } else if PropertyDescriptor::is_data_descriptor(desc) {
        if PropertyDescriptor::has_writable(desc) {
            let p_2 =
                rt::operator_new(size_of::<v8_object::PropertyDescriptor>()) as *mut v8_object::PropertyDescriptor;
            v8_object::PropertyDescriptor::construct_with_value_and_writable(
                p_2,
                Utils::to_local_2::<UnionHeapNumberBigInt>(PropertyDescriptor::value(desc)),
                PropertyDescriptor::writable(desc),
            );
            UniquePtrPropertyDescriptor::reset::<()>(&raw mut descriptor, p_2);
        } else {
            let p_2 =
                rt::operator_new(size_of::<v8_object::PropertyDescriptor>()) as *mut v8_object::PropertyDescriptor;
            v8_object::PropertyDescriptor::construct_with_value(
                p_2,
                Utils::to_local_2::<UnionHeapNumberBigInt>(PropertyDescriptor::value(desc)),
            );
            UniquePtrPropertyDescriptor::reset::<()>(&raw mut descriptor, p_2);
        }
    }
    if PropertyDescriptor::has_enumerable(desc) {
        v8_object::PropertyDescriptor::set_enumerable(descriptor.arrow(), PropertyDescriptor::enumerable(desc));
    }
    if PropertyDescriptor::has_configurable(desc) {
        v8_object::PropertyDescriptor::set_configurable(descriptor.arrow(), PropertyDescriptor::configurable(desc));
    }
    rt::object!(
        args = PropertyCallbackArguments::construct_with_should_throw(
            isolate,
            LookupIterator::get_holder_for_api(it),
            should_throw
        )
    );
    let intercepted: Intercepted =
        if LookupIterator::is_element_with_object(it, <Tagged<JSReceiver>>::from_tagged::<JSObject>(holder.deref())) {
            PropertyCallbackArguments::call_indexed_definer(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
                descriptor.deref(),
            )
        } else {
            PropertyCallbackArguments::call_named_definer(
                args,
                isolate,
                interceptor,
                LookupIterator::name(it),
                descriptor.deref(),
            )
        };
    PropertyCallbackArguments::get_boolean_return_value(args, isolate, intercepted, c"Definer".as_ptr(), false)
}

pub unsafe fn perform_access_check(it: *mut LookupIterator) -> Maybe<bool> {
    let isolate = LookupIterator::isolate(it);
    while matches!(LookupIterator::state(it), LookupIteratorState::ACCESS_CHECK) {
        if !LookupIterator::has_access(it) {
            if Isolate::report_failed_access_check(isolate, LookupIterator::get_holder::<JSObject>(it)).is_empty() {
                return nothing_bool();
            }
            unreachable!();
        }
        LookupIterator::next(it);
    }
    just_move::<bool>(true)
}

impl JSReceiver {
    /// ES6 9.1.6.1
    /// static
    pub unsafe fn ordinary_define_own_property_property_key(
        isolate: *mut Isolate,
        object: DirectHandle<JSObject>,
        key: *const PropertyKey,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN
            )
        );
        // Deal with access checks first.
        maybe_return!(perform_access_check(it), nothing_bool());
        // 1. Let current be O.[[GetOwnProperty]](P).
        // 2. ReturnIfAbrupt(current).
        let mut current = PropertyDescriptor::new();
        maybe_return!(Self::get_own_property_descriptor(it, &raw mut current), nothing_bool());
        // TODO(jkummerow/verwaest): It would be nice if we didn't have to reset
        // the iterator every time. Currently, the reasons why we need it are because
        // get_own_property_descriptor can have side effects, namely:
        // - Interceptors
        // - Accessors (which might change the holder's map)
        LookupIterator::restart(it);
        // Skip over the access check after restarting -- we've already checked it.
        while matches!(LookupIterator::state(it), LookupIteratorState::ACCESS_CHECK) {
            LookupIterator::next(it);
        }
        // Handle interceptor.
        if matches!(LookupIterator::state(it), LookupIteratorState::INTERCEPTOR) {
            if LookupIterator::holder_is_receiver_or_hidden_prototype(it) {
                let mut result = InterceptorResult::False;
                if !Maybe::<InterceptorResult>::to(
                    &define_property_with_interceptor_internal(
                        it,
                        LookupIterator::get_interceptor(it),
                        should_throw,
                        desc,
                    ),
                    &raw mut result,
                ) {
                    // An exception was thrown in the interceptor. Propagate.
                    return nothing_bool();
                }
                match result {
                    InterceptorResult::False => {
                        // Throw type_error if necessary in case the callback failed
                        // to define the property.
                        return Object::cannot_create_property(
                            isolate,
                            LookupIterator::get_receiver(it),
                            DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it)),
                            should_throw,
                        );
                    }
                    InterceptorResult::True => return just_move::<bool>(true),
                    InterceptorResult::NotIntercepted => {
                        // Proceed lookup.
                    }
                }
                // We need to restart the lookup in case the interceptor ran with side
                // effects.
                LookupIterator::restart(it);
            }
        }
        // 3. Let extensible be the value of the [[Extensible]] internal slot of O.
        let extensible = JSObject::is_extensible(isolate, object);
        Self::validate_and_apply_property_descriptor(
            isolate,
            it,
            extensible,
            desc,
            &raw mut current,
            should_throw,
            DirectHandle::<Name>::new(),
        )
    }

    /// ES6 9.1.6.2
    /// ES6 9.1.6.2
    /// static
    pub unsafe fn is_compatible_property_descriptor(
        isolate: *mut Isolate,
        extensible: bool,
        desc: *mut PropertyDescriptor,
        current: *mut PropertyDescriptor,
        property_name: DirectHandle<Name>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // 1. Return ValidateAndApplyPropertyDescriptor(undefined, undefined,
        //    Extensible, Desc, Current).
        Self::validate_and_apply_property_descriptor(
            isolate,
            std::ptr::null_mut::<LookupIterator>(),
            extensible,
            desc,
            current,
            should_throw,
            property_name,
        )
    }

    /// ES6 9.1.6.3
    /// |it| can be NULL in cases where the ES spec passes |undefined| as the
    /// receiver. Exactly one of |it| and |property_name| must be provided.
    /// https://tc39.es/ecma262/#sec-validateandapplypropertydescriptor
    /// static
    pub unsafe fn validate_and_apply_property_descriptor(
        isolate: *mut Isolate,
        it: *mut LookupIterator,
        extensible: bool,
        desc: *mut PropertyDescriptor,
        current: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
        property_name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        // We either need a LookupIterator, or a property name.
        let desc_is_data_descriptor = PropertyDescriptor::is_data_descriptor(desc);
        let desc_is_accessor_descriptor = PropertyDescriptor::is_accessor_descriptor(desc);
        let desc_is_generic_descriptor = PropertyDescriptor::is_generic_descriptor(desc);
        // 1. (Assert)
        // 2. If current is undefined, then
        if PropertyDescriptor::is_empty(current) {
            // 2a. If extensible is false, return false.
            if !extensible {
                if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                    return just_move::<bool>(false);
                } else {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                                Isolate::factory(isolate),
                                MessageTemplate::DefineDisallowed,
                                if !it.is_null() { LookupIterator::get_name(it) } else { property_name },
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return nothing_bool();
                }
            }
            // 2c. If IsGenericDescriptor(Desc) or IsDataDescriptor(Desc) is true, then:
            // (This is equivalent to !is_accessor_descriptor(desc).)
            if !desc_is_accessor_descriptor {
                // 2c i. If O is not undefined, create an own data property named P of
                // object O whose [[Value]], [[Writable]], [[Enumerable]] and
                // [[Configurable]] attribute values are described by Desc. If the value
                // of an attribute field of Desc is absent, the attribute of the newly
                // created property is set to its default value.
                if !it.is_null() {
                    if !PropertyDescriptor::has_writable(desc) {
                        PropertyDescriptor::set_writable(desc, false);
                    }
                    if !PropertyDescriptor::has_enumerable(desc) {
                        PropertyDescriptor::set_enumerable(desc, false);
                    }
                    if !PropertyDescriptor::has_configurable(desc) {
                        PropertyDescriptor::set_configurable(desc, false);
                    }
                    let value = DirectHandle::<Object>::from_handle(if PropertyDescriptor::has_value(desc) {
                        Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(PropertyDescriptor::value(desc))
                    } else {
                        cast::<Handle<Undefined>, Handle<Object>, Object, Undefined>(
                            FactoryBase::<Factory>::undefined_value(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        )
                    });
                    let result = JSObject::define_own_property_ignore_attributes_object_direct_handle(
                        it,
                        value,
                        PropertyDescriptor::to_attributes(desc),
                        AccessorInfoHandling::DONT_FORCE_FIELD,
                        EnforceDefineSemantics::Set,
                    );
                    if result.is_null() {
                        return nothing_bool();
                    }
                }
            } else {
                // 2d. Else Desc must be an accessor Property Descriptor,
                // 2d i. If O is not undefined, create an own accessor property named P
                // of object O whose [[Get]], [[Set]], [[Enumerable]] and
                // [[Configurable]] attribute values are described by Desc. If the value
                // of an attribute field of Desc is absent, the attribute of the newly
                // created property is set to its default value.
                if !it.is_null() {
                    if !PropertyDescriptor::has_enumerable(desc) {
                        PropertyDescriptor::set_enumerable(desc, false);
                    }
                    if !PropertyDescriptor::has_configurable(desc) {
                        PropertyDescriptor::set_configurable(desc, false);
                    }
                    let getter = DirectHandle::<Object>::from_handle(if PropertyDescriptor::has_get(desc) {
                        Handle::<Object>::from_handle::<UnionHeapNumberFunctionTemplateInfo>(PropertyDescriptor::get(
                            desc,
                        ))
                    } else {
                        cast::<Handle<Null>, Handle<Object>, Object, Null>(FactoryBase::<Factory>::null_value(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ))
                    });
                    let setter = DirectHandle::<Object>::from_handle(if PropertyDescriptor::has_set(desc) {
                        Handle::<Object>::from_handle::<UnionHeapNumberFunctionTemplateInfo>(PropertyDescriptor::set(
                            desc,
                        ))
                    } else {
                        cast::<Handle<Null>, Handle<Object>, Object, Null>(FactoryBase::<Factory>::null_value(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ))
                    });
                    let result = JSObject::define_own_accessor_ignore_attributes(
                        it,
                        getter,
                        setter,
                        PropertyDescriptor::to_attributes(desc),
                    );
                    if result.is_null() {
                        return nothing_bool();
                    }
                }
            }
            // 2e. Return true.
            return just_move::<bool>(true);
        }
        // 3. If every field in Desc is absent, return true. (This also has a shortcut
        // not in the spec: if every field value matches the current value, return.)
        if (!PropertyDescriptor::has_enumerable(desc)
            || PropertyDescriptor::enumerable(desc) == PropertyDescriptor::enumerable(current))
            && (!PropertyDescriptor::has_configurable(desc)
                || PropertyDescriptor::configurable(desc) == PropertyDescriptor::configurable(current))
            && !PropertyDescriptor::has_value(desc)
            && (!PropertyDescriptor::has_writable(desc)
                || (PropertyDescriptor::has_writable(current)
                    && PropertyDescriptor::writable(current) == PropertyDescriptor::writable(desc)))
            && (!PropertyDescriptor::has_get(desc)
                || (PropertyDescriptor::has_get(current)
                    && Object::same_value(
                        PropertyDescriptor::get(current).deref_3().base,
                        PropertyDescriptor::get(desc).deref_3().base,
                    )))
            && (!PropertyDescriptor::has_set(desc)
                || (PropertyDescriptor::has_set(current)
                    && Object::same_value(
                        PropertyDescriptor::set(current).deref_3().base,
                        PropertyDescriptor::set(desc).deref_3().base,
                    )))
        {
            return just_move::<bool>(true);
        }
        // 4. If current.[[Configurable]] is false, then
        if !PropertyDescriptor::configurable(current) {
            // 4a. If Desc.[[Configurable]] is present and its value is true, return
            // false.
            if PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc) {
                return_failure!(isolate, get_should_throw(isolate, should_throw), it, property_name);
            }
            // 4b. If Desc.[[Enumerable]] is present and
            // ! SameValue(Desc.[[Enumerable]], current.[[Enumerable]]) is false, return
            // false.
            if PropertyDescriptor::has_enumerable(desc)
                && PropertyDescriptor::enumerable(desc) != PropertyDescriptor::enumerable(current)
            {
                return_failure!(isolate, get_should_throw(isolate, should_throw), it, property_name);
            }
        }
        let current_is_data_descriptor = PropertyDescriptor::is_data_descriptor(current);
        // 5. If ! IsGenericDescriptor(Desc) is true, no further validation is
        // required.
        if desc_is_generic_descriptor {
            // Nothing to see here.

            // 6. Else if ! SameValue(!IsDataDescriptor(current),
            // !is_data_descriptor(Desc)) is false, the
        } else if current_is_data_descriptor != desc_is_data_descriptor {
            // 6a. If current.[[Configurable]] is false, return false.
            if !PropertyDescriptor::configurable(current) {
                return_failure!(isolate, get_should_throw(isolate, should_throw), it, property_name);
            }
            // 6b. If IsDataDescriptor(current) is true, then:
            if current_is_data_descriptor {
                // 6b i. If O is not undefined, convert the property named P of object O
                // from a data property to an accessor property. Preserve the existing
                // values of the converted property's [[Configurable]] and [[Enumerable]]
                // attributes and set the rest of the property's attributes to their
                // default values.
                // --> Folded into step 9
            } else {
                // 6c i. If O is not undefined, convert the property named P of object O
                // from an accessor property to a data property. Preserve the existing
                // values of the converted property’s [[Configurable]] and [[Enumerable]]
                // attributes and set the rest of the property’s attributes to their
                // default values.
                // --> Folded into step 9
            }
            // 7. Else if IsDataDescriptor(current) and IsDataDescriptor(Desc) are both
            // true, then:
        } else if current_is_data_descriptor && desc_is_data_descriptor {
            // 7a. If current.[[Configurable]] is false and current.[[Writable]] is
            // false, then
            if !PropertyDescriptor::configurable(current) && !PropertyDescriptor::writable(current) {
                // 7a i. If Desc.[[Writable]] is present and Desc.[[Writable]] is true,
                // return false.
                if PropertyDescriptor::has_writable(desc) && PropertyDescriptor::writable(desc) {
                    return_failure!(isolate, get_should_throw(isolate, should_throw), it, property_name);
                }
                // 7a ii. If Desc.[[Value]] is present and SameValue(Desc.[[Value]],
                // current.[[Value]]) is false, return false.
                if PropertyDescriptor::has_value(desc) {
                    // We'll succeed applying the property, but the value is already the
                    // same and the property is read-only, so skip actually writing the
                    // property. Otherwise we may try to e.g., write to frozen elements.
                    if Object::same_value(
                        PropertyDescriptor::value(desc).deref_3().base,
                        PropertyDescriptor::value(current).deref_3().base,
                    ) {
                        return just_move::<bool>(true);
                    }
                    return_failure!(isolate, get_should_throw(isolate, should_throw), it, property_name);
                }
            }
        } else {
            // 8. Else,
            // 8a. Assert: ! IsAccessorDescriptor(current) and
            // ! is_accessor_descriptor(Desc) are both true.
            // 8b. If current.[[Configurable]] is false, then:
            if !PropertyDescriptor::configurable(current) {
                // 8a i. If Desc.[[Set]] is present and SameValue(Desc.[[Set]],
                // current.[[Set]]) is false, return false.
                if PropertyDescriptor::has_set(desc)
                    && !Object::same_value(
                        PropertyDescriptor::set(desc).deref_3().base,
                        PropertyDescriptor::set(current).deref_3().base,
                    )
                {
                    return_failure!(isolate, get_should_throw(isolate, should_throw), it, property_name);
                }
                // 8a ii. If Desc.[[Get]] is present and SameValue(Desc.[[Get]],
                // current.[[Get]]) is false, return false.
                if PropertyDescriptor::has_get(desc)
                    && !Object::same_value(
                        PropertyDescriptor::get(desc).deref_3().base,
                        PropertyDescriptor::get(current).deref_3().base,
                    )
                {
                    return_failure!(isolate, get_should_throw(isolate, should_throw), it, property_name);
                }
            }
        }
        // 9. If O is not undefined, then:
        if !it.is_null() {
            // 9a. For each field of Desc that is present, set the corresponding
            // attribute of the property named P of object O to the value of the field.
            let mut attrs = NONE;
            if PropertyDescriptor::has_enumerable(desc) {
                attrs = attrs | if PropertyDescriptor::enumerable(desc) { NONE } else { DONT_ENUM };
            } else {
                attrs = attrs | if PropertyDescriptor::enumerable(current) { NONE } else { DONT_ENUM };
            }
            if PropertyDescriptor::has_configurable(desc) {
                attrs = attrs | if PropertyDescriptor::configurable(desc) { NONE } else { DONT_DELETE };
            } else {
                attrs = attrs | if PropertyDescriptor::configurable(current) { NONE } else { DONT_DELETE };
            }
            if desc_is_data_descriptor || (desc_is_generic_descriptor && current_is_data_descriptor) {
                if PropertyDescriptor::has_writable(desc) {
                    attrs = attrs | if PropertyDescriptor::writable(desc) { NONE } else { READ_ONLY };
                } else {
                    attrs = attrs | if PropertyDescriptor::writable(current) { NONE } else { READ_ONLY };
                }
                let value = DirectHandle::<Object>::from_handle(if PropertyDescriptor::has_value(desc) {
                    Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(PropertyDescriptor::value(desc))
                } else if PropertyDescriptor::has_value(current) {
                    Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(PropertyDescriptor::value(current))
                } else {
                    cast::<Handle<Undefined>, Handle<Object>, Object, Undefined>(
                        FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                    )
                });
                return JSObject::define_own_property_ignore_attributes_object(
                    it,
                    value,
                    attrs,
                    should_throw,
                    AccessorInfoHandling::DONT_FORCE_FIELD,
                    EnforceDefineSemantics::Set,
                    StoreOrigin::Named,
                    if PropertyDescriptor::has_value(current) {
                        MaybeDirectHandle::<Object>::from_handle::<UnionHeapNumberBigInt>(PropertyDescriptor::value(
                            current,
                        ))
                    } else {
                        MaybeDirectHandle::<Object>::new()
                    },
                );
            } else {
                let getter = DirectHandle::<Object>::from_handle(if PropertyDescriptor::has_get(desc) {
                    Handle::<Object>::from_handle::<UnionHeapNumberFunctionTemplateInfo>(PropertyDescriptor::get(desc))
                } else if PropertyDescriptor::has_get(current) {
                    Handle::<Object>::from_handle::<UnionHeapNumberFunctionTemplateInfo>(PropertyDescriptor::get(
                        current,
                    ))
                } else {
                    cast::<Handle<Null>, Handle<Object>, Object, Null>(FactoryBase::<Factory>::null_value(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    ))
                });
                let setter = DirectHandle::<Object>::from_handle(if PropertyDescriptor::has_set(desc) {
                    Handle::<Object>::from_handle::<UnionHeapNumberFunctionTemplateInfo>(PropertyDescriptor::set(desc))
                } else if PropertyDescriptor::has_set(current) {
                    Handle::<Object>::from_handle::<UnionHeapNumberFunctionTemplateInfo>(PropertyDescriptor::set(
                        current,
                    ))
                } else {
                    cast::<Handle<Null>, Handle<Object>, Object, Null>(FactoryBase::<Factory>::null_value(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    ))
                });
                let result = JSObject::define_own_accessor_ignore_attributes(it, getter, setter, attrs);
                if result.is_null() {
                    return nothing_bool();
                }
            }
        }
        // 10. Return true.
        just_move::<bool>(true)
    }

    /// ES6 7.3.4 (when passed kDontThrow)
    pub unsafe fn create_data_property(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        Self::create_data_property_property_key(
            isolate,
            object,
            {
                rt::local!(v = PropertyKey::construct_direct_handle(isolate, key));
                *v
            },
            value,
            should_throw,
        )
    }

    pub unsafe fn create_data_property_js_any(
        isolate: *mut Isolate,
        object: DirectHandle<UnionHeapNumberBigInt>,
        mut key: PropertyKey,
        value: DirectHandle<Object>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if !is_js_receiver(object.deref_3().base) {
            return Object::cannot_create_property(
                isolate,
                object,
                DirectHandle::<Object>::from_direct_handle_name(PropertyKey::get_name(&raw mut key, isolate)),
                should_throw,
            );
        }
        Self::create_data_property_property_key(
            isolate,
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<Self>, Self, UnionHeapNumberBigInt>(object),
            key,
            value,
            should_throw,
        )
    }

    pub unsafe fn create_data_property_property_key(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mut key: PropertyKey,
        value: DirectHandle<Object>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if is_js_object_heap_object(object.deref().base) {
            // Shortcut.
            return JSObject::create_data_property(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(object),
                key,
                value,
                should_throw,
            );
        }
        let mut new_desc = PropertyDescriptor::new();
        PropertyDescriptor::set_value(
            &raw mut new_desc,
            cast::<DirectHandle<Object>, DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(value),
        );
        PropertyDescriptor::set_writable(&raw mut new_desc, true);
        PropertyDescriptor::set_enumerable(&raw mut new_desc, true);
        PropertyDescriptor::set_configurable(&raw mut new_desc, true);
        Self::define_own_property(
            isolate,
            object,
            DirectHandle::<Object>::from_direct_handle_name(PropertyKey::get_name(&raw mut key, isolate)),
            &raw mut new_desc,
            should_throw,
        )
    }

    /// Add private fields to the receiver, ignoring extensibility and the
    /// traps. The caller should check that the private field does not already
    /// exist on the receiver before calling this method.
    pub unsafe fn add_private_field(
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        loop {
            match LookupIterator::state(it) {
                LookupIteratorState::WASM_OBJECT => {
                    return_failure!(isolate, ShouldThrow::ThrowOnError);
                }
                LookupIteratorState::JSPROXY
                | LookupIteratorState::MODULE_NAMESPACE
                | LookupIteratorState::DATA
                | LookupIteratorState::INTERCEPTOR
                | LookupIteratorState::ACCESSOR
                | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                    unreachable!();
                }
                LookupIteratorState::ACCESS_CHECK => {
                    if !LookupIterator::has_access(it) {
                        if Isolate::report_failed_access_check(
                            LookupIterator::isolate(it),
                            LookupIterator::get_holder::<JSObject>(it),
                        )
                        .is_empty()
                        {
                            return nothing_bool();
                        }
                        unreachable!();
                    }
                }
                LookupIteratorState::TRANSITION | LookupIteratorState::NOT_FOUND => {
                    return Object::transition_and_write_data_property(
                        it,
                        value,
                        NONE,
                        should_throw,
                        StoreOrigin::MaybeKeyed,
                    );
                }
            }
            LookupIterator::next(it);
        }
    }

    pub unsafe fn get_own_property_descriptor_isolate(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
    ) -> Maybe<bool> {
        rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>(isolate, key));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                *lookup_key,
                LookupIteratorConfiguration::OWN
            )
        );
        Self::get_own_property_descriptor(it, desc)
    }
}

pub unsafe fn get_property_descriptor_with_interceptor(
    it: *mut LookupIterator,
    desc: *mut PropertyDescriptor,
) -> Maybe<bool> {
    let mut interceptor = DirectHandle::<InterceptorInfo>::new();
    while matches!(LookupIterator::state(it), LookupIteratorState::ACCESS_CHECK) {
        if LookupIterator::has_access(it) {
            LookupIterator::next(it);
        } else {
            interceptor = LookupIterator::get_interceptor_for_failed_access_check(it);
            if interceptor.is_null() {
                LookupIterator::restart(it);
                return just_move::<bool>(false);
            }
            check!(!interceptor.is_null(), c"!interceptor.is_null()");
            break;
        }
    }
    if matches!(LookupIterator::state(it), LookupIteratorState::INTERCEPTOR) {
        interceptor = LookupIterator::get_interceptor(it);
    }
    if interceptor.is_null() {
        return just_move::<bool>(false);
    }
    let isolate = LookupIterator::isolate(it);
    if !InterceptorInfo::has_descriptor(interceptor.arrow().arrow().arrow()) {
        return just_move::<bool>(false);
    }
    let holder = LookupIterator::get_holder::<JSObject>(it);
    rt::object!(args = PropertyCallbackArguments::construct(isolate, LookupIterator::get_holder_for_api(it)));
    let result: Handle<UnionHeapNumberBigInt> =
        if LookupIterator::is_element_with_object(it, <Tagged<JSReceiver>>::from_tagged::<JSObject>(holder.deref())) {
            PropertyCallbackArguments::call_indexed_descriptor(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
            )
        } else {
            PropertyCallbackArguments::call_named_descriptor(args, isolate, interceptor, LookupIterator::name(it))
        };
    // An exception was thrown in the interceptor. Propagate.
    if Isolate::has_exception(isolate) {
        return nothing_bool();
    }
    if !result.base.is_null() {
        // Request was successfully intercepted, try to set the property
        // descriptor.
        let is_descriptor = PropertyDescriptor::to_property_descriptor(isolate, result, desc);
        return if is_descriptor { just_move::<bool>(true) } else { nothing_bool() };
    }
    LookupIterator::next(it);
    just_move::<bool>(false)
}

impl JSReceiver {
    /// ES6 9.1.5.1
    /// Returns true on success, false if the property didn't exist, nothing if
    /// an exception was thrown.
    /// static
    pub unsafe fn get_own_property_descriptor(it: *mut LookupIterator, desc: *mut PropertyDescriptor) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        // "Virtual" dispatch.
        if LookupIterator::is_found(it) && is_js_proxy_heap_object(LookupIterator::get_holder::<Self>(it).deref().base)
        {
            return JSProxy::get_own_property_descriptor(
                isolate,
                LookupIterator::get_holder::<JSProxy>(it),
                LookupIterator::get_name(it),
                desc,
            );
        }
        let intercepted = get_property_descriptor_with_interceptor(it, desc);
        maybe_return!(intercepted, nothing_bool());
        if Maybe::<bool>::from_just(&raw const intercepted) {
            return just_move::<bool>(true);
        }
        // Request was not intercepted, continue as normal.
        // 1. (Assert)
        // 2. If O does not have an own property with key P, return undefined.
        let maybe = Self::get_property_attributes(it);
        maybe_return!(maybe, nothing_bool());
        let attrs = Maybe::<u32>::from_just(&raw const maybe);
        if attrs == ABSENT {
            return just_move::<bool>(false);
        }
        // 3. Let D be a newly created Property Descriptor with no fields.
        // 4. Let X be O's own property whose key is P.
        let mut accessors = DirectHandle::<Object>::new();
        if matches!(LookupIterator::state(it), LookupIteratorState::ACCESSOR) {
            accessors = LookupIterator::get_accessors(it);
        }
        // 5. If X is a data property, then
        if accessors.is_null() || !is_accessor_pair(accessors.deref_object()) {
            // 5a. Set D.[[Value]] to the value of X's [[Value]] attribute.
            let maybe_value: MaybeHandle<UnionHeapNumberBigInt> = if accessors.is_null() {
                cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                    Object::get_property(it, false),
                )
            } else {
                Object::get_property_with_accessor_with_info(
                    it,
                    cast::<DirectHandle<Object>, DirectHandle<AccessorInfo>, AccessorInfo, Object>(accessors),
                )
            };
            let mut value = DirectHandle::<UnionHeapNumberBigInt>::new();
            if !maybe_value.to_handle_direct_handle(&raw mut value) {
                return nothing_bool();
            }
            PropertyDescriptor::set_value(desc, value);
            // 5b. Set D.[[Writable]] to the value of X's [[Writable]] attribute
            PropertyDescriptor::set_writable(desc, (attrs & READ_ONLY) == 0);
        } else {
            // 6. Else X is an accessor property, so
            let accessor_pair =
                cast::<DirectHandle<Object>, DirectHandle<AccessorPair>, AccessorPair, Object>(accessors);
            let holder_realm = DirectHandle::<NativeContext>::with_object(
                *optional::<Tagged<NativeContext>>::value_mut_3(&mut Self::get_creation_context(
                    LookupIterator::get_holder::<Self>(it).arrow().arrow().arrow(),
                )),
                isolate,
            );
            // 6a. Set D.[[Get]] to the value of X's [[Get]] attribute.
            PropertyDescriptor::set_get(
                desc,
                DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_handle_js_any(AccessorPair::get_component(
                    isolate,
                    holder_realm,
                    accessor_pair,
                    AccessorComponent::ACCESSOR_GETTER,
                )),
            );
            // 6b. Set D.[[Set]] to the value of X's [[Set]] attribute.
            PropertyDescriptor::set_set(
                desc,
                DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_handle_js_any(AccessorPair::get_component(
                    isolate,
                    holder_realm,
                    accessor_pair,
                    AccessorComponent::ACCESSOR_SETTER,
                )),
            );
        }
        // 7. Set D.[[Enumerable]] to the value of X's [[Enumerable]] attribute.
        PropertyDescriptor::set_enumerable(desc, (attrs & DONT_ENUM) == 0);
        // 8. Set D.[[Configurable]] to the value of X's [[Configurable]] attribute.
        PropertyDescriptor::set_configurable(desc, (attrs & DONT_DELETE) == 0);
        // 9. Return D.
        just_move::<bool>(true)
    }

    /// ES6 7.3.14 (when passed kDontThrow)
    /// 'level' must be SEALED or FROZEN.
    pub unsafe fn set_integrity_level(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        level_: PropertyAttributes,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if is_js_object_heap_object(receiver.deref().base) {
            let object = cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(receiver);
            if !JSObject::has_sloppy_arguments_elements(object.arrow().arrow().arrow())
                && !is_js_module_namespace_heap_object(object.deref().base)
            {
                // Fast path.
                // Prevent memory leaks by not adding unnecessary transitions.
                let test = JSObject::test_integrity_level(isolate, object, level_);
                maybe_return!(test, nothing_bool());
                if Maybe::<bool>::from_just(&raw const test) {
                    return test;
                }
                if level_ == SEALED {
                    return JSObject::prevent_extensions_with_transition::<4>(isolate, object, should_throw);
                } else {
                    return JSObject::prevent_extensions_with_transition::<5>(isolate, object, should_throw);
                }
            }
        }
        maybe_return!(Self::prevent_extensions(isolate, receiver, should_throw), nothing_bool());
        let mut keys = DirectHandle::<FixedArray>::new();
        assign_return_on_exception_3!(&raw mut keys, Self::own_property_keys(isolate, receiver));
        let mut no_conf = PropertyDescriptor::new();
        PropertyDescriptor::set_configurable(&raw mut no_conf, false);
        let mut no_conf_no_write = PropertyDescriptor::new();
        PropertyDescriptor::set_configurable(&raw mut no_conf_no_write, false);
        PropertyDescriptor::set_writable(&raw mut no_conf_no_write, false);
        let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            keys.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        if level_ == SEALED {
            for i in 0..keys_len {
                let key = DirectHandle::<Object>::with_object_object(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    isolate,
                );
                maybe_return!(
                    Self::define_own_property(
                        isolate,
                        receiver,
                        key,
                        &raw mut no_conf,
                        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)
                    ),
                    nothing_bool()
                );
            }
            return just_move::<bool>(true);
        }
        for i in 0..keys_len {
            let key = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                isolate,
            );
            let mut current_desc = PropertyDescriptor::new();
            let owned = Self::get_own_property_descriptor_isolate(isolate, receiver, key, &raw mut current_desc);
            maybe_return!(owned, nothing_bool());
            if Maybe::<bool>::from_just(&raw const owned) {
                let mut desc = *if PropertyDescriptor::is_accessor_descriptor(&raw mut current_desc) {
                    &raw mut no_conf
                } else {
                    &raw mut no_conf_no_write
                };
                maybe_return!(
                    Self::define_own_property(
                        isolate,
                        receiver,
                        key,
                        &raw mut desc,
                        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)
                    ),
                    nothing_bool()
                );
            }
        }
        just_move::<bool>(true)
    }
}

pub unsafe fn generic_test_integrity_level(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    level_: PropertyAttributes,
) -> Maybe<bool> {
    let extensible = JSReceiver::is_extensible(isolate, receiver);
    maybe_return!(extensible, nothing_bool());
    if Maybe::<bool>::from_just(&raw const extensible) {
        return just_move::<bool>(false);
    }
    let mut keys = DirectHandle::<FixedArray>::new();
    assign_return_on_exception_3!(&raw mut keys, JSReceiver::own_property_keys(isolate, receiver));
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        keys.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    for i in 0..keys_len {
        let key = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            isolate,
        );
        let mut current_desc = PropertyDescriptor::new();
        let owned = JSReceiver::get_own_property_descriptor_isolate(isolate, receiver, key, &raw mut current_desc);
        maybe_return!(owned, nothing_bool());
        if Maybe::<bool>::from_just(&raw const owned) {
            if PropertyDescriptor::configurable(&raw const current_desc) {
                return just_move::<bool>(false);
            }
            if level_ == FROZEN
                && PropertyDescriptor::is_data_descriptor(&raw mut current_desc)
                && PropertyDescriptor::writable(&raw const current_desc)
            {
                return just_move::<bool>(false);
            }
        }
    }
    just_move::<bool>(true)
}

impl JSReceiver {
    /// ES6 7.3.15
    /// 'level' must be SEALED or FROZEN.
    pub unsafe fn test_integrity_level(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        level_: PropertyAttributes,
    ) -> Maybe<bool> {
        if !is_custom_elements_receiver_map(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject)) {
            return JSObject::test_integrity_level(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(receiver),
                level_,
            );
        }
        generic_test_integrity_level(isolate, receiver, level_)
    }

    /// ES6 [[PreventExtensions]] (when passed kDontThrow)
    pub unsafe fn prevent_extensions(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if is_js_proxy_heap_object(object.deref().base) {
            return JSProxy::prevent_extensions(
                cast::<DirectHandle<Self>, DirectHandle<JSProxy>, JSProxy, Self>(object),
                should_throw,
            );
        }
        if is_wasm_object_heap_object(object.deref().base) {
            return_failure!(isolate, ShouldThrow::ThrowOnError);
        }
        JSObject::prevent_extensions(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(object),
            should_throw,
        )
    }

    pub unsafe fn is_extensible(isolate: *mut Isolate, object: DirectHandle<Self>) -> Maybe<bool> {
        if is_js_proxy_heap_object(object.deref().base) {
            return JSProxy::is_extensible(cast::<DirectHandle<Self>, DirectHandle<JSProxy>, JSProxy, Self>(object));
        }
        if is_wasm_object_heap_object(object.deref().base) {
            return just_move::<bool>(false);
        }
        just_move::<bool>(JSObject::is_extensible(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(object),
        ))
    }

    /// ES6 section 7.1.1 ToPrimitive
    pub unsafe fn to_primitive_direct_handle(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeDirectHandle<Object> {
        let mut exotic_to_prim = DirectHandle::<Object>::new();
        if !Object::get_method(
            isolate,
            receiver,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_primitive_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .to(&raw mut exotic_to_prim)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_undefined_object(exotic_to_prim.deref_object()) {
            let hint_string = DirectHandle::<Object>::from_direct_handle(Factory::to_primitive_hint_string(
                Isolate::factory(isolate),
                hint,
            ));
            let mut result = DirectHandle::<Object>::new();
            assign_return_on_exception!(
                &raw mut result,
                Execution::call(
                    isolate,
                    exotic_to_prim,
                    DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
                    ConstVector::<DirectHandle<Object>>::with_data(&raw const hint_string, 1)
                )
            );
            if is_primitive(result.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(result);
            }
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::CannotConvertToPrimitive)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        Self::ordinary_to_primitive_direct_handle(
            isolate,
            receiver,
            if matches!(hint, ToPrimitiveHint::String) {
                OrdinaryToPrimitiveHint::String
            } else {
                OrdinaryToPrimitiveHint::Number
            },
        )
    }

    pub unsafe fn to_primitive_handle(
        isolate: *mut Isolate,
        receiver: Handle<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeHandle<Object> {
        let mut exotic_to_prim = DirectHandle::<Object>::new();
        if !Object::get_method(
            isolate,
            DirectHandle::<Self>::from_handle(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_primitive_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .to(&raw mut exotic_to_prim)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_undefined_object(exotic_to_prim.deref_object()) {
            let hint_string = DirectHandle::<Object>::from_direct_handle(Factory::to_primitive_hint_string(
                Isolate::factory(isolate),
                hint,
            ));
            let mut result = Handle::<Object>::new();
            if !Execution::call(
                isolate,
                exotic_to_prim,
                DirectHandle::<Object>::from_handle_js_receiver(receiver),
                ConstVector::<DirectHandle<Object>>::with_data(&raw const hint_string, 1),
            )
            .to(&raw mut result)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if is_primitive(result.deref_object()) {
                return MaybeHandle::from_handle::<Object>(result);
            }
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::CannotConvertToPrimitive)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        Self::ordinary_to_primitive_handle(
            isolate,
            DirectHandle::<Self>::from_handle(receiver),
            if matches!(hint, ToPrimitiveHint::String) {
                OrdinaryToPrimitiveHint::String
            } else {
                OrdinaryToPrimitiveHint::Number
            },
        )
    }

    /// ES6 section 7.1.1.1 OrdinaryToPrimitive
    pub unsafe fn ordinary_to_primitive_direct_handle(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        hint: OrdinaryToPrimitiveHint,
    ) -> MaybeDirectHandle<Object> {
        let mut method_names = rt::room!([DirectHandle<String>; 2]);
        rt::construct_array(
            &raw mut method_names as *mut DirectHandle<String>,
            rt::len(&raw const method_names),
            |e_1| *e_1 = DirectHandle::<String>::new(),
        );
        match hint {
            OrdinaryToPrimitiveHint::Number => {
                method_names[0] =
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::value_of_string::<
                        Isolate,
                    >(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>));
                method_names[1] = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::to_string_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            OrdinaryToPrimitiveHint::String => {
                method_names[0] = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::to_string_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                method_names[1] =
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::value_of_string::<
                        Isolate,
                    >(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>));
            }
        }
        for name in rt::values_in(&raw const method_names) {
            let mut method = DirectHandle::<Object>::new();
            assign_return_on_exception!(
                &raw mut method,
                Self::get_property(isolate, receiver, DirectHandle::<Name>::from_direct_handle(name))
            );
            if is_callable(method.deref_object()) {
                let mut result = DirectHandle::<Object>::new();
                assign_return_on_exception!(
                    &raw mut result,
                    Execution::call(
                        isolate,
                        method,
                        DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
                        ConstVector::<DirectHandle<Object>>::new()
                    )
                );
                if is_primitive(result.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle(result);
                }
            }
        }
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::CannotConvertToPrimitive)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    pub unsafe fn ordinary_to_primitive_handle(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        hint: OrdinaryToPrimitiveHint,
    ) -> MaybeHandle<Object> {
        let mut method_names = rt::room!([DirectHandle<String>; 2]);
        rt::construct_array(
            &raw mut method_names as *mut DirectHandle<String>,
            rt::len(&raw const method_names),
            |e_1| *e_1 = DirectHandle::<String>::new(),
        );
        match hint {
            OrdinaryToPrimitiveHint::Number => {
                method_names[0] =
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::value_of_string::<
                        Isolate,
                    >(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>));
                method_names[1] = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::to_string_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            OrdinaryToPrimitiveHint::String => {
                method_names[0] = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::to_string_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                method_names[1] =
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::value_of_string::<
                        Isolate,
                    >(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>));
            }
        }
        for name in rt::values_in(&raw const method_names) {
            let mut method = DirectHandle::<Object>::new();
            if !Self::get_property(isolate, receiver, DirectHandle::<Name>::from_direct_handle(name))
                .to_direct_handle(&raw mut method)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if is_callable(method.deref_object()) {
                let mut result = Handle::<Object>::new();
                if !Execution::call(
                    isolate,
                    method,
                    DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
                    ConstVector::<DirectHandle<Object>>::new(),
                )
                .to(&raw mut result)
                {
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
                if is_primitive(result.deref_object()) {
                    return MaybeHandle::from_handle::<Object>(result);
                }
            }
        }
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::CannotConvertToPrimitive)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
}

pub unsafe fn fast_get_own_values_or_entries(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    get_entries: bool,
    result: *mut Handle<FixedArray>,
) -> Maybe<bool> {
    let map = DirectHandle::<Map>::with_object(
        HeapObject::map(
            cast::<Tagged<JSReceiver>, Tagged<JSReceiver>, JSReceiver, JSReceiver>(receiver.deref()).arrow()
                as *const HeapObject,
        ),
        isolate,
    );
    if !is_js_object_map(map.deref()) {
        return just_move::<bool>(false);
    }
    if !Map::only_has_simple_properties(map.arrow().arrow().arrow()) {
        return just_move::<bool>(false);
    }
    let object = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(receiver.deref()),
        isolate,
    );
    let mut descriptors =
        DirectHandle::<DescriptorArray>::with_object(Map::instance_descriptors(map.arrow().arrow().arrow()), isolate);
    let number_of_own_descriptors = Map::number_of_own_descriptors(map.arrow().arrow().arrow()) as u32;
    let object_2 = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
    let number_of_own_elements: usize = ((**(object_2 as *const *const ElementsAccessorVtable)).get_capacity)(
        object_2,
        rt::same_bytes(object.deref()),
        rt::same_bytes(JSObject::elements(object.arrow().arrow().arrow())),
    );
    if number_of_own_elements.wrapping_add(number_of_own_descriptors as usize) > FixedArray::MAX_LENGTH as usize {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayLength)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return nothing_bool();
    }
    // The static cast is safe after the range check right above.
    let values_or_entries = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        number_of_own_descriptors.wrapping_add(number_of_own_elements as u32),
        AllocationType::Young,
        AllocationHint::new(),
    );
    let mut count: u32 = 0;
    if JSObject::elements(object.arrow().arrow().arrow()).base.base.ne(ReadOnlyRoots::from_isolate(isolate)
        .empty_fixed_array()
        .base
        .base
        .base)
    {
        let object_3 = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
        if ((**(object_3 as *const *const ElementsAccessorVtable)).collect_values_or_entries)(
            object_3,
            isolate,
            rt::same_bytes(object),
            rt::same_bytes(DirectHandle::<FixedArray>::from_handle(values_or_entries)),
            number_of_own_elements as u32,
            get_entries,
            &raw mut count,
            ENUMERABLE_STRINGS,
        )
        .is_empty()
        {
            return nothing_bool();
        }
    }
    // We may have already lost stability, if collect_values_or_entries had
    // side-effects.
    let mut stable =
        map.deref().base.base.eq(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).base.base);
    if stable {
        DirectHandle::<DescriptorArray>::set_value::<Tagged<DescriptorArray>>(
            &raw mut descriptors,
            Map::instance_descriptors(map.arrow().arrow().arrow()),
        );
    }
    let mut range = InternalIndexRange::new(number_of_own_descriptors as usize);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let index = InternalIndex::deref(&raw mut begin);
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            let next_key = DirectHandle::<Name>::with_object(
                DescriptorArray::get_key(descriptors.arrow().arrow().arrow(), index),
                isolate,
            );
            if !is_string_heap_object(next_key.deref().base) {
                break 'next;
            }
            let mut prop_value = DirectHandle::<Object>::new();
            // Directly decode from the descriptor array if |from| did not change shape.
            if stable {
                let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), index);
                if !details.is_enumerable() {
                    break 'next;
                }
                if matches!(details.kind(), PropertyKind::Data) {
                    if matches!(details.location(), PropertyLocation::Descriptor) {
                        prop_value = direct_handle_tagged::<TaggedObject, Object>(
                            DescriptorArray::get_strong_value(descriptors.arrow().arrow().arrow(), index),
                            isolate,
                        );
                    } else {
                        let representation = details.representation();
                        let field_index = FieldIndex::for_details(map.deref(), details);
                        prop_value = DirectHandle::<Object>::from_handle_js_any(JSObject::fast_property_at(
                            isolate,
                            object,
                            representation,
                            field_index,
                        ));
                    }
                } else {
                    rt::local!(
                        it = LookupIterator::construct(
                            isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                            next_key,
                            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                        )
                    );
                    assign_return_on_exception_2!(&raw mut prop_value, Object::get_property(it, false));
                    stable = HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject)
                        .base
                        .base
                        .eq(map.deref().base.base);
                    DirectHandle::<DescriptorArray>::set_value::<Tagged<DescriptorArray>>(
                        &raw mut descriptors,
                        Map::instance_descriptors(map.arrow().arrow().arrow()),
                    );
                }
            } else {
                // If the map did change, do a slower lookup. We are still guaranteed that
                // the object has a simple shape, and that the key is a name.
                rt::local!(
                    it = LookupIterator::construct(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                        next_key,
                        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                    )
                );
                if !LookupIterator::is_found(it) {
                    break 'next;
                }
                if !LookupIterator::is_enumerable(it) {
                    break 'next;
                }
                assign_return_on_exception_2!(&raw mut prop_value, Object::get_property(it, false));
            }
            if get_entries {
                prop_value = make_entry_pair_object(
                    isolate,
                    DirectHandle::<Object>::from_direct_handle_name(next_key),
                    prop_value,
                );
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                values_or_entries.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                count,
                prop_value.deref_object(),
                DEFAULT_MODE,
            );
            count = count.wrapping_add(1);
        }
        InternalIndex::inc(&raw mut begin);
    }
    *result = FixedArray::right_trim_or_empty_handle(isolate, values_or_entries, count);
    just_move::<bool>(true)
}

pub unsafe fn get_own_values_or_entries(
    isolate: *mut Isolate,
    object: DirectHandle<JSReceiver>,
    filter: PropertyFilter,
    try_fast_path: bool,
    get_entries: bool,
) -> MaybeDirectHandle<FixedArray> {
    let mut values_or_entries = Handle::<FixedArray>::new();
    if try_fast_path && filter == ENUMERABLE_STRINGS {
        let fast_values_or_entries =
            fast_get_own_values_or_entries(isolate, object, get_entries, &raw mut values_or_entries);
        if fast_values_or_entries.is_nothing() {
            return MaybeDirectHandle::new();
        }
        if Maybe::<bool>::from_just(&raw const fast_values_or_entries) {
            return MaybeDirectHandle::from_handle::<FixedArray>(values_or_entries);
        }
    }
    let key_filter = filter & !ONLY_ENUMERABLE;
    let mut keys = DirectHandle::<FixedArray>::new();
    if !KeyAccumulator::get_keys_isolate(
        isolate,
        object,
        KeyCollectionMode::OwnOnly,
        key_filter,
        GetKeysConversion::ConvertToString,
        false,
        false,
    )
    .to_direct_handle(&raw mut keys)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        keys.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    values_or_entries = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        keys_len,
        AllocationType::Young,
        AllocationHint::new(),
    );
    let mut length: u32 = 0;
    for i in 0..keys_len {
        let key = DirectHandle::<Name>::with_object(
            cast::<TaggedObject, Tagged<Name>, Name, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )),
            isolate,
        );
        if (filter & ONLY_ENUMERABLE) as i32 != 0 {
            let mut descriptor = PropertyDescriptor::new();
            let did_get_descriptor = JSReceiver::get_own_property_descriptor_isolate(
                isolate,
                object,
                DirectHandle::<Object>::from_direct_handle_name(key),
                &raw mut descriptor,
            );
            maybe_return!(did_get_descriptor, MaybeDirectHandle::<FixedArray>::new());
            if !Maybe::<bool>::from_just(&raw const did_get_descriptor)
                || !PropertyDescriptor::enumerable(&raw const descriptor)
            {
                continue;
            }
        }
        let mut value = DirectHandle::<Object>::new();
        if !Object::get_property_or_element(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
            key,
        )
        .to_direct_handle(&raw mut value)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if get_entries {
            let entry_storage = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                2,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                entry_storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                TaggedObject::from_tagged_impl(key.deref().base.base),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                entry_storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                1,
                value.deref_object(),
                DEFAULT_MODE,
            );
            value = DirectHandle::<Object>::from_handle_js_array(Factory::new_js_array_with_elements_u32(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(entry_storage),
                ElementsKind::PACKED_ELEMENTS,
                2,
                AllocationType::Young,
            ));
        }
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            values_or_entries.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            length,
            value.deref_object(),
            DEFAULT_MODE,
        );
        length = length.wrapping_add(1);
    }
    MaybeDirectHandle::from_handle::<FixedArray>(FixedArray::right_trim_or_empty_handle(
        isolate,
        values_or_entries,
        length,
    ))
}

impl JSReceiver {
    pub unsafe fn get_own_values(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        filter: PropertyFilter,
        try_fast_path: bool,
    ) -> MaybeDirectHandle<FixedArray> {
        get_own_values_or_entries(isolate, object, filter, try_fast_path, false)
    }

    pub unsafe fn get_own_entries(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        filter: PropertyFilter,
        try_fast_path: bool,
    ) -> MaybeDirectHandle<FixedArray> {
        get_own_values_or_entries(isolate, object, filter, try_fast_path, true)
    }

    pub unsafe fn set_prototype(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        value: DirectHandle<Object>,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if is_wasm_object_heap_object(object.deref().base) {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::WasmObjectsAreOpaque)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return nothing_bool();
            }
        }
        if is_js_proxy_heap_object(object.deref().base) {
            if !is_js_receiver(value.deref_object()) && !is_null_object(value.deref_object()) {
                if matches!(should_throw, ShouldThrow::DontThrow) {
                    return just_move::<bool>(false);
                } else {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            Factory::new_type_error_with_args_object(
                                Isolate::factory(isolate),
                                MessageTemplate::ProtoObjectOrNull,
                                value,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return nothing_bool();
                }
            }
            return JSProxy::set_prototype(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSProxy>, JSProxy, Self>(object),
                cast::<DirectHandle<Object>, DirectHandleNullJSPrototype, Union<Self, Null>, Object>(value),
                from_javascript,
                should_throw,
            );
        }
        JSObject::set_prototype(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<JSObject>, JSObject, Self>(object),
            value,
            from_javascript,
            should_throw,
        )
    }

    pub unsafe fn has_proxy_in_prototype(this: *mut Self, isolate: *mut Isolate) -> bool {
        {
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    isolate,
                    <Tagged<Self>>::from_ptr(this),
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !PrototypeIterator::is_at_end(iter) {
                if is_js_proxy_heap_object(
                    PrototypeIterator::get_current::<TaggedJSPrototype, Union<Self, Null>>(iter).base,
                ) {
                    return true;
                }
                PrototypeIterator::advance_ignoring_proxies(iter);
            }
        }
        false
    }

    /// TC39 "Dynamic Code Brand Checks"
    pub unsafe fn is_code_like(this: *const Self, isolate: *mut Isolate) -> bool {
        let maybe_constructor = Map::get_constructor(HeapObject::map(this as *const HeapObject).arrow());
        if !is_js_function(maybe_constructor) {
            return false;
        }
        if !SharedFunctionInfo::is_api_function(
            JSFunction::shared(cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(maybe_constructor).arrow())
                .arrow(),
        ) {
            return false;
        }
        let instance_template = TaggedObject::from_tagged_impl(
            FunctionTemplateInfo::get_instance_template(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(
                        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(maybe_constructor).arrow(),
                    )
                    .arrow(),
                )
                .arrow(),
            )
            .base
            .base,
        );
        if is_undefined_object(instance_template) {
            return false;
        }
        ObjectTemplateInfo::code_like(
            cast::<TaggedObject, Tagged<ObjectTemplateInfo>, ObjectTemplateInfo, Object>(instance_template).arrow(),
        )
    }
}

impl JSObject {
    pub unsafe fn make(
        constructor: DirectHandle<JSFunction>,
        new_target: DirectHandle<JSReceiver>,
        site: DirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> MaybeHandle<Self> {
        // If called through new, new.target can be:
        // - a subclass of constructor,
        // - a proxy wrapper around constructor, or
        // - the constructor itself.
        // If called through Reflect.construct, it's guaranteed to be a constructor.
        let isolate = Isolate::Current();
        let mut initial_map = DirectHandle::<Map>::new();
        if !JSFunction::get_derived_map(isolate, constructor, new_target).to_direct_handle(&raw mut initial_map) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let result = Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            initial_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(site),
            new_js_object_type,
        );
        MaybeHandle::from_handle::<Self>(result)
    }

    pub unsafe fn new_with_map(
        isolate: *mut Isolate,
        initial_map: DirectHandle<Map>,
        site: DirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> MaybeDirectHandle<Self> {
        let result = DirectHandle::<Self>::from_handle(Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            initial_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(site),
            new_js_object_type,
        ));
        MaybeDirectHandle::from_direct_handle(result)
    }

    /// 9.1.12 object_create ( proto [ , internalSlotsList ] )
    /// Notice: This is NOT 19.1.2.2 Object.create ( O, Properties )
    pub unsafe fn object_create(
        isolate: *mut Isolate,
        prototype: DirectHandleNullJSPrototype,
    ) -> MaybeDirectHandle<Self> {
        // Generate the map with the specified {prototype} based on the Object
        // function's initial map from the current native context.
        let map = Map::get_object_create_map(isolate, prototype);
        // Actually allocate the object.
        MaybeDirectHandle::from_handle::<Self>(Factory::new_fast_or_slow_js_object_from_map(
            Isolate::factory(isolate),
            map,
        ))
    }
}

impl JSArray {
    #[inline(never)]
    pub unsafe fn has_read_only_length_slow_path(array: DirectHandle<Self>) -> bool {
        // Look at the object.
        let isolate = Isolate::Current();
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(array),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(array),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        let _cmp = cmp_eq_impl_lookup_iterator_state(LookupIteratorState::ACCESSOR, LookupIterator::state(it));
        rt::check!(_cmp, v8_fatal, c"LookupIterator::ACCESSOR == it.state()");
        LookupIterator::is_read_only(it)
    }
}

impl JSObject {
    #[inline(never)]
    pub unsafe fn make_elements_writable(isolate: *mut Isolate, object: DirectHandle<Self>) {
        let raw_elems = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(Self::elements(
            object.arrow().arrow().arrow(),
        ));
        let elems = DirectHandle::<FixedArray>::with_object(raw_elems, isolate);
        let writable_elems = DirectHandle::<FixedArray>::from_handle(Factory::copy_fixed_array_with_map(
            Isolate::factory(isolate),
            elems,
            DirectHandle::<Map>::from_handle(FactoryBase::<Factory>::fixed_array_map(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            AllocationType::Young,
        ));
        Self::set_elements(
            object.arrow().arrow().arrow(),
            <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(writable_elems.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

/// For FATAL in JSObject::get_header_size
pub unsafe fn non_api_instance_type_to_string(instance_type: InstanceType) -> *const i8 {
    match instance_type {
        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => return c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
        instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            return c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => return c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
        instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            return c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            return c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            return c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::SEQ_TWO_BYTE_STRING_TYPE => return c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
        instance_types::CONS_TWO_BYTE_STRING_TYPE => return c"CONS_TWO_BYTE_STRING_TYPE".as_ptr(),
        instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => return c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
        instance_types::SLICED_TWO_BYTE_STRING_TYPE => return c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr(),
        instance_types::THIN_TWO_BYTE_STRING_TYPE => return c"THIN_TWO_BYTE_STRING_TYPE".as_ptr(),
        instance_types::SEQ_ONE_BYTE_STRING_TYPE => return c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
        instance_types::CONS_ONE_BYTE_STRING_TYPE => return c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(),
        instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => return c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
        instance_types::SLICED_ONE_BYTE_STRING_TYPE => return c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
        instance_types::THIN_ONE_BYTE_STRING_TYPE => return c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(),
        instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            return c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            return c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => return c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
        instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            return c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => return c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
        instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            return c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            return c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            return c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr();
        }
        instance_types::SYMBOL_TYPE => return c"SYMBOL_TYPE".as_ptr(),
        instance_types::BIG_INT_BASE_TYPE => return c"BIG_INT_BASE_TYPE".as_ptr(),
        instance_types::HEAP_NUMBER_TYPE => return c"HEAP_NUMBER_TYPE".as_ptr(),
        instance_types::ODDBALL_TYPE => return c"ODDBALL_TYPE".as_ptr(),
        instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
            return c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr();
        }
        instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
            return c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr();
        }
        instance_types::ASYNC_RESUME_TASK_TYPE => return c"ASYNC_RESUME_TASK_TYPE".as_ptr(),
        instance_types::CALLABLE_TASK_TYPE => return c"CALLABLE_TASK_TYPE".as_ptr(),
        instance_types::CALLBACK_TASK_TYPE => return c"CALLBACK_TASK_TYPE".as_ptr(),
        instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
            return c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr();
        }
        instance_types::LOAD_HANDLER_TYPE => return c"LOAD_HANDLER_TYPE".as_ptr(),
        instance_types::STORE_HANDLER_TYPE => return c"STORE_HANDLER_TYPE".as_ptr(),
        instance_types::ACCESS_CHECK_INFO_TYPE => return c"ACCESS_CHECK_INFO_TYPE".as_ptr(),
        instance_types::ACCESSOR_PAIR_TYPE => return c"ACCESSOR_PAIR_TYPE".as_ptr(),
        instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => return c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr(),
        instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => return c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
        instance_types::ASYNC_GENERATOR_REQUEST_TYPE => return c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr(),
        instance_types::BREAK_POINT_TYPE => return c"BREAK_POINT_TYPE".as_ptr(),
        instance_types::BREAK_POINT_INFO_TYPE => return c"BREAK_POINT_INFO_TYPE".as_ptr(),
        instance_types::BYTECODE_WRAPPER_TYPE => return c"BYTECODE_WRAPPER_TYPE".as_ptr(),
        instance_types::CALL_SITE_INFO_TYPE => return c"CALL_SITE_INFO_TYPE".as_ptr(),
        instance_types::CLASS_BOILERPLATE_TYPE => return c"CLASS_BOILERPLATE_TYPE".as_ptr(),
        instance_types::CLASS_POSITIONS_TYPE => return c"CLASS_POSITIONS_TYPE".as_ptr(),
        instance_types::CODE_WRAPPER_TYPE => return c"CODE_WRAPPER_TYPE".as_ptr(),
        instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => return c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr(),
        instance_types::ENUM_CACHE_TYPE => return c"ENUM_CACHE_TYPE".as_ptr(),
        instance_types::ERROR_STACK_DATA_TYPE => return c"ERROR_STACK_DATA_TYPE".as_ptr(),
        instance_types::FEEDBACK_CELL_TYPE => return c"FEEDBACK_CELL_TYPE".as_ptr(),
        instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => return c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr(),
        instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => return c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr(),
        instance_types::MODULE_REQUEST_TYPE => return c"MODULE_REQUEST_TYPE".as_ptr(),
        instance_types::PROMISE_CAPABILITY_TYPE => return c"PROMISE_CAPABILITY_TYPE".as_ptr(),
        instance_types::PROMISE_REACTION_TYPE => return c"PROMISE_REACTION_TYPE".as_ptr(),
        instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => return c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr(),
        instance_types::PROTOTYPE_INFO_TYPE => return c"PROTOTYPE_INFO_TYPE".as_ptr(),
        instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => return c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr(),
        instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
            return c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr();
        }
        instance_types::REG_EXP_DATA_WRAPPER_TYPE => return c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr(),
        instance_types::SCRIPT_TYPE => return c"SCRIPT_TYPE".as_ptr(),
        instance_types::SCRIPT_OR_MODULE_TYPE => return c"SCRIPT_OR_MODULE_TYPE".as_ptr(),
        instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => return c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr(),
        instance_types::STACK_FRAME_INFO_TYPE => return c"STACK_FRAME_INFO_TYPE".as_ptr(),
        instance_types::STACK_TRACE_INFO_TYPE => return c"STACK_TRACE_INFO_TYPE".as_ptr(),
        instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => return c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr(),
        instance_types::TUPLE2_TYPE => return c"TUPLE2_TYPE".as_ptr(),
        instance_types::WASM_EXCEPTION_TAG_TYPE => return c"WASM_EXCEPTION_TAG_TYPE".as_ptr(),
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
            return c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr();
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            return c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr();
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
            return c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr();
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
            return c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr();
        }
        instance_types::REG_EXP_DATA_TYPE => return c"REG_EXP_DATA_TYPE".as_ptr(),
        instance_types::ATOM_REG_EXP_DATA_TYPE => return c"ATOM_REG_EXP_DATA_TYPE".as_ptr(),
        instance_types::IR_REG_EXP_DATA_TYPE => return c"IR_REG_EXP_DATA_TYPE".as_ptr(),
        instance_types::WASM_FUNCTION_DATA_TYPE => return c"WASM_FUNCTION_DATA_TYPE".as_ptr(),
        instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => return c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr(),
        instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => return c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr(),
        instance_types::BYTECODE_ARRAY_TYPE => return c"BYTECODE_ARRAY_TYPE".as_ptr(),
        instance_types::CODE_TYPE => return c"CODE_TYPE".as_ptr(),
        instance_types::DEBUG_INFO_TYPE => return c"DEBUG_INFO_TYPE".as_ptr(),
        instance_types::INTERPRETER_DATA_TYPE => return c"INTERPRETER_DATA_TYPE".as_ptr(),
        instance_types::WASM_DISPATCH_TABLE_TYPE => return c"WASM_DISPATCH_TABLE_TYPE".as_ptr(),
        instance_types::WASM_INTERNAL_FUNCTION_TYPE => return c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr(),
        instance_types::WASM_SUSPENDER_OBJECT_TYPE => return c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => return c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr(),
        instance_types::PROTECTED_FIXED_ARRAY_TYPE => return c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr(),
        instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => return c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
        instance_types::TRUSTED_BYTE_ARRAY_TYPE => return c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr(),
        instance_types::TRUSTED_FIXED_ARRAY_TYPE => return c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr(),
        instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => return c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
        instance_types::INSTRUCTION_STREAM_TYPE => return c"INSTRUCTION_STREAM_TYPE".as_ptr(),
        instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => return c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr(),
        instance_types::TRUSTED_FOREIGN_TYPE => return c"TRUSTED_FOREIGN_TYPE".as_ptr(),
        instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => {
            return c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr();
        }
        instance_types::WASM_IMPORT_DATA_TYPE => return c"WASM_IMPORT_DATA_TYPE".as_ptr(),
        instance_types::MAP_TYPE => return c"MAP_TYPE".as_ptr(),
        instance_types::WASM_CUSTOM_MAP_TYPE => return c"WASM_CUSTOM_MAP_TYPE".as_ptr(),
        instance_types::FOREIGN_TYPE => return c"FOREIGN_TYPE".as_ptr(),
        instance_types::FIXED_ARRAY_TYPE => return c"FIXED_ARRAY_TYPE".as_ptr(),
        instance_types::HASH_TABLE_TYPE => return c"HASH_TABLE_TYPE".as_ptr(),
        instance_types::EPHEMERON_HASH_TABLE_TYPE => return c"EPHEMERON_HASH_TABLE_TYPE".as_ptr(),
        instance_types::GLOBAL_DICTIONARY_TYPE => return c"GLOBAL_DICTIONARY_TYPE".as_ptr(),
        instance_types::NAME_DICTIONARY_TYPE => return c"NAME_DICTIONARY_TYPE".as_ptr(),
        instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => return c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr(),
        instance_types::NUMBER_DICTIONARY_TYPE => return c"NUMBER_DICTIONARY_TYPE".as_ptr(),
        instance_types::REGISTERED_SYMBOL_TABLE_TYPE => return c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr(),
        instance_types::SIMPLE_NAME_DICTIONARY_TYPE => return c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr(),
        instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => return c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr(),
        instance_types::ORDERED_HASH_MAP_TYPE => return c"ORDERED_HASH_MAP_TYPE".as_ptr(),
        instance_types::ORDERED_HASH_SET_TYPE => return c"ORDERED_HASH_SET_TYPE".as_ptr(),
        instance_types::ORDERED_NAME_DICTIONARY_TYPE => return c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
        instance_types::WEAK_FIXED_ARRAY_TYPE => return c"WEAK_FIXED_ARRAY_TYPE".as_ptr(),
        instance_types::TRANSITION_ARRAY_TYPE => return c"TRANSITION_ARRAY_TYPE".as_ptr(),
        instance_types::BYTE_ARRAY_TYPE => return c"BYTE_ARRAY_TYPE".as_ptr(),
        instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => return c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr(),
        instance_types::FIXED_DOUBLE_ARRAY_TYPE => return c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(),
        instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => return c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
        instance_types::REG_EXP_MATCH_INFO_TYPE => return c"REG_EXP_MATCH_INFO_TYPE".as_ptr(),
        instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => return c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr(),
        instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => return c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
        instance_types::AWAIT_CONTEXT_TYPE => return c"AWAIT_CONTEXT_TYPE".as_ptr(),
        instance_types::BLOCK_CONTEXT_TYPE => return c"BLOCK_CONTEXT_TYPE".as_ptr(),
        instance_types::CATCH_CONTEXT_TYPE => return c"CATCH_CONTEXT_TYPE".as_ptr(),
        instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => return c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr(),
        instance_types::EVAL_CONTEXT_TYPE => return c"EVAL_CONTEXT_TYPE".as_ptr(),
        instance_types::FUNCTION_CONTEXT_TYPE => return c"FUNCTION_CONTEXT_TYPE".as_ptr(),
        instance_types::MODULE_CONTEXT_TYPE => return c"MODULE_CONTEXT_TYPE".as_ptr(),
        instance_types::NATIVE_CONTEXT_TYPE => return c"NATIVE_CONTEXT_TYPE".as_ptr(),
        instance_types::SCRIPT_CONTEXT_TYPE => return c"SCRIPT_CONTEXT_TYPE".as_ptr(),
        instance_types::WITH_CONTEXT_TYPE => return c"WITH_CONTEXT_TYPE".as_ptr(),
        instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => return c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr(),
        instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => return c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr(),
        instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => return c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr(),
        instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => return c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr(),
        instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => return c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr(),
        instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => return c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr(),
        instance_types::TURBOFAN_BITSET_TYPE_TYPE => return c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr(),
        instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => return c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr(),
        instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
            return c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr();
        }
        instance_types::TURBOFAN_RANGE_TYPE_TYPE => return c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr(),
        instance_types::TURBOFAN_UNION_TYPE_TYPE => return c"TURBOFAN_UNION_TYPE_TYPE".as_ptr(),
        instance_types::SMALL_ORDERED_HASH_MAP_TYPE => return c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr(),
        instance_types::SMALL_ORDERED_HASH_SET_TYPE => return c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr(),
        instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => return c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
        instance_types::FUNCTION_TEMPLATE_INFO_TYPE => return c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr(),
        instance_types::OBJECT_TEMPLATE_INFO_TYPE => return c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr(),
        instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => return c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr(),
        instance_types::SOURCE_TEXT_MODULE_TYPE => return c"SOURCE_TEXT_MODULE_TYPE".as_ptr(),
        instance_types::SYNTHETIC_MODULE_TYPE => return c"SYNTHETIC_MODULE_TYPE".as_ptr(),
        instance_types::ACCESSOR_INFO_TYPE => return c"ACCESSOR_INFO_TYPE".as_ptr(),
        instance_types::ALLOCATION_SITE_TYPE => return c"ALLOCATION_SITE_TYPE".as_ptr(),
        instance_types::ARRAY_LIST_TYPE => return c"ARRAY_LIST_TYPE".as_ptr(),
        instance_types::CELL_TYPE => return c"CELL_TYPE".as_ptr(),
        instance_types::CONTEXT_CELL_TYPE => return c"CONTEXT_CELL_TYPE".as_ptr(),
        instance_types::COVERAGE_INFO_TYPE => return c"COVERAGE_INFO_TYPE".as_ptr(),
        instance_types::CPP_GCMANAGED_BASE_TYPE => return c"CPP_GCMANAGED_BASE_TYPE".as_ptr(),
        instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => return c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr(),
        instance_types::DESCRIPTOR_ARRAY_TYPE => return c"DESCRIPTOR_ARRAY_TYPE".as_ptr(),
        instance_types::DOUBLE_STRING_CACHE_TYPE => return c"DOUBLE_STRING_CACHE_TYPE".as_ptr(),
        instance_types::EMBEDDER_DATA_ARRAY_TYPE => return c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr(),
        instance_types::FEEDBACK_METADATA_TYPE => return c"FEEDBACK_METADATA_TYPE".as_ptr(),
        instance_types::FEEDBACK_VECTOR_TYPE => return c"FEEDBACK_VECTOR_TYPE".as_ptr(),
        instance_types::FILLER_TYPE => return c"FILLER_TYPE".as_ptr(),
        instance_types::FREE_SPACE_TYPE => return c"FREE_SPACE_TYPE".as_ptr(),
        instance_types::HASH_SEED_WRAPPER_TYPE => return c"HASH_SEED_WRAPPER_TYPE".as_ptr(),
        instance_types::HOLE_TYPE => return c"HOLE_TYPE".as_ptr(),
        instance_types::INTERCEPTOR_INFO_TYPE => return c"INTERCEPTOR_INFO_TYPE".as_ptr(),
        instance_types::MEGA_DOM_HANDLER_TYPE => return c"MEGA_DOM_HANDLER_TYPE".as_ptr(),
        instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
            return c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr();
        }
        instance_types::PREPARSE_DATA_TYPE => return c"PREPARSE_DATA_TYPE".as_ptr(),
        instance_types::PROPERTY_ARRAY_TYPE => return c"PROPERTY_ARRAY_TYPE".as_ptr(),
        instance_types::PROPERTY_CELL_TYPE => return c"PROPERTY_CELL_TYPE".as_ptr(),
        instance_types::SCOPE_INFO_TYPE => return c"SCOPE_INFO_TYPE".as_ptr(),
        instance_types::SCRIPT_CONTEXT_TABLE_TYPE => return c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr(),
        instance_types::SHARED_FUNCTION_INFO_TYPE => return c"SHARED_FUNCTION_INFO_TYPE".as_ptr(),
        instance_types::SORT_STATE_TYPE => return c"SORT_STATE_TYPE".as_ptr(),
        instance_types::SWISS_NAME_DICTIONARY_TYPE => return c"SWISS_NAME_DICTIONARY_TYPE".as_ptr(),
        instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => return c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr(),
        instance_types::WASM_CONTINUATION_OBJECT_TYPE => return c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_FAST_API_CALL_DATA_TYPE => return c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr(),
        instance_types::WASM_FUNC_REF_TYPE => return c"WASM_FUNC_REF_TYPE".as_ptr(),
        instance_types::WASM_NULL_TYPE => return c"WASM_NULL_TYPE".as_ptr(),
        instance_types::WASM_RESUME_DATA_TYPE => return c"WASM_RESUME_DATA_TYPE".as_ptr(),
        instance_types::WASM_STACK_OBJECT_TYPE => return c"WASM_STACK_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_STRING_VIEW_ITER_TYPE => return c"WASM_STRING_VIEW_ITER_TYPE".as_ptr(),
        instance_types::WASM_TYPE_INFO_TYPE => return c"WASM_TYPE_INFO_TYPE".as_ptr(),
        instance_types::WEAK_ARRAY_LIST_TYPE => return c"WEAK_ARRAY_LIST_TYPE".as_ptr(),
        instance_types::WEAK_CELL_TYPE => return c"WEAK_CELL_TYPE".as_ptr(),
        instance_types::WASM_ARRAY_TYPE => return c"WASM_ARRAY_TYPE".as_ptr(),
        instance_types::WASM_STRUCT_TYPE => return c"WASM_STRUCT_TYPE".as_ptr(),
        instance_types::JS_PROXY_TYPE => return c"JS_PROXY_TYPE".as_ptr(),
        instance_types::JS_OBJECT_TYPE => return c"JS_OBJECT_TYPE".as_ptr(),
        instance_types::JS_MODULE_NAMESPACE_TYPE => return c"JS_MODULE_NAMESPACE_TYPE".as_ptr(),
        instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => return c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr(),
        instance_types::JS_GLOBAL_OBJECT_TYPE => return c"JS_GLOBAL_OBJECT_TYPE".as_ptr(),
        instance_types::JS_GLOBAL_PROXY_TYPE => return c"JS_GLOBAL_PROXY_TYPE".as_ptr(),
        instance_types::JS_SPECIAL_API_OBJECT_TYPE => return c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr(),
        instance_types::JS_PRIMITIVE_WRAPPER_TYPE => return c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr(),
        instance_types::JS_API_OBJECT_TYPE => return c"JS_API_OBJECT_TYPE".as_ptr(),
        instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE => return c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr(),
        instance_types::JS_DATA_VIEW_TYPE => return c"JS_DATA_VIEW_TYPE".as_ptr(),
        instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => return c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr(),
        instance_types::JS_TYPED_ARRAY_TYPE => return c"JS_TYPED_ARRAY_TYPE".as_ptr(),
        instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => return c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr(),
        instance_types::JS_ARRAY_BUFFER_TYPE => return c"JS_ARRAY_BUFFER_TYPE".as_ptr(),
        instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => return c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE => return c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr(),
        instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            return c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
        }
        instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            return c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
        }
        instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            return c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
        }
        instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            return c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
        }
        instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            return c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
        }
        instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            return c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr();
        }
        instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::JS_ARRAY_CONSTRUCTOR_TYPE => return c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::JS_PROMISE_CONSTRUCTOR_TYPE => return c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE => return c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::JS_CLASS_CONSTRUCTOR_TYPE => return c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr(),
        instance_types::JS_BOUND_FUNCTION_TYPE => return c"JS_BOUND_FUNCTION_TYPE".as_ptr(),
        instance_types::JS_WRAPPED_FUNCTION_TYPE => return c"JS_WRAPPED_FUNCTION_TYPE".as_ptr(),
        instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE => return c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_PROTOTYPE_TYPE => return c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE => return c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_OBJECT_PROTOTYPE_TYPE => return c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_PROMISE_PROTOTYPE_TYPE => return c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_REG_EXP_PROTOTYPE_TYPE => return c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE => return c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_SET_PROTOTYPE_TYPE => return c"JS_SET_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE => return c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE => return c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => return c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_DROP_HELPER_TYPE => return c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => return c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => return c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_MAP_HELPER_TYPE => return c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => return c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => return c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr(),
        instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => return c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr(),
        instance_types::JS_MAP_KEY_ITERATOR_TYPE => return c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => return c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_MAP_VALUE_ITERATOR_TYPE => return c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => return c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_SET_VALUE_ITERATOR_TYPE => return c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => return c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr(),
        instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => return c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
        instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => return c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
        instance_types::JS_GENERATOR_OBJECT_TYPE => return c"JS_GENERATOR_OBJECT_TYPE".as_ptr(),
        instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => return c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr(),
        instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => return c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr(),
        instance_types::JS_MAP_TYPE => return c"JS_MAP_TYPE".as_ptr(),
        instance_types::JS_SET_TYPE => return c"JS_SET_TYPE".as_ptr(),
        instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => return c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr(),
        instance_types::JS_PROMISE_TYPE => return c"JS_PROMISE_TYPE".as_ptr(),
        instance_types::JS_WEAK_MAP_TYPE => return c"JS_WEAK_MAP_TYPE".as_ptr(),
        instance_types::JS_WEAK_SET_TYPE => return c"JS_WEAK_SET_TYPE".as_ptr(),
        instance_types::JS_ARGUMENTS_OBJECT_TYPE => return c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr(),
        instance_types::JS_ARRAY_TYPE => return c"JS_ARRAY_TYPE".as_ptr(),
        instance_types::JS_ARRAY_ITERATOR_TYPE => return c"JS_ARRAY_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => return c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_COLLATOR_TYPE => return c"JS_COLLATOR_TYPE".as_ptr(),
        instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE => return c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr(),
        instance_types::JS_DATE_TYPE => return c"JS_DATE_TYPE".as_ptr(),
        instance_types::JS_DATE_TIME_FORMAT_TYPE => return c"JS_DATE_TIME_FORMAT_TYPE".as_ptr(),
        instance_types::JS_DISPLAY_NAMES_TYPE => return c"JS_DISPLAY_NAMES_TYPE".as_ptr(),
        instance_types::JS_DURATION_FORMAT_TYPE => return c"JS_DURATION_FORMAT_TYPE".as_ptr(),
        instance_types::JS_ERROR_TYPE => return c"JS_ERROR_TYPE".as_ptr(),
        instance_types::JS_EXTERNAL_OBJECT_TYPE => return c"JS_EXTERNAL_OBJECT_TYPE".as_ptr(),
        instance_types::JS_FINALIZATION_REGISTRY_TYPE => return c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr(),
        instance_types::JS_LIST_FORMAT_TYPE => return c"JS_LIST_FORMAT_TYPE".as_ptr(),
        instance_types::JS_LOCALE_TYPE => return c"JS_LOCALE_TYPE".as_ptr(),
        instance_types::JS_MESSAGE_OBJECT_TYPE => return c"JS_MESSAGE_OBJECT_TYPE".as_ptr(),
        instance_types::JS_NUMBER_FORMAT_TYPE => return c"JS_NUMBER_FORMAT_TYPE".as_ptr(),
        instance_types::JS_PLURAL_RULES_TYPE => return c"JS_PLURAL_RULES_TYPE".as_ptr(),
        instance_types::JS_RAW_JSON_TYPE => return c"JS_RAW_JSON_TYPE".as_ptr(),
        instance_types::JS_REG_EXP_TYPE => return c"JS_REG_EXP_TYPE".as_ptr(),
        instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => return c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => return c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr(),
        instance_types::JS_SEGMENT_ITERATOR_TYPE => return c"JS_SEGMENT_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_SEGMENTER_TYPE => return c"JS_SEGMENTER_TYPE".as_ptr(),
        instance_types::JS_SEGMENTS_TYPE => return c"JS_SEGMENTS_TYPE".as_ptr(),
        instance_types::JS_SHADOW_REALM_TYPE => return c"JS_SHADOW_REALM_TYPE".as_ptr(),
        instance_types::JS_STRING_ITERATOR_TYPE => return c"JS_STRING_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_TEMPORAL_DURATION_TYPE => return c"JS_TEMPORAL_DURATION_TYPE".as_ptr(),
        instance_types::JS_TEMPORAL_INSTANT_TYPE => return c"JS_TEMPORAL_INSTANT_TYPE".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => return c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => return c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => return c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => return c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => return c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr(),
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => return c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr(),
        instance_types::JS_V8_BREAK_ITERATOR_TYPE => return c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr(),
        instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => return c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr(),
        instance_types::JS_WEAK_REF_TYPE => return c"JS_WEAK_REF_TYPE".as_ptr(),
        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => return c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr(),
        instance_types::WASM_EXCEPTION_PACKAGE_TYPE => return c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr(),
        instance_types::WASM_GLOBAL_OBJECT_TYPE => return c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_INSTANCE_OBJECT_TYPE => return c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_MEMORY_OBJECT_TYPE => return c"WASM_MEMORY_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_MODULE_OBJECT_TYPE => return c"WASM_MODULE_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_SUSPENDING_OBJECT_TYPE => return c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_TABLE_OBJECT_TYPE => return c"WASM_TABLE_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_TAG_OBJECT_TYPE => return c"WASM_TAG_OBJECT_TYPE".as_ptr(),
        instance_types::WASM_VALUE_OBJECT_TYPE => return c"WASM_VALUE_OBJECT_TYPE".as_ptr(),
        _ => {}
    }
    unreachable!()
}

impl JSObject {
    /// Get the header size for a JSObject.  Used to compute the index of
    /// embedder fields as well as the number of embedder fields.
    /// LINT.IfChange(get_header_size)
    pub unsafe fn get_header_size_instance_type(type_: InstanceType) -> i32 {
        match type_ {
            instance_types::JS_SPECIAL_API_OBJECT_TYPE | instance_types::JS_API_OBJECT_TYPE => {
                JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::HEADER_SIZE
            }
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_TYPE
            | instance_types::JS_PROMISE_PROTOTYPE_TYPE
            | instance_types::JS_REG_EXP_PROTOTYPE_TYPE
            | instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_SET_PROTOTYPE_TYPE
            | instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE
            | instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE
            | instance_types::JS_ARGUMENTS_OBJECT_TYPE
            | instance_types::JS_ERROR_TYPE => Self::HEADER_SIZE,
            instance_types::JS_GENERATOR_OBJECT_TYPE => size_of::<JSGeneratorObject>() as i32,
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => size_of::<JSAsyncFunctionObject>() as i32,
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => size_of::<JSAsyncGeneratorObject>() as i32,
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => size_of::<JSAsyncFromSyncIterator>() as i32,
            instance_types::JS_GLOBAL_PROXY_TYPE => JSGlobalProxy::HEADER_SIZE,
            instance_types::JS_GLOBAL_OBJECT_TYPE => JSGlobalObject::HEADER_SIZE,
            instance_types::JS_BOUND_FUNCTION_TYPE => JSBoundFunction::HEADER_SIZE,
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => JSFunctionWithoutPrototype::HEADER_SIZE,
            instance_types::JS_FUNCTION_TYPE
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
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => JSFunctionWithPrototype::HEADER_SIZE,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => size_of::<JSPrimitiveWrapper>() as i32,
            instance_types::JS_DATE_TYPE => size_of::<JSDate>() as i32,
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => size_of::<JSDisposableStackBase>() as i32,
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => size_of::<JSAsyncDisposableStack>() as i32,
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => size_of::<JSSyncDisposableStack>() as i32,
            instance_types::JS_ARRAY_TYPE => JSArray::HEADER_SIZE,
            instance_types::JS_ARRAY_BUFFER_TYPE => JSArrayBuffer::HEADER_SIZE,
            instance_types::JS_ARRAY_ITERATOR_TYPE => size_of::<JSArrayIterator>() as i32,
            instance_types::JS_TYPED_ARRAY_TYPE => JSTypedArray::HEADER_SIZE,
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => JSTypedArray::HEADER_SIZE,
            instance_types::JS_DATA_VIEW_TYPE => JSDataViewOrRabGsabDataView::HEADER_SIZE,
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => JSDataViewOrRabGsabDataView::HEADER_SIZE,
            instance_types::JS_SET_TYPE => size_of::<JSSet>() as i32,
            instance_types::JS_MAP_TYPE => size_of::<JSMap>() as i32,
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => {
                JSCollectionIterator::HEADER_SIZE
            }
            instance_types::JS_MAP_KEY_ITERATOR_TYPE
            | instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_MAP_VALUE_ITERATOR_TYPE => JSCollectionIterator::HEADER_SIZE,
            instance_types::JS_WEAK_REF_TYPE => size_of::<JSWeakRef>() as i32,
            instance_types::JS_FINALIZATION_REGISTRY_TYPE => JSFinalizationRegistry::HEADER_SIZE,
            instance_types::JS_WEAK_MAP_TYPE => size_of::<JSWeakMap>() as i32,
            instance_types::JS_WEAK_SET_TYPE => size_of::<JSWeakSet>() as i32,
            instance_types::JS_PROMISE_TYPE => size_of::<JSPromise>() as i32,
            instance_types::JS_REG_EXP_TYPE => JSRegExp::HEADER_SIZE,
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => size_of::<JSRegExpStringIterator>() as i32,
            instance_types::JS_MESSAGE_OBJECT_TYPE => size_of::<JSMessageObject>() as i32,
            instance_types::JS_EXTERNAL_OBJECT_TYPE => size_of::<JSExternalObject>() as i32,
            instance_types::JS_SHADOW_REALM_TYPE => size_of::<JSShadowRealm>() as i32,
            instance_types::JS_STRING_ITERATOR_TYPE => size_of::<JSStringIterator>() as i32,
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE => size_of::<JSIteratorMapHelper>() as i32,
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => size_of::<JSIteratorFilterHelper>() as i32,
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => size_of::<JSIteratorTakeHelper>() as i32,
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE => size_of::<JSIteratorDropHelper>() as i32,
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => size_of::<JSIteratorFlatMapHelper>() as i32,
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => size_of::<JSIteratorConcatHelper>() as i32,
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => size_of::<JSIteratorZipHelper>() as i32,
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => size_of::<JSIteratorZipKeyedHelper>() as i32,
            instance_types::JS_MODULE_NAMESPACE_TYPE => JSModuleNamespace::HEADER_SIZE,
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => JSModuleNamespace::HEADER_SIZE,
            instance_types::JS_TEMPORAL_DURATION_TYPE => size_of::<JSTemporalDuration>() as i32,
            instance_types::JS_TEMPORAL_INSTANT_TYPE => size_of::<JSTemporalInstant>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => size_of::<JSTemporalPlainDate>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => size_of::<JSTemporalPlainDateTime>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => size_of::<JSTemporalPlainMonthDay>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => size_of::<JSTemporalPlainTime>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => size_of::<JSTemporalPlainYearMonth>() as i32,
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => size_of::<JSTemporalZonedDateTime>() as i32,
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => size_of::<JSValidIteratorWrapper>() as i32,
            instance_types::JS_WRAPPED_FUNCTION_TYPE => JSWrappedFunction::HEADER_SIZE,
            instance_types::JS_RAW_JSON_TYPE => Self::HEADER_SIZE,
            instance_types::JS_V8_BREAK_ITERATOR_TYPE => JSV8BreakIterator::HEADER_SIZE,
            instance_types::JS_COLLATOR_TYPE => JSCollator::HEADER_SIZE,
            instance_types::JS_DATE_TIME_FORMAT_TYPE => JSDateTimeFormat::HEADER_SIZE,
            instance_types::JS_DISPLAY_NAMES_TYPE => JSDisplayNames::HEADER_SIZE,
            instance_types::JS_DURATION_FORMAT_TYPE => JSDurationFormat::HEADER_SIZE,
            instance_types::JS_LIST_FORMAT_TYPE => JSListFormat::HEADER_SIZE,
            instance_types::JS_LOCALE_TYPE => JSLocale::HEADER_SIZE,
            instance_types::JS_NUMBER_FORMAT_TYPE => JSNumberFormat::HEADER_SIZE,
            instance_types::JS_PLURAL_RULES_TYPE => JSPluralRules::HEADER_SIZE,
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => JSRelativeTimeFormat::HEADER_SIZE,
            instance_types::JS_SEGMENT_ITERATOR_TYPE => JSSegmentIterator::HEADER_SIZE,
            instance_types::JS_SEGMENTER_TYPE => JSSegmenter::HEADER_SIZE,
            instance_types::JS_SEGMENTS_TYPE => JSSegments::HEADER_SIZE,
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => WasmCustomMapWrapper::HEADER_SIZE,
            instance_types::WASM_GLOBAL_OBJECT_TYPE => WasmGlobalObject::HEADER_SIZE,
            instance_types::WASM_INSTANCE_OBJECT_TYPE => WasmInstanceObject::HEADER_SIZE,
            instance_types::WASM_MEMORY_OBJECT_TYPE => WasmMemoryObject::HEADER_SIZE,
            instance_types::WASM_MODULE_OBJECT_TYPE => WasmModuleObject::HEADER_SIZE,
            instance_types::WASM_TABLE_OBJECT_TYPE => WasmTableObject::HEADER_SIZE,
            instance_types::WASM_VALUE_OBJECT_TYPE => Self::HEADER_SIZE,
            instance_types::WASM_TAG_OBJECT_TYPE => WasmTagObject::HEADER_SIZE,
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE => Self::HEADER_SIZE,
            instance_types::WASM_STACK_OBJECT_TYPE => WasmStackObject::HEADER_SIZE,
            instance_types::WASM_SUSPENDING_OBJECT_TYPE => WasmSuspendingObject::HEADER_SIZE,
            _ => {
                // Special type check for API Objects because they are in a large variable
                // instance type range.
                if is_js_api_object(type_) {
                    return JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::HEADER_SIZE;
                }
                fatal!(c"unexpected instance type: %s\n".as_ptr(), non_api_instance_type_to_string(type_))
            }
        }
    }

    // LINT.ThenChange()

    /// Used from Object::get_property().
    pub unsafe fn get_property_with_failed_access_check(it: *mut LookupIterator) -> MaybeHandle<UnionHeapNumberBigInt> {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::get_holder::<Self>(it);
        let interceptor = LookupIterator::get_interceptor_for_failed_access_check(it);
        if !interceptor.is_null() {
            let mut result = Handle::<UnionHeapNumberBigInt>::new();
            let mut done = false;
            if !get_property_with_interceptor_internal(it, interceptor, &raw mut done).to(&raw mut result) {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if done {
                return MaybeHandle::from_handle::<UnionHeapNumberBigInt>(result);
            }
        }
        // Cross-Origin [[Get]] of Well-Known Symbols does not throw, and returns
        // undefined.
        let name = LookupIterator::get_name(it);
        if is_symbol_heap_object(name.deref().base)
            && Symbol::is_well_known_symbol(cast::<Tagged<Name>, Tagged<Symbol>, Symbol, Name>(name.deref()).arrow())
        {
            return MaybeHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        if Isolate::report_failed_access_check(isolate, checked).is_empty() {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        unreachable!()
    }

    pub unsafe fn get_property_attributes_with_failed_access_check(it: *mut LookupIterator) -> Maybe<u32> {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::get_holder::<Self>(it);
        let interceptor = LookupIterator::get_interceptor_for_failed_access_check(it);
        if !interceptor.is_null() {
            let result = get_property_attributes_with_interceptor_internal(it, interceptor);
            if Isolate::has_exception(isolate) {
                return nothing_6();
            }
            if result.from_maybe(&ABSENT) != ABSENT {
                return result;
            }
        }
        if Isolate::report_failed_access_check(isolate, checked).is_empty() {
            return nothing_6();
        }
        unreachable!()
    }

    pub unsafe fn set_property_with_failed_access_check(
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::get_holder::<Self>(it);
        let interceptor = LookupIterator::get_interceptor_for_failed_access_check(it);
        if !interceptor.is_null() {
            let mut result = InterceptorResult::False;
            if !Maybe::<InterceptorResult>::to(
                &set_property_with_interceptor_internal(it, interceptor, should_throw, value),
                &raw mut result,
            ) {
                // An exception was thrown in the interceptor. Propagate.
                return nothing_bool();
            }
            match result {
                InterceptorResult::False => {
                    return_failure_2!(isolate, get_should_throw(isolate, should_throw), it);
                }
                InterceptorResult::True => return just_move::<bool>(true),
                InterceptorResult::NotIntercepted => {
                    // Fall through to report failed access check.
                }
            }
        }
        if Isolate::report_failed_access_check(isolate, checked).is_empty() {
            return nothing_bool();
        }
        unreachable!()
    }

    /// Sets the property value in a normalized object given (key, value, details).
    /// Handles the special representation of JS global objects.
    pub unsafe fn set_normalized_property(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        mut details: PropertyDetails,
    ) -> Maybe<bool> {
        let isolate = Isolate::Current();
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        let hash = Name::hash(name.arrow().arrow().arrow());
        if is_js_global_object_heap_object(object.deref().base) {
            let global_obj = cast::<DirectHandle<Self>, DirectHandle<JSGlobalObject>, JSGlobalObject, Self>(object);
            let mut dictionary = DirectHandle::<GlobalDictionary>::with_object(
                JSGlobalObject::global_dictionary(global_obj.arrow().arrow().arrow(), ACQUIRE_LOAD),
                isolate,
            );
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_entry_read_only_roots::<
                DirectHandle<Name>,
                { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                GlobalDictionaryShape,
            >(
                dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                roots,
                name,
                hash as i32,
            );
            if entry.is_not_found() {
                let cell_type: PropertyCellType = if is_undefined_object(value.deref_object()) {
                    PropertyCellType::Undefined
                } else {
                    PropertyCellType::Constant
                };
                details = details.set_cell_type(cell_type);
                let cell =
                    Factory::new_property_cell(Isolate::factory(isolate), name, details, value, AllocationType::Old);
                assign_return_on_exception_3!(
                    &raw mut dictionary,
                    BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::add::<
                        GlobalDictionaryShape,
                        GlobalDictionaryShape,
                        (),
                        0,
                        0,
                        0,
                    >(
                        isolate,
                        dictionary,
                        name,
                        DirectHandle::<Object>::from_handle_property_cell(cell),
                        details,
                        std::ptr::null_mut::<InternalIndex>()
                    )
                );
                JSGlobalObject::set_global_dictionary(
                    global_obj.arrow().arrow().arrow(),
                    dictionary.deref(),
                    RELEASE_STORE,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                PropertyCell::prepare_for_and_set_value(isolate, dictionary, entry, value, details);
            }
        } else {
            let mut dictionary = DirectHandle::<NameDictionary>::with_object(
                JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
                isolate,
            );
            let entry = HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
                DirectHandle<Name>,
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                BaseNameDictionaryShape,
                BaseNameDictionaryShape,
            >(
                dictionary.arrow().arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                name,
            );
            if entry.is_not_found() {
                assign_return_on_exception_3!(
                    &raw mut dictionary,
                    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
                        BaseShape<DirectHandle<Name>>,
                        BaseDictionaryShape<DirectHandle<Name>>,
                        NameDictionaryShape,
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        { NameDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        isolate, dictionary, name, value, details, std::ptr::null_mut::<InternalIndex>()
                    )
                );
                JSReceiver::set_properties(
                    object.arrow().arrow().arrow() as *mut JSReceiver,
                    <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<NameDictionary>(
                        dictionary.deref(),
                    ),
                );
            } else {
                let original_details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                    dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                );
                let enumeration_index = original_details.dictionary_index();
                details = details.set_index(enumeration_index);
                Dictionary::<NameDictionary, NameDictionaryShape>::set_entry::<
                    { NameDictionary::ENTRY_VALUE_INDEX },
                    { HAS_DETAILS },
                    BaseDictionaryShape<DirectHandle<Name>>,
                    NameDictionaryShape,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionary::ENTRY_DETAILS_INDEX },
                >(
                    dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                    TaggedObject::from_tagged_impl(name.deref().base.base),
                    value.deref_object(),
                    details,
                );
            }
            // TODO(pthier): Add flags to swiss dictionaries.
            if Name::is_interesting(name.arrow().arrow().arrow(), isolate) {
                NameDictionary::set_may_have_interesting_properties(dictionary.arrow().arrow().arrow(), true);
            }
        }
        just_move::<bool>(true)
    }

    pub unsafe fn set_normalized_element(
        object: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) {
        let isolate = Isolate::Current();
        let mut dictionary = DirectHandle::<NumberDictionary>::with_object(
            cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(Self::elements(
                object.arrow().arrow().arrow(),
            )),
            isolate,
        );
        dictionary = NumberDictionary::set_direct_handle(isolate, dictionary, index, value, object, details);
        Self::set_elements(
            object.arrow().arrow().arrow(),
            <Tagged<FixedArrayBase>>::from_tagged::<NumberDictionary>(dictionary.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Dispatched behavior.
    pub unsafe fn js_object_short_print(this: *mut Self, accumulator: *mut StringStream) {
        match Map::instance_type(HeapObject::map(&raw const (*this).base.base).arrow()) {
            instance_types::JS_ARRAY_TYPE => {
                let length: f64 = if is_undefined_object(
                    JSArray::length(
                        cast_ptr::<Self, JSArray, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                    )
                    .base,
                ) {
                    0.0
                } else {
                    Object::number_value(JSArray::length(
                        cast_ptr::<Self, JSArray, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                    ))
                };
                StringStream::add_with_args_string_view_u32(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSArray[%u]>".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    rt::f64_to_u32(length),
                );
            }
            instance_types::JS_BOUND_FUNCTION_TYPE => {
                let bound_function =
                    cast_ptr::<Self, JSBoundFunction, Tagged<Self>>(this, SourceLocation::current_if_debug());
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSBoundFunction".as_ptr(),
                        __size: 16,
                        _of: std::marker::PhantomData,
                    },
                );
                StringStream::add_with_args::<*mut rt::c_void>(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" (BoundTargetFunction %p)>".as_ptr(),
                        __size: 26,
                        _of: std::marker::PhantomData,
                    },
                    JSBoundFunction::bound_target_function(bound_function.arrow()).base.base.ptr() as *mut rt::c_void,
                );
            }
            instance_types::JS_WEAK_MAP_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSWeakMap>".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_WEAK_SET_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSWeakSet>".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_REG_EXP_TYPE => {
                let isolate = Isolate::Current();
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSRegExp".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                );
                let regexp = cast_ptr::<Self, JSRegExp, Tagged<Self>>(this, SourceLocation::current_if_debug());
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" ".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                String::string_short_print(
                    cast::<Tagged<String>, Tagged<String>, String, String>(JSRegExp::source(
                        regexp.arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    ))
                    .arrow(),
                    accumulator,
                );
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c">".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE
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
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::JS_CLASS_CONSTRUCTOR_TYPE
            | instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
            | instance_types::JS_FUNCTION_TYPE => {
                let function = cast_ptr::<Self, JSFunction, Tagged<Self>>(this, SourceLocation::current_if_debug());
                rt::scoped!(
                    UniquePtrI8Array,
                    fun_name = SharedFunctionInfo::debug_name_c_str(JSFunction::shared(function.arrow()).arrow())
                );
                if *fun_name.index(0) != 0 {
                    StringStream::add(
                        accumulator,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"<JSFunction ".as_ptr(),
                            __size: 12,
                            _of: std::marker::PhantomData,
                        },
                    );
                    StringStream::add(accumulator, basic_string_view::<i8, CharTraitsI8>::from_s(fun_name.get()));
                } else {
                    StringStream::add(
                        accumulator,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"<JSFunction".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if (*V8_FLAGS.p()).trace_file_names.to_bool() {
                    let mut script = <Tagged<Script>>::new();
                    if try_cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject, (), (), (), (), (), (), false>(
                        SharedFunctionInfo::script(JSFunction::shared(function.arrow()).arrow()),
                        &raw mut script,
                    ) {
                        let source_name = Script::name(script.arrow());
                        let mut str_ = <Tagged<String>>::new();
                        if try_cast::<TaggedObject, Tagged<String>, String, Object, (), (), (), (), (), (), false>(
                            source_name,
                            &raw mut str_,
                        ) {
                            if String::length(str_.arrow()) > 0 {
                                StringStream::add(
                                    accumulator,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c" <".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                );
                                StringStream::put_string(accumulator, str_);
                                StringStream::add(
                                    accumulator,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c">".as_ptr(),
                                        __size: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                );
                            }
                        }
                    }
                }
                StringStream::add_with_args::<*mut rt::c_void>(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" (sfi = %p)".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    JSFunction::shared(function.arrow()).base.base.ptr() as *mut rt::c_void,
                );
                StringStream::put(accumulator, b'>' as i8);
            }
            instance_types::JS_GENERATOR_OBJECT_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSGenerator>".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSAsyncFunctionObject>".as_ptr(),
                        __size: 23,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JS AsyncGenerator>".as_ptr(),
                        __size: 19,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_MESSAGE_OBJECT_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSMessageObject>".as_ptr(),
                        __size: 17,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_EXTERNAL_OBJECT_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<JSExternalObject>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<CppHeapExternalObject>".as_ptr(),
                        __size: 23,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::CPP_GCMANAGED_BASE_TYPE => {
                StringStream::add(
                    accumulator,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<CppGCManagedBase>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            _ => {
                let map_of_this = HeapObject::map(&raw const (*this).base.base);
                let constructor = Map::get_constructor(map_of_this.arrow());
                let mut printed = false;
                let is_global_proxy =
                    is_heap_object::<JSGlobalProxy, CastTraitsJSGlobalProxy>(&raw const (*this).base.base);
                if is_js_function(constructor) {
                    let sfi = JSFunction::shared(
                        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(constructor).arrow(),
                    );
                    let constructor_name = SharedFunctionInfo::name(sfi.arrow());
                    if String::length(constructor_name.arrow()) > 0 {
                        StringStream::add(
                            accumulator,
                            if is_global_proxy {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"<GlobalObject ".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"<".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        );
                        StringStream::put_string(accumulator, constructor_name);
                        StringStream::add_with_args_tagged::<*const i8, Tagged<Map>, Map>(
                            accumulator,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c" %smap = %p".as_ptr(),
                                __size: 11,
                                _of: std::marker::PhantomData,
                            },
                            if Map::is_deprecated(map_of_this.arrow()) {
                                c"deprecated-".as_ptr()
                            } else {
                                rt::EMPTY.as_ptr()
                            },
                            map_of_this,
                        );
                        printed = true;
                    }
                } else if is_function_template_info(constructor) {
                    StringStream::add(
                        accumulator,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"<RemoteObject>".as_ptr(),
                            __size: 14,
                            _of: std::marker::PhantomData,
                        },
                    );
                    printed = true;
                }
                if !printed {
                    StringStream::add(
                        accumulator,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"<JS".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    );
                    if is_global_proxy {
                        StringStream::add(
                            accumulator,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"GlobalProxy".as_ptr(),
                                __size: 11,
                                _of: std::marker::PhantomData,
                            },
                        );
                    } else if is_heap_object::<JSGlobalObject, CastTraitsJSGlobalObject>(&raw const (*this).base.base) {
                        StringStream::add(
                            accumulator,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"GlobalObject".as_ptr(),
                                __size: 12,
                                _of: std::marker::PhantomData,
                            },
                        );
                    } else {
                        StringStream::add(
                            accumulator,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Object".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        );
                    }
                }
                if is_heap_object::<JSPrimitiveWrapper, CastTraitsJSPrimitiveWrapper>(&raw const (*this).base.base) {
                    StringStream::add(
                        accumulator,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c" value = ".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    );
                    short_print_string_stream(
                        JSPrimitiveWrapper::value(
                            cast_ptr::<Self, JSPrimitiveWrapper, Tagged<Self>>(
                                this,
                                SourceLocation::current_if_debug(),
                            )
                            .arrow(),
                        )
                        .base,
                        accumulator,
                    );
                }
                StringStream::put(accumulator, b'>' as i8);
            }
        }
    }

    pub unsafe fn print_elements_transition(
        file: *mut IOFILE,
        object: DirectHandle<Self>,
        from_kind: ElementsKind,
        from_elements: DirectHandle<FixedArrayBase>,
        to_kind: ElementsKind,
        to_elements: DirectHandle<FixedArrayBase>,
    ) {
        if from_kind != to_kind {
            rt::object!(os = OFStream::construct(file));
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(os as *mut basic_ostream, c"elements transition [".as_ptr()),
                            elements_kind_to_string(from_kind),
                        ),
                        c" -> ".as_ptr(),
                    ),
                    elements_kind_to_string(to_kind),
                ),
                c"] in ".as_ptr(),
            );
            JavaScriptFrame::print_top(Isolate::Current(), file, false, true);
            print_f_io_file(file, c" for ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(object.deref().base.base, file);
            print_f_io_file(file, c" from ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(from_elements.deref().base.base, file);
            print_f_io_file(file, c" to ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(to_elements.deref().base.base, file);
            print_f_io_file(file, c"\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn print_instance_migration(
        this: *mut Self,
        file: *mut IOFILE,
        original_map: Tagged<Map>,
        new_map: Tagged<Map>,
    ) {
        if Map::is_dictionary_map(new_map.arrow()) {
            print_f_io_file(file, c"[migrating to slow]\n".as_ptr(), rt::va!());
            return;
        }
        print_f_io_file(file, c"[migrating]".as_ptr(), rt::va!());
        let o = Map::instance_descriptors(original_map.arrow());
        let n = Map::instance_descriptors(new_map.arrow());
        let mut range = Map::iterate_own_descriptors(original_map.arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let o_r = DescriptorArray::get_details(o.arrow(), i).representation();
            let n_r = DescriptorArray::get_details(n.arrow(), i).representation();
            let name = DescriptorArray::get_key(o.arrow(), i);
            if is_string_heap_object(name.base) {
                String::print_on(cast::<Tagged<Name>, Tagged<String>, String, Name>(name).arrow(), file);
            } else {
                print_f_io_file(file, c"{symbol %p}".as_ptr(), rt::va!(name.base.base.ptr() as *mut rt::c_void));
            }
            if !o_r.equals(n_r) {
                print_f_io_file(file, c":%s->%s ".as_ptr(), rt::va!(o_r.mnemonic(), n_r.mnemonic()));
            } else if matches!(DescriptorArray::get_details(o.arrow(), i).location(), PropertyLocation::Descriptor)
                && matches!(DescriptorArray::get_details(n.arrow(), i).location(), PropertyLocation::Field)
            {
                print_f_io_file(file, c" ".as_ptr(), rt::va!());
            }
            InternalIndex::inc(&raw mut begin);
        }
        if Map::elements_kind(original_map.arrow()) != Map::elements_kind(new_map.arrow()) {
            print_f_io_file(
                file,
                c"elements_kind[%i->%i]".as_ptr(),
                rt::va!(Map::elements_kind(original_map.arrow()) as i32, Map::elements_kind(new_map.arrow()) as i32),
            );
        }
        print_f_io_file(file, c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn is_unmodified_api_object(o: FullObjectSlot) -> bool {
        let object = o.deref();
        if HeapObject::is_smi_object(object) {
            return false;
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object);
        let map = HeapObject::map(heap_object.arrow());
        if !is_js_object_map_(map) {
            return false;
        }
        if !Self::is_droppable_api_object(map) {
            return false;
        }
        let maybe_constructor = Map::get_constructor(map.arrow());
        if !is_js_function(maybe_constructor) {
            return false;
        }
        let js_object = cast::<TaggedObject, Tagged<Self>, Self, Object>(object);
        if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            Self::elements(js_object.arrow()).arrow(),
        )) != 0
        {
            return false;
        }
        // Check that the object is not a key in a WeakMap (over-approximation).
        if !is_undefined_object(JSReceiver::get_identity_hash(js_object.arrow() as *mut JSReceiver)) {
            return false;
        }
        let constructor = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(maybe_constructor);
        JSFunction::initial_map(constructor.arrow()).base.base.eq(map.base.base)
    }

    pub unsafe fn update_prototype_user_registration(
        old_map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        isolate: *mut Isolate,
    ) {
        let was_registered = Self::unregister_prototype_user(old_map, isolate);
        if HeapObject::map(old_map.arrow().arrow().arrow() as *const HeapObject).base.base.ne(HeapObject::map(
            new_map.arrow().arrow().arrow() as *const HeapObject,
        )
        .base
        .base)
        {
            // Only JSGlobalProxy maps can change their meta_map (upon navigation,
            // detachment, or remote context reinitialization). Clear the cached
            // object_create_map so it is not reused across native contexts.
            let mut proto_info = <Tagged<PrototypeInfo>>::new();
            if Map::try_get_prototype_info(old_map.arrow().arrow().arrow(), &raw mut proto_info) {
                PrototypeInfo::clear_object_create_map(proto_info.arrow());
            }
        }
        Map::set_prototype_info(
            new_map.arrow().arrow().arrow(),
            Map::prototype_info(old_map.arrow().arrow().arrow()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_info(
            old_map.arrow().arrow().arrow(),
            TaggedUnion::<UnionPrototypeInfoSmi, TaggedObject>::from_tagged_smi(Smi::zero()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if (*V8_FLAGS.p()).trace_prototype_users.to_bool() {
            print_f(
                c"Moving prototype_info %p from map %p to map %p.\n".as_ptr(),
                rt::va!(
                    Map::prototype_info(new_map.arrow().arrow().arrow()).base.base.ptr() as *mut rt::c_void,
                    HeapObject::ptr(old_map.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
                    HeapObject::ptr(new_map.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void
                ),
            );
        }
        if was_registered {
            if Map::has_prototype_info(new_map.arrow().arrow().arrow()) {
                // The new map isn't registered with its prototype yet; reflect this fact
                // in the PrototypeInfo it just inherited from the old map.
                PrototypeInfo::set_registry_slot(
                    cast::<
                        TaggedUnion<UnionPrototypeInfoSmi, TaggedObject>,
                        Tagged<PrototypeInfo>,
                        PrototypeInfo,
                        UnionPrototypeInfoSmi,
                    >(Map::prototype_info(new_map.arrow().arrow().arrow()))
                    .arrow(),
                    PrototypeInfo::UNREGISTERED,
                );
            }
            Self::lazy_register_prototype_user(new_map, isolate);
        }
    }

    /// Updates prototype chain tracking information when an object changes its
    /// map from |old_map| to |new_map|.
    pub unsafe fn notify_map_change(old_map: DirectHandle<Map>, new_map: DirectHandle<Map>, isolate: *mut Isolate) {
        if !Map::is_prototype_map(old_map.arrow().arrow().arrow()) {
            return;
        }
        Self::invalidate_prototype_chains(old_map.deref());
        // If the map was registered with its prototype before, ensure that it
        // registers with its new prototype now. This preserves the invariant that
        // when a map on a prototype chain is registered with its prototype, then
        // all prototypes further up the chain are also registered with their
        // respective prototypes.
        Self::update_prototype_user_registration(old_map, new_map, isolate);
    }
}

/// To migrate a fast instance to a fast map:
/// - First check whether the instance needs to be rewritten. If not, simply
///   change the map.
/// - Otherwise, allocate a fixed array large enough to hold all fields, in
///   addition to unused space.
/// - Copy all existing properties in, in the following order: backing store
///   properties, unused fields, inobject properties.
/// - If all allocation succeeded, commit the state atomically:
///   * Copy inobject properties from the backing store back into the object.
///   * Trim the difference in instance size of the object. This also cleanly
///     frees inobject properties that moved to the backing store.
///   * If there are properties left in the backing store, trim of the space used
///     to temporarily store the inobject properties.
///   * If there are properties left in the backing store, install the backing
///     store.
pub unsafe fn migrate_fast_to_fast(isolate: *mut Isolate, object: DirectHandle<JSObject>, new_map: DirectHandle<Map>) {
    let old_map =
        DirectHandle::<Map>::with_object(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate);
    // In case of a regular transition.
    if Map::get_back_pointer(new_map.arrow().arrow().arrow()).base.eq(old_map.deref().base.base) {
        // If the map does not add named properties, simply set the map.
        if Map::number_of_own_descriptors(old_map.arrow().arrow().arrow())
            == Map::number_of_own_descriptors(new_map.arrow().arrow().arrow())
        {
            HeapObject::set_map_isolate::<Isolate>(
                object.arrow().arrow().arrow() as *mut HeapObject,
                isolate,
                new_map.deref(),
                RELEASE_STORE,
            );
            return;
        }
        // If the map adds a new Descriptor property, simply set the map.
        let details = Map::get_last_descriptor_details(new_map.arrow().arrow().arrow());
        if matches!(details.location(), PropertyLocation::Descriptor) {
            HeapObject::set_map_isolate::<Isolate>(
                object.arrow().arrow().arrow() as *mut HeapObject,
                isolate,
                new_map.deref(),
                RELEASE_STORE,
            );
            return;
        }
        // Check if we still have space in the {object}, in which case we
        // can also simply set the map (modulo a special case for mutable
        // double boxes).
        let index = FieldIndex::for_details(new_map.deref(), details);
        if index.is_inobject()
            || (index.outobject_array_index() as u32)
                < *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(
                    JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver).arrow(),
                ))
        {
            // Allocate HeapNumbers for double fields.
            if index.is_double() {
                let mut value = FactoryBase::<Factory>::new_uninitialized_heap_number(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                );
                JSObject::fast_property_at_put(
                    object.arrow().arrow().arrow(),
                    index,
                    TaggedObject::from_tagged_impl(value.deref().base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            HeapObject::set_map_isolate::<Isolate>(
                object.arrow().arrow().arrow() as *mut HeapObject,
                isolate,
                new_map.deref(),
                RELEASE_STORE,
            );
            return;
        }
        // This migration is a transition from a map that has run out of property
        // space. Extend the backing store.
        let grow_by = Map::unused_property_fields(new_map.arrow().arrow().arrow()).wrapping_add(1);
        let old_storage = DirectHandle::<PropertyArray>::with_object(
            JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver),
            isolate,
        );
        let new_storage = Factory::copy_property_array_and_grow(Isolate::factory(isolate), old_storage, grow_by as u32);
        // Properly initialize newly added property.
        let mut value: DirectHandle<Object> = if details.representation().is_double() {
            DirectHandle::<Object>::from_handle_uninitialized_heap_number(
                FactoryBase::<Factory>::new_uninitialized_heap_number(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        } else {
            DirectHandle::<Object>::from_handle_uninitialized_hole(FactoryBase::<Factory>::uninitialized_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        };
        PropertyArray::set(new_storage.arrow().arrow().arrow(), index.outobject_array_index(), value.deref_object());
        // From here on we cannot fail and we shouldn't GC anymore.
        // Set the new property value and do the map transition.
        JSReceiver::set_properties(
            object.arrow().arrow().arrow() as *mut JSReceiver,
            <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<PropertyArray>(new_storage.deref()),
        );
        HeapObject::set_map_isolate::<Isolate>(
            object.arrow().arrow().arrow() as *mut HeapObject,
            isolate,
            new_map.deref(),
            RELEASE_STORE,
        );
        return;
    }
    let mut old_number_of_fields: i32 = 0;
    let number_of_fields = Map::number_of_fields(new_map.arrow().arrow().arrow(), ConcurrencyMode::Synchronous);
    let inobject = Map::get_in_object_properties(new_map.arrow().arrow().arrow());
    let unused = Map::unused_property_fields(new_map.arrow().arrow().arrow());
    // Nothing to do if no functions were converted to fields and no smis were
    // converted to doubles.
    if !Map::instances_need_rewriting_i32(
        old_map.arrow().arrow().arrow(),
        new_map.deref(),
        number_of_fields,
        inobject,
        unused,
        &raw mut old_number_of_fields,
        ConcurrencyMode::Synchronous,
    ) {
        HeapObject::set_map_isolate::<Isolate>(
            object.arrow().arrow().arrow() as *mut HeapObject,
            isolate,
            new_map.deref(),
            RELEASE_STORE,
        );
        return;
    }
    let total_size = number_of_fields.wrapping_add(unused);
    let external = total_size.wrapping_sub(inobject);
    let array = Factory::new_property_array(Isolate::factory(isolate), external as u32, AllocationType::Young);
    // We use this array to temporarily store the inobject properties.
    let inobject_props = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        inobject as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let old_descriptors = DirectHandle::<DescriptorArray>::with_object(
        Map::instance_descriptors(old_map.arrow().arrow().arrow()),
        isolate,
    );
    let new_descriptors = DirectHandle::<DescriptorArray>::with_object(
        Map::instance_descriptors(new_map.arrow().arrow().arrow()),
        isolate,
    );
    let old_nof = Map::number_of_own_descriptors(old_map.arrow().arrow().arrow());
    let new_nof = Map::number_of_own_descriptors(new_map.arrow().arrow().arrow());
    // This method only supports generalizing instances to at least the same
    // number of properties.
    let mut range = InternalIndexRange::new(old_nof as usize);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let details = DescriptorArray::get_details(new_descriptors.arrow().arrow().arrow(), i);
            if !matches!(details.location(), PropertyLocation::Field) {
                break 'next;
            }
            let old_details = DescriptorArray::get_details(old_descriptors.arrow().arrow().arrow(), i);
            let old_representation = old_details.representation();
            let representation = details.representation();
            let mut value: Handle<UnionHeapNumberHoleUninitializedHeapNumber>;
            if matches!(old_details.location(), PropertyLocation::Descriptor) {
                if matches!(old_details.kind(), PropertyKind::Accessor) {
                    // In case of Accessor -> Data property reconfiguration, the property
                    // must already be prepared for data of certain type.
                    if details.representation().is_double() {
                        value = Handle::<UnionHeapNumberHoleUninitializedHeapNumber>::from_handle::<
                            UninitializedHeapNumber,
                        >(FactoryBase::<Factory>::new_uninitialized_heap_number(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ));
                    } else {
                        value = Handle::<UnionHeapNumberHoleUninitializedHeapNumber>::from_handle::<UninitializedHole>(
                            FactoryBase::<Factory>::uninitialized_value(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                } else {
                    value = Handle::<UnionHeapNumberHoleUninitializedHeapNumber>::from_handle::<UnionHeapNumberBigInt>(
                        handle::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt>(
                            cast::<
                                TaggedObject,
                                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                                UnionHeapNumberBigInt,
                                Object,
                            >(DescriptorArray::get_strong_value(
                                old_descriptors.arrow().arrow().arrow(),
                                i,
                            )),
                            isolate,
                        ),
                    );
                }
            } else {
                let index = FieldIndex::for_details(old_map.deref(), old_details);
                value = Handle::<UnionHeapNumberHoleUninitializedHeapNumber>::from_handle::<UnionHeapNumberBigInt>(
                    handle::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt>(
                        JSObject::raw_fast_property_at(object.arrow().arrow().arrow(), index),
                        isolate,
                    ),
                );
                if !old_representation.is_double() && representation.is_double() {
                    value = Object::new_storage_for(isolate, value, representation);
                } else if old_representation.is_double() && !representation.is_double() {
                    if is_uninitialized_heap_number(value.deref_3().base) {
                        value = Handle::<UnionHeapNumberHoleUninitializedHeapNumber>::from_handle::<UninitializedHole>(
                            FactoryBase::<Factory>::uninitialized_value(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    } else {
                        value =
                            Handle::<UnionHeapNumberHoleUninitializedHeapNumber>::from_handle::<UnionHeapNumberBigInt>(
                                Object::wrap_for_read::<Isolate, Factory, { AllocationType::Young as u8 }>(
                                    isolate,
                                    cast::<
                                        Handle<UnionHeapNumberHoleUninitializedHeapNumber>,
                                        Handle<UnionHeapNumberBigInt>,
                                        UnionHeapNumberBigInt,
                                        UnionHeapNumberHoleUninitializedHeapNumber,
                                    >(value),
                                    old_representation,
                                ),
                            );
                    }
                }
            }
            let target_offset = DescriptorArray::get_offset_in_words(new_descriptors.arrow().arrow().arrow(), i);
            if details.is_in_object() {
                let target_index = target_offset
                    .wrapping_sub(Map::get_in_object_properties_start_in_words(new_map.arrow().arrow().arrow()) as i32);
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    inobject_props.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    target_index as u32,
                    value.deref_3().base,
                    DEFAULT_MODE,
                );
            } else {
                let target_index = PropertyArray::offset_in_words_to_index(target_offset);
                PropertyArray::set(array.arrow().arrow().arrow(), target_index, value.deref_3().base);
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    let mut range_2 = InternalIndexRange::with_max(old_nof as usize, new_nof as usize);
    let mut begin_2 = InternalIndexRange::begin(&raw mut range_2);
    let end_2 = InternalIndexRange::end(&raw mut range_2);
    while begin_2.ne(end_2) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin_2);
            let details = DescriptorArray::get_details(new_descriptors.arrow().arrow().arrow(), i);
            if !matches!(details.location(), PropertyLocation::Field) {
                break 'next;
            }
            let mut value: DirectHandle<Object> = if details.representation().is_double() {
                DirectHandle::<Object>::from_handle_uninitialized_heap_number(
                    FactoryBase::<Factory>::new_uninitialized_heap_number(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            } else {
                DirectHandle::<Object>::from_handle_uninitialized_hole(FactoryBase::<Factory>::uninitialized_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            };
            let target_offset = DescriptorArray::get_offset_in_words(new_descriptors.arrow().arrow().arrow(), i);
            if details.is_in_object() {
                let target_index = target_offset
                    .wrapping_sub(Map::get_in_object_properties_start_in_words(new_map.arrow().arrow().arrow()) as i32);
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    inobject_props.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    target_index as u32,
                    value.deref_object(),
                    DEFAULT_MODE,
                );
            } else {
                let target_index = PropertyArray::offset_in_words_to_index(target_offset);
                PropertyArray::set(array.arrow().arrow().arrow(), target_index, value.deref_object());
            }
        }
        InternalIndex::inc(&raw mut begin_2);
    }
    // From here on we cannot fail and we shouldn't GC anymore.
    let heap = Isolate::heap(isolate);
    // Copy (real) inobject properties. If necessary, stop at number_of_fields to
    // avoid overwriting |one_pointer_filler_map|.
    let limit = inobject.min(number_of_fields);
    for i in 0..limit {
        let index = FieldIndex::for_property_index(new_map.deref(), i, Representation::tagged());
        let mut value = <TaggedArrayBase<FixedArray, Object>>::get(
            inobject_props.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i as u32,
        );
        JSObject::fast_property_at_put(
            object.arrow().arrow().arrow(),
            index,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    JSReceiver::set_properties(
        object.arrow().arrow().arrow() as *mut JSReceiver,
        <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<PropertyArray>(array.deref()),
    );
    // Create filler object past the new instance size.
    let old_instance_size = Map::instance_size(old_map.arrow().arrow().arrow());
    let new_instance_size = Map::instance_size(new_map.arrow().arrow().arrow());
    let instance_size_delta = old_instance_size.wrapping_sub(new_instance_size);
    if instance_size_delta > 0 {
        Heap::notify_object_size_change(
            heap,
            object.deref().base,
            old_instance_size,
            new_instance_size,
            StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(true),
        );
    }
    // We are storing the new map using release store after creating a filler for
    // the left-over space to avoid races with the sweeper thread.
    HeapObject::set_map_isolate::<Isolate>(
        object.arrow().arrow().arrow() as *mut HeapObject,
        isolate,
        new_map.deref(),
        RELEASE_STORE,
    );
}

pub unsafe fn migrate_fast_to_slow(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    new_map: DirectHandle<Map>,
    expected_additional_properties: i32,
) {
    // The global object is always normalized.
    // JSGlobalProxy must never be normalized
    let _scope = rt::scoped(HandleScope::new(isolate));
    let map =
        DirectHandle::<Map>::with_object(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate);
    // Allocate new content.
    let real_size = Map::number_of_own_descriptors(map.arrow().arrow().arrow());
    let mut property_count = real_size;
    if expected_additional_properties > 0 {
        property_count = property_count.wrapping_add(expected_additional_properties);
    } else {
        // Make space for two more properties.
        let initial_capacity = NameDictionary::INITIAL_CAPACITY;
        property_count = property_count.wrapping_add(initial_capacity);
    }
    let mut dictionary = Factory::new_name_dictionary(Isolate::factory(isolate), property_count);
    let descs =
        DirectHandle::<DescriptorArray>::with_object(Map::instance_descriptors(map.arrow().arrow().arrow()), isolate);
    let mut range = InternalIndexRange::new(real_size as usize);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        let details = DescriptorArray::get_details(descs.arrow().arrow().arrow(), i);
        let key =
            DirectHandle::<Name>::with_object(DescriptorArray::get_key(descs.arrow().arrow().arrow(), i), isolate);
        let mut value: DirectHandle<Object>;
        if matches!(details.location(), PropertyLocation::Field) {
            let index = FieldIndex::for_details(map.deref(), details);
            if matches!(details.kind(), PropertyKind::Data) {
                value = DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    UnionHeapNumberBigInt,
                >(
                    JSObject::raw_fast_property_at(object.arrow().arrow().arrow(), index),
                    isolate,
                ));
                if details.representation().is_double() {
                    if is_uninitialized_heap_number(value.deref_object()) {
                        // This might happen when we are migrating a half-initialized
                        // object literal in order to replace this property with an
                        // accessor pair.
                        value = DirectHandle::<Object>::from_handle_uninitialized_hole(
                            FactoryBase::<Factory>::uninitialized_value(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    } else {
                        let old_value = HeapNumber::value(
                            cast::<DirectHandle<Object>, DirectHandle<HeapNumber>, HeapNumber, Object>(value)
                                .arrow()
                                .arrow()
                                .arrow(),
                        );
                        value = DirectHandle::<Object>::from_handle_heap_number(
                            FactoryBase::<Factory>::new_heap_number_young(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                old_value,
                            ),
                        );
                    }
                }
            } else {
                value = DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    UnionHeapNumberBigInt,
                >(
                    JSObject::raw_fast_property_at(object.arrow().arrow().arrow(), index),
                    isolate,
                ));
            }
        } else {
            value = direct_handle_tagged::<TaggedObject, Object>(
                DescriptorArray::get_strong_value(descs.arrow().arrow().arrow(), i),
                isolate,
            );
        }
        let constness = PropertyConstness::Mutable;
        let d = PropertyDetails::with_kind_and_constness(details.kind(), details.attributes(), constness, 0);
        dictionary = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(isolate, dictionary, key, value, d, std::ptr::null_mut::<InternalIndex>())
        .to_handle_checked();
        InternalIndex::inc(&raw mut begin);
    }
    // Copy the next enumeration index from instance descriptor.
    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::set_next_enumeration_index(
        dictionary.arrow().arrow().arrow() as *mut BaseNameDictionary<NameDictionary, NameDictionaryShape>,
        real_size.wrapping_add(1),
    );
    // TODO(pthier): Add flags to swiss dictionaries.
    NameDictionary::set_may_have_interesting_properties(
        dictionary.arrow().arrow().arrow(),
        Map::may_have_interesting_properties(map.arrow().arrow().arrow()),
    );
    // From here on we cannot fail and we shouldn't GC anymore.
    let heap = Isolate::heap(isolate);
    // Resize the object in the heap if necessary.
    let old_instance_size = Map::instance_size(map.arrow().arrow().arrow());
    let new_instance_size = Map::instance_size(new_map.arrow().arrow().arrow());
    let instance_size_delta = old_instance_size.wrapping_sub(new_instance_size);
    if instance_size_delta > 0 {
        Heap::notify_object_size_change(
            heap,
            object.deref().base,
            old_instance_size,
            new_instance_size,
            StrongAlias::<ClearRecordedSlotsTag, bool>::from_move(true),
        );
    }
    // We are storing the new map using release store after creating a filler for
    // the left-over space to avoid races with the sweeper thread.
    HeapObject::set_map_isolate::<Isolate>(
        object.arrow().arrow().arrow() as *mut HeapObject,
        isolate,
        new_map.deref(),
        RELEASE_STORE,
    );
    JSReceiver::set_properties(
        object.arrow().arrow().arrow() as *mut JSReceiver,
        <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<NameDictionary>(dictionary.deref()),
    );
    // Ensure that in-object space of slow-mode object does not contain random
    // garbage.
    let inobject_properties = Map::get_in_object_properties(new_map.arrow().arrow().arrow());
    if inobject_properties != 0 {
        for i in 0..inobject_properties {
            let index = FieldIndex::for_property_index(new_map.deref(), i, Representation::tagged());
            JSObject::fast_property_at_put(
                object.arrow().arrow().arrow(),
                index,
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
}

impl JSObject {
    pub unsafe fn migrate_to_map(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        new_map: DirectHandle<Map>,
        expected_additional_properties: i32,
    ) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        if HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).base.base.eq(new_map.deref().base.base)
        {
            return;
        }
        let old_map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        Self::notify_map_change(old_map, new_map, isolate);
        if Map::is_dictionary_map(old_map.arrow().arrow().arrow()) {
            // For slow-to-fast migrations JSObject::migrate_slow_to_fast()
            // must be used instead.
            check!(Map::is_dictionary_map(new_map.arrow().arrow().arrow()), c"new_map->is_dictionary_map()");
            // Slow-to-slow migration is trivial.
            HeapObject::set_map_isolate::<Isolate>(
                object.arrow().arrow().arrow() as *mut HeapObject,
                isolate,
                new_map.deref(),
                RELEASE_STORE,
            );
        } else if !Map::is_dictionary_map(new_map.arrow().arrow().arrow()) {
            migrate_fast_to_fast(isolate, object, new_map);
            if Map::is_prototype_map(old_map.arrow().arrow().arrow()) {
                // Transfer ownership to the new map. Keep the descriptor pointer of the
                // old map intact because the concurrent marker might be iterating the
                // object with the old map.
                Map::set_owns_descriptors(old_map.arrow().arrow().arrow(), false);
                // Ensure that no transition was inserted for prototype migrations.
            }
        } else {
            migrate_fast_to_slow(isolate, object, new_map, expected_additional_properties);
        }
        // Careful: Don't allocate here!
        // For some callers of this method, |object| might be in an inconsistent
        // state now: the new map might have a new elements_kind, but the object's
        // elements pointer hasn't been updated yet. Callers will fix this, but in
        // the meantime, (indirectly) calling JSObjectVerify() must be avoided.
        // When adding code here, add a DisallowGarbageCollection too.
    }

    /// Forces a prototype without any of the checks that the regular set_prototype
    /// would do.
    pub unsafe fn force_set_prototype(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        proto: DirectHandleNullJSPrototype,
    ) {
        // object.__proto__ = proto;
        let old_map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        let new_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            old_map,
            c"ForceSetPrototype".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_prototype_isolate(isolate, new_map, proto, true);
        Self::migrate_to_map(isolate, object, new_map, 0);
    }
}

impl JSGlobalProxy {
    /// Migrates |global_proxy| to a new contextless map configured with the given
    /// |prototype| and |constructor|.
    pub unsafe fn migrate_to_contextless_map(
        isolate: *mut Isolate,
        global_proxy: DirectHandle<Self>,
        prototype: DirectHandleNullJSPrototype,
        constructor: DirectHandleNullFunctionTemplateInfo,
        reason: *const i8,
    ) {
        // NOTE: Turbofan's JSNativeContextSpecialization and Maglev depend on
        // detach_global or navigation causing a map change.
        let old_map = DirectHandle::<Map>::with_object(
            HeapObject::map(global_proxy.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        let new_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            old_map,
            reason,
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        // Detach the new map from the native context (by using the contextless
        // meta_map) before migrating so update_prototype_user_registration detects the
        // context change and clears the cached object_create_map in PrototypeInfo.
        HeapObject::set_map(
            new_map.arrow().arrow().arrow() as *mut HeapObject,
            isolate,
            <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).meta_map()),
        );
        Map::set_constructor(
            new_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(constructor.deref_2().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_isolate(isolate, new_map, prototype, true);
        JSObject::migrate_to_map(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_global_proxy(global_proxy),
            new_map,
            0,
        );
    }
}

impl JSObject {
    pub unsafe fn set_property_with_interceptor(
        it: *mut LookupIterator,
        should_throw: Maybe<ShouldThrow>,
        value: DirectHandle<Object>,
    ) -> Maybe<InterceptorResult> {
        set_property_with_interceptor_internal(it, LookupIterator::get_interceptor(it), should_throw, value)
    }

    /// Returns a new map with all transitions dropped from the object's current
    /// map and the ElementsKind set.
    pub unsafe fn get_elements_transition_map(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        to_kind: ElementsKind,
    ) -> DirectHandle<Map> {
        let map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        Map::transition_elements_to(isolate, map, to_kind)
    }

    /// Extend the receiver with a single fast property appeared first in the
    /// passed map. This also extends the property backing store if necessary.
    pub unsafe fn allocate_storage_for_map(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mut map: DirectHandle<Map>,
    ) {
        let obj_kind = Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow());
        let map_kind = Map::elements_kind(map.arrow().arrow().arrow());
        if map_kind != obj_kind {
            let mut to_kind = get_more_general_elements_kind(map_kind, obj_kind);
            if is_dictionary_elements_kind(obj_kind) {
                to_kind = obj_kind;
            }
            if is_dictionary_elements_kind(to_kind) {
                Self::normalize_elements(isolate, object);
            } else {
                Self::transition_elements_kind(isolate, object, to_kind);
            }
            {
                rt::local!(t = MapUpdater::construct(isolate, map));
                map = MapUpdater::reconfigure_elements_kind(t, to_kind);
            }
        }
        let number_of_fields = Map::number_of_fields(map.arrow().arrow().arrow(), ConcurrencyMode::Synchronous);
        let inobject = Map::get_in_object_properties(map.arrow().arrow().arrow());
        let unused = Map::unused_property_fields(map.arrow().arrow().arrow());
        let total_size = number_of_fields.wrapping_add(unused);
        let external = total_size.wrapping_sub(inobject);
        // Allocate mutable double boxes if necessary. It is always necessary if we
        // have external properties, but is also necessary if we only have inobject
        // properties but don't unbox double fields.

        let descriptors = DirectHandle::<DescriptorArray>::with_object(
            Map::instance_descriptors(map.arrow().arrow().arrow()),
            isolate,
        );
        let storage = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            inobject as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let array = Factory::new_property_array(Isolate::factory(isolate), external as u32, AllocationType::Young);
        let mut range = Map::iterate_own_descriptors(map.arrow().arrow().arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), i);
                let representation = details.representation();
                if !representation.is_double() {
                    break 'next;
                }
                let index = FieldIndex::for_details(map.deref(), details);
                let box_ = FactoryBase::<Factory>::new_uninitialized_heap_number(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                );
                if index.is_inobject() {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        index.property_index() as u32,
                        TaggedObject::from_tagged_impl(box_.deref().base.base),
                        DEFAULT_MODE,
                    );
                } else {
                    PropertyArray::set(
                        array.arrow().arrow().arrow(),
                        index.outobject_array_index(),
                        TaggedObject::from_tagged_impl(box_.deref().base.base),
                    );
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        JSReceiver::set_properties(
            object.arrow().arrow().arrow() as *mut JSReceiver,
            <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<PropertyArray>(array.deref()),
        );
        for i in 0..inobject {
            let index = FieldIndex::for_property_index(map.deref(), i, Representation::tagged());
            let value = <TaggedArrayBase<FixedArray, Object>>::get(
                storage.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i as u32,
            );
            Self::fast_property_at_put(
                object.arrow().arrow().arrow(),
                index,
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        HeapObject::set_map_isolate::<Isolate>(
            object.arrow().arrow().arrow() as *mut HeapObject,
            isolate,
            map.deref(),
            RELEASE_STORE,
        );
    }

    /// Migrates the given object to a map whose field representations are the
    /// lowest upper bound of all known representations for that field.
    pub unsafe fn migrate_instance(isolate: *mut Isolate, object: DirectHandle<Self>) {
        let original_map =
            Handle::<Map>::with_object(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate);
        let map = Map::update(isolate, DirectHandle::<Map>::from_handle(original_map));
        Map::set_is_migration_target(map.arrow().arrow().arrow(), true);
        Self::migrate_to_map(isolate, object, map, 0);
        if (*V8_FLAGS.p()).trace_migration.to_bool() {
            Self::print_instance_migration(
                object.arrow().arrow().arrow(),
                *stdout.p(),
                original_map.deref(),
                map.deref(),
            );
        }
    }

    /// Migrates the given object only if the target map is already available,
    /// or returns false if such a map is not yet available.
    pub unsafe fn try_migrate_instance(isolate: *mut Isolate, object: DirectHandle<Self>) -> bool {
        rt::object!(no_deoptimization = DisallowDeoptimization::construct_with_isolate(isolate));
        let original_map =
            Handle::<Map>::with_object(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate);
        let mut new_map = DirectHandle::<Map>::new();
        if !Map::try_update(isolate, original_map).to_handle_direct_handle(&raw mut new_map) {
            return false;
        }
        Self::migrate_to_map(isolate, object, new_map, 0);
        if (*V8_FLAGS.p()).trace_migration.to_bool()
            && original_map
                .deref()
                .base
                .base
                .ne(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).base.base)
        {
            Self::print_instance_migration(
                object.arrow().arrow().arrow(),
                *stdout.p(),
                original_map.deref(),
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            );
        }
        true
    }
}

pub unsafe fn try_fast_add_data_property(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object>,
    attributes: PropertyAttributes,
) -> bool {
    if is_special_receiver_map(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject)) {
        return false;
    }
    let map = TransitionsAccessor::search_transition(
        &mut TransitionsAccessor::new(
            isolate,
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            false,
        ),
        name.deref(),
        PropertyKind::Data,
        attributes,
    );
    if map.base.is_null() {
        return false;
    }
    let mut new_map = DirectHandle::<Map>::with_object(map, isolate);
    if Map::is_deprecated(map.arrow()) {
        new_map = Map::update(isolate, new_map);
        if Map::is_dictionary_map(new_map.arrow().arrow().arrow()) {
            return false;
        }
    }
    let descriptor = Map::last_added(new_map.arrow().arrow().arrow());
    new_map = Map::prepare_for_data_property(isolate, new_map, descriptor, PropertyConstness::Const, value);
    if Map::is_dictionary_map(new_map.arrow().arrow().arrow()) {
        return false;
    }
    JSObject::migrate_to_map(isolate, object, new_map, 0);
    // TODO(leszeks): Avoid re-loading the property details, which we already
    // loaded in prepare_for_data_property.
    let details =
        DescriptorArray::get_details(Map::instance_descriptors(new_map.arrow().arrow().arrow()).arrow(), descriptor);
    JSObject::write_to_field(object.arrow().arrow().arrow(), descriptor, details, value.deref_object());
    true
}

impl JSObject {
    pub unsafe fn add_property(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mut name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) {
        name = Factory::internalize_name_name_2(Isolate::factory(isolate), name);
        if try_fast_add_data_property(isolate, object, name, value, attributes) {
            return;
        }
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                name,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        let _cmp = cmp_ne_impl_lookup_iterator_state(LookupIteratorState::ACCESS_CHECK, LookupIterator::state(it));
        rt::check!(_cmp, v8_fatal, c"LookupIterator::ACCESS_CHECK != it.state()");
        check!(Object::add_data_property(it, value, attributes, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError), StoreOrigin::Named, EnforceDefineSemantics::Set).is_just(), c"Object::AddDataProperty(&it, value, attributes, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
    }

    /// {name} must be a UTF-8 encoded, null-terminated string.
    pub unsafe fn add_property_str(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: *const i8,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) {
        Self::add_property(
            isolate,
            object,
            DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8>::from_s(name),
            )),
            value,
            attributes,
        );
    }

    /// Reconfigures a property to a data property with attributes, even if it is not
    /// reconfigurable.
    /// Requires a LookupIterator that does not look at the prototype chain beyond
    /// hidden prototypes.
    pub unsafe fn define_own_property_ignore_attributes_object(
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
        should_throw: Maybe<ShouldThrow>,
        handling: AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
        store_origin: StoreOrigin,
        old_value: MaybeDirectHandle<Object>,
    ) -> Maybe<bool> {
        LookupIterator::update_protector(it, MaybeDirectHandle::<Object>::from_direct_handle(value), old_value);
        loop {
            match LookupIterator::state(it) {
                LookupIteratorState::JSPROXY
                | LookupIteratorState::TRANSITION
                | LookupIteratorState::STRING_LOOKUP_START_OBJECT
                | LookupIteratorState::MODULE_NAMESPACE => {
                    unreachable!();
                }
                LookupIteratorState::WASM_OBJECT => {
                    // {add_data_property} will throw if no other case is hit.
                }
                LookupIteratorState::ACCESS_CHECK => {
                    if !LookupIterator::has_access(it) {
                        let isolate = LookupIterator::isolate(it);
                        if Isolate::report_failed_access_check(isolate, LookupIterator::get_holder::<Self>(it))
                            .is_empty()
                        {
                            return nothing_bool();
                        }
                        unreachable!();
                    }
                }
                // If there's an interceptor, try to store the property with the
                // interceptor.
                // In case of success, the attributes will have been reset to the default
                // attributes of the interceptor, rather than the incoming attributes.
                //
                // TODO(verwaest): JSProxy afterwards verify the attributes that the
                // JSProxy claims it has, and verifies that they are compatible. If not,
                // they throw. Here we should do the same.
                LookupIteratorState::INTERCEPTOR => {
                    let mut result = InterceptorResult::False;
                    if matches!(semantics, EnforceDefineSemantics::Define) {
                        let mut descriptor = PropertyDescriptor::new();
                        PropertyDescriptor::set_configurable(&raw mut descriptor, (attributes & DONT_DELETE) == 0);
                        PropertyDescriptor::set_enumerable(&raw mut descriptor, (attributes & DONT_ENUM) == 0);
                        PropertyDescriptor::set_writable(&raw mut descriptor, (attributes & READ_ONLY) == 0);
                        PropertyDescriptor::set_value(
                            &raw mut descriptor,
                            cast::<
                                DirectHandle<Object>,
                                DirectHandle<UnionHeapNumberBigInt>,
                                UnionHeapNumberBigInt,
                                Object,
                            >(value),
                        );
                        if !Maybe::<InterceptorResult>::to(
                            &define_property_with_interceptor_internal(
                                it,
                                LookupIterator::get_interceptor(it),
                                should_throw,
                                &raw mut descriptor,
                            ),
                            &raw mut result,
                        ) {
                            // An exception was thrown in the interceptor. Propagate.
                            return nothing_bool();
                        }
                    } else if matches!(handling, AccessorInfoHandling::DONT_FORCE_FIELD) {
                        if !Maybe::<InterceptorResult>::to(
                            &Self::set_property_with_interceptor(it, should_throw, value),
                            &raw mut result,
                        ) {
                            // An exception was thrown in the interceptor. Propagate.
                            return nothing_bool();
                        }
                    } else {
                        result = InterceptorResult::NotIntercepted;
                    }
                    match result {
                        InterceptorResult::False => {
                            // Throw type_error if necessary in case the callback failed
                            // to define the property.
                            return Object::cannot_create_property(
                                LookupIterator::isolate(it),
                                LookupIterator::get_receiver(it),
                                DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it)),
                                should_throw,
                            );
                        }
                        InterceptorResult::True => return just_move::<bool>(true),
                        InterceptorResult::NotIntercepted => {
                            // Proceed lookup.
                        }
                    }
                    if matches!(semantics, EnforceDefineSemantics::Define) {
                        LookupIterator::restart(it);
                        let can_define = Self::check_if_can_define_as_configurable(
                            LookupIterator::isolate(it),
                            it,
                            value,
                            should_throw,
                        );
                        if can_define.is_nothing() || !Maybe::<bool>::from_just(&raw const can_define) {
                            return can_define;
                        }
                    }
                    // The interceptor declined to handle the operation, so proceed defining
                    // own property without the interceptor.
                    let isolate = LookupIterator::isolate(it);
                    let receiver = LookupIterator::get_receiver(it);
                    rt::local!(
                        own_lookup = LookupIterator::construct_with_key(
                            isolate,
                            receiver,
                            LookupIterator::get_key(it),
                            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                        )
                    );
                    return Self::define_own_property_ignore_attributes_object(
                        own_lookup,
                        value,
                        attributes,
                        should_throw,
                        handling,
                        semantics,
                        store_origin,
                        MaybeDirectHandle::<Object>::new(),
                    );
                }
                LookupIteratorState::ACCESSOR => {
                    let accessors = LookupIterator::get_accessors(it);
                    // Special handling for AccessorInfo, which behaves like a data
                    // property.
                    if is_accessor_info(accessors.deref_object())
                        && matches!(handling, AccessorInfoHandling::DONT_FORCE_FIELD)
                    {
                        let current_attributes = LookupIterator::property_attributes(it);
                        // Ensure the context isn't changed after calling into accessors.
                        // Update the attributes before calling the setter. The setter may
                        // later change the shape of the property.
                        if current_attributes != attributes {
                            if LookupIterator::transition_to_accessor_pair(it, accessors, attributes).is_empty() {
                                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                            }
                        }
                        return Object::set_property_with_accessor(
                            it,
                            cast::<DirectHandle<Object>, DirectHandle<AccessorInfo>, AccessorInfo, Object>(accessors),
                            value,
                            should_throw,
                        );
                    }
                    LookupIterator::reconfigure_data_property(it, value, attributes);
                    return just_move::<bool>(true);
                }
                LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                    return Object::redefine_incompatible_property(
                        LookupIterator::isolate(it),
                        DirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it)),
                        value,
                        should_throw,
                    );
                }
                LookupIteratorState::DATA => {
                    // Regular property update if the attributes match.
                    if LookupIterator::property_attributes(it) == attributes {
                        return Object::set_data_property(it, value);
                    }
                    // The non-matching attribute case for JSTypedArrays has already been
                    // handled by JSTypedArray::define_own_property.
                    // Reconfigure the data property if the attributes mismatch.
                    LookupIterator::reconfigure_data_property(it, value, attributes);
                    return just_move::<bool>(true);
                }
                LookupIteratorState::NOT_FOUND => {
                    return Object::add_data_property(it, value, attributes, should_throw, store_origin, semantics);
                }
            }
            LookupIterator::next(it);
        }
    }

    pub unsafe fn set_own_property_ignore_attributes(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                Isolate::Current(),
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                name,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::define_own_property_ignore_attributes_object_direct_handle(
            it,
            value,
            attributes,
            AccessorInfoHandling::DONT_FORCE_FIELD,
            EnforceDefineSemantics::Set,
        )
    }

    pub unsafe fn set_own_element_ignore_attributes(
        object: DirectHandle<Self>,
        index: usize,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                index,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::define_own_property_ignore_attributes_object_direct_handle(
            it,
            value,
            attributes,
            AccessorInfoHandling::DONT_FORCE_FIELD,
            EnforceDefineSemantics::Set,
        )
    }

    pub unsafe fn define_property_or_element_ignore_attributes(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                *key,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::define_own_property_ignore_attributes_object_direct_handle(
            it,
            value,
            attributes,
            AccessorInfoHandling::DONT_FORCE_FIELD,
            EnforceDefineSemantics::Set,
        )
    }

    /// Used from JSReceiver.
    pub unsafe fn get_property_attributes_with_interceptor(it: *mut LookupIterator) -> Maybe<u32> {
        get_property_attributes_with_interceptor_internal(it, LookupIterator::get_interceptor(it))
    }

    pub unsafe fn normalize_properties_bool(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
        expected_additional_properties: i32,
        use_cache: bool,
        reason: *const i8,
    ) {
        if !JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver) {
            return;
        }
        let map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        let new_map = DirectHandle::<Map>::from_handle(Map::normalize_elements_kind(
            isolate,
            map,
            Map::elements_kind(map.arrow().arrow().arrow()),
            DirectHandleNullJSPrototype::new(),
            mode,
            use_cache,
            reason,
        ));
        Self::migrate_to_map(isolate, object, new_map, expected_additional_properties);
    }

    pub unsafe fn migrate_slow_to_fast(object: DirectHandle<Self>, mut unused_property_fields: i32, reason: *const i8) {
        let isolate = Isolate::Current();
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        if JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver) {
            return;
        }
        let factory = Isolate::factory(isolate);
        let dictionary = direct_handle_tagged::<Tagged<NameDictionary>, NameDictionary>(
            JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
            isolate,
        );
        let number_of_elements =
            HashTableBase::number_of_elements(dictionary.arrow().arrow().arrow() as *const HashTableBase) as i32;
        // Make sure we preserve dictionary representation if there are too many
        // descriptors.
        if number_of_elements > MAX_NUMBER_OF_DESCRIPTORS {
            return;
        }
        let iteration_order = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            BaseShape<DirectHandle<Name>>,
        >(isolate, dictionary);
        let iteration_length =
            HashTableBase::number_of_elements(dictionary.arrow().arrow().arrow() as *const HashTableBase) as i32;
        let mut number_of_fields: i32 = 0;
        // Compute the length of the instance descriptor.
        for i in 0..iteration_length {
            let mut kind = PropertyKind::Data;
            let index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                iteration_order.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i as u32,
            )) as usize);
            kind = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                index,
            )
            .kind();
            if matches!(kind, PropertyKind::Data) {
                number_of_fields = number_of_fields.wrapping_add(1);
            }
        }
        let old_map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        let inobject_props = Map::get_in_object_properties(old_map.arrow().arrow().arrow());
        // Allocate new map.
        let new_map = DirectHandle::<Map>::from_handle(Map::copy_drop_descriptors(isolate, old_map));
        // We should not only set this bit if we need to. We should not retain the
        // old bit because turning a map into dictionary always sets this bit.
        Map::set_may_have_interesting_properties(
            new_map.arrow().arrow().arrow(),
            Map::has_named_interceptor(new_map.arrow().arrow().arrow())
                || Map::is_access_check_needed(new_map.arrow().arrow().arrow()),
        );
        Map::set_is_dictionary_map(new_map.arrow().arrow().arrow(), false);
        Self::notify_map_change(old_map, new_map, isolate);
        if number_of_elements == 0 {
            // Transform the object.
            Map::set_in_object_unused_property_fields(new_map.arrow().arrow().arrow(), inobject_props);
            HeapObject::set_map_isolate::<Isolate>(
                object.arrow().arrow().arrow() as *mut HeapObject,
                isolate,
                new_map.deref(),
                RELEASE_STORE,
            );
            JSReceiver::set_properties(
                object.arrow().arrow().arrow() as *mut JSReceiver,
                <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged_read_only::<FixedArray>(
                    ReadOnlyRoots::from_isolate(isolate).empty_fixed_array(),
                ),
            );
            // Check that it really works.
            if (*V8_FLAGS.p()).log_maps.to_bool() {
                if (*V8_FLAGS.p()).log.to_bool() {
                    V8FileLogger::map_event(
                        Isolate::v8_file_logger(isolate),
                        c"SlowToFast".as_ptr(),
                        old_map,
                        new_map,
                        reason,
                        DirectHandle::<HeapObject>::new(),
                    );
                }
            }
            return;
        }
        // Allocate the instance descriptor.
        let descriptors = DirectHandle::<DescriptorArray>::from_handle(DescriptorArray::allocate::<Isolate, Factory>(
            isolate,
            number_of_elements,
            0,
            AllocationType::Young,
        ));
        let mut number_of_allocated_fields =
            number_of_fields.wrapping_add(unused_property_fields).wrapping_sub(inobject_props);
        if number_of_allocated_fields < 0 {
            // There is enough inobject space for all fields (including unused).
            number_of_allocated_fields = 0;
            unused_property_fields = inobject_props.wrapping_sub(number_of_fields);
        }
        // Allocate the property array for the fields.
        let fields = Factory::new_property_array(factory, number_of_allocated_fields as u32, AllocationType::Young);
        let is_transitionable_elements_kind =
            is_transitionable_fast_elements_kind(Map::elements_kind(old_map.arrow().arrow().arrow()));
        // Fill in the instance descriptor and the fields.
        let instance_size_in_words = Map::instance_size_in_words(new_map.arrow().arrow().arrow());
        let mut field_storage = FieldStorageLocation::first(
            Map::get_in_object_properties_start_in_words(new_map.arrow().arrow().arrow()),
            instance_size_in_words,
        );
        let mut descriptor_index: i32 = 0;
        for i in 0..iteration_length {
            let mut details = PropertyDetails::empty(PropertyCellType::NoCell);
            let index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                iteration_order.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i as u32,
            )) as usize);
            let k = NameDictionary::name_at(dictionary.arrow().arrow().arrow(), index);
            let value =
                Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<{ NameDictionary::ENTRY_VALUE_INDEX }>(
                    dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    index,
                );
            details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                index,
            );
            // Dictionary keys are internalized upon insertion.
            // TODO(jkummerow): Turn this into a DCHECK if it's not hit in the wild.
            check!(is_unique_name_name(k), c"IsUniqueName(k)");
            let key = DirectHandle::<Name>::with_object(k, isolate);
            // Properly mark the {new_map} if the {key} is an "interesting symbol".
            if Name::is_interesting(key.arrow().arrow().arrow(), isolate) {
                Map::set_may_have_interesting_properties(new_map.arrow().arrow().arrow(), true);
            }
            rt::local!(d = Descriptor::construct());
            if matches!(details.kind(), PropertyKind::Data) {
                // Ensure that we make constant field only when elements kind is not
                // transitionable.
                let constness: PropertyConstness =
                    if is_transitionable_elements_kind { PropertyConstness::Mutable } else { PropertyConstness::Const };
                // TODO(v8:11248): Consider always setting constness to kMutable
                // once all prototypes stay in dictionary mode and we are not interested
                // in tracking constness for fast mode properties anymore.
                // TODO(verwaest): value->optimal_representation();
                *d = Descriptor::data_field(
                    key,
                    field_storage,
                    details.attributes(),
                    constness,
                    Representation::tagged(),
                    &MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle_field_type(
                        FieldType::any_with_isolate(isolate),
                    )),
                );
            } else {
                *d = Descriptor::accessor_constant(
                    key,
                    direct_handle_tagged::<TaggedObject, Object>(value, isolate),
                    details.attributes(),
                );
            }
            details = Descriptor::get_details(d);
            if matches!(details.location(), PropertyLocation::Field) {
                if field_storage.is_in_object {
                    Self::in_object_property_put_at_offset(
                        object.arrow().arrow().arrow(),
                        field_storage.offset_in_words as i32 * TAGGED_SIZE,
                        value,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    let property_array_index =
                        PropertyArray::offset_in_words_to_index(field_storage.offset_in_words as i32);
                    PropertyArray::set(fields.arrow().arrow().arrow(), property_array_index, value);
                }
                field_storage = field_storage.next(instance_size_in_words, details.field_width_in_words());
            }
            DescriptorArray::set(descriptors.arrow().arrow().arrow(), InternalIndex::new(descriptor_index as usize), d);
            descriptor_index = descriptor_index.wrapping_add(1);
        }
        DescriptorArray::sort(descriptors.arrow().arrow().arrow());
        Map::initialize_descriptors(new_map.arrow().arrow().arrow(), descriptors.deref());
        if number_of_allocated_fields == 0 {
            Map::set_in_object_unused_property_fields(new_map.arrow().arrow().arrow(), unused_property_fields);
        } else {
            Map::set_out_of_object_unused_property_fields(new_map.arrow().arrow().arrow(), unused_property_fields);
        }
        if (*V8_FLAGS.p()).log_maps.to_bool() {
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::map_event(
                    Isolate::v8_file_logger(isolate),
                    c"SlowToFast".as_ptr(),
                    old_map,
                    new_map,
                    reason,
                    DirectHandle::<HeapObject>::new(),
                );
            }
        }
        // Transform the object.
        HeapObject::set_map_isolate::<Isolate>(
            object.arrow().arrow().arrow() as *mut HeapObject,
            isolate,
            new_map.deref(),
            RELEASE_STORE,
        );
        JSReceiver::set_properties(
            object.arrow().arrow().arrow() as *mut JSReceiver,
            <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<PropertyArray>(fields.deref()),
        );
        // Check that it really works.
    }

    pub unsafe fn require_slow_elements(this: *mut Self, dictionary: Tagged<NumberDictionary>) {
        if NumberDictionary::requires_slow_elements(dictionary.arrow()) {
            return;
        }
        NumberDictionary::set_requires_slow_elements(dictionary.arrow());
        if Map::is_prototype_map(HeapObject::map(&raw const (*this).base.base).arrow()) {
            // If this object is a prototype (the callee will check), invalidate any
            // prototype chains involving it.
            Self::invalidate_prototype_chains(HeapObject::map(&raw const (*this).base.base));
        }
    }

    pub unsafe fn normalize_elements(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
    ) -> DirectHandle<NumberDictionary> {
        let is_sloppy_arguments = Self::has_sloppy_arguments_elements(object.arrow().arrow().arrow());
        let mut elements = Self::elements(object.arrow().arrow().arrow());
        if is_sloppy_arguments {
            <Tagged<FixedArrayBase>>::assign::<
                TaggedFixedArrayUnionNumberDictionary,
                Union<FixedArray, NumberDictionary>,
            >(
                &raw mut elements,
                SloppyArgumentsElements::arguments(
                    cast::<
                        Tagged<FixedArrayBase>,
                        Tagged<SloppyArgumentsElements>,
                        SloppyArgumentsElements,
                        FixedArrayBase,
                    >(elements)
                    .arrow(),
                ),
            );
        }
        if is_number_dictionary_heap_object(elements.base) {
            return direct_handle_tagged::<Tagged<NumberDictionary>, NumberDictionary>(
                cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(elements),
                isolate,
            );
        }
        let object_2 = Self::get_elements_accessor(object.arrow().arrow().arrow());
        let dictionary: DirectHandle<NumberDictionary> = ((**(object_2 as *const *const ElementsAccessorVtable))
            .normalize)(
            object_2, isolate, rt::same_bytes(object)
        );
        // Switch to using the dictionary as the backing storage for elements.
        let target_kind: ElementsKind = if is_sloppy_arguments {
            ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS
        } else if Self::has_fast_string_wrapper_elements(object.arrow().arrow().arrow()) {
            ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
        } else {
            ElementsKind::DICTIONARY_ELEMENTS
        };
        let new_map = Self::get_elements_transition_map(isolate, object, target_kind);
        // Set the new map first to satisfy the elements type assert in
        // set_elements().
        Self::migrate_to_map(isolate, object, new_map, 0);
        if is_sloppy_arguments {
            SloppyArgumentsElements::set_arguments(cast::<Tagged<FixedArrayBase>, Tagged<SloppyArgumentsElements>, SloppyArgumentsElements, FixedArrayBase>(Self::elements(object.arrow().arrow().arrow())).arrow(), TaggedFixedArrayUnionNumberDictionary::from_tagged::<NumberDictionary>(dictionary.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            Self::set_elements(
                object.arrow().arrow().arrow(),
                <Tagged<FixedArrayBase>>::from_tagged::<NumberDictionary>(dictionary.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        dictionary
    }

    pub unsafe fn delete_property_with_interceptor(
        it: *mut LookupIterator,
        should_throw: ShouldThrow,
    ) -> Maybe<InterceptorResult> {
        let isolate = LookupIterator::isolate(it);
        // Make sure that the top context does not change when doing callbacks or
        // interceptor calls.
        let interceptor = LookupIterator::get_interceptor(it);
        if !InterceptorInfo::has_deleter(interceptor.arrow().arrow().arrow()) {
            return just_move::<InterceptorResult>(InterceptorResult::NotIntercepted);
        }
        let holder = LookupIterator::get_holder::<Self>(it);
        rt::object!(
            args = PropertyCallbackArguments::construct_with_should_throw(
                isolate,
                LookupIterator::get_holder_for_api(it),
                just::<ShouldThrow>(should_throw)
            )
        );
        let intercepted: Intercepted =
            if LookupIterator::is_element_with_object(it, <Tagged<JSReceiver>>::from_tagged::<Self>(holder.deref())) {
                PropertyCallbackArguments::call_indexed_deleter(
                    args,
                    isolate,
                    interceptor,
                    LookupIterator::array_index(it),
                )
            } else {
                PropertyCallbackArguments::call_named_deleter(args, isolate, interceptor, LookupIterator::name(it))
            };
        PropertyCallbackArguments::get_boolean_return_value(args, isolate, intercepted, c"Deleter".as_ptr(), false)
    }

    /// Adds or reconfigures a property to attributes NONE. It will fail when it
    /// cannot.
    pub unsafe fn create_data_property(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: PropertyKey,
        value: DirectHandle<Object>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if !key.is_element() {
            if try_fast_add_data_property(isolate, object, key.name(), value, NONE) {
                return just_move::<bool>(true);
            }
        }
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                key,
                LookupIteratorConfiguration::OWN
            )
        );
        let can_define = Self::check_if_can_define_as_configurable(isolate, it, value, should_throw);
        if can_define.is_nothing() || !Maybe::<bool>::from_just(&raw const can_define) {
            return can_define;
        }
        if Self::define_own_property_ignore_attributes_object_direct_handle(
            it,
            value,
            NONE,
            AccessorInfoHandling::DONT_FORCE_FIELD,
            EnforceDefineSemantics::Set,
        )
        .is_empty()
        {
            return nothing_bool();
        }
        just_move::<bool>(true)
    }
}

pub unsafe fn test_dictionary_properties_integrity_level<Dictionary: Copy, T: Copy, U: Copy, const N: i32>(
    dict: Tagged<Dictionary>,
    roots: ReadOnlyRoots,
    level_: PropertyAttributes,
) -> bool
where
    HashTable<Dictionary, T>: EntryToIndex,
    dictionary::Dictionary<Dictionary, T>: DetailsAt,
{
    let mut range = HashTableBase::iterate_entries(dict.arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let mut key = TaggedObject::new();
            if !HashTable::<Dictionary, T>::to_key_read_only_roots::<BaseShape<U>>(
                dict.arrow() as *mut HashTable<Dictionary, T>,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if Object::filter_key(key, ALL_PROPERTIES) {
                break 'next;
            }
            let details = <dictionary::Dictionary<Dictionary, T> as DetailsAt>::details_at(
                dict.arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                i,
            );
            if details.is_configurable() {
                return false;
            }
            if level_ == FROZEN
                && (matches!(details.kind(), PropertyKind::Data)
                    || is_accessor_info(dictionary::Dictionary::<Dictionary, T>::value_at::<N>(
                        dict.arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                        i,
                    )))
                && !details.is_read_only()
            {
                return false;
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    true
}

pub unsafe fn test_fast_properties_integrity_level(map: Tagged<Map>, level_: PropertyAttributes) -> bool {
    let descriptors = Map::instance_descriptors(map.arrow());
    let mut range = Map::iterate_own_descriptors(map.arrow());
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            if Name::is_any_private(DescriptorArray::get_key(descriptors.arrow(), i).arrow()) {
                break 'next;
            }
            let details = DescriptorArray::get_details(descriptors.arrow(), i);
            if details.is_configurable() {
                return false;
            }
            if level_ == FROZEN
                && (matches!(details.kind(), PropertyKind::Data)
                    || is_accessor_info(DescriptorArray::get_strong_value(descriptors.arrow(), i)))
                && !details.is_read_only()
            {
                return false;
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    true
}

pub unsafe fn test_properties_integrity_level(object: Tagged<JSObject>, level_: PropertyAttributes) -> bool {
    if JSReceiver::has_fast_properties(object.arrow() as *const JSReceiver) {
        return test_fast_properties_integrity_level(HeapObject::map(object.arrow() as *const HeapObject), level_);
    }
    test_dictionary_properties_integrity_level::<
        NameDictionary,
        NameDictionaryShape,
        DirectHandle<Name>,
        { NameDictionary::ENTRY_VALUE_INDEX },
    >(JSReceiver::property_dictionary(object.arrow() as *const JSReceiver), get_read_only_roots(), level_)
}

pub unsafe fn test_elements_integrity_level(
    isolate: *mut Isolate,
    object: Tagged<JSObject>,
    level_: PropertyAttributes,
) -> bool {
    let kind = JSObject::get_elements_kind(object.arrow());
    if is_dictionary_elements_kind(kind) {
        return test_dictionary_properties_integrity_level::<
            NumberDictionary,
            NumberDictionaryShape,
            u32,
            { NumberDictionary::ENTRY_VALUE_INDEX },
        >(
            cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(
                JSObject::elements(object.arrow()),
            ),
            get_read_only_roots(),
            level_,
        );
    }
    if is_typed_array_or_rab_gsab_typed_array_elements_kind(kind) {
        if level_ == FROZEN
            && JSArrayBufferView::byte_length(
                cast::<Tagged<JSObject>, Tagged<JSArrayBufferView>, JSArrayBufferView, JSObject>(object).arrow(),
            ) > 0
        {
            // TypedArrays with elements can't be frozen.
            return false;
        }
        return test_properties_integrity_level(object, level_);
    }
    if is_frozen_elements_kind(kind) {
        return true;
    }
    if is_sealed_elements_kind(kind) && level_ != FROZEN {
        return true;
    }
    if is_nonextensible_elements_kind(kind) && level_ == NONE {
        return true;
    }
    let accessor = ElementsAccessor::for_kind(kind);
    // Only DICTIONARY_ELEMENTS and SLOW_SLOPPY_ARGUMENTS_ELEMENTS have
    // PropertyAttributes so just test if empty
    ((**(accessor as *const *const ElementsAccessorVtable)).number_of_elements)(
        accessor,
        isolate,
        rt::same_bytes(object),
    ) == 0
}

pub unsafe fn fast_test_integrity_level(
    isolate: *mut Isolate,
    object: Tagged<JSObject>,
    level_: PropertyAttributes,
) -> bool {
    !Map::is_extensible(HeapObject::map(object.arrow() as *const HeapObject).arrow())
        && test_elements_integrity_level(isolate, object, level_)
        && test_properties_integrity_level(object, level_)
}

impl JSObject {
    pub unsafe fn test_integrity_level(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        level_: PropertyAttributes,
    ) -> Maybe<bool> {
        if !is_custom_elements_receiver_map(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject))
            && !Self::has_sloppy_arguments_elements(object.arrow().arrow().arrow())
        {
            return just_move::<bool>(fast_test_integrity_level(isolate, object.deref(), level_));
        }
        generic_test_integrity_level(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(object),
            level_,
        )
    }

    pub unsafe fn prevent_extensions(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if !Self::has_sloppy_arguments_elements(object.arrow().arrow().arrow()) {
            return Self::prevent_extensions_with_transition::<0>(isolate, object, should_throw);
        }
        if is_access_check_needed_heap_object(object.deref().base)
            && !Isolate::may_access(
                isolate,
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                object,
            )
        {
            if Isolate::report_failed_access_check(isolate, object).is_empty() {
                return nothing_bool();
            }
            unreachable!();
        }
        if !Map::is_extensible(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            return just_move::<bool>(true);
        }
        if is_js_global_proxy_heap_object(object.deref().base) {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(object),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NULL
                )
            );
            if PrototypeIterator::is_at_end(iter) {
                return just_move::<bool>(true);
            }
            return Self::prevent_extensions(
                isolate,
                PrototypeIterator::get_current_with_iterator::<Self>(iter),
                should_throw,
            );
        }
        if Map::has_named_interceptor(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow())
            || Map::has_indexed_interceptor(
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow(),
            )
        {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::CannotPreventExt)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return nothing_bool();
            }
        }
        // Normalize fast elements.
        let dictionary = Self::normalize_elements(isolate, object);
        // Make sure that we never go back to fast case.
        if dictionary.deref().base.base.ne(ReadOnlyRoots::from_isolate(isolate)
            .empty_slow_element_dictionary()
            .base
            .base
            .base)
        {
            Self::require_slow_elements(object.arrow().arrow().arrow(), dictionary.deref());
        }
        // Do a map transition, other objects with this map may still
        // be extensible.
        // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
        let new_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
                isolate,
            ),
            c"PreventExtensions".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_is_extensible(new_map.arrow().arrow().arrow(), false);
        Self::migrate_to_map(isolate, object, new_map, 0);
        just_move::<bool>(true)
    }

    pub unsafe fn is_extensible(isolate: *mut Isolate, object: DirectHandle<Self>) -> bool {
        if is_access_check_needed_heap_object(object.deref().base)
            && !Isolate::may_access(
                isolate,
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                object,
            )
        {
            return true;
        }
        if is_js_global_proxy_heap_object(object.deref().base) {
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    isolate,
                    <Tagged<JSReceiver>>::from_tagged::<Self>(object.deref()),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NULL
                )
            );
            if PrototypeIterator::is_at_end(iter) {
                return false;
            }
            return Map::is_extensible(HeapObject::map(PrototypeIterator::get_current::<Tagged<Self>, Self>(iter).arrow() as *const HeapObject).arrow());
        }
        Map::is_extensible(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow())
    }

    pub unsafe fn read_from_options_bag(
        options: DirectHandle<Object>,
        option_name: DirectHandle<String>,
        isolate: *mut Isolate,
    ) -> MaybeDirectHandle<Object> {
        if is_js_receiver(options.deref_object()) {
            let js_options = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(options);
            return MaybeDirectHandle::from_maybe_handle(JSReceiver::get_property(
                isolate,
                js_options,
                DirectHandle::<Name>::from_direct_handle(option_name),
            ));
        }
        MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn apply_attributes_to_dictionary_global_dictionary(
        isolate: *mut Isolate,
        roots: ReadOnlyRoots,
        dictionary: DirectHandle<GlobalDictionary>,
        attributes: PropertyAttributes,
    ) {
        let mut range = HashTableBase::iterate_entries(dictionary.arrow().arrow().arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut k = TaggedObject::new();
                if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::to_key_read_only_roots::<GlobalDictionaryShape>(
                    dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                if Object::filter_key(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::details_at(
                    dictionary.arrow().arrow().arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                    i,
                );
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes & READ_ONLY) as i32 != 0 && matches!(details.kind(), PropertyKind::Accessor) {
                    let v = GlobalDictionary::value_at(dictionary.arrow().arrow().arrow(), i);
                    if is_accessor_pair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.copy_add_attributes(property_attributes_from_int(attrs));
                Dictionary::<GlobalDictionary, GlobalDictionaryShape>::details_at_put::<
                    GlobalDictionaryShape,
                    (),
                    0,
                    0,
                    0,
                >(
                    dictionary.arrow().arrow().arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                    i,
                    details,
                );
            }
            InternalIndex::inc(&raw mut begin);
        }
    }
}

pub unsafe fn create_element_dictionary(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
) -> DirectHandle<NumberDictionary> {
    let mut new_element_dictionary = DirectHandle::<NumberDictionary>::new();
    if !JSObject::has_typed_array_or_rab_gsab_typed_array_elements(object.arrow().arrow().arrow())
        && !JSObject::has_dictionary_elements(object.arrow().arrow().arrow())
        && !JSObject::has_slow_string_wrapper_elements(object.arrow().arrow().arrow())
    {
        let length: u32 = if is_js_array_heap_object(object.deref().base) {
            Smi::to_uint(
                JSArray::length(
                    cast::<DirectHandle<JSObject>, DirectHandle<JSArray>, JSArray, JSObject>(object)
                        .arrow()
                        .arrow()
                        .arrow(),
                )
                .base,
            )
        } else {
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                JSObject::elements(object.arrow().arrow().arrow()).arrow(),
            ))
        };
        new_element_dictionary = if length == 0 {
            DirectHandle::<NumberDictionary>::from_handle(FactoryBase::<Factory>::empty_slow_element_dictionary::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        } else {
            let object_2 = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
            ((**(object_2 as *const *const ElementsAccessorVtable)).normalize)(
                object_2,
                isolate,
                rt::same_bytes(object),
            )
        };
    }
    new_element_dictionary
}

impl JSObject {
    /// Access fast-case object properties at index.
    pub unsafe fn fast_property_at(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        representation: Representation,
        index: FieldIndex,
    ) -> Handle<UnionHeapNumberBigInt> {
        let raw_value = Handle::<UnionHeapNumberBigInt>::with_object_tagged_2(
            Self::raw_fast_property_at(object.arrow().arrow().arrow(), index),
            isolate,
        );
        Object::wrap_for_read::<Isolate, Factory, { AllocationType::Young as u8 }>(isolate, raw_value, representation)
    }

    /// Access property in dictionary mode object at the given dictionary index.
    pub unsafe fn dictionary_property_at(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        dict_index: InternalIndex,
    ) -> Handle<Object> {
        let dict = JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver);
        handle::<TaggedObject, Object>(
            Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<{ NameDictionary::ENTRY_VALUE_INDEX }>(
                dict.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                dict_index,
            ),
            isolate,
        )
    }

    /// Same as above, but it will return {} if we would be reading out of the
    /// bounds of the object or if the dictionary is pending allocation. Use this
    /// version for concurrent access.
    pub unsafe fn dictionary_property_at_js_object(
        object: DirectHandle<Self>,
        dict_index: InternalIndex,
        heap: *mut Heap,
    ) -> optional<TaggedObject> {
        let backing_store = JSReceiver::raw_properties_or_hash_with_tag(
            object.arrow().arrow().arrow() as *const JSReceiver,
            RELAXED_LOAD,
        );
        if !HeapObject::is_heap_object_smi(backing_store) {
            return optional::new();
        }
        if Heap::is_pending_allocation(
            heap,
            cast::<
                TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
                TaggedHeapObject,
                HeapObject,
                UnionSwissNameDictionary,
            >(backing_store),
        ) {
            return optional::new();
        }
        if !is_property_dictionary(backing_store.base) {
            return optional::new();
        }
        let mut maybe_obj =
            Dictionary::<NameDictionary, NameDictionaryShape>::try_value_at::<{ NameDictionary::ENTRY_VALUE_INDEX }>(
                cast::<
                    TaggedUnion<UnionSwissNameDictionary, TaggedObject>,
                    Tagged<NameDictionary>,
                    NameDictionary,
                    UnionSwissNameDictionary,
                >(backing_store)
                .arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                dict_index,
            );
        if !maybe_obj.to_bool() {
            return optional::new();
        }
        optional::from_v_ref(*optional::<TaggedObject>::value_mut(&raw mut maybe_obj))
    }

    /// TODO(cbruni/jkummerow): Consider moving this into elements.cc.
    pub unsafe fn has_enumerable_elements(this: *mut Self) -> bool {
        // TODO(cbruni): cleanup
        let object = <Tagged<Self>>::from_ptr(this);
        match Self::get_elements_kind(object.arrow()) {
            ElementsKind::PACKED_SMI_ELEMENTS
            | ElementsKind::PACKED_ELEMENTS
            | ElementsKind::PACKED_FROZEN_ELEMENTS
            | ElementsKind::PACKED_SEALED_ELEMENTS
            | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                let length: u32 = if is_js_array_heap_object(object.base) {
                    Smi::to_uint(
                        JSArray::length(cast::<Tagged<Self>, Tagged<JSArray>, JSArray, Self>(object).arrow()).base,
                    )
                } else {
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                        Self::elements(object.arrow()).arrow(),
                    ))
                };
                length > 0
            }
            ElementsKind::HOLEY_SMI_ELEMENTS
            | ElementsKind::HOLEY_FROZEN_ELEMENTS
            | ElementsKind::HOLEY_SEALED_ELEMENTS
            | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS => {
                let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                    Self::elements(object.arrow()),
                );
                let length: u32 = if is_js_array_heap_object(object.base) {
                    Smi::to_uint(
                        JSArray::length(cast::<Tagged<Self>, Tagged<JSArray>, JSArray, Self>(object).arrow()).base,
                    )
                } else {
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                        elements.arrow() as *const FixedArrayBase
                    ))
                };
                let isolate = Isolate::Current();
                for i in 0..length {
                    if !FixedArray::is_the_hole(elements.arrow(), isolate, i) {
                        return true;
                    }
                }
                false
            }
            ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                let length: u32 = if is_js_array_heap_object(object.base) {
                    Smi::to_uint(
                        JSArray::length(cast::<Tagged<Self>, Tagged<JSArray>, JSArray, Self>(object).arrow()).base,
                    )
                } else {
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                        Self::elements(object.arrow()).arrow(),
                    ))
                };
                // Zero-length arrays would use the empty FixedArray...
                if length == 0 {
                    return false;
                }
                // ...so only cast to FixedDoubleArray otherwise.
                let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    Self::elements(object.arrow()),
                );
                for i in 0..length {
                    if !FixedDoubleArray::is_the_hole(elements.arrow(), i) {
                        return true;
                    }
                }
                false
            }
            ElementsKind::UINT8_ELEMENTS
            | ElementsKind::INT8_ELEMENTS
            | ElementsKind::UINT16_ELEMENTS
            | ElementsKind::INT16_ELEMENTS
            | ElementsKind::UINT32_ELEMENTS
            | ElementsKind::INT32_ELEMENTS
            | ElementsKind::BIGUINT64_ELEMENTS
            | ElementsKind::BIGINT64_ELEMENTS
            | ElementsKind::UINT8_CLAMPED_ELEMENTS
            | ElementsKind::FLOAT32_ELEMENTS
            | ElementsKind::FLOAT64_ELEMENTS
            | ElementsKind::FLOAT16_ELEMENTS => {
                let byte_length = JSArrayBufferView::byte_length(
                    cast::<Tagged<Self>, Tagged<JSTypedArray>, JSTypedArray, Self>(object).arrow()
                        as *const JSArrayBufferView,
                );
                byte_length > 0
            }
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS
            | ElementsKind::RAB_GSAB_INT8_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
            | ElementsKind::RAB_GSAB_INT16_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
            | ElementsKind::RAB_GSAB_INT32_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                let length = JSTypedArray::get_length(
                    cast::<Tagged<Self>, Tagged<JSTypedArray>, JSTypedArray, Self>(object).arrow(),
                );
                length > 0
            }
            ElementsKind::DICTIONARY_ELEMENTS => {
                let elements = cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(
                    Self::elements(object.arrow()),
                );
                Dictionary::<NumberDictionary, NumberDictionaryShape>::number_of_enumerable_properties::<BaseShape<u32>>(
                    elements.arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                ) > 0
            }
            ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
                // We're approximating non-empty arguments objects here.
                true
            }
            ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS => {
                if String::length(
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        Tagged<String>,
                        String,
                        UnionHeapNumberBigInt,
                    >(JSPrimitiveWrapper::value(
                        cast::<Tagged<Self>, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, Self>(object).arrow(),
                    ))
                    .arrow(),
                ) > 0
                {
                    return true;
                }
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    Self::elements(object.arrow()).arrow(),
                )) > 0
            }
            ElementsKind::WASM_ARRAY_ELEMENTS => unimplemented!(),
            ElementsKind::NO_ELEMENTS => false,
        }
    }

    pub unsafe fn define_own_accessor_ignore_attributes_js_object(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        Self::define_own_accessor_ignore_attributes(it, getter, setter, attributes)
    }

    pub unsafe fn define_own_accessor_ignore_attributes(
        it: *mut LookupIterator,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = LookupIterator::isolate(it);
        LookupIterator::update_protector(it, MaybeDirectHandle::<Object>::new(), MaybeDirectHandle::<Object>::new());
        maybe_return_null!(perform_access_check(it));
        let object = cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<Self>, Self, UnionHeapNumberBigInt>(
            LookupIterator::get_receiver(it),
        );
        // Ignore accessors on typed arrays.
        if LookupIterator::is_element(it)
            && Self::has_typed_array_or_rab_gsab_typed_array_elements(object.arrow().arrow().arrow())
        {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        if LookupIterator::transition_to_accessor_property(it, getter, setter, attributes).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }

    /// Defines an AccessorInfo property on the given object.
    pub unsafe fn set_accessor(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        info: DirectHandle<AccessorInfo>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        // Ignore accessors on typed arrays.
        if LookupIterator::is_element(it)
            && Self::has_typed_array_or_rab_gsab_typed_array_elements(object.arrow().arrow().arrow())
        {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        let can_define = Self::check_if_can_define_as_configurable(
            isolate,
            it,
            DirectHandle::<Object>::from_direct_handle_accessor_info(info),
            nothing_should_throw(),
        );
        maybe_return_null!(can_define);
        if !Maybe::<bool>::from_just(&raw const can_define) {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        maybe_return!(
            LookupIterator::transition_to_accessor_pair(
                it,
                DirectHandle::<Object>::from_direct_handle_accessor_info(info),
                attributes
            ),
            MaybeDirectHandle::<Object>::new()
        );
        MaybeDirectHandle::from_direct_handle_js_object(object)
    }

    /// Check if a data property can be created on the object. It will fail with
    /// an error when it cannot.
    pub unsafe fn check_if_can_define_as_configurable(
        isolate: *mut Isolate,
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // Deal with access checks first.
        maybe_return!(perform_access_check(it), nothing_bool());
        if LookupIterator::is_found(it) {
            let attributes = JSReceiver::get_property_attributes(it);
            maybe_return!(attributes, nothing_bool());
            if Maybe::<u32>::from_just(&raw const attributes) != ABSENT {
                if (Maybe::<u32>::from_just(&raw const attributes) & DONT_DELETE) != 0 {
                    if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                        return just_move::<bool>(false);
                    } else {
                        Isolate::throw(
                            isolate,
                            TaggedObject::from_tagged_impl(
                                Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                                    Isolate::factory(isolate),
                                    MessageTemplate::RedefineDisallowed,
                                    LookupIterator::get_name(it),
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return nothing_bool();
                    }
                }
                return just_move::<bool>(true);
            }
            // Property does not exist, check object extensibility.
        }
        if !Self::is_extensible(
            isolate,
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<Self>, Self, UnionHeapNumberBigInt>(
                LookupIterator::get_receiver(it),
            ),
        ) {
            if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::DefineDisallowed,
                            LookupIterator::get_name(it),
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return nothing_bool();
            }
        }
        just_move::<bool>(true)
    }

    pub unsafe fn slow_reverse_lookup(this: *mut Self, value: TaggedObject) -> TaggedObject {
        if JSReceiver::has_fast_properties(this as *const JSReceiver) {
            let descs = Map::instance_descriptors(HeapObject::map(&raw const (*this).base.base).arrow());
            let value_is_number = is_number(value);
            let mut range = Map::iterate_own_descriptors(HeapObject::map(&raw const (*this).base.base).arrow());
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                let i = InternalIndex::deref(&raw mut begin);
                let details = DescriptorArray::get_details(descs.arrow(), i);
                if matches!(details.location(), PropertyLocation::Field) {
                    let field_index = FieldIndex::for_details(HeapObject::map(&raw const (*this).base.base), details);
                    let property = Self::raw_fast_property_at(this, field_index).base;
                    if field_index.is_double() {
                        if value_is_number
                            && HeapNumber::value(
                                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(property).arrow(),
                            ) == Object::number_value(cast::<
                                TaggedObject,
                                TaggedNumber,
                                Union<Smi, HeapNumber>,
                                Object,
                            >(value))
                        {
                            return TaggedObject::from_tagged_impl(
                                DescriptorArray::get_key(descs.arrow(), i).base.base,
                            );
                        }
                    } else if property.base.eq(value.base) {
                        return TaggedObject::from_tagged_impl(DescriptorArray::get_key(descs.arrow(), i).base.base);
                    }
                } else if matches!(details.kind(), PropertyKind::Data) {
                    if DescriptorArray::get_strong_value(descs.arrow(), i).base.eq(value.base) {
                        return TaggedObject::from_tagged_impl(DescriptorArray::get_key(descs.arrow(), i).base.base);
                    }
                }
                InternalIndex::inc(&raw mut begin);
            }
            TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base)
        } else if is_heap_object::<JSGlobalObject, CastTraitsJSGlobalObject>(&raw const (*this).base.base) {
            Dictionary::<GlobalDictionary, GlobalDictionaryShape>::slow_reverse_lookup_global_dictionary(
                JSGlobalObject::global_dictionary(
                    cast_ptr::<Self, JSGlobalObject, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                    ACQUIRE_LOAD,
                )
                .arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                value,
            )
        } else {
            Dictionary::<NameDictionary, NameDictionaryShape>::slow_reverse_lookup::<
                DirectHandle<Name>,
                { NameDictionary::ENTRY_VALUE_INDEX },
            >(
                JSReceiver::property_dictionary(this as *const JSReceiver).arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                value,
            )
        }
    }

    /// To be passed to PrototypeUsers::compact.
    pub unsafe fn prototype_registry_compaction_callback(value: TaggedHeapObject, old_index: i32, new_index: i32) {
        let map = cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(value);
        let proto_info = cast::<
            TaggedUnion<UnionPrototypeInfoSmi, TaggedObject>,
            Tagged<PrototypeInfo>,
            PrototypeInfo,
            UnionPrototypeInfoSmi,
        >(Map::prototype_info(map.arrow()));
        PrototypeInfo::set_registry_slot(proto_info.arrow(), new_index);
    }

    pub unsafe fn make_prototypes_fast(
        receiver: DirectHandle<Object>,
        where_to_start: WhereToStart,
        isolate: *mut Isolate,
    ) {
        if !is_js_receiver(receiver.deref_object()) {
            return;
        }
        {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(receiver),
                    where_to_start,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !PrototypeIterator::is_at_end(iter) {
                'next: {
                    let current = DirectHandle::<Object>::from_direct_handle_js_prototype(
                        PrototypeIterator::get_current_with_iterator::<Union<JSReceiver, Null>>(iter),
                    );
                    if is_wasm_object(current.deref_object()) {
                        break 'next;
                    }
                    if !is_js_object_that_can_be_tracked_as_prototype(current.deref_object()) {
                        return;
                    }
                    let current_obj = cast::<DirectHandle<Object>, DirectHandle<Self>, Self, Object>(current);
                    let current_map = HeapObject::map(current_obj.arrow().arrow().arrow() as *const HeapObject);
                    if Map::is_prototype_map(current_map.arrow()) {
                        // If the map is already marked as should be fast, we're done. Its
                        // prototypes will have been marked already as well.
                        if Map::should_be_fast_prototype_map(current_map.arrow()) {
                            return;
                        }
                        let map = DirectHandle::<Map>::with_object(current_map, isolate);
                        Map::set_should_be_fast_prototype_map(map, true, isolate);
                        Self::optimize_as_prototype(current_obj, true);
                    }
                }
                PrototypeIterator::advance(iter);
            }
        }
    }
}

pub unsafe fn prototype_benefits_from_normalization(object: Tagged<JSObject>) -> bool {
    if !JSReceiver::has_fast_properties(object.arrow() as *const JSReceiver) {
        return false;
    }
    if is_js_global_proxy_heap_object(object.base) {
        return false;
    }
    // TODO(v8:11248) make bootstrapper create dict mode prototypes, too?
    if Bootstrapper::is_active(Isolate::bootstrapper(Isolate::Current())) {
        return false;
    }
    !Map::is_prototype_map(HeapObject::map(object.arrow() as *const HeapObject).arrow())
        || !Map::should_be_fast_prototype_map(HeapObject::map(object.arrow() as *const HeapObject).arrow())
}

impl JSObject {
    pub unsafe fn optimize_as_prototype(object: DirectHandle<Self>, enable_setup_mode: bool) {
        if is_js_global_object_heap_object(object.deref().base) {
            return;
        }
        let isolate = Isolate::Current();
        let mut closure_info = DirectHandle::<PrototypeSharedClosureInfo>::new();
        if (*V8_FLAGS.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            let mut tagged_closure_info = <Tagged<PrototypeSharedClosureInfo>>::new();
            if Map::try_get_prototype_shared_closure_info(
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow(),
                &raw mut tagged_closure_info,
            ) {
                closure_info = direct_handle_tagged::<Tagged<PrototypeSharedClosureInfo>, PrototypeSharedClosureInfo>(
                    tagged_closure_info,
                    isolate,
                );
            }
        }
        if Map::is_prototype_map(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            if enable_setup_mode && prototype_benefits_from_normalization(object.deref()) {
                // This is the only way prototype_benefits_from_normalization can be true:
                // First normalize to ensure all JSFunctions are DATA_CONSTANT.
                let use_cache = true;
                Self::normalize_properties_bool(
                    isolate,
                    object,
                    PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
                    0,
                    use_cache,
                    c"NormalizeAsPrototype".as_ptr(),
                );
            }
            if !false
                && Map::should_be_fast_prototype_map(
                    HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow(),
                )
                && !JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver)
            {
                Self::migrate_slow_to_fast(object, 0, c"OptimizeAsPrototype".as_ptr());
            }
        } else {
            let new_map: DirectHandle<Map> =
                if enable_setup_mode && prototype_benefits_from_normalization(object.deref()) {
                    // First normalize to ensure all JSFunctions are DATA_CONSTANT. Don't use
                    // the cache, since we're going to use the normalized version directly,
                    // without making a copy.
                    let use_cache = false;
                    Self::normalize_properties_bool(
                        isolate,
                        object,
                        PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
                        0,
                        use_cache,
                        c"NormalizeAndCopyAsPrototype".as_ptr(),
                    );
                    // A new map was created.
                    direct_handle_tagged::<Tagged<Map>, Map>(
                        HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
                        isolate,
                    )
                } else {
                    DirectHandle::<Map>::from_handle(Map::copy(
                        isolate,
                        direct_handle_tagged::<Tagged<Map>, Map>(
                            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
                            isolate,
                        ),
                        c"CopyAsPrototype".as_ptr(),
                        TransitionKindFlag::SPECIAL_TRANSITION,
                    ))
                };
            Map::set_is_prototype_map(new_map.arrow().arrow().arrow(), true);
            // Replace the pointer to the exact constructor with the Object function
            // from the same context if undetectable from JS. This is to avoid keeping
            // memory alive unnecessarily.
            let maybe_constructor = Map::get_constructor_raw(new_map.arrow().arrow().arrow());
            if is_js_function(maybe_constructor) {
                let constructor = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(maybe_constructor);
                if !SharedFunctionInfo::is_api_function(JSFunction::shared(constructor.arrow()).arrow()) {
                    let context = JSFunction::native_context(constructor.arrow());
                    let object_function = Context::object_function(context.arrow() as *const Context);
                    Map::set_constructor(
                        new_map.arrow().arrow().arrow(),
                        TaggedObject::from_tagged_impl(object_function.base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
            Self::migrate_to_map(isolate, object, new_map, 0);
        }
        if (*V8_FLAGS.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            if !closure_info.is_null() {
                let mut proto_info = <Tagged<PrototypeInfo>>::new();
                if try_cast_tagged_union::<
                    UnionPrototypeInfoSmi,
                    TaggedObject,
                    Tagged<PrototypeInfo>,
                    PrototypeInfo,
                    CastTraitsPrototypeInfo,
                    (),
                >(
                    Map::prototype_info(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
                    &raw mut proto_info,
                ) {
                    PrototypeInfo::set_prototype_shared_closure_info(
                        proto_info.arrow(),
                        TaggedPrototypeSharedClosureInfo::from_tagged::<PrototypeSharedClosureInfo>(
                            closure_info.deref(),
                        ),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
    }

    pub unsafe fn reoptimize_if_prototype(object: DirectHandle<Self>) {
        let map = HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject);
        if !Map::is_prototype_map(map.arrow()) {
            return;
        }
        if !Map::should_be_fast_prototype_map(map.arrow()) {
            return;
        }
        Self::optimize_as_prototype(object, true);
    }

    pub unsafe fn lazy_register_prototype_user(user: DirectHandle<Map>, isolate: *mut Isolate) {
        // Contract: In line with invalidate_prototype_chains()'s requirements,
        // leaf maps don't need to register as users, only prototypes do.

        let mut current_user = user;
        let mut current_user_info = Map::get_or_create_prototype_info_map(user, isolate);
        let mut iter = PrototypeIterator::new_direct_handle(isolate, user, WhereToEnd::END_AT_NULL);
        'outer: while !PrototypeIterator::is_at_end(&raw const iter) {
            'next: {
                // Walk up the prototype chain as far as links haven't been registered yet.
                if PrototypeInfo::registry_slot(current_user_info.arrow().arrow().arrow())
                    != PrototypeInfo::UNREGISTERED
                {
                    break 'outer;
                }
                let maybe_proto = DirectHandle::<Object>::from_direct_handle_js_prototype(
                    PrototypeIterator::get_current_with_iterator::<Union<JSReceiver, Null>>(&raw const iter),
                );
                // This checks for both proxies and shared objects.
                //
                // Proxies on the prototype chain are not supported. They make it
                // impossible to make any assumptions about the prototype chain anyway.
                //
                // Objects in the shared heap have fixed layouts and their maps never
                // change, so they don't need to be tracked as prototypes
                // anyway. Additionally, registering users of shared objects is not
                // threadsafe.
                if !is_any_object_that_can_be_tracked_as_prototype(maybe_proto.deref_object()) {
                    break 'next;
                }
                let proto = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(maybe_proto);
                let proto_info = Map::get_or_create_prototype_info(proto, isolate);
                let maybe_registry = Handle::<Object>::with_object_object(
                    PrototypeInfo::prototype_users(proto_info.arrow().arrow().arrow()).base,
                    isolate,
                );
                let registry: Handle<WeakArrayList> = if HeapObject::is_smi_object(maybe_registry.deref_object()) {
                    Handle::<WeakArrayList>::from_handle::<ReadOnly<WeakArrayList>>(handle::<
                        TaggedWeakArrayListReadOnly,
                        ReadOnly<WeakArrayList>,
                    >(
                        ReadOnlyRoots::from_heap(Isolate::heap(isolate)).empty_weak_array_list(),
                        isolate,
                    ))
                } else {
                    cast::<Handle<Object>, Handle<WeakArrayList>, WeakArrayList, Object>(maybe_registry)
                };
                let mut slot: i32 = 0;
                let new_array = PrototypeUsers::add(isolate, registry, current_user, &raw mut slot);
                PrototypeInfo::set_registry_slot(current_user_info.arrow().arrow().arrow(), slot);
                if !maybe_registry.base.is_identical_to_handle_base(new_array.base) {
                    PrototypeInfo::set_prototype_users(
                        proto_info.arrow().arrow().arrow(),
                        TaggedSmiUnionWeakArrayList::from_tagged::<WeakArrayList>(new_array.deref()),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                if (*V8_FLAGS.p()).trace_prototype_users.to_bool() {
                    print_f(
                        c"Registering %p as a user of prototype %p (map=%p).\n".as_ptr(),
                        rt::va!(
                            HeapObject::ptr(current_user.arrow().arrow().arrow() as *const HeapObject)
                                as *mut rt::c_void,
                            HeapObject::ptr(proto.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
                            HeapObject::map(proto.arrow().arrow().arrow() as *const HeapObject).base.base.ptr()
                                as *mut rt::c_void
                        ),
                    );
                }
                current_user = direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(proto.arrow().arrow().arrow() as *const HeapObject),
                    isolate,
                );
                current_user_info = proto_info;
            }
            PrototypeIterator::advance(&raw mut iter);
        }
    }

    /// Can be called regardless of whether |user| was actually registered with
    /// |prototype|. Returns true when there was a registration.
    /// static
    pub unsafe fn unregister_prototype_user(user: DirectHandle<Map>, isolate: *mut Isolate) -> bool {
        // If it doesn't have a PrototypeInfo, it was never registered.
        if !Map::has_prototype_info(user.arrow().arrow().arrow()) {
            return false;
        }
        // If it had no prototype before, see if it had users that might expect
        // registration.
        if !is_any_object_that_can_be_tracked_as_prototype_heap_object(
            Map::prototype(user.arrow().arrow().arrow()).base,
        ) {
            let users = PrototypeInfo::prototype_users(
                cast::<
                    TaggedUnion<UnionPrototypeInfoSmi, TaggedObject>,
                    Tagged<PrototypeInfo>,
                    PrototypeInfo,
                    UnionPrototypeInfoSmi,
                >(Map::prototype_info(user.arrow().arrow().arrow()))
                .arrow(),
            )
            .base;
            return is_weak_array_list(users);
        }
        let prototype = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Map::prototype(
                user.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let user_info = Map::get_or_create_prototype_info_map(user, isolate);
        let slot = PrototypeInfo::registry_slot(user_info.arrow().arrow().arrow());
        if slot == PrototypeInfo::UNREGISTERED {
            return false;
        }
        let maybe_proto_info =
            Map::prototype_info(HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow()).base;
        // User knows its registry slot, prototype info and user registry must exist.
        let proto_info = DirectHandle::<PrototypeInfo>::with_object(
            cast::<TaggedObject, Tagged<PrototypeInfo>, PrototypeInfo, Object>(maybe_proto_info),
            isolate,
        );
        let prototype_users = DirectHandle::<WeakArrayList>::with_object(
            cast::<TaggedSmiUnionWeakArrayList, Tagged<WeakArrayList>, WeakArrayList, Union<Smi, WeakArrayList>>(
                PrototypeInfo::prototype_users(proto_info.arrow().arrow().arrow()),
            ),
            isolate,
        );
        PrototypeUsers::mark_slot_empty(prototype_users.deref(), slot);
        if (*V8_FLAGS.p()).trace_prototype_users.to_bool() {
            print_f(
                c"Unregistering %p as a user of prototype %p.\n".as_ptr(),
                rt::va!(
                    HeapObject::ptr(user.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
                    HeapObject::ptr(prototype.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void
                ),
            );
        }
        true
    }
}

/// This function must be kept in sync with
/// AccessorAssembler::invalidate_validity_cell_if_prototype() which does pre-checks
/// before jumping here.
pub unsafe fn invalidate_one_prototype_validity_cell_internal(map: Tagged<Map>) {
    if (*V8_FLAGS.p()).trace_prototype_users.to_bool() {
        print_f(c"Invalidating prototype map %p 's cell\n".as_ptr(), rt::va!(map.base.base.ptr() as *mut rt::c_void));
    }
    let maybe_cell = Map::prototype_validity_cell(map.arrow(), RELAXED_LOAD).base;
    if maybe_cell.base.ne(Map::NO_VALIDITY_CELL_SENTINEL.base) {
        // Just set the value; the cell will be replaced lazily.
        let cell = cast::<TaggedObject, Tagged<Cell>, Cell, Object>(maybe_cell);
        if Cell::maybe_value(cell.arrow()).base.ne(Map::PROTOTYPE_CHAIN_INVALID.base) {
            Cell::set_maybe_value(
                cell.arrow(),
                TaggedMaybeObject::from_tagged_cleared_weak_value(Map::PROTOTYPE_CHAIN_INVALID),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
    }
    let mut prototype_info = <Tagged<PrototypeInfo>>::new();
    if Map::try_get_prototype_info(map.arrow(), &raw mut prototype_info) {
        PrototypeInfo::set_prototype_chain_enum_cache(
            prototype_info.arrow(),
            TaggedUnion::<UnionFixedArraySmiUndefined, TaggedObject>::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Previously created non-existent data handlers might no longer be valid,
        // ensure they are re-created if necessary.
        for i in 0..CachedHandlerIndex::CachedHandlerCount as i32 {
            PrototypeInfo::set_cached_handler(
                prototype_info.arrow(),
                i,
                TaggedSmiUnionLoadHandler::from_tagged_smi(Smi::zero()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
    }
    // We may inline accesses to constants stored in dictionary mode prototypes in
    // optimized code. When doing so, we install dependencies of group
    // |PROTOTYPE_CHECK_GROUP| on each prototype between the receiver's immediate
    // prototype and the holder of the constant property. This dependency is used
    // both to detect changes to the constant value itself, and other changes to
    // the prototype chain that invalidate the access to the given property from
    // the given receiver (like adding the property to another prototype between
    // the receiver and the (previous) holder). This works by de-opting this group
    // whenever the validity cell would be invalidated. However, the actual value
    // of the validity cell is not used. Therefore, we always trigger the de-opt
    // here, even if the cell was already invalid.
}

pub unsafe fn invalidate_prototype_chains_internal(mut map: Tagged<Map>) {
    // We handle linear prototype chains by looping, and multiple children
    // by recursion, in order to reduce the likelihood of running into stack
    // overflows. So, conceptually, the outer loop iterates the depth of the
    // prototype tree, and the inner loop iterates the breadth of a node.
    let mut next_map = <Tagged<Map>>::new();
    while !map.base.is_null() {
        invalidate_one_prototype_validity_cell_internal(map);
        let mut proto_info = <Tagged<PrototypeInfo>>::new();
        if !Map::try_get_prototype_info(map.arrow(), &raw mut proto_info) {
            return;
        }
        if !is_weak_array_list(PrototypeInfo::prototype_users(proto_info.arrow()).base) {
            return;
        }
        let prototype_users =
            cast::<TaggedSmiUnionWeakArrayList, Tagged<WeakArrayList>, WeakArrayList, Union<Smi, WeakArrayList>>(
                PrototypeInfo::prototype_users(proto_info.arrow()),
            );
        let prototype_users_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(prototype_users.arrow()));
        // For now, only maps register themselves as users.
        for i in PrototypeUsers::FIRST_INDEX as u32..prototype_users_len {
            let mut heap_object = TaggedHeapObject::new();
            if WeakArrayList::get(prototype_users.arrow(), i).base.get_heap_object_if_weak(&raw mut heap_object)
                && is_map_heap_object(heap_object)
            {
                // Walk the prototype chain (backwards, towards leaf objects) if
                // necessary.
                if next_map.base.is_null() {
                    next_map = cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(heap_object);
                } else {
                    invalidate_prototype_chains_internal(cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(
                        heap_object,
                    ));
                }
            }
        }
        map = next_map;
        next_map = <Tagged<Map>>::new();
    }
}

impl JSObject {
    pub unsafe fn invalidate_prototype_chains(map: Tagged<Map>) -> Tagged<Map> {
        invalidate_prototype_chains_internal(map);
        map
    }

    /// We also invalidate global objects validity cell when a new lexical
    /// environment variable is added. This is necessary to ensure that
    /// Load/StoreGlobalIC handlers that load/store from global object's prototype
    /// get properly invalidated.
    /// Note, that the normal Load/StoreICs that load/store through the global object
    /// in the prototype chain are not affected by appearance of a new lexical
    /// variable and therefore we don't propagate invalidation down.
    /// static
    pub unsafe fn invalidate_prototype_validity_cell(global: Tagged<JSGlobalObject>) {
        invalidate_one_prototype_validity_cell_internal(HeapObject::map(global.arrow() as *const HeapObject));
    }

    /// Set the object's prototype (only JSReceiver and null are allowed values).
    pub unsafe fn set_prototype(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        value_obj: DirectHandle<Object>,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if from_javascript {
            if is_access_check_needed_heap_object(object.deref().base)
                && !Isolate::may_access(
                    isolate,
                    DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                    object,
                )
            {
                if Isolate::report_failed_access_check(isolate, object).is_empty() {
                    return nothing_bool();
                }
                unreachable!();
            }
        }
        // Silently ignore the change if value is not a JSReceiver or null.
        // SpiderMonkey behaves this way.
        let mut value = DirectHandleNullJSPrototype::new();
        if !try_cast_object_direct_handle::<
            Union<JSReceiver, Null>,
            CastTraitsImpl<JSReceiver>,
            CastTraitsJSReceiver,
            CastTraitsImpl<Null>,
            CastTraitsNull,
        >(value_obj, &raw mut value)
        {
            return just_move::<bool>(true);
        }
        let mut all_extensible =
            Map::is_extensible(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow());
        let mut real_receiver = object;
        if from_javascript {
            // Find the first object in the chain whose prototype object is not
            // hidden.
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(real_receiver),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NON_HIDDEN
                )
            );
            while !PrototypeIterator::is_at_end(iter) {
                // Casting to JSObject is fine because hidden prototypes are never
                // JSProxies.
                real_receiver = PrototypeIterator::get_current_with_iterator::<Self>(iter);
                PrototypeIterator::advance(iter);
                all_extensible = all_extensible
                    && Map::is_extensible(
                        HeapObject::map(real_receiver.arrow().arrow().arrow() as *const HeapObject).arrow(),
                    );
            }
        }
        let map = DirectHandle::<Map>::with_object(
            HeapObject::map(real_receiver.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        // Nothing to do if prototype is already set.
        if Map::prototype(map.arrow().arrow().arrow()).base.base.eq(value.deref_2().base.base) {
            return just_move::<bool>(true);
        }
        let immutable_proto = Map::is_immutable_proto(map.arrow().arrow().arrow());
        if immutable_proto {
            let msg: DirectHandle<Object> = if is_js_object_prototype(object.deref().base) {
                // is [[Object.prototype]]
                DirectHandle::<Object>::from_handle_internalized_string(
                    FactoryBase::<Factory>::object_prototype_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            } else {
                DirectHandle::<Object>::from_direct_handle_js_object(object)
            };
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_object(
                            Isolate::factory(isolate),
                            MessageTemplate::ImmutablePrototypeSet,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return nothing_bool();
            }
        }
        // From 6.1.7.3 Invariants of the Essential Internal Methods
        //
        // [[SetPrototypeOf]] ( V )
        // * ...
        // * If target is non-extensible, [[SetPrototypeOf]] must return false,
        //   unless V is the SameValue as the target's observed [[GetPrototypeOf]]
        //   value.
        if !all_extensible {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args::<DirectHandle<Self>, Self>(
                            Isolate::factory(isolate),
                            MessageTemplate::NonExtensibleProto,
                            object,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return nothing_bool();
            }
        }
        // Before we can set the prototype we need to be sure prototype cycles are
        // prevented.  It is sufficient to validate that the receiver is not in the
        // new prototype chain.
        let mut receiver = <Tagged<JSReceiver>>::new();
        if try_cast_tagged_union::<
            Union<JSReceiver, Null>,
            TaggedHeapObject,
            Tagged<JSReceiver>,
            JSReceiver,
            CastTraitsJSReceiver,
            (),
        >(value.deref_2(), &raw mut receiver)
        {
            {
                rt::local!(
                    iter = PrototypeIterator::construct_tagged(
                        isolate,
                        receiver,
                        WhereToStart::StartAtReceiver,
                        WhereToEnd::END_AT_NULL
                    )
                );
                while !PrototypeIterator::is_at_end(iter) {
                    if PrototypeIterator::get_current::<Tagged<JSReceiver>, JSReceiver>(iter)
                        .base
                        .base
                        .eq(object.deref().base.base)
                    {
                        // Cycle detected.
                        if matches!(should_throw, ShouldThrow::DontThrow) {
                            return just_move::<bool>(false);
                        } else {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::CyclicProto)
                                        .deref()
                                        .base
                                        .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return nothing_bool();
                        }
                    }
                    PrototypeIterator::advance(iter);
                }
            }
        }
        // Set the new prototype of the object.

        Isolate::update_protectors_on_set_prototype(
            isolate,
            real_receiver,
            DirectHandle::<Object>::from_direct_handle_js_prototype(value),
        );
        let new_map: DirectHandle<Map> = {
            rt::local!(t = MapUpdater::construct(isolate, map));
            DirectHandle::<Map>::from_handle(MapUpdater::apply_prototype_transition(t, value))
        };
        Self::migrate_to_map(isolate, real_receiver, new_map, 0);
        just_move::<bool>(true)
    }

    /// Makes the object prototype immutable
    /// Never called from JavaScript
    pub unsafe fn set_immutable_proto(isolate: *mut Isolate, object: DirectHandle<Self>) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        let map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            isolate,
        );
        // Nothing to do if prototype is already set.
        if Map::is_immutable_proto(map.arrow().arrow().arrow()) {
            return;
        }
        let new_map = Map::transition_to_immutable_proto(isolate, map);
        HeapObject::set_map_isolate::<Isolate>(
            object.arrow().arrow().arrow() as *mut HeapObject,
            isolate,
            new_map.deref(),
            RELEASE_STORE,
        );
    }

    pub unsafe fn ensure_can_contain_elements_java_script_arguments(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        args: *mut Arguments<{ ArgumentsType::JS as i32 }>,
        arg_count: u32,
        mode: EnsureElementsMode,
    ) {
        Self::ensure_can_contain_elements::<FullObjectSlot>(
            isolate,
            object,
            FullObjectSlot::with_ptr_ptr((*args).address_of_arg_at(0)),
            arg_count,
            mode,
        );
    }

    pub unsafe fn validate_elements(isolate: *mut Isolate, object: Tagged<Self>) {}

    /// Would we convert a fast elements array to dictionary mode given
    /// an access at key?
    pub unsafe fn would_convert_to_slow_elements(this: *mut Self, index: u32) -> bool {
        if !Self::has_fast_elements(this) {
            return false;
        }
        let capacity =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(Self::elements(this).arrow()));
        let mut new_capacity: u32 = 0;
        should_convert_to_slow_elements_js_object(
            <Tagged<Self>>::from_ptr(this),
            capacity,
            index,
            &raw mut new_capacity,
        )
    }
}

pub unsafe fn should_convert_to_fast_elements(
    object: Tagged<JSObject>,
    dictionary: Tagged<NumberDictionary>,
    index: u32,
    new_capacity: *mut u32,
) -> bool {
    // If properties with non-standard attributes or accessors were added, we
    // cannot go back to fast elements.
    if NumberDictionary::requires_slow_elements(dictionary.arrow()) {
        return false;
    }
    // Adding a property with this index will require slow elements.
    if index >= Smi::MAX_VALUE as u32 {
        return false;
    }
    if is_js_array_heap_object(object.base) {
        let length = JSArray::length(cast::<Tagged<JSObject>, Tagged<JSArray>, JSArray, JSObject>(object).arrow()).base;
        if !is_smi_object(length) {
            return false;
        }
        *new_capacity = Smi::to_int(length) as u32;
    } else if is_js_arguments_object_heap_object(object.base) {
        return false;
    } else {
        *new_capacity = NumberDictionary::max_number_key(dictionary.arrow()).wrapping_add(1);
    }
    *new_capacity = (index + 1).max(*new_capacity);
    let dictionary_size = HashTableBase::capacity(dictionary.arrow() as *const HashTableBase)
        .wrapping_mul(HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE as u32);
    // Turn fast if the dictionary only saves 50% space.
    2u32.wrapping_mul(dictionary_size) >= *new_capacity
}

pub unsafe fn best_fitting_fast_elements_kind(object: Tagged<JSObject>) -> ElementsKind {
    if !Map::can_have_fast_transitionable_elements_kind(HeapObject::map(object.arrow() as *const HeapObject).arrow()) {
        return ElementsKind::HOLEY_ELEMENTS;
    }
    if JSObject::has_sloppy_arguments_elements(object.arrow()) {
        return ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS;
    }
    if JSObject::has_string_wrapper_elements(object.arrow()) {
        return ElementsKind::FAST_STRING_WRAPPER_ELEMENTS;
    }
    let dictionary = JSObject::element_dictionary(object.arrow());
    let mut kind = ElementsKind::HOLEY_SMI_ELEMENTS;
    let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let mut key = TaggedObject::new();
            if !HashTable::<NumberDictionary, NumberDictionaryShape>::to_key_read_only_roots::<BaseShape<u32>>(
                dictionary.arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
                get_read_only_roots(),
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if is_number(key) {
                let value = Dictionary::<NumberDictionary, NumberDictionaryShape>::value_at::<
                    { NumberDictionary::ENTRY_VALUE_INDEX },
                >(
                    dictionary.arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, i
                );
                if !is_number(value) {
                    return ElementsKind::HOLEY_ELEMENTS;
                }
                if !is_smi_object(value) {
                    if !(*V8_FLAGS.p()).unbox_double_arrays.to_bool() {
                        return ElementsKind::HOLEY_ELEMENTS;
                    }
                    kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                }
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    kind
}

impl JSObject {
    pub unsafe fn add_data_element(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> Maybe<bool> {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        let mut old_length: u32 = 0;
        let mut new_capacity: u32 = 0;
        if is_js_array_heap_object(object.deref().base) {
            check!(
                Object::to_array_length(
                    JSArray::length(cast::<Tagged<Self>, Tagged<JSArray>, JSArray, Self>(object.deref()).arrow()).base,
                    &raw mut old_length
                ),
                c"Object::ToArrayLength(Cast<JSArray>(*object)->length(), &old_length)"
            );
        }
        let mut kind = Self::get_elements_kind(object.arrow().arrow().arrow());
        let mut elements = Self::elements(object.arrow().arrow().arrow());
        let mut dictionary_kind = ElementsKind::DICTIONARY_ELEMENTS;
        if is_sloppy_arguments_elements_kind(kind) {
            <Tagged<FixedArrayBase>>::assign::<
                TaggedFixedArrayUnionNumberDictionary,
                Union<FixedArray, NumberDictionary>,
            >(
                &raw mut elements,
                SloppyArgumentsElements::arguments(
                    cast::<
                        Tagged<FixedArrayBase>,
                        Tagged<SloppyArgumentsElements>,
                        SloppyArgumentsElements,
                        FixedArrayBase,
                    >(elements)
                    .arrow(),
                ),
            );
            dictionary_kind = ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS;
        } else if is_string_wrapper_elements_kind(kind) {
            dictionary_kind = ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS;
        }
        if attributes != NONE {
            kind = dictionary_kind;
        } else if is_number_dictionary_heap_object(elements.base) {
            kind = if should_convert_to_fast_elements(
                object.deref(),
                cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(elements),
                index,
                &raw mut new_capacity,
            ) {
                best_fitting_fast_elements_kind(object.deref())
            } else {
                dictionary_kind
            };
        } else if should_convert_to_slow_elements_js_object(
            object.deref(),
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(elements.arrow())),
            index,
            &raw mut new_capacity,
        ) {
            kind = dictionary_kind;
        }
        let mut to = Object::optimal_elements_kind(value.deref_object());
        if is_holey_elements_kind(kind) || !is_js_array_heap_object(object.deref().base) || index > old_length {
            to = get_holey_elements_kind(to);
            kind = get_holey_elements_kind(kind);
        }
        to = get_more_general_elements_kind(kind, to);
        let accessor = ElementsAccessor::for_kind(to);
        maybe_return!(
            ((**(accessor as *const *const ElementsAccessorVtable)).add)(
                accessor,
                isolate,
                rt::same_bytes(object),
                index,
                rt::same_bytes(value),
                attributes,
                new_capacity
            ),
            nothing_bool()
        );
        if is_js_array_heap_object(object.deref().base) && index >= old_length {
            let new_length = DirectHandleHeapNumber::from_handle(FactoryBase::<Factory>::new_number_from_uint::<
                Isolate,
                { AllocationType::Young as u8 },
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                index.wrapping_add(1),
            ));
            JSArray::set_length_number(
                cast::<Tagged<Self>, Tagged<JSArray>, JSArray, Self>(object.deref()).arrow(),
                new_length.deref_3(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        just_move::<bool>(true)
    }

    pub unsafe fn transition_elements_kind(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mut to_kind: ElementsKind,
    ) {
        let from_kind = Self::get_elements_kind(object.arrow().arrow().arrow());
        if is_holey_elements_kind(from_kind) {
            to_kind = get_holey_elements_kind(to_kind);
        }
        if from_kind == to_kind {
            return;
        }
        // This method should never be called for any other case.
        Self::update_allocation_site::<{ AllocationSiteUpdateMode::Update as i32 }>(isolate, object, to_kind);
        if Self::elements(object.arrow().arrow().arrow()).base.base.eq(ReadOnlyRoots::from_isolate(isolate)
            .empty_fixed_array()
            .base
            .base
            .base)
            || is_double_elements_kind(from_kind) == is_double_elements_kind(to_kind)
        {
            // No change is needed to the elements() buffer, the transition
            // only requires a map change.
            let new_map = Self::get_elements_transition_map(isolate, object, to_kind);
            Self::migrate_to_map(isolate, object, new_map, 0);
            if FlagValues::TRACE_ELEMENTS_TRANSITIONS.to_bool() {
                let elms = DirectHandle::<FixedArrayBase>::with_object(
                    Self::elements(object.arrow().arrow().arrow()),
                    isolate,
                );
                Self::print_elements_transition(*stdout.p(), object, from_kind, elms, to_kind, elms);
            }
        } else {
            let c = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                Self::elements(object.arrow().arrow().arrow()).arrow(),
            ));
            let object_2 = ElementsAccessor::for_kind(to_kind);
            if ((**(object_2 as *const *const ElementsAccessorVtable)).grow_capacity_and_convert)(
                object_2,
                isolate,
                rt::same_bytes(object),
                c,
            )
            .is_nothing()
            {
                // TODO(victorgomes): Temporarily forcing a fatal error here in case of
                // overflow, until all users of TransitionElementsKind can handle
                // exceptions.
                fatal!(c"Fatal JavaScript invalid size error when transitioning elements kind");
            }
        }
    }
}

pub unsafe fn holey_elements_usage<BackingStore: Copy>(object: Tagged<JSObject>, store: Tagged<BackingStore>) -> u32
where
    BackingStore: IsTheHole,
{
    let isolate = Isolate::Current();
    let limit: u32 = if is_js_array_heap_object(object.base) {
        Smi::to_uint(JSArray::length(cast::<Tagged<JSObject>, Tagged<JSArray>, JSArray, JSObject>(object).arrow()).base)
    } else {
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            store.arrow() as *const FixedArrayBase
        ))
    };
    let mut used: u32 = 0;
    for i in 0..limit {
        if !<BackingStore as IsTheHole>::is_the_hole(store.arrow(), isolate, i) {
            used = used.wrapping_add(1);
        }
    }
    used
}

impl JSObject {
    /// Gets the number of currently used elements.
    pub unsafe fn get_fast_elements_usage(this: *mut Self) -> u32 {
        let mut store = Self::elements(this);
        let on = Self::get_elements_kind(this);
        match on {
            ElementsKind::PACKED_SMI_ELEMENTS
            | ElementsKind::PACKED_DOUBLE_ELEMENTS
            | ElementsKind::PACKED_ELEMENTS
            | ElementsKind::PACKED_FROZEN_ELEMENTS
            | ElementsKind::PACKED_SEALED_ELEMENTS
            | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS => {
                if is_heap_object::<JSArray, CastTraitsJSArray>(&raw const (*this).base.base) {
                    Smi::to_uint(
                        JSArray::length(
                            cast_ptr::<Self, JSArray, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                        )
                        .base,
                    )
                } else {
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(store.arrow()))
                }
            }
            ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS
            | ElementsKind::HOLEY_SMI_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS
            | ElementsKind::HOLEY_FROZEN_ELEMENTS
            | ElementsKind::HOLEY_SEALED_ELEMENTS
            | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::FAST_STRING_WRAPPER_ELEMENTS => {
                if on == ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS {
                    <Tagged<FixedArrayBase>>::assign::<
                        TaggedFixedArrayUnionNumberDictionary,
                        Union<FixedArray, NumberDictionary>,
                    >(
                        &raw mut store,
                        SloppyArgumentsElements::arguments(
                            cast::<
                                Tagged<FixedArrayBase>,
                                Tagged<SloppyArgumentsElements>,
                                SloppyArgumentsElements,
                                FixedArrayBase,
                            >(store)
                            .arrow(),
                        ),
                    );
                }
                holey_elements_usage::<FixedArray>(
                    <Tagged<Self>>::from_ptr(this),
                    cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(store),
                )
            }
            ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    Self::elements(this).arrow(),
                )) == 0
                {
                    return 0;
                }
                holey_elements_usage::<FixedDoubleArray>(
                    <Tagged<Self>>::from_ptr(this),
                    cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(store),
                )
            }
            ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS
            | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
            | ElementsKind::DICTIONARY_ELEMENTS
            | ElementsKind::WASM_ARRAY_ELEMENTS
            | ElementsKind::NO_ELEMENTS
            | ElementsKind::UINT8_ELEMENTS
            | ElementsKind::INT8_ELEMENTS
            | ElementsKind::UINT16_ELEMENTS
            | ElementsKind::INT16_ELEMENTS
            | ElementsKind::UINT32_ELEMENTS
            | ElementsKind::INT32_ELEMENTS
            | ElementsKind::BIGUINT64_ELEMENTS
            | ElementsKind::BIGINT64_ELEMENTS
            | ElementsKind::UINT8_CLAMPED_ELEMENTS
            | ElementsKind::FLOAT32_ELEMENTS
            | ElementsKind::FLOAT64_ELEMENTS
            | ElementsKind::FLOAT16_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
            | ElementsKind::RAB_GSAB_INT8_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
            | ElementsKind::RAB_GSAB_INT16_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
            | ElementsKind::RAB_GSAB_INT32_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => unreachable!(),
        }
    }

    /// The result must be checked first for exceptions. If there's no exception,
    /// the output parameter |done| indicates whether the interceptor has a result
    /// or not.
    pub unsafe fn get_property_with_interceptor(
        it: *mut LookupIterator,
        done: *mut bool,
    ) -> MaybeHandle<UnionHeapNumberBigInt> {
        get_property_with_interceptor_internal(it, LookupIterator::get_interceptor(it), done)
    }

    /// Support functions for v8 api (needed for correct interceptor behavior).
    pub unsafe fn has_real_named_property(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        JSReceiver::has_property(it)
    }

    pub unsafe fn has_real_element_property(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        index: u32,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                index as usize,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        JSReceiver::has_property(it)
    }

    pub unsafe fn has_real_named_callback_property(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        let maybe_result = JSReceiver::get_property_attributes(it);
        if maybe_result.is_just() {
            just_move::<bool>(matches!(LookupIterator::state(it), LookupIteratorState::ACCESSOR))
        } else {
            nothing_bool()
        }
    }
}

impl JSGlobalObject {
    pub unsafe fn invalidate_property_cell(global: DirectHandle<Self>, name: DirectHandle<Name>) {
        let isolate = Isolate::Current();
        // Regardless of whether the property is there or not invalidate
        // Load/StoreGlobalICs that load/store through global object's prototype.
        JSObject::invalidate_prototype_validity_cell(global.deref());
        let dictionary = direct_handle_tagged::<Tagged<GlobalDictionary>, GlobalDictionary>(
            Self::global_dictionary(global.arrow().arrow().arrow(), ACQUIRE_LOAD),
            isolate,
        );
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_entry::<
            DirectHandle<Name>,
            { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            GlobalDictionaryShape,
            BaseNameDictionaryShape,
        >(
            dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            isolate,
            name,
        );
        if entry.is_not_found() {
            return;
        }
        let cell = DirectHandle::<PropertyCell>::with_object(
            GlobalDictionary::cell_at(dictionary.arrow().arrow().arrow(), entry),
            isolate,
        );
        let value =
            DirectHandle::<Object>::with_object_object(PropertyCell::value(cell.arrow().arrow().arrow()), isolate);
        let mut details = PropertyCell::property_details(cell.arrow().arrow().arrow());
        details = details.set_cell_type(PropertyCellType::Mutable);
        PropertyCell::invalidate_and_replace_entry(isolate, dictionary, entry, details, value);
    }

    /// https://tc39.es/ecma262/#sec-hasrestrictedglobalproperty
    pub unsafe fn has_restricted_global_property(
        isolate: *mut Isolate,
        global: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        let mut config = LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR;
        if JSObject::has_named_interceptor(global.arrow().arrow().arrow() as *const JSObject)
            && InterceptorInfo::has_dont_delete_property(
                JSObject::get_named_interceptor(global.arrow().arrow().arrow() as *const JSObject).arrow(),
            )
        {
            config = LookupIteratorConfiguration::OWN;
        }
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_global_object(global),
                name,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_global_object(global),
                config
            )
        );
        let maybe = JSReceiver::get_property_attributes(it);
        if maybe.is_nothing() {
            return nothing_bool();
        }
        // Global var and function bindings (except those that are introduced by
        // non-strict direct eval) are non-configurable and are therefore restricted
        // global properties.
        just_move::<bool>((Maybe::<u32>::from_just(&raw const maybe) & DONT_DELETE) != 0)
    }
}

impl JSDate {
    pub unsafe fn make(
        isolate: *mut Isolate,
        constructor: DirectHandle<JSFunction>,
        new_target: DirectHandle<JSReceiver>,
        mut tv: f64,
    ) -> MaybeDirectHandle<Self> {
        let mut result = DirectHandle::<Self>::new();
        if !cast::<MaybeHandle<JSObject>, MaybeHandle<Self>, Self, JSObject>(JSObject::make(
            constructor,
            new_target,
            DirectHandle::<AllocationSite>::new(),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ))
        .to_direct_handle(&raw mut result)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if DateCache::try_time_clip(&raw mut tv) {
            Self::set_value_isolate(result.arrow().arrow().arrow(), isolate, tv);
        } else {
            Self::set_nan_value(result.arrow().arrow().arrow());
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    /// Returns the time value (UTC) identifying the current time in milliseconds.
    pub unsafe fn current_time_value(isolate: *mut Isolate) -> isize {
        if (*V8_FLAGS.p()).log_timer_events.to_bool() {
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::current_time_event(Isolate::v8_file_logger(isolate));
            }
        }
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            return 4;
        }
        // According to ECMA-262, section 15.9.1, page 117, the precision of
        // the number in a Date object representing a particular instant in
        // time is milliseconds. Therefore, we floor the result of getting
        // the OS time.
        let object = V8::get_current_platform();
        Platform::current_clock_time_milliseconds(object)
    }

    /// Returns the date field with the specified index.
    /// See FieldIndex for the list of date fields.
    /// Arguments and result are raw Address values because this is called
    /// via ExternalReference.
    /// {raw_date} is a tagged Object pointer.
    /// {smi_index} is a tagged Smi.
    /// The return value is a tagged Object pointer.
    pub unsafe fn get_field(isolate: *mut Isolate, raw_object: usize, smi_index: usize) -> usize {
        // Called through call_c_function.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let object = TaggedObject::with_o(raw_object);
        let index = TaggedSmi::with_ptr(smi_index);
        Self::do_get_field(
            cast::<TaggedObject, Tagged<Self>, Self, Object>(object).arrow(),
            isolate,
            JSDateFieldIndex::field_index(index.value() as u32),
        )
        .base
        .ptr()
    }

    pub unsafe fn do_get_field(this: *mut Self, isolate: *mut Isolate, index: JSDateFieldIndex) -> TaggedObject {
        let date_cache = Isolate::date_cache(isolate);
        if (index as i32) < JSDateFieldIndex::FirstUncachedField as i32 {
            let stamp = Self::cache_stamp(this).base;
            if stamp.base.ne(Isolate::date_cache_stamp(isolate).base) && HeapObject::is_smi_object(stamp) {
                // Since the stamp is not NaN, the value is also not NaN.
                let local_time_ms = DateCache::to_local(date_cache, rt::f64_to_isize(Self::value(this)));
                Self::set_cached_fields(this, isolate, local_time_ms, date_cache);
            }
            match index {
                JSDateFieldIndex::Year => return Self::year(this).base,
                JSDateFieldIndex::Month => return Self::month(this).base,
                JSDateFieldIndex::Day => return Self::day(this).base,
                JSDateFieldIndex::Weekday => return Self::weekday(this).base,
                JSDateFieldIndex::Hour => return Self::hour(this).base,
                JSDateFieldIndex::Minute => return Self::min(this).base,
                JSDateFieldIndex::Second => return Self::sec(this).base,
                _ => {
                    unreachable!();
                }
            }
        }
        if index as i32 >= JSDateFieldIndex::FirstUTCField as i32 {
            return Self::get_utc_field(this, index, Self::value(this), date_cache);
        }
        let time = Self::value(this);
        if isnan_f64(time) {
            return TaggedObject::from_tagged_impl(get_read_only_roots().nan_value().base.base.base);
        }
        let local_time_ms = DateCache::to_local(date_cache, rt::f64_to_isize(time));
        let days = DateCache::days_from_time(local_time_ms);
        if matches!(index, JSDateFieldIndex::Days) {
            return TaggedObject::from_tagged_impl(Smi::from_int(days).base);
        }
        let time_in_day_ms = DateCache::time_in_day(local_time_ms, days);
        if matches!(index, JSDateFieldIndex::Millisecond) {
            return TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms % 1000).base);
        }
        TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms).base)
    }

    pub unsafe fn get_utc_field(
        this: *mut Self,
        index: JSDateFieldIndex,
        value: f64,
        date_cache: *mut DateCache,
    ) -> TaggedObject {
        if isnan_f64(value) {
            return TaggedObject::from_tagged_impl(get_read_only_roots().nan_value().base.base.base);
        }
        let time_ms: isize = rt::f64_to_isize(value);
        if matches!(index, JSDateFieldIndex::TimezoneOffset) {
            return TaggedObject::from_tagged_impl(
                Smi::from_int(DateCache::timezone_offset_ms(date_cache, time_ms)).base,
            );
        }
        let days = DateCache::days_from_time(time_ms);
        if matches!(index, JSDateFieldIndex::WeekdayUTC) {
            return TaggedObject::from_tagged_impl(Smi::from_int(DateCache::weekday(date_cache, days)).base);
        }
        if index as i32 <= JSDateFieldIndex::DayUTC as i32 {
            let mut year: i32 = 0;
            let mut month: i32 = 0;
            let mut day: i32 = 0;
            DateCache::year_month_day_from_days(date_cache, days, &raw mut year, &raw mut month, &raw mut day);
            if matches!(index, JSDateFieldIndex::YearUTC) {
                return TaggedObject::from_tagged_impl(Smi::from_int(year).base);
            }
            if matches!(index, JSDateFieldIndex::MonthUTC) {
                return TaggedObject::from_tagged_impl(Smi::from_int(month).base);
            }
            return TaggedObject::from_tagged_impl(Smi::from_int(day).base);
        }
        let time_in_day_ms = DateCache::time_in_day(time_ms, days);
        match index {
            JSDateFieldIndex::HourUTC => {
                TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms / (60 * 60 * 1000)).base)
            }
            JSDateFieldIndex::MinuteUTC => {
                TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms / (60 * 1000) % 60).base)
            }
            JSDateFieldIndex::SecondUTC => {
                TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms / 1000 % 60).base)
            }
            JSDateFieldIndex::MillisecondUTC => {
                TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms % 1000).base)
            }
            JSDateFieldIndex::DaysUTC => TaggedObject::from_tagged_impl(Smi::from_int(days).base),
            JSDateFieldIndex::TimeInDayUTC => TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms).base),
            _ => unreachable!(),
        }
    }

    pub unsafe fn set_value_isolate(this: *mut Self, isolate: *mut Isolate, value: f64) {
        Self::set_value(this, value);
        let date_cache = Isolate::date_cache(isolate);
        // Since the stamp is not NaN, the value is also not NaN.
        let local_time_ms = DateCache::to_local(date_cache, rt::f64_to_isize(value));
        Self::set_cached_fields(this, isolate, local_time_ms, date_cache);
    }

    pub unsafe fn set_nan_value(this: *mut Self) {
        Self::set_value(this, f64::NAN);
        let nan = <Tagged<HeapNumber>>::from_tagged_read_only(get_read_only_roots().nan_value());
        Self::set_cache_stamp(this, TaggedNumber::from_tagged::<HeapNumber>(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_year(this, TaggedNumber::from_tagged::<HeapNumber>(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_month(this, TaggedNumber::from_tagged::<HeapNumber>(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_day(this, TaggedNumber::from_tagged::<HeapNumber>(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_hour(this, TaggedNumber::from_tagged::<HeapNumber>(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_min(this, TaggedNumber::from_tagged::<HeapNumber>(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_sec(this, TaggedNumber::from_tagged::<HeapNumber>(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_weekday(this, TaggedNumber::from_tagged::<HeapNumber>(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    pub unsafe fn update_fields_after_deserialization(this: *mut Self, isolate: *mut Isolate) {
        let time = Self::value(this);
        if isnan_f64(time) {
            // In this case all the cached fields are set to NaNs, thus no updates
            // necessary.
            return;
        }
        let date_cache = Isolate::date_cache(isolate);
        let local_time_ms = DateCache::to_local(date_cache, rt::f64_to_isize(time));
        Self::set_cached_fields(this, isolate, local_time_ms, date_cache);
    }

    /// Computes and caches the cacheable fields of the date.
    #[inline]
    pub unsafe fn set_cached_fields(
        this: *mut Self,
        isolate: *mut Isolate,
        local_time_ms: isize,
        date_cache: *mut DateCache,
    ) {
        let days = DateCache::days_from_time(local_time_ms);
        let time_in_day_ms = DateCache::time_in_day(local_time_ms, days);
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        DateCache::year_month_day_from_days(date_cache, days, &raw mut year, &raw mut month, &raw mut day);
        let weekday = DateCache::weekday(date_cache, days);
        let hour = time_in_day_ms / (60 * 60 * 1000);
        let min = time_in_day_ms / (60 * 1000) % 60;
        let sec = time_in_day_ms / 1000 % 60;
        Self::set_cache_stamp(
            this,
            TaggedNumber::from_tagged_smi(Isolate::get_date_cache_stamp_and_record_usage(isolate)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::set_year(this, TaggedNumber::from_tagged_smi(Smi::from_int(year)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_month(
            this,
            TaggedNumber::from_tagged_smi(Smi::from_int(month)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::set_day(this, TaggedNumber::from_tagged_smi(Smi::from_int(day)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_weekday(
            this,
            TaggedNumber::from_tagged_smi(Smi::from_int(weekday)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::set_hour(this, TaggedNumber::from_tagged_smi(Smi::from_int(hour)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_min(this, TaggedNumber::from_tagged_smi(Smi::from_int(min)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_sec(this, TaggedNumber::from_tagged_smi(Smi::from_int(sec)), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }
}

impl JSMessageObject {
    pub unsafe fn initialize_source_positions(isolate: *mut Isolate, message: DirectHandle<Self>) {
        Script::init_line_ends(
            isolate,
            direct_handle_tagged::<Tagged<Script>, Script>(Self::script(message.arrow().arrow().arrow()), isolate),
        );
        if Self::shared_info(message.arrow().arrow().arrow()).base.eq(Smi::from_int(-1).base) {
            Self::set_shared_info(
                message.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let shared_info = Handle::<SharedFunctionInfo>::with_object(
            cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(Self::shared_info(
                message.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let mut is_compiled_scope = IsCompiledScope::new();
        SharedFunctionInfo::ensure_bytecode_array_available(
            isolate,
            shared_info,
            &raw mut is_compiled_scope,
            StrongAlias::<CreateSourcePositionsTag, bool>::from_move(true),
        );
        SharedFunctionInfo::ensure_source_positions_available(
            isolate,
            DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
        );
        let position = AbstractCode::source_position(
            SharedFunctionInfo::abstract_code(shared_info.arrow().arrow(), isolate).arrow(),
            isolate,
            Self::bytecode_offset(message.arrow().arrow().arrow()).value(),
        );
        Self::set_start_position(message.arrow().arrow().arrow(), position);
        Self::set_end_position(message.arrow().arrow().arrow(), position.wrapping_add(1));
        Self::set_shared_info(
            message.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(Smi::zero().base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn get_line_number(this: *const Self) -> i32 {
        if Self::start_position(this) == -1 {
            return Message::NO_LINE_NUMBER_INFO;
        }
        DirectHandle::<Script>::with_object(Self::script(this), Isolate::Current());
        let mut info = ScriptPositionInfo::new();
        if !Script::get_position_info(
            Self::script(this).arrow(),
            Self::start_position(this),
            &raw mut info,
            OffsetFlag::WithOffset,
        ) {
            return Message::NO_LINE_NUMBER_INFO;
        }
        info.line.wrapping_add(1)
    }

    pub unsafe fn get_column_number(this: *const Self) -> i32 {
        if Self::start_position(this) == -1 {
            return -1;
        }
        DirectHandle::<Script>::with_object(Self::script(this), Isolate::Current());
        let mut info = ScriptPositionInfo::new();
        if !Script::get_position_info(
            Self::script(this).arrow(),
            Self::start_position(this),
            &raw mut info,
            OffsetFlag::WithOffset,
        ) {
            return -1;
        }
        // Note: No '+1' in contrast to get_line_number.
        info.column
    }

    pub unsafe fn get_source(this: *const Self) -> Tagged<String> {
        let script_object = Self::script(this);
        if Script::has_valid_source(script_object.arrow()) {
            let source = TaggedObject::from_tagged_impl(Script::source(script_object.arrow()).base.base);
            if is_string(source) {
                return cast::<TaggedObject, Tagged<String>, String, Object>(source);
            }
        }
        <Tagged<String>>::from_tagged_internalized_string(
            ReadOnlyRoots::from_isolate(Isolate::Current()).empty_string(),
        )
    }

    /// Returns the source code line containing the given source
    /// position, or the empty string if the position is invalid.
    /// ensure_source_positions_available must have been called before calling this.
    pub unsafe fn get_source_line(this: *const Self) -> DirectHandle<String> {
        let isolate = Isolate::Current();
        if matches!(Script::type_(Self::script(this).arrow()), ScriptType::Wasm) {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let mut info = ScriptPositionInfo::new();
        if !Script::get_position_info(
            Self::script(this).arrow(),
            Self::start_position(this),
            &raw mut info,
            OffsetFlag::WithOffset,
        ) {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let src = Handle::<String>::with_object(
            cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Script::source(
                Self::script(this).arrow(),
            )),
            isolate,
        );
        DirectHandle::from_handle(Factory::new_sub_string_handle(
            Isolate::factory(isolate),
            src,
            info.line_start as u32,
            info.line_end as u32,
        ))
    }
}
