// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-objects-inl.h, src/objects/js-objects.cc, src/objects/js-objects.h

use crate::instance_types;
use crate::imports::stdout;
use crate::include::v8_object;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, ExternalPointerTag, FIRST_EXTERNAL_TYPE_TAG, HEAP_OBJECT_TAG, Internals,
    LAST_EXTERNAL_TYPE_TAG,
};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_copy, nothing};
use crate::include::v8_message::Message;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::Intercepted;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::ostream::print_str;
use crate::lib::string_view::string_view;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api::Utils;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomicops::relaxed_store_i32;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::{check, check_implies, fatal, unimplemented, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::{AllowAllocation, ClearRecordedSlots, CreateSourcePositions};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::{
    AllowJSObjectModification, AllowSideEffectsInInterruptHandler, DisallowDeoptimization, DisallowJavascriptExecution,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationSiteUpdateMode, AllocationType, CPP_HEAP_POINTER_SLOT_SIZE,
    ConcurrencyMode, EMBEDDER_DATA_SLOT_SIZE, EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS, InterceptorResult, LanguageMode,
    MAX_UINT32, MAX_UINT8, NewJSObjectType, OrdinaryToPrimitiveHint, PropertiesEnumerationMode, RELAXED_LOAD,
    RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, ShouldThrow, StoreOrigin,
    TAGGED_SIZE, TAGGED_SIZE_LOG2, ToPrimitiveHint, WhereToStart, is_sloppy,
};
use crate::src::common::message_template::{MessageTemplate, message_template_from_int};
use crate::src::date::date::DateCache;
use crate::src::execution::arguments::JavaScriptArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::JavaScriptFrame;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_5, assign_return_on_exception, assign_return_on_exception_2,
    assign_return_on_exception_5, assign_return_on_exception_6, maybe_return, maybe_return_null, return_failure,
    return_failure_2, return_on_exception, return_on_exception_2, throw_new_error, throw_new_error_2,
    throw_new_error_return_failure,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleFunctionTemplateInfo, Handle, HandleScope, Handle_2, direct_handle_tagged, handle,
    indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE_STATIC,
};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::v8::V8;
use crate::src::logging::log::log;
use crate::src::objects::{dictionary, heap_object, instance_type};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::{JSArgumentsObject, SloppyArgumentsElements};
use crate::src::objects::casting::{
    CastTraitsImpl, CastTraitsImplUnion, cast, cast_ptr, is_heap_object, try_cast, try_cast_direct_handle,
    try_cast_tagged_union, unchecked_cast,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::StackTraceInfo;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, DetailsAt, Dictionary, GlobalDictionary,
    GlobalDictionaryShape, HAS_DETAILS, NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryShape,
    ValueAt,
};
use crate::src::objects::elements::ElementsAccessor;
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
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, WeakArrayList};
use crate::src::objects::fixed_array_base::{FixedArrayBase, MAX_FIXED_ARRAY_CAPACITY};
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{BaseShape, HashTable, HashTableBase, MAX_CAPACITY, MAX_CAPACITY_2};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    CastTraitsJSProxy, CastTraitsPrototypeInfo, CastTraitsScript, CastTraitsString, HeapObject, is_accessor_info,
    is_accessor_pair, is_bigint, is_function_template_info, is_global_dictionary, is_js_arguments_object_heap_object,
    is_js_array_heap_object, is_js_bound_function_heap_object, is_js_deferred_module_namespace_heap_object,
    is_js_error_heap_object_ptr, is_js_function, is_js_function_heap_object, is_js_global_object_heap_object,
    is_js_global_proxy_heap_object, is_js_module_namespace, is_js_module_namespace_heap_object,
    is_js_object_heap_object, is_js_object_prototype, is_js_proxy_heap_object, is_js_receiver,
    is_js_typed_array_heap_object, is_map_heap_object, is_number_dictionary_heap_object, is_property_array_heap_object,
    is_property_dictionary, is_property_dictionary_heap_object, is_script, is_shared_function_info, is_string,
    is_string_heap_object, is_symbol, is_symbol_heap_object, is_uninitialized_heap_number,
    is_uninitialized_heap_number_heap_object, is_wasm_object, is_wasm_object_heap_object, is_weak_array_list,
};
use crate::src::objects::hole::TheHole;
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
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionFixedArray,
    TaggedUnionPrototypeInfo, TaggedUnionSwissNameDictionary,
};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember, TaggedMemberSwissNameDictionary, UnalignedDoubleMember};
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{
    JSAny, JSCallable, JSPrototype, Number, Union, Union3, Union4, UnionStringHoleUninitializedHeapNumber,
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
use crate::src::utils::utils::{printf, printf_io_file};
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmCustomMapWrapper, WasmGlobalObject, WasmInstanceObject, WasmMemoryObject, WasmModuleObject,
    WasmObject, WasmStackObject, WasmSuspendingObject, WasmTableObject, WasmTagObject,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::thread_id::ThreadId, src::objects::heap_object::is_heap_number, src::objects::heap_object::is_name,
    src::objects::heap_object::is_native_context, src::objects::heap_object::is_prototype_info,
    src::objects::heap_object::is_wasm_custom_map_heap_object, src::objects::oddball_predicates::is_the_hole_object,
    src::objects::property_details::ALL_ATTRIBUTES_MASK,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiver {
    pub base: HeapObject,
    pub properties_or_hash: TaggedMemberSwissNameDictionary,
}

rt::derives!(JSReceiver, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObject {
    pub base: JSReceiver,
    pub elements: TaggedMember<FixedArrayBase>,
}

rt::derives!(JSObject, base: JSReceiver);
// MAX_INSTANCE_SIZE in words must fit in one byte.
const _: () = assert!(JSObject::MAX_INSTANCE_SIZE >> TAGGED_SIZE_LOG2 <= MAX_UINT8);
const _: () = assert!(MAX_NUMBER_OF_DESCRIPTORS + JSObject::FIELDS_ADDED <= PropertyArray::MAX_LENGTH);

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
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
        expected_additional_properties: i32,
        reason: Ptr<i8>,
    ) {
        let use_cache = true;
        Self::normalize_properties_bool(isolate, object, mode, expected_additional_properties, use_cache, reason);
    }

    pub unsafe fn fast_property_at_raw(
        p0: *mut Isolate,
        p1: DirectHandle<Self>,
        p2: Representation,
        p3: FieldIndex,
    ) -> Handle<JSAny> {
        Self::fast_property_at(Ptr::new(p0), p1, p2, p3)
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

rt::derives!(JSObjectExact, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectWithEmbedderSlots {
    pub base: JSObject,
}

rt::derives!(JSObjectWithEmbedderSlots, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAPIObjectWithEmbedderSlots {
    pub base: JSObject,
    pub cpp_heap_wrappable: CppHeapPointerMember,
}

rt::derives!(JSAPIObjectWithEmbedderSlots, base: JSObject);

impl JSAPIObjectWithEmbedderSlots {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCustomElementsObject {
    pub base: JSObject,
}

rt::derives!(JSCustomElementsObject, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpecialObject {
    pub base: JSCustomElementsObject,
    pub cpp_heap_wrappable: CppHeapPointerMember,
}

rt::derives!(JSSpecialObject, base: JSCustomElementsObject);

impl JSSpecialObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

/// The set of tags that a JSExternalObject's value may carry. Any user-
/// facing v8::External pointer maps to a tag in [FIRST_EXTERNAL_TYPE_TAG,
/// LAST_EXTERNAL_TYPE_TAG]. Defined here so the ExternalPointerMember field
/// below can reference it at template-argument position.
pub const EXTERNAL_OBJECT_VALUE_TAG_RANGE: CppHeapPointerTagRange =
    CppHeapPointerTagRange { first: FIRST_EXTERNAL_TYPE_TAG, last: LAST_EXTERNAL_TYPE_TAG };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSExternalObject {
    pub base: JSObject,
    pub value: ExternalPointerMember,
}

rt::derives!(JSExternalObject, base: JSObject);

/// JSAccessorPropertyDescriptor is just a JSObject with a specific initial
/// map. This initial map adds in-object properties for "get", "set",
/// "enumerable" and "configurable" properties, as assigned by the
/// FromPropertyDescriptor function for regular accessor properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAccessorPropertyDescriptor {
    pub base: JSObject,
}

rt::derives!(JSAccessorPropertyDescriptor, base: JSObject);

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

rt::derives!(JSDataPropertyDescriptor, base: JSObject);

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

rt::derives!(JSIteratorResult, base: JSObject);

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

rt::derives!(JSGlobalProxy, base: JSSpecialObject);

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

rt::derives!(JSGlobalObject, base: JSSpecialObject);

impl JSGlobalObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapper {
    pub base: JSCustomElementsObject,
    pub value: TaggedMember<JSAny>,
}

rt::derives!(JSPrimitiveWrapper, base: JSCustomElementsObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDate {
    pub base: JSObject,
    pub value: UnalignedDoubleMember,
    pub year: TaggedMember<Number>,
    pub month: TaggedMember<Number>,
    pub day: TaggedMember<Number>,
    pub weekday: TaggedMember<Number>,
    pub hour: TaggedMember<Number>,
    pub min: TaggedMember<Number>,
    pub sec: TaggedMember<Number>,
    pub cache_stamp: TaggedMember<Number>,
}

rt::derives!(JSDate, base: JSObject);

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
    pub const FIRST_UNCACHED_FIELD: Self = Self::Millisecond;

    pub const FIRST_UTC_FIELD: Self = Self::YearUTC;
}

impl JSDate {
    pub unsafe fn get_field_plain(p0: *mut Isolate, p1: usize, p2: usize) -> usize {
        Self::get_field(Ptr::new(p0), p1, p2)
    }
}

impl JSDateFieldIndex {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::TimezoneOffset as u32 {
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
    pub stack_trace: TaggedMember<Union<StackTraceInfo, TheHole>>,
    pub shared_info: TaggedMember<Union<Smi, SharedFunctionInfo>>,
    /// Raw data fields below (treated as non-pointers by BodyDescriptor).
    pub bytecode_offset: TaggedMember<Smi>,
    pub start_position: TaggedMember<Smi>,
    pub end_position: TaggedMember<Smi>,
    pub error_level: TaggedMember<Smi>,
}

rt::derives!(JSMessageObject, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncFromSyncIterator {
    pub base: JSObject,
    pub sync_iterator: TaggedMember<JSReceiver>,
    pub next: TaggedMember<Object>,
}

rt::derives!(JSAsyncFromSyncIterator, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStringIterator {
    pub base: JSObject,
    pub string: TaggedMember<String>,
    pub index: TaggedMember<Smi>,
}

rt::derives!(JSStringIterator, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSValidIteratorWrapper {
    pub base: JSObject,
    pub underlying: JSValidIteratorWrapperIteratorRecord,
}

rt::derives!(JSValidIteratorWrapper, base: JSObject);

/// Match iterator::IteratorRecord as one struct-typed field. Keep it nested
/// because the CSA record already uses v8::internal::IteratorRecord.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSValidIteratorWrapperIteratorRecord {
    pub object: TaggedMember<JSReceiver>,
    pub next: TaggedMember<JSAny>,
}

/// JSPromiseWithResolversResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "promise", "resolve", and
/// "reject", in that order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromiseWithResolversResult {
    pub base: JSObject,
}

rt::derives!(JSPromiseWithResolversResult, base: JSObject);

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

rt::derives!(JSUint8ArraySetFromResult, base: JSObject);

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

rt::derives!(JSInternalPrototypeBase, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSObjectPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSRegExpPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromisePrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSPromisePrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSTypedArrayPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSSetPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSIteratorPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSArrayIteratorPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMapIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSMapIteratorPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSSetIteratorPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStringIteratorPrototype {
    pub base: JSInternalPrototypeBase,
}

rt::derives!(JSStringIteratorPrototype, base: JSInternalPrototypeBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSApiObject {
    pub base: JSAPIObjectWithEmbedderSlots,
}

rt::derives!(JSApiObject, base: JSAPIObjectWithEmbedderSlots);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLastDummyApiObject {
    pub base: JSApiObject,
}

rt::derives!(JSLastDummyApiObject, base: JSApiObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpecialApiObject {
    pub base: JSSpecialObject,
}

rt::derives!(JSSpecialApiObject, base: JSSpecialObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextExtensionObject {
    pub base: JSObject,
}

rt::derives!(JSContextExtensionObject, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSError {
    pub base: JSObject,
}

rt::derives!(JSError, base: JSObject);

impl JSObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn elements(&self) -> Tagged<FixedArrayBase> { self.elements.load() }

    #[inline]
    pub unsafe fn elements_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> Tagged<FixedArrayBase> {
        self.elements.relaxed_load::<Tagged<FixedArrayBase>>()
    }

    #[inline]
    pub unsafe fn set_elements(&self, value: Tagged<FixedArrayBase>, mode: WriteBarrierMode) {
        self.elements.relaxed_store(self.base.base.p(), value, mode);
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn get_property(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> MaybeHandle<Object> {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(receiver),
                name,
                DirectHandle::from_direct_handle_js_receiver(receiver),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if !it.is_found() {
            return MaybeHandle::from_handle(it.factory().undefined_value());
        }
        Object::get_property(it, false)
    }

    #[inline]
    pub unsafe fn get_element(isolate: Ptr<Isolate>, receiver: DirectHandle<Self>, index: u32) -> MaybeHandle<Object> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(receiver),
                index as usize,
                DirectHandle::from_direct_handle_js_receiver(receiver),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if !it.is_found() {
            return MaybeHandle::from_handle(it.factory().undefined_value());
        }
        Object::get_property(it, false)
    }

    #[inline]
    pub unsafe fn get_data_property_isolate(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        allow_allocation: AllowAllocation,
    ) -> Handle<Object> {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                name,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
            )
        );
        if !it.is_found() {
            return Handle::from_handle(it.factory().undefined_value());
        }
        Self::get_data_property(it, allow_allocation)
    }

    /// Get the first non-hidden prototype.
    #[inline]
    pub unsafe fn get_prototype(isolate: Ptr<Isolate>, receiver: DirectHandle<Self>) -> MaybeDirectHandle<JSPrototype> {
        // We don't expect access checks to be needed on JSProxy objects.
        // DCHECK(!is_access_check_needed(*receiver) || is_js_object(*receiver));
        rt::local!(
            iter = PrototypeIterator::construct(
                isolate,
                receiver,
                WhereToStart::StartAtReceiver,
                WhereToEnd::END_AT_NON_HIDDEN
            )
        );
        loop {
            if !iter.advance_following_proxies() {
                return MaybeDirectHandle::new();
            }
            if iter.is_at_end() {
                break;
            }
        }
        MaybeDirectHandle::from_direct_handle_2(PrototypeIterator::get_current_with_iterator::<
            JSPrototype,
            Handle<JSPrototype>,
        >(iter))
    }

    #[inline]
    pub unsafe fn get_property_str(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Self>,
        name: Ptr<i8>,
    ) -> MaybeHandle<Object> {
        let str_ = <DirectHandle<String>>::from_handle(
            isolate.factory().internalize_utf8_string(string_view::from_value(name)),
        );
        Self::get_property(isolate, receiver, DirectHandle::from_direct_handle(str_))
    }

    /// ES6 [[OwnPropertyKeys]] (modulo return type)
    #[inline]
    pub unsafe fn own_property_keys(
        isolate: Ptr<Isolate>,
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
    pub unsafe fn prototype_has_no_elements(isolate: Ptr<Isolate>, object: Tagged<Self>) -> bool {
        let mut prototype = cast::<HeapObject, JSPrototype, _, TaggedHeapObject>(object.map().prototype());
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let null = roots.null_value().base.base;
        let empty_fixed_array = <Tagged<FixedArrayBase>>::from_tagged_fixed_array(roots.empty_fixed_array());
        let empty_slow_element_dictionary =
            <Tagged<FixedArrayBase>>::from_tagged_number_dictionary(roots.empty_slow_element_dictionary());
        while prototype.base.ne(null.base) {
            let map = prototype.map();
            if is_custom_elements_receiver_map(map) {
                return false;
            }
            let elements = cast::<Self, HeapObject, _, Tagged<Self>>(prototype).elements();
            if elements.base.base.ne(empty_fixed_array.base.base)
                && elements.base.base.ne(empty_slow_element_dictionary.base.base)
            {
                return false;
            }
            prototype = cast::<HeapObject, JSPrototype, _, TaggedHeapObject>(map.prototype());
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
    pub unsafe fn raw_properties_or_hash(&self) -> TaggedUnionSwissNameDictionary { self.properties_or_hash.load_3() }

    #[inline]
    pub unsafe fn set_raw_properties_or_hash(&self, value: TaggedUnionSwissNameDictionary, mode: WriteBarrierMode) {
        self.properties_or_hash.store_heap_object_ptr_2(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn raw_properties_or_hash_with_tag(&self, tag: RelaxedLoadTag) -> TaggedUnionSwissNameDictionary {
        self.properties_or_hash.relaxed_load::<TaggedUnionSwissNameDictionary>()
    }

    #[inline]
    pub unsafe fn set_raw_properties_or_hash_relaxed_store_tag(
        &self,
        value: TaggedUnionSwissNameDictionary,
        p2: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.properties_or_hash.relaxed_store(self.p().cast(), value, mode);
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn get_transitioned_elements_kind_compressed_object_slot(
        isolate: Ptr<Isolate>,
        current_kind: ElementsKind,
        mut elements: CompressedObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        if matches!(current_kind, ElementsKind::HOLEY_ELEMENTS) {
            return current_kind;
        }
        let mut target_kind = current_kind;
        // DCHECK(mode != ALLOW_COPIED_DOUBLE_ELEMENTS);
        let mut is_holey = is_holey_elements_kind(current_kind);
        let the_hole = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        let end = elements.add(count);
        while elements.lt(end.base) {
            let current = elements.deref();
            if current.eq(the_hole.base) {
                is_holey = true;
                target_kind = get_holey_elements_kind(target_kind);
            } else if is_undefined_object(current) {
                if matches!(mode, EnsureElementsMode::ALLOW_CONVERTED_DOUBLE_ELEMENTS) {
                    if is_smi_elements_kind(target_kind) {
                        target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                    } else if matches!(target_kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                        target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                        // DCHECK(target_kind == PACKED_ELEMENTS || target_kind == HOLEY_ELEMENTS || target_kind ==
                        //     HOLEY_DOUBLE_ELEMENTS);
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
            elements.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
        target_kind
    }

    #[inline]
    pub unsafe fn get_transitioned_elements_kind_full_object_slot(
        isolate: Ptr<Isolate>,
        current_kind: ElementsKind,
        mut elements: FullObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        if matches!(current_kind, ElementsKind::HOLEY_ELEMENTS) {
            return current_kind;
        }
        let mut target_kind = current_kind;
        // DCHECK(mode != ALLOW_COPIED_DOUBLE_ELEMENTS);
        let mut is_holey = is_holey_elements_kind(current_kind);
        let the_hole = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        let end = elements.add(count);
        while elements.lt(end.base) {
            let current = elements.deref();
            if current.eq(the_hole.base) {
                is_holey = true;
                target_kind = get_holey_elements_kind(target_kind);
            } else if is_undefined_object(current) {
                if matches!(mode, EnsureElementsMode::ALLOW_CONVERTED_DOUBLE_ELEMENTS) {
                    if is_smi_elements_kind(target_kind) {
                        target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                    } else if matches!(target_kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                        target_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                        // DCHECK(target_kind == PACKED_ELEMENTS || target_kind == HOLEY_ELEMENTS || target_kind ==
                        //     HOLEY_DOUBLE_ELEMENTS);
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
            elements.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
        target_kind
    }
}

rt::forward!(JSObject as GetTransitionedElementsKind<CompressedObjectSlot>: get_transitioned_elements_kind(isolate: Ptr<Isolate>, current_kind: ElementsKind, elements: CompressedObjectSlot, count: u32, mode: EnsureElementsMode) -> ElementsKind = Self::get_transitioned_elements_kind_compressed_object_slot);
rt::forward!(JSObject as GetTransitionedElementsKind<FullObjectSlot>: get_transitioned_elements_kind(isolate: Ptr<Isolate>, current_kind: ElementsKind, elements: FullObjectSlot, count: u32, mode: EnsureElementsMode) -> ElementsKind = Self::get_transitioned_elements_kind_full_object_slot);

pub trait GetTransitionedElementsKind<TSlot>: Sized {
    unsafe fn get_transitioned_elements_kind(
        isolate: Ptr<Isolate>,
        current_kind: ElementsKind,
        elements: TSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind;
}

impl JSObject {
    /// Makes sure that this object can contain the specified elements.
    /// TSlot here is either ObjectSlot or FullObjectSlot.
    #[inline]
    pub unsafe fn ensure_can_contain_elements<TSlot: Copy>(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        objects: TSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) where
        Self: GetTransitionedElementsKind<TSlot>,
    {
        let current_kind = object.get_elements_kind();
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
        const N: i32,
        const M: i32,
        U: Copy,
        const K: i32,
    >(
        isolate: Ptr<Isolate>,
        roots: ReadOnlyRoots,
        dictionary: DirectHandle<Dictionary>,
        attributes: PropertyAttributes,
    ) where
        dictionary::Dictionary<Dictionary, T>: DetailsAt + ValueAt,
    {
        let range = dictionary.arrow().arrow().arrow().cast::<HashTableBase>().iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !dictionary
                    .arrow()
                    .arrow()
                    .arrow()
                    .cast::<HashTable<Dictionary, T>>()
                    .to_key_read_only_roots::<N, M, BaseShape<U>>(roots, i, k.p())
                {
                    break 'next;
                }
                if Object::filter_key(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details = <dictionary::Dictionary<Dictionary, T> as DetailsAt>::details_at(
                    &dictionary.arrow().arrow().arrow().cast::<dictionary::Dictionary<Dictionary, T>>(),
                    i,
                );
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes & READ_ONLY) as i32 != 0 && matches!(details.kind(), PropertyKind::Accessor) {
                    let v = <dictionary::Dictionary<Dictionary, T> as ValueAt>::value_at(
                        &dictionary.arrow().arrow().arrow().cast::<dictionary::Dictionary<Dictionary, T>>(),
                        i,
                    );
                    if is_accessor_pair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.copy_add_attributes(property_attributes_from_int(attrs));
                dictionary
                    .arrow()
                    .arrow()
                    .arrow()
                    .cast::<dictionary::Dictionary<Dictionary, T>>()
                    .details_at_put::<BaseDictionaryShape<U>, T, N, M, K>(i, details);
            }
            begin.inc();
        }
    }

    /// Helper for fast versions of preventExtensions, seal, and freeze.
    /// attrs is one of NONE, SEALED, or FROZEN (depending on the operation).
    pub unsafe fn prevent_extensions_with_transition<const ATTRS: u32>(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        // Sealing/freezing sloppy arguments or namespace objects should be handled
        // elsewhere.
        // DCHECK(!object->has_sloppy_arguments_elements());
        // DCHECK_IMPLIES(IsJSModuleNamespace(*object), attrs == NONE);
        if is_access_check_needed_heap_object(object.deref().base)
            && !isolate.may_access(DirectHandle::from_handle(isolate.native_context()), object)
        {
            if isolate.report_failed_access_check(object).is_empty() {
                // DCHECK((isolate)->has_exception());
                return nothing::<bool>();
            }
            unreachable!();
        }
        if ATTRS == NONE && !object.map().is_extensible() {
            return just(true);
        }
        let old_elements_kind = object.map().elements_kind();
        if is_frozen_elements_kind(old_elements_kind) {
            return just(true);
        }
        if ATTRS != FROZEN && is_sealed_elements_kind(old_elements_kind) {
            return just(true);
        }
        if is_js_global_proxy_heap_object(object.deref().base) {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(object),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NULL
                )
            );
            if iter.is_at_end() {
                return just(true);
            }
            // DCHECK(is_js_global_object(*PrototypeIterator::get_current(iter)));
            return Self::prevent_extensions_with_transition::<ATTRS>(
                isolate,
                PrototypeIterator::get_current_with_iterator::<Self, Handle_2<Self>>(iter),
                should_throw,
            );
        }
        if object.map().has_named_interceptor()
            || object.map().has_indexed_interceptor()
            || (object.has_typed_array_or_rab_gsab_typed_array_elements()
                && cast::<JSTypedArray, Self, _, Tagged<JSTypedArray>>(object.deref()).is_variable_length())
        {
            let mut message = MessageTemplate::None;
            match ATTRS {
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
            return_failure_2!(isolate, should_throw, new_type_error(message));
        }
        let transition_marker: DirectHandle<Symbol> = if ATTRS == NONE {
            <DirectHandle<Symbol>>::from_handle(isolate.factory().nonextensible_symbol())
        } else if ATTRS == SEALED {
            <DirectHandle<Symbol>>::from_handle(isolate.factory().sealed_symbol())
        } else {
            <DirectHandle<Symbol>>::from_handle(isolate.factory().frozen_symbol())
        };
        // Currently, there are only have sealed/frozen Object element kinds and
        // Map::migrate_to_map doesn't handle properties' attributes reconfiguring and
        // elements kind change in one go. If seal or freeze with Smi or Double
        // elements kind, we will transition to Object elements kind first to make
        // sure of valid element access.
        match object.map().elements_kind() {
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
        let mut new_element_dictionary = <DirectHandle<NumberDictionary>>::new();
        let mut old_map = <DirectHandle<Map>>::with_object(object.map(), isolate);
        old_map = Map::update(isolate, old_map);
        let mut transition_map = <DirectHandle<Map>>::new();
        let maybe_transition_map = MaybeDirectHandle::from_maybe_handle(TransitionsAccessor::search_special_isolate(
            isolate,
            old_map,
            transition_marker.deref(),
        ));
        if maybe_transition_map.to_handle(transition_map.p()) {
            // DCHECK(transition_map->has_dictionary_elements() ||
            //     transition_map->has_typed_array_or_rab_gsab_typed_array_elements() || transition_map->elements_kind() ==
            //     SLOW_STRING_WRAPPER_ELEMENTS || transition_map->has_any_nonextensible_elements());
            // DCHECK(!transition_map->is_extensible());
            if !transition_map.has_any_nonextensible_elements() {
                new_element_dictionary = create_element_dictionary(isolate, object);
            }
            Self::migrate_to_map(isolate, object, transition_map, 0);
        } else if TransitionsAccessor::can_have_more_transitions(isolate, old_map) {
            // Create a new descriptor array with the appropriate property attributes
            let new_map = <DirectHandle<Map>>::from_handle(Map::copy_for_prevent_extensions(
                isolate,
                old_map,
                ATTRS,
                transition_marker,
                c"CopyForPreventExtensions".p(),
                false,
            ));
            if !new_map.has_any_nonextensible_elements() {
                new_element_dictionary = create_element_dictionary(isolate, object);
            }
            Self::migrate_to_map(isolate, object, new_map, 0);
        } else {
            // DCHECK(old_map->is_dictionary_map() || !old_map->is_prototype_map());
            // Slow path: need to normalize properties for safety
            Self::normalize_properties(
                isolate,
                object,
                PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                0,
                c"SlowPreventExtensions".p(),
            );
            // Create a new map, since other objects with this map may be extensible.
            // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
            let new_map = <DirectHandle<Map>>::from_handle(Map::copy(
                isolate,
                direct_handle_tagged(object.map(), isolate),
                c"SlowCopyForPreventExtensions".p(),
                TransitionKindFlag::SPECIAL_TRANSITION,
            ));
            new_map.set_is_extensible(false);
            new_element_dictionary = create_element_dictionary(isolate, object);
            if !new_element_dictionary.is_null() {
                let new_kind: ElementsKind = if is_string_wrapper_elements_kind(old_map.elements_kind()) {
                    ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
                } else {
                    ElementsKind::DICTIONARY_ELEMENTS
                };
                new_map.set_elements_kind(new_kind);
            }
            Self::migrate_to_map(isolate, object, new_map, 0);
            if ATTRS != NONE {
                let roots = ReadOnlyRoots::from_isolate(isolate);
                if is_js_global_object_heap_object(object.deref().base) {
                    let dictionary = <DirectHandle<GlobalDictionary>>::with_object(
                        cast::<JSGlobalObject, Self, _, Tagged<JSGlobalObject>>(object.deref())
                            .global_dictionary(ACQUIRE_LOAD),
                        isolate,
                    );
                    Self::apply_attributes_to_dictionary_global_dictionary(isolate, roots, dictionary, ATTRS);
                } else {
                    let dictionary = <DirectHandle<NameDictionary>>::with_object(object.property_dictionary(), isolate);
                    Self::apply_attributes_to_dictionary::<
                        _,
                        NameDictionaryShape,
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        DirectHandle<Name>,
                        { NameDictionary::ENTRY_DETAILS_INDEX },
                    >(isolate, roots, dictionary, ATTRS);
                }
            }
        }
        if object.map().has_any_nonextensible_elements() {
            // DCHECK(new_element_dictionary.is_null());
            return just(true);
        }
        // prevent_extensions works without modifications to typed array elements if
        // the typed array is fixed length; see
        // https://tc39.es/ecma262/#sec-typedarray-preventextensions. Seal and freeze
        // work only if there are no actual elements, because TypedArray elements
        // cannot be reconfigured; see
        // https://tc39.es/ecma262/#sec-typedarray-defineownproperty.
        if object.has_typed_array_or_rab_gsab_typed_array_elements() {
            // DCHECK(new_element_dictionary.is_null());
            if ATTRS != NONE && cast::<JSTypedArray, Self, _, Tagged<JSTypedArray>>(object.deref()).get_length() > 0 {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error(if ATTRS == SEALED {
                                MessageTemplate::CannotSealArrayBufferView
                            } else {
                                MessageTemplate::CannotFreezeArrayBufferView
                            })
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            return just(true);
        }
        // DCHECK(object->map()->has_dictionary_elements() || object->map()->elements_kind() ==
        //     SLOW_STRING_WRAPPER_ELEMENTS);
        if !new_element_dictionary.is_null() {
            object.set_elements(
                Tagged::from_tagged(new_element_dictionary.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if object.elements().base.base.ne(ReadOnlyRoots::from_isolate(isolate)
            .empty_slow_element_dictionary()
            .base
            .base
            .base)
        {
            let dictionary = <DirectHandle<NumberDictionary>>::with_object(object.element_dictionary(), isolate);
            // Make sure we never go back to the fast case
            object.require_slow_elements(dictionary.deref());
            if ATTRS != NONE {
                Self::apply_attributes_to_dictionary::<
                    _,
                    NumberDictionaryShape,
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                    u32,
                    { NumberDictionary::ENTRY_DETAILS_INDEX },
                >(isolate, ReadOnlyRoots::from_isolate(isolate), dictionary, ATTRS);
            }
        }
        just(true)
    }

    /// These methods do not perform access checks!
    pub unsafe fn update_allocation_site<const UPDATE_OR_CHECK: i32>(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        to_kind: ElementsKind,
    ) -> bool {
        if !is_js_array_heap_object(object.deref().base) {
            return false;
        }
        let mut raw_site = <Tagged<AllocationSite>>::new();
        if !isolate.allocation_site_cache().lookup(cast::<JSArray, Self, _, _>(object.deref()), raw_site.p()) {
            return false;
        }
        let site = direct_handle_tagged::<AllocationSite, _, Handle_2<AllocationSite>>(raw_site, isolate);
        AllocationSite::digest_transition_feedback::<UPDATE_OR_CHECK>(isolate, site, to_kind)
    }

    #[inline]
    pub unsafe fn ensure_can_contain_elements_fixed_array_base(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        elements: DirectHandle<FixedArrayBase>,
        length: u32,
        mut mode: EnsureElementsMode,
    ) {
        let roots = get_read_only_roots();
        if elements.map().base.base.ne(roots.fixed_double_array_map().base.base.base) {
            // DCHECK(elements->map() == roots.fixed_array_map() || elements->map() == roots.fixed_cow_array_map());
            if matches!(mode, EnsureElementsMode::ALLOW_COPIED_DOUBLE_ELEMENTS) {
                mode = EnsureElementsMode::DONT_ALLOW_DOUBLE_ELEMENTS;
            }
            let objects =
                cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(elements).raw_field_of_first_element();
            Self::ensure_can_contain_elements(isolate, object, objects, length, mode);
            return;
        }
        rt::dcheck!(matches!(mode, EnsureElementsMode::ALLOW_COPIED_DOUBLE_ELEMENTS));
        if matches!(object.get_elements_kind(), ElementsKind::HOLEY_SMI_ELEMENTS) {
            Self::transition_elements_kind(isolate, object, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        } else if matches!(object.get_elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS) {
            let double_array = cast::<FixedDoubleArray, FixedArrayBase, _, DirectHandle<FixedDoubleArray>>(elements);
            for i in 0..length {
                if double_array.is_the_hole(i) {
                    Self::transition_elements_kind(isolate, object, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
                    return;
                }
            }
            Self::transition_elements_kind(isolate, object, ElementsKind::PACKED_DOUBLE_ELEMENTS);
        }
    }

    #[inline]
    pub unsafe fn set_map_and_elements(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        new_map: DirectHandle<Map>,
        value: DirectHandle<FixedArrayBase>,
    ) {
        Self::migrate_to_map(isolate, object, new_map, 0);
        // DCHECK((object->map()->has_fast_smi_or_object_elements() || (*value ==
        //     ReadOnlyRoots(isolate).empty_fixed_array()) || object->map()->has_fast_string_wrapper_elements()) ==
        //     (value->map() == ReadOnlyRoots(isolate).fixed_array_map() || value->map() ==
        //     ReadOnlyRoots(isolate).fixed_cow_array_map()));
        // DCHECK((*value == ReadOnlyRoots(isolate).empty_fixed_array()) || (object->map()->has_fast_double_elements()
        //     == IsFixedDoubleArray(*value)));
        object.set_elements(value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn initialize_elements(&self) {
        let elements = self.map().get_initial_elements();
        self.set_elements(elements, WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn get_indexed_interceptor(&self) -> Tagged<InterceptorInfo> { self.map().get_indexed_interceptor() }

    /// Retrieve interceptors.
    #[inline]
    pub unsafe fn get_named_interceptor(&self) -> Tagged<InterceptorInfo> { self.map().get_named_interceptor() }

    #[inline]
    pub unsafe fn get_header_size(map: Tagged<Map>) -> i32 {
        // Check for the most common kind of JavaScript object before
        // falling into the generic switch. This speeds up the internal
        // field operations considerably on average.
        let instance_type = map.instance_type();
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
    pub unsafe fn get_embedder_fields_start_offset(&self) -> i32 {
        Self::get_embedder_fields_start_offset_with_map(self.map())
    }

    #[inline]
    pub unsafe fn may_have_embedder_fields_with_map(map: Tagged<Map>) -> bool {
        let instance_type = map.instance_type();
        // TODO(v8) It'd be nice if all objects with embedder data slots inherited
        // from JSObjectJSAPIObjectWithEmbedderSlotsWithEmbedderSlots, but this is
        // currently not possible due to instance_type constraints.
        is_js_object_with_embedder_slots(instance_type)
            || is_jsapi_object_with_embedder_slots(instance_type)
            || is_js_special_object(instance_type)
    }

    #[inline]
    pub unsafe fn may_have_embedder_fields(&self) -> bool { Self::may_have_embedder_fields_with_map(self.map()) }

    #[inline]
    pub unsafe fn get_embedder_field_count_with_map(map: Tagged<Map>) -> i32 {
        // We inline some code from Map::instance_size and Map::get_in_object_properties
        // here, to avoid reading the map's instance size field twice.
        // See https://crbug.com/355120682.
        let instance_size_in_words = map.instance_size_in_words();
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
            instance_size_in_words.wrapping_sub(map.get_in_object_properties_start_in_words() as i32);
        (instance_size.wrapping_sub(Self::get_embedder_fields_start_offset_with_map(map)) >> TAGGED_SIZE_LOG2)
            .wrapping_sub(in_object_properties)
            / EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS
    }

    #[inline]
    pub unsafe fn get_embedder_field_count(&self) -> i32 { Self::get_embedder_field_count_with_map(self.map()) }

    #[inline]
    // DCHECK_LT(static_cast<unsigned>(index), static_cast<unsigned>(get_embedder_field_count()));
    pub unsafe fn get_embedder_field_offset(&self, index: i32) -> i32 {
        self.get_embedder_fields_start_offset().wrapping_add(EMBEDDER_DATA_SLOT_SIZE.wrapping_mul(index))
    }

    #[inline]
    pub unsafe fn get_embedder_field(&self, index: i32) -> TaggedObject {
        EmbedderDataSlot::with_object(Tagged::from_ptr(self.p()), index).load_tagged()
    }

    #[inline]
    pub unsafe fn set_embedder_field(&self, index: i32, value: TaggedObject) {
        EmbedderDataSlot::store_tagged_js_object(Tagged::from_ptr(self.p()), index, value);
    }

    #[inline]
    pub unsafe fn set_embedder_field_smi(&self, index: i32, value: TaggedSmi) {
        Ptr::to(&mut EmbedderDataSlot::with_object(Tagged::from_ptr(self.p()), index)).store_smi(value);
    }

    /// Returns true if this object is an Api object which can, if unmodified, be
    /// dropped during minor GC because the embedder can recreate it again later.
    #[inline]
    pub unsafe fn is_droppable_api_object(map: Tagged<Map>) -> bool {
        let instance_type = map.instance_type();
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
    pub unsafe fn raw_fast_property_at(&self, index: FieldIndex) -> TaggedUnion<JSAny, TaggedObject> {
        if index.is_inobject() {
            <TaggedField<JSAny>>::relaxed_load::<TaggedUnion<JSAny, TaggedObject>>(
                TaggedHeapObject::from_heap_object(self.base.base.p()),
                index.offset(),
            )
        } else {
            unchecked_cast::<TaggedUnion<JSAny, TaggedObject>>(self.property_array().get(index.outobject_array_index()))
        }
    }

    /// See comment in the body of the method to understand the conditions
    /// in which this method is meant to be used, and what guarantees it
    /// provides against invalid reads from another thread during object
    /// mutation.
    #[inline]
    pub unsafe fn raw_inobject_property_at(
        &self,
        original_map: Tagged<Map>,
        index: FieldIndex,
    ) -> optional_3<TaggedObject> {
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
        let maybe_tagged_object =
            <TaggedField<Object>>::acquire_load(TaggedHeapObject::from_heap_object(self.base.base.p()), index.offset());
        if original_map.base.base.ne(self.map_with_tag(ACQUIRE_LOAD).base.base) {
            return optional_3::new();
        }
        optional_3::from_value(maybe_tagged_object)
    }

    #[inline]
    pub unsafe fn raw_fast_inobject_property_at_put(
        &self,
        index: FieldIndex,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(index.is_inobject());
        let offset = index.offset();
        <TaggedField<Object>>::relaxed_store_i32(TaggedHeapObject::from_heap_object(self.base.base.p()), offset, value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.p(),
            self.raw_maybe_weak_field(offset),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn fast_property_at_put(&self, index: FieldIndex, value: TaggedObject, mode: WriteBarrierMode) {
        if index.is_inobject() {
            self.raw_fast_inobject_property_at_put(index, value, mode);
        } else {
            rt::dcheck!(matches!(mode, WriteBarrierMode::UPDATE_WRITE_BARRIER));
            self.property_array().set(index.outobject_array_index(), value);
        }
    }

    #[inline]
    pub unsafe fn write_to_field(&self, descriptor: InternalIndex, details: PropertyDetails, value: TaggedObject) {
        rt::dcheck!(matches!(details.location(), PropertyLocation::Field));
        rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
        let index = FieldIndex::for_details(self.map(), details);
        if details.representation().is_double() {
            let box_ = cast::<
                Union<HeapNumber, UninitializedHeapNumber>,
                JSAny,
                _,
                TaggedUnion<Union<HeapNumber, UninitializedHeapNumber>>,
            >(self.raw_fast_property_at(index));
            // DCHECK_NE(box, value);
            if is_uninitialized_hole_object(value) {
                // Leave the uninitialized heap number box intact.
                rt::dcheck!(is_uninitialized_heap_number_heap_object(box_.base));
                return;
            }
            // Manipulating the signaling NaN used for the hole and uninitialized
            // double field sentinel in C++, e.g. with base::bit_cast or
            // value()/set_value(), will change its value on ia32 (the x87 stack is used
            // to return values and stores to the stack silently clear the signalling
            // bit).
            let bits: usize = if HeapObject::is_smi_object(value) {
                bit_cast::<usize, _>(Ptr::to(&mut (Smi::to_int(value) as f64)))
            } else {
                cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(value).value_as_bits()
            };
            if is_uninitialized_heap_number_heap_object(box_.base) {
                cast::<
                    UninitializedHeapNumber,
                    Union<HeapNumber, UninitializedHeapNumber>,
                    _,
                    Tagged<UninitializedHeapNumber>,
                >(box_)
                .set_value_as_bits(bits);
                let isolate = Isolate::Current();
                box_.base.set_map_safe_transition_no_write_barrier(
                    isolate,
                    Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).heap_number_map()),
                );
            } else {
                cast::<HeapNumber, Union<HeapNumber, UninitializedHeapNumber>, _, Tagged<HeapNumber>>(box_)
                    .set_value_as_bits(bits);
            }
        } else {
            self.fast_property_at_put(index, value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    /// Access to in object properties.
    #[inline]
    pub unsafe fn get_in_object_property_offset(&self, index: i32) -> i32 {
        self.map().get_in_object_property_offset(index)
    }

    #[inline]
    // DCHECK_GE(offset, get_in_object_property_offset(0));
    // DCHECK_LT(offset, Size());
    pub unsafe fn in_object_property_at_offset(&self, offset: i32) -> TaggedObject {
        <TaggedField<Object>>::load_2(TaggedHeapObject::from_heap_object(self.base.base.p()), offset)
    }

    #[inline]
    pub unsafe fn in_object_property_put_at_index(
        &self,
        index: i32,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) -> TaggedObject {
        // Adjust for the number of properties stored in the object.
        self.in_object_property_put_at_offset(self.get_in_object_property_offset(index), value, mode)
    }

    #[inline]
    pub unsafe fn in_object_property_put_at_offset(
        &self,
        offset: i32,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) -> TaggedObject {
        rt::dcheck!(offset >= self.get_in_object_property_offset(0));
        rt::dcheck!(offset < HeapObject::size(self));
        <TaggedField<Object>>::store_i32(TaggedHeapObject::from_heap_object(self.base.base.p()), offset, value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.p(),
            self.raw_maybe_weak_field(offset),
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
        &self,
        map: Tagged<Map>,
        start_offset: i32,
        is_slack_tracking_in_progress: bool,
        new_js_object_type: NewJSObjectType,
    ) {
        let size = map.instance_size() as u32;
        let mut current_offset = start_offset as u32;
        let undefined_filler = crate::static_roots::UndefinedValue;
        let filler_map = crate::static_roots::OnePointerFillerMap;
        // Fills memory at current offset and moves forward the offset.
        let fill_memory_tagged_until = {
            let current_offset = current_offset.p();
            move |end_offset: u32, filler: u32| {
                rt::dcheck!(Self::HEADER_SIZE as u32 <= *current_offset);
                rt::dcheck!(*current_offset <= end_offset);
                rt::dcheck!(end_offset <= size);
                // TODO(442989225): This loop should ideally be just a memset_tagged().
                // Unfortunately, this currently results in performance regressions.
                while *current_offset < end_offset {
                    relaxed_store_i32(
                        Ptr::new(
                            self.ptr().wrapping_add(*current_offset as usize).wrapping_sub(HEAP_OBJECT_TAG as usize)
                                as *mut i32,
                        )
                        .raw(),
                        filler as i32,
                    );
                    *current_offset.m() = (*current_offset).wrapping_add(TAGGED_SIZE as u32);
                }
                rt::dcheck!(*current_offset <= size);
            }
        };
        rt::dcheck!(
            !matches!(new_js_object_type, NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper)
                || !Self::may_have_embedder_fields_with_map(map)
        );
        rt::dcheck!(
            !!Self::may_have_embedder_fields_with_map(map) || Self::get_embedder_field_count_with_map(map) == 0
        );
        if !matches!(new_js_object_type, NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper)
            && Self::may_have_embedder_fields_with_map(map)
        {
            let embedder_field_start = Self::get_embedder_fields_start_offset_with_map(map) as u32;
            // Fill start with references to the undefined value object.
            fill_memory_tagged_until(embedder_field_start, undefined_filler);
            // Initialize embedder data slots.
            rt::dcheck!(current_offset == embedder_field_start);
            let mut i: i32 = 0;
            while i < Self::get_embedder_field_count_with_map(map) {
                // TODO(v8): consider initializing embedded data slots with Smi::zero().
                Ptr::to(&mut EmbedderDataSlot::with_object(Tagged::from_ptr(self.p()), i))
                    .initialize(TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base));
                current_offset = current_offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE as u32);
                i += 1;
            }
        }
        rt::dcheck!(current_offset <= size);
        if is_slack_tracking_in_progress {
            let end_of_pre_allocated_offset =
                size.wrapping_sub(map.unused_property_fields().wrapping_mul(TAGGED_SIZE) as u32);
            // Fill pre allocated slots with references to the undefined value object.
            fill_memory_tagged_until(end_of_pre_allocated_offset, undefined_filler);
            // Fill the remainder with one word filler objects (ie just a map word)
            fill_memory_tagged_until(size, filler_map);
        } else {
            fill_memory_tagged_until(size, undefined_filler);
        }
    }

    #[inline]
    pub unsafe fn define_own_property_ignore_attributes_object_direct_handle(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
        handling: AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeDirectHandle<Object> {
        maybe_return_null!(Self::define_own_property_ignore_attributes_object(
            it,
            value,
            attributes,
            just(ShouldThrow::ThrowOnError),
            handling,
            semantics,
            StoreOrigin::Named,
            MaybeDirectHandle::new()
        ));
        MaybeDirectHandle::from_direct_handle_2(value)
    }

    #[inline]
    pub unsafe fn define_own_property_ignore_attributes_object_handle(
        it: Ptr<LookupIterator>,
        value: Handle<Object>,
        attributes: PropertyAttributes,
        handling: AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeHandle<Object> {
        if Self::define_own_property_ignore_attributes_object(
            it,
            DirectHandle::from_handle(value),
            attributes,
            just(ShouldThrow::ThrowOnError),
            handling,
            semantics,
            StoreOrigin::Named,
            MaybeDirectHandle::new(),
        )
        .is_empty()
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle_2(value)
    }

    #[inline]
    pub unsafe fn define_own_property_ignore_attributes_string(
        it: Ptr<LookupIterator>,
        value: DirectHandle<String>,
        attributes: PropertyAttributes,
        handling: AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeDirectHandle<Object> {
        maybe_return_null!(Self::define_own_property_ignore_attributes_object(
            it,
            DirectHandle::from_direct_handle(value),
            attributes,
            just(ShouldThrow::ThrowOnError),
            handling,
            semantics,
            StoreOrigin::Named,
            MaybeDirectHandle::new()
        ));
        MaybeDirectHandle::from_direct_handle_string(value)
    }
}

impl JSExternalObject {
    #[inline]
    pub unsafe fn value(&self, isolate: IsolateForSandbox, tag_range: CppHeapPointerTagRange) -> Ptr<rt::c_void> {
        // Accessors take a runtime tag / tag_range (callers pick it dynamically
        // based on v8::External tag values); ExternalPointerMember's template
        // member variants require compile-time tags, so route through the
        // field_address-based free functions instead.
        let result = read_external_pointer_field_with_tag_range(self.value.storage_address(), isolate, tag_range);
        Ptr::new(result as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn init_value(
        &self,
        isolate: IsolateForSandbox,
        tag: ExternalPointerTag,
        initial_value: Ptr<rt::c_void>,
    ) {
        init_external_pointer_field_external_pointer_tag(
            self.p().raw() as usize,
            self.value.storage_address(),
            isolate,
            tag,
            initial_value.raw() as usize,
        );
    }
}

impl JSStringIterator {
    #[inline]
    pub unsafe fn set_string(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.string.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_index(&self, value: i32) {
        self.index.store_smi(self.base.base.base.p(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

impl JSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn set_sync_iterator(&self, value: Tagged<JSReceiver>, mode: WriteBarrierMode) {
        self.sync_iterator.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_next(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.next.store_object(self.base.base.base.p(), value, mode);
    }
}

impl JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn value(&self) -> TaggedUnion<JSAny, TaggedObject> { self.value.load_3() }

    #[inline]
    pub unsafe fn set_value(&self, value: TaggedUnion<JSAny, TaggedObject>, mode: WriteBarrierMode) {
        self.value.store_heap_object_ptr_2(self.base.base.base.base.p(), value, mode);
    }
}

impl JSDate {
    #[inline]
    pub unsafe fn value(&self) -> f64 { self.value.value() }

    #[inline]
    pub unsafe fn set_value(&self, v: f64) { self.value.set_value(v); }

    #[inline]
    pub unsafe fn set_year(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.year.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn year(&self) -> TaggedUnion<Number, TaggedObject> { self.year.load_3() }

    #[inline]
    pub unsafe fn month(&self) -> TaggedUnion<Number, TaggedObject> { self.month.load_3() }

    #[inline]
    pub unsafe fn set_month(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.month.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn day(&self) -> TaggedUnion<Number, TaggedObject> { self.day.load_3() }

    #[inline]
    pub unsafe fn set_day(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.day.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_weekday(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.weekday.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn weekday(&self) -> TaggedUnion<Number, TaggedObject> { self.weekday.load_3() }

    #[inline]
    pub unsafe fn hour(&self) -> TaggedUnion<Number, TaggedObject> { self.hour.load_3() }

    #[inline]
    pub unsafe fn set_hour(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.hour.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn min(&self) -> TaggedUnion<Number, TaggedObject> { self.min.load_3() }

    #[inline]
    pub unsafe fn set_min(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.min.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn sec(&self) -> TaggedUnion<Number, TaggedObject> { self.sec.load_3() }

    #[inline]
    pub unsafe fn set_sec(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.sec.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn cache_stamp(&self) -> TaggedUnion<Number, TaggedObject> { self.cache_stamp.load_3() }

    #[inline]
    pub unsafe fn set_cache_stamp(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.cache_stamp.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }
}

impl JSMessageObject {
    #[inline]
    pub unsafe fn did_ensure_source_positions_available(&self) -> bool { self.shared_info().eq(Smi::zero().base) }

    /// Initializes the source positions in the object if possible. Does nothing if
    /// called more than once. If called when stack space is exhausted, then the
    /// source positions will be not be set and calling it again when there is more
    /// stack space will not have any effect.
    #[inline]
    pub unsafe fn ensure_source_positions_available(isolate: Ptr<Isolate>, message: DirectHandle<Self>) {
        // DCHECK(message->script()->has_line_ends());
        if !message.did_ensure_source_positions_available() {
            Self::initialize_source_positions(isolate, message);
        }
    }

    /// Gets the start and end positions for the message.
    /// ensure_source_positions_available must have been called before calling these.
    #[inline]
    pub unsafe fn get_start_position(&self) -> i32 {
        // TODO(cbruni): make this DCHECK stricter (>= 0).
        rt::dcheck!(-1 <= self.start_position());
        self.start_position()
    }

    #[inline]
    pub unsafe fn get_end_position(&self) -> i32 {
        // TODO(cbruni): make this DCHECK stricter (>= 0).
        rt::dcheck!(-1 <= self.end_position());
        self.end_position()
    }

    /// [type]: the type of error message.
    #[inline]
    pub unsafe fn type_(&self) -> MessageTemplate { message_template_from_int(self.raw_type()) }

    #[inline]
    pub unsafe fn set_type(&self, value: MessageTemplate) { self.set_raw_type(value as i32); }

    /// [shared]: optional SharedFunctionInfo that can be used to reconstruct the
    /// source position if not available when the message was generated.
    #[inline]
    pub unsafe fn shared_info(&self) -> TaggedObject { self.shared_info.load_3().base }

    #[inline]
    pub unsafe fn set_shared_info(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.shared_info.store_heap_object_ptr_2(self.base.base.base.p(), cast::<Union<Smi, SharedFunctionInfo>, Object, _, TaggedUnion<Union<Smi, SharedFunctionInfo>, TaggedObject>>(value), mode);
    }

    /// [bytecode_offset]: optional offset using along with |shared| to generation
    /// source positions.
    #[inline]
    pub unsafe fn bytecode_offset(&self) -> TaggedSmi { self.bytecode_offset.load_smi() }

    #[inline]
    pub unsafe fn set_bytecode_offset(&self, value: TaggedSmi) {
        self.bytecode_offset.store_smi(self.base.base.base.p(), value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// [start_position]: the start position in the script for the error message.
    #[inline]
    pub unsafe fn start_position(&self) -> i32 { self.start_position.load_smi().value() }

    #[inline]
    pub unsafe fn set_start_position(&self, value: i32) {
        self.start_position.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [end_position]: the end position in the script for the error message.
    #[inline]
    pub unsafe fn end_position(&self) -> i32 { self.end_position.load_smi().value() }

    #[inline]
    pub unsafe fn set_end_position(&self, value: i32) {
        self.end_position.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn error_level(&self) -> i32 { self.error_level.load_smi().value() }

    #[inline]
    pub unsafe fn set_error_level(&self, value: i32) {
        self.error_level.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn raw_type(&self) -> i32 { self.message_type.load_smi().value() }

    #[inline]
    pub unsafe fn set_raw_type(&self, value: i32) {
        self.message_type.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn argument(&self) -> TaggedObject { self.argument.load_object() }

    #[inline]
    pub unsafe fn set_argument(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.argument.store_object(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn script(&self) -> Tagged<Script> { self.script.load() }

    #[inline]
    pub unsafe fn set_script(&self, value: Tagged<Script>, mode: WriteBarrierMode) {
        self.script.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn stack_trace(&self) -> TaggedUnion<Union<StackTraceInfo, TheHole>> { self.stack_trace.load_2() }

    #[inline]
    pub unsafe fn set_stack_trace(&self, value: TaggedUnion<Union<StackTraceInfo, TheHole>>, mode: WriteBarrierMode) {
        self.stack_trace.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn get_elements_kind(&self) -> ElementsKind {
        let kind = self.map().elements_kind();
        kind
    }

    #[inline]
    pub unsafe fn get_elements_accessor(&self) -> Ptr<ElementsAccessor> {
        ElementsAccessor::for_kind(self.get_elements_kind())
    }

    /// Returns true if an object has elements of PACKED_ELEMENTS or
    /// HOLEY_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn has_object_elements(&self) -> bool { is_object_elements_kind(self.get_elements_kind()) }

    /// Returns true if an object has elements of PACKED_SMI_ELEMENTS or
    /// HOLEY_SMI_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn has_smi_elements(&self) -> bool { is_smi_elements_kind(self.get_elements_kind()) }

    /// Returns true if an object has elements of PACKED_SMI_ELEMENTS,
    /// HOLEY_SMI_ELEMENTS, PACKED_ELEMENTS, or HOLEY_ELEMENTS.
    #[inline]
    pub unsafe fn has_smi_or_object_elements(&self) -> bool { is_smi_or_object_elements_kind(self.get_elements_kind()) }

    /// Returns true if an object has elements of PACKED_DOUBLE_ELEMENTS or
    /// HOLEY_DOUBLE_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn has_double_elements(&self) -> bool { is_double_elements_kind(self.get_elements_kind()) }

    /// Returns true if an object has elements of HOLEY_SMI_ELEMENTS,
    /// HOLEY_DOUBLE_ELEMENTS, or HOLEY_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn has_holey_elements(&self) -> bool { is_holey_elements_kind(self.get_elements_kind()) }

    /// Returns true if an object has any of the "fast" elements kinds.
    #[inline]
    pub unsafe fn has_fast_elements(&self) -> bool { is_fast_elements_kind(self.get_elements_kind()) }

    #[inline]
    pub unsafe fn has_dictionary_elements(&self) -> bool { is_dictionary_elements_kind(self.get_elements_kind()) }

    /// Returns true if an object has elements of PACKED_ELEMENTS
    #[inline]
    pub unsafe fn has_packed_elements(&self) -> bool {
        matches!(self.get_elements_kind(), ElementsKind::PACKED_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_slow_arguments_elements(&self) -> bool {
        is_slow_arguments_elements_kind(self.get_elements_kind())
    }

    #[inline]
    pub unsafe fn has_sloppy_arguments_elements(&self) -> bool {
        is_sloppy_arguments_elements_kind(self.get_elements_kind())
    }

    #[inline]
    pub unsafe fn has_string_wrapper_elements(&self) -> bool {
        is_string_wrapper_elements_kind(self.get_elements_kind())
    }

    #[inline]
    pub unsafe fn has_fast_string_wrapper_elements(&self) -> bool {
        matches!(self.get_elements_kind(), ElementsKind::FAST_STRING_WRAPPER_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_slow_string_wrapper_elements(&self) -> bool {
        matches!(self.get_elements_kind(), ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS)
    }

    #[inline]
    // DCHECK(!elements().is_null());
    pub unsafe fn has_typed_array_or_rab_gsab_typed_array_elements(&self) -> bool {
        self.map().has_typed_array_or_rab_gsab_typed_array_elements()
    }

    #[inline]
    pub unsafe fn has_fixed_bigint64_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::BIGINT64_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_big_uint64_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::BIGUINT64_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_float16_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::FLOAT16_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_float32_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::FLOAT32_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_float64_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::FLOAT64_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_int16_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::INT16_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_int32_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::INT32_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_int8_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::INT8_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_uint16_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::UINT16_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_uint32_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::UINT32_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_uint8_clamped_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::UINT8_CLAMPED_ELEMENTS)
    }

    #[inline]
    pub unsafe fn has_fixed_uint8_elements(&self) -> bool {
        matches!(self.map().elements_kind(), ElementsKind::UINT8_ELEMENTS)
    }

    /// Lookup interceptors are used for handling properties controlled by host
    /// objects.
    #[inline]
    pub unsafe fn has_named_interceptor(&self) -> bool { self.map().has_named_interceptor() }

    #[inline]
    pub unsafe fn has_indexed_interceptor(&self) -> bool { self.map().has_indexed_interceptor() }
}

impl JSGlobalObject {
    #[inline]
    pub unsafe fn global_proxy(&self) -> Tagged<JSGlobalProxy> { self.global_proxy.load() }

    #[inline]
    pub unsafe fn set_global_proxy(&self, value: Tagged<JSGlobalProxy>, mode: WriteBarrierMode) {
        self.global_proxy.store(self.base.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn global_proxy_for_api(&self) -> Tagged<JSGlobalProxy> { self.global_proxy_for_api.load() }

    #[inline]
    pub unsafe fn set_global_proxy_for_api(&self, value: Tagged<JSGlobalProxy>, mode: WriteBarrierMode) {
        self.global_proxy_for_api.store(self.base.base.base.base.base.p(), value, mode);
    }

    #[inline]
    // DCHECK(!has_fast_properties());
    pub unsafe fn global_dictionary(&self, p1: AcquireLoadTag) -> Tagged<GlobalDictionary> {
        cast::<GlobalDictionary, Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>, _, _>(
            self.properties_or_hash.acquire_load::<TaggedUnionSwissNameDictionary>(),
        )
    }

    #[inline]
    pub unsafe fn set_global_dictionary(
        &self,
        value: Tagged<GlobalDictionary>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.properties_or_hash.release_store(
            self.base.base.base.base.base.p(),
            TaggedUnionSwissNameDictionary::from_tagged(cast::<
                FixedArrayBase,
                GlobalDictionary,
                _,
                Tagged<FixedArrayBase>,
            >(value)),
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_global_proxy(&self) -> TaggedHeapObject {
        cast::<HeapObject, JSGlobalProxy, _, _>(self.global_proxy.load())
    }
}

impl JSObject {
    /// Gets slow elements.
    #[inline]
    // DCHECK(has_dictionary_elements() || has_slow_string_wrapper_elements());
    pub unsafe fn element_dictionary(&self) -> Tagged<NumberDictionary> {
        cast::<NumberDictionary, FixedArrayBase, _, _>(self.elements())
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn initialize_properties(&self, isolate: Ptr<Isolate>) {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(roots.empty_fixed_array().base.base));
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(roots.empty_property_dictionary().base.base));
        // DCHECK(!HeapLayout::in_young_generation(roots.empty_ordered_property_dictionary()));
        if self.map().is_dictionary_map() {
            self.properties_or_hash.store_no_write_barrier(TaggedUnionSwissNameDictionary::from_tagged_read_only(
                roots.empty_property_dictionary(),
            ));
        } else {
            self.properties_or_hash.store_no_write_barrier(TaggedUnionSwissNameDictionary::from_tagged_read_only(
                roots.empty_fixed_array(),
            ));
        }
    }

    /// Returns true if there is no slow (ie, dictionary) backing store.
    #[inline]
    pub unsafe fn has_fast_properties(&self) -> bool {
        self.raw_properties_or_hash_with_tag(RELAXED_LOAD);
        // DCHECK(is_smi(properties_or_hash_obj) || ((is_global_dictionary(properties_or_hash_obj) ||
        //     is_property_dictionary(properties_or_hash_obj)) == map()->is_dictionary_map()));
        !self.map().is_dictionary_map()
    }

    /// Gets slow properties for non-global objects (if
    /// v8_enable_swiss_name_dictionary is not set).
    #[inline]
    pub unsafe fn property_dictionary(&self) -> Tagged<NameDictionary> {
        // DCHECK(!Is<JSGlobalObject>(this));
        rt::dcheck!(!self.has_fast_properties());
        rt::dcheck!(!false);
        let prop = self.raw_properties_or_hash();
        if HeapObject::is_smi(prop) {
            return Tagged::from_tagged_read_only(get_read_only_roots().empty_property_dictionary());
        }
        cast::<NameDictionary, Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>, _, _>(prop)
    }

    /// Returns the properties array backing store if it
    /// exists. Otherwise, returns an empty_property_array when there's a
    /// Smi (hash code) or an empty_fixed_array for a fast properties
    /// map.
    #[inline]
    pub unsafe fn property_array(&self) -> Tagged<PropertyArray> {
        rt::dcheck!(self.has_fast_properties());
        let prop = self.raw_properties_or_hash();
        if HeapObject::is_smi(prop) || prop.base.base.eq(get_read_only_roots().empty_fixed_array().base.base.base) {
            return Tagged::from_tagged_read_only(get_read_only_roots().empty_property_array());
        }
        cast::<PropertyArray, Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>, _, _>(prop)
    }
}

impl JSObject {
    /// Requires: has_fast_elements().
    #[inline]
    pub unsafe fn ensure_writable_fast_elements(isolate: Ptr<Isolate>, object: DirectHandle<Self>) {
        // DCHECK(object->has_smi_or_object_elements() || object->has_fast_string_wrapper_elements() ||
        //     object->HasAnyNonextensibleElements());
        let raw_elems = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(object.elements());
        if raw_elems.map().base.base.eq(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map().base.base.base) {
            Self::make_elements_writable(isolate, object);
        }
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn get_creation_context(&self) -> optional_3<Tagged<NativeContext>> {
        let meta_map = self.map().map();
        if !is_meta_map(meta_map) {
            return optional_3::from_value(Self::get_creation_context_slow(self.map()));
        }
        rt::dcheck!(is_meta_map(meta_map));
        let maybe_native_context = meta_map.native_context_or_null();
        if is_null_object(maybe_native_context) {
            return optional_3::new();
        }
        rt::dcheck!(is_native_context(maybe_native_context));
        optional_3::from_value(cast::<NativeContext, Object, _, Tagged<NativeContext>>(maybe_native_context))
    }

    #[inline]
    pub unsafe fn get_creation_context_with_isolate(&self, isolate: Ptr<Isolate>) -> MaybeDirectHandle<NativeContext> {
        let maybe_context = self.get_creation_context();
        if !maybe_context.base.base.base.base.base.has_value() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<NativeContext, _, Handle_2<NativeContext>>(
            *maybe_context.value_mut(),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn has_property_isolate(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        Self::has_property_or_element(isolate, object, {
            rt::local!(v = PropertyKey::construct_direct_handle(isolate, name));
            *v
        })
    }

    #[inline]
    pub unsafe fn has_element(isolate: Ptr<Isolate>, object: DirectHandle<Self>, index: u32) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                index as usize,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        Self::has_property(it)
    }

    #[inline]
    pub unsafe fn has_property_or_element(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        key: PropertyKey,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                key,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        Self::has_property(it)
    }

    #[inline]
    pub unsafe fn has_own_property(isolate: Ptr<Isolate>, object: DirectHandle<Self>, index: usize) -> Maybe<bool> {
        if is_js_object_heap_object(object.deref().base) {
            // Shortcut.
            rt::local!(
                it = LookupIterator::construct_with_index_and_lookup_start_object(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(object),
                    index,
                    DirectHandle::from_direct_handle_js_receiver(object),
                    LookupIteratorConfiguration::OWN
                )
            );
            return Self::has_property(it);
        }
        let attributes = Self::get_own_property_attributes_usize(isolate, object, index);
        maybe_return!(attributes, nothing::<bool>());
        just(attributes.from_just() != ABSENT)
    }

    #[inline]
    pub unsafe fn get_property_attributes_isolate(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<u32> {
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                *key,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        Self::get_property_attributes(it)
    }

    #[inline]
    pub unsafe fn get_own_property_attributes(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<u32> {
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                *key,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::get_property_attributes(it)
    }

    #[inline]
    pub unsafe fn get_own_property_attributes_usize(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        index: usize,
    ) -> Maybe<u32> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                index,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::get_property_attributes(it)
    }
}

impl JSGlobalObject {
    #[inline]
    pub unsafe fn native_context(&self) -> Tagged<NativeContext> {
        *(*Ptr::to(&mut self.get_creation_context())).deref_move_2()
    }

    #[inline]
    pub unsafe fn is_detached(&self) -> bool { self.global_proxy().is_detached_from(Tagged::from_ptr(self.p())) }
}

impl JSGlobalProxy {
    #[inline]
    pub unsafe fn is_detached_from(&self, global: Tagged<JSGlobalObject>) -> bool {
        self.map().prototype().base.base.ne(global.base.base)
    }

    #[inline]
    pub unsafe fn is_detached(&self) -> bool {
        // Currently we expect a non-detached global proxy to have a non-null
        // hidden prototype.
        let is_detached = is_null(self.map().prototype().base);
        // DCHECK_IMPLIES(is_detached, !get_creation_context().has_value());
        is_detached
    }

    #[inline]
    // DCHECK_GE(embedder_field_count, 0);
    pub unsafe fn size_with_embedder_fields(embedder_field_count: i32) -> i32 {
        Self::HEADER_SIZE.wrapping_add(embedder_field_count.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE))
    }
}

impl JSIteratorResult {
    #[inline]
    pub unsafe fn set_value(&self, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(set_condition);
        <TaggedField<Object, 12>>::store_object::<12>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::VALUE_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn value(&self) -> TaggedObject {
        let value = <TaggedField<Object, 12>>::load::<TaggedObject, 12>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        );
        // DCHECK(get_condition);
        value
    }

    #[inline]
    pub unsafe fn done(&self) -> TaggedObject {
        let value = <TaggedField<Object, 16>>::load::<TaggedObject, 16>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            0,
        );
        // DCHECK(get_condition);
        value
    }

    #[inline]
    pub unsafe fn set_done(&self, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(set_condition);
        <TaggedField<Object, 16>>::store_object::<16>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::DONE_OFFSET as i32),
            value,
            mode,
        );
    }
}

impl JSUint8ArraySetFromResult {
    #[inline]
    pub unsafe fn set_read(&self, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(set_condition);
        <TaggedField<Object, 12>>::store_object::<12>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::READ_OFFSET as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_written(&self, value: TaggedObject, mode: WriteBarrierMode) {
        // DCHECK(set_condition);
        <TaggedField<Object, 16>>::store_object::<16>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::WRITTEN_OFFSET as i32),
            value,
            mode,
        );
    }
}

/// If the fast-case backing storage takes up much more memory than a dictionary
/// backing storage would, the object should have slow elements.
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
    new_capacity: Ptr<u32>,
) -> bool {
    const { assert!(JSObject::MAX_UNCHECKED_OLD_FAST_ELEMENTS_LENGTH <= JSObject::MAX_UNCHECKED_FAST_ELEMENTS_LENGTH) };
    if index < capacity {
        *new_capacity.m() = capacity;
        return false;
    }
    if index.wrapping_sub(capacity) >= JSObject::MAX_GAP {
        return true;
    }
    *new_capacity.m() = JSObject::new_elements_capacity(index.wrapping_add(1));
    rt::dcheck!(index < *new_capacity);
    if *new_capacity <= JSObject::MAX_UNCHECKED_OLD_FAST_ELEMENTS_LENGTH as u32
        || (*new_capacity <= JSObject::MAX_UNCHECKED_FAST_ELEMENTS_LENGTH as u32
            && HeapLayout::in_young_generation_heap_object(object.base))
    {
        return false;
    }
    should_convert_to_slow_elements(object.get_fast_elements_usage(), *new_capacity)
}

impl JSReceiver {
    pub unsafe fn has_property(it: Ptr<LookupIterator>) -> Maybe<bool> {
        loop {
            'next: {
                match it.state() {
                    LookupIteratorState::TRANSITION | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::JSPROXY => {
                        return JSProxy::has_property(
                            it.isolate(),
                            it.get_holder::<JSProxy, Handle_2<JSProxy>>(),
                            it.get_name(),
                        );
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::INTERCEPTOR => {
                        let result = JSObject::get_property_attributes_with_interceptor(it);
                        if result.is_nothing() {
                            return nothing::<bool>();
                        }
                        if result.from_just() != ABSENT {
                            return just(true);
                        }
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if it.has_access() {
                            break 'next;
                        }
                        let result = JSObject::get_property_attributes_with_failed_access_check(it);
                        if result.is_nothing() {
                            return nothing::<bool>();
                        }
                        return just(result.from_just() != ABSENT);
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        // TypedArray out-of-bounds access.
                        return just(false);
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            let holder =
                                it.get_holder::<JSDeferredModuleNamespace, Handle_2<JSDeferredModuleNamespace>>();
                            JSDeferredModuleNamespace::evaluate_module_sync(it.isolate(), holder);
                            let isolate = it.isolate();
                            if isolate.has_exception() {
                                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                            }
                        }
                        JSModuleNamespace::maybe_count_missing_default_with_star_export(it);
                    }
                    LookupIteratorState::ACCESSOR | LookupIteratorState::DATA => return just(true),
                    LookupIteratorState::NOT_FOUND => return just(false),
                }
            }
            it.next();
        }
    }

    pub unsafe fn has_own_property_name(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        if is_js_module_namespace_heap_object(object.deref().base) {
            let mut desc = PropertyDescriptor::new();
            return Self::get_own_property_descriptor_isolate(
                isolate,
                object,
                DirectHandle::from_direct_handle_name(name),
                desc.p(),
            );
        }
        if is_js_object_heap_object(object.deref().base) {
            // Shortcut.
            rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(object),
                    *key,
                    LookupIteratorConfiguration::OWN
                )
            );
            return Self::has_property(it);
        }
        let attributes = Self::get_own_property_attributes(isolate, object, name);
        maybe_return!(attributes, nothing::<bool>());
        just(attributes.from_just() != ABSENT)
    }

    pub unsafe fn get_data_property(it: Ptr<LookupIterator>, allow_allocation: AllowAllocation) -> Handle<Object> {
        loop {
            'next: {
                let on = it.state();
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
                            if !it.isolate().context().base.is_null() && it.has_access() {
                                break 'next;
                            }
                        }
                        it.not_found();
                        return Handle::from_handle(it.isolate().factory().undefined_value());
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::ACCESSOR => {
                        let accessors = LookupIterator::get_accessors(it.raw());
                        // Special handling for AccessorInfo, which behaves like a data
                        // property. Skip it when interrupt-handler side effects are disallowed
                        // (during non-kAnyEffect interrupts, where optimized code assumes no
                        // heap writes): even HasNoSideEffect getters (JS-observable
                        // side-effect free) can mutate V8-internal object/map state — such as
                        // lazy function_prototype_getter, replace_on_access reconfiguring the
                        // holder, or error construction migrating slow Error prototypes when a
                        // getter throws (e.g. TDZ module_namespace_entry_getter).
                        if *allow_allocation.to_ref()
                            && AllowSideEffectsInInterruptHandler::is_allowed(it.isolate())
                            && is_accessor_info(accessors.deref_object())
                        {
                            let info = cast::<AccessorInfo, Object, _, DirectHandle<AccessorInfo>>(accessors);
                            if matches!(info.getter_side_effect_type(), SideEffectType::HasNoSideEffect) {
                                rt::object!(try_catch = TryCatch::construct(it.isolate().cast()));
                                try_catch.set_verbose(false);
                                try_catch.set_capture_message(false);
                                let mut result = Handle::<Object>::new();
                                if Object::get_property_with_accessor_with_info(it, info)
                                    .to_handle_3::<_, Handle<JSAny>>(result.p())
                                {
                                    return result;
                                }
                            }
                        }
                        it.not_found();
                        return Handle::from_handle(it.isolate().factory().undefined_value());
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return Handle::from_handle(it.isolate().factory().undefined_value());
                    }
                    LookupIteratorState::DATA => return LookupIterator::get_data_value(it.raw(), allow_allocation),
                    LookupIteratorState::NOT_FOUND => {
                        return Handle::from_handle(it.isolate().factory().undefined_value());
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        let ns = it.get_holder::<JSModuleNamespace, Handle_2<JSModuleNamespace>>();
                        if is_js_deferred_module_namespace_heap_object(ns.deref().base)
                            && JSDeferredModuleNamespace::triggers_evaluation(it)
                        {
                            it.not_found();
                            return Handle::from_handle(it.isolate().factory().undefined_value());
                        }
                    }
                }
            }
            it.next();
        }
    }

    /// Like get_data_property, but returns an empty handle (without throwing) if
    /// the lookup doesn't end at a data property, or if completing it would
    /// require calling an interceptor, a proxy trap or any getter other than a
    /// side-effect free AccessorInfo getter.
    pub unsafe fn try_get_data_property(it: Ptr<LookupIterator>) -> MaybeHandle<Object> {
        let isolate = it.isolate();
        let allow_side_effects = AllowSideEffectsInInterruptHandler::is_allowed(isolate);
        loop {
            'next: {
                match it.state() {
                    LookupIteratorState::TRANSITION | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if it.has_access() {
                            break 'next;
                        }
                        return MaybeHandle::new();
                    }
                    LookupIteratorState::INTERCEPTOR | LookupIteratorState::JSPROXY => return MaybeHandle::new(),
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
                        let accessors = LookupIterator::get_accessors(it.raw());
                        if !is_accessor_info(accessors.deref_object()) {
                            return MaybeHandle::new();
                        }
                        let info = cast::<AccessorInfo, Object, _, DirectHandle<AccessorInfo>>(accessors);
                        if !matches!(info.getter_side_effect_type(), SideEffectType::HasNoSideEffect) {
                            return MaybeHandle::new();
                        }
                        rt::object!(try_catch = TryCatch::construct(isolate.cast()));
                        try_catch.set_verbose(false);
                        try_catch.set_capture_message(false);
                        let mut result = Handle::<Object>::new();
                        if !Object::get_property_with_accessor_with_info(it, info)
                            .to_handle_3::<_, Handle<JSAny>>(result.p())
                        {
                            return MaybeHandle::new();
                        }
                        return MaybeHandle::from_handle_2(result);
                    }
                    LookupIteratorState::DATA => {
                        if !allow_side_effects {
                            let value = LookupIterator::get_data_value(it.raw(), AllowAllocation::new(true));
                            if is_shared_function_info(value.deref_object()) {
                                return MaybeHandle::new();
                            }
                            return MaybeHandle::from_handle_2(value);
                        }
                        // Unlike get_data_value(), this also instantiates lazy closures.
                        return Object::get_property(it, false);
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND | LookupIteratorState::NOT_FOUND => {
                        return MaybeHandle::new();
                    }
                }
            }
            it.next();
        }
    }

    pub unsafe fn has_in_prototype_chain(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        proto: DirectHandle<Object, Handle<Object>>,
    ) -> Maybe<bool> {
        rt::local!(
            iter =
                PrototypeIterator::construct(isolate, object, WhereToStart::StartAtReceiver, WhereToEnd::END_AT_NULL)
        );
        loop {
            if !iter.advance_following_proxies() {
                return nothing::<bool>();
            }
            if iter.is_at_end() {
                return just(false);
            }
            if PrototypeIterator::get_current_with_iterator::<JSPrototype, Handle<JSPrototype>>(iter)
                .is_identical_to_direct_handle(proto)
            {
                return just(true);
            }
        }
    }
}

pub unsafe fn check_is_extensible_with_private(
    it: Ptr<LookupIterator>,
    should_throw: Maybe<ShouldThrow>,
) -> Maybe<bool> {
    // DCHECK(it->GetName()->is_any_private_name());
    let receiver = it.get_store_target::<JSReceiver, Handle_2<JSReceiver>>();
    // DCHECK(!is_js_global_proxy(*receiver));
    let isolate = it.isolate();
    let disallowed_message: MessageTemplate = if it.get_name().is_private_brand() {
        MessageTemplate::DefineDisallowedPrivateMethod
    } else {
        MessageTemplate::DefineDisallowed
    };
    if is_js_proxy_heap_object(receiver.deref().base) {
        let proxy = cast::<JSProxy, JSReceiver, _, DirectHandle<JSProxy>>(receiver);
        if !proxy.is_revoked() {
            let handler = <DirectHandle<JSReceiver>>::with_object(
                cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.handler()),
                isolate,
            );
            let trap = DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                handler,
                DirectHandle::from_handle_internalized_string(isolate.factory().is_extensible_string()),
                AllowAllocation::new(false),
            ));
            if !is_null_or_undefined(trap.deref_object()) {
                isolate.count_usage(UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap);
            }
        }
        if V8_FLAGS.js_nonextensible_applies_to_private.to_value() {
            // PrivateFieldAdd / InitializeInstanceElements:
            // If ? IsExtensible(O) is false, throw a TypeError exception.
            let is_extensible = JSProxy::is_extensible(proxy);
            maybe_return!(is_extensible, nothing::<bool>());
            if !is_extensible.from_just() {
                return_failure!(
                    isolate,
                    get_should_throw(isolate, should_throw),
                    new_type_error_with_args_name_direct_handle(disallowed_message, it.get_name())
                );
            }
            // Calling JSProxy::is_extensible invokes user JavaScript (the
            // isExtensible trap), which can re-entrantly install private fields
            // or mutate the proxy. Restart the iterator to verify that the
            // private field was not added during the trap.
            it.restart();
        }
        rt::dcheck!(
            matches!(it.state(), LookupIteratorState::DATA) || matches!(it.state(), LookupIteratorState::NOT_FOUND)
        );
        return just(true);
    }
    let receiver_map = receiver.map();
    if receiver_map.is_extensible() {
        return just(true);
    }
    if matches!(it.state(), LookupIteratorState::NOT_FOUND) {
        isolate.count_usage(UseCounterFeature::ExtendingNonExtensibleWithPrivate);
    }
    if V8_FLAGS.js_nonextensible_applies_to_private.to_value() {
        return_failure!(
            isolate,
            get_should_throw(isolate, should_throw),
            new_type_error_with_args_name_direct_handle(disallowed_message, it.get_name())
        );
    }
    just(true)
}

impl JSReceiver {
    /// Check if private name property can be store on the object. It will return
    /// false with an error when it cannot but didn't throw, or a Nothing if
    /// it throws.
    pub unsafe fn check_private_name_store(it: Ptr<LookupIterator>, is_define: bool) -> Maybe<bool> {
        // DCHECK(it->GetName()->is_any_private_name());
        let isolate = it.isolate();
        let name_string = <DirectHandle<String>>::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                cast::<Symbol, Name, _, DirectHandle<Symbol>>(it.get_name()).description(),
            ),
            isolate,
        );
        loop {
            match it.state() {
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
                    if !it.has_access() {
                        if isolate
                            .report_failed_access_check(cast::<JSObject, JSAny, _, _>(it.get_receiver()))
                            .is_empty()
                        {
                            return nothing::<bool>();
                        }
                        unreachable!();
                    }
                }
                LookupIteratorState::WASM_OBJECT => {
                    return_failure!(
                        isolate,
                        ShouldThrow::ThrowOnError,
                        new_type_error(MessageTemplate::WasmObjectsAreOpaque)
                    );
                }
                LookupIteratorState::DATA | LookupIteratorState::NOT_FOUND => {
                    if is_define {
                        maybe_return!(
                            check_is_extensible_with_private(it, nothing::<ShouldThrow>()),
                            nothing::<bool>()
                        );
                        if matches!(it.state(), LookupIteratorState::DATA) {
                            let reinit_message: MessageTemplate = if it.get_name().is_private_brand() {
                                MessageTemplate::InvalidPrivateBrandReinitialization
                            } else {
                                MessageTemplate::InvalidPrivateFieldReinitialization
                            };
                            return_failure!(
                                isolate,
                                get_should_throw(isolate, nothing::<ShouldThrow>()),
                                new_type_error_with_args_name_direct_handle(reinit_message, it.get_name())
                            );
                        }
                        return just(true);
                    }
                    if matches!(it.state(), LookupIteratorState::DATA) {
                        return just(true);
                    }
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, nothing::<ShouldThrow>()),
                        new_type_error_with_args_string_direct_handle(
                            MessageTemplate::InvalidPrivateMemberWrite,
                            name_string
                        )
                    );
                }
            }
            it.next();
        }
    }
}

pub unsafe fn has_excluded_property(
    excluded_properties: Vector<DirectHandle<Object, Handle<Object>>>,
    search_element: DirectHandle<Object, Handle<Object>>,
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
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSReceiver>,
    source: DirectHandle<Object, Handle<Object>>,
    mode: PropertiesEnumerationMode,
    excluded_properties: Vector<DirectHandle<Object, Handle<Object>>>,
    use_set: bool,
) -> Maybe<bool> {
    // Non-empty strings are the only non-JSReceivers that need to be handled
    // explicitly by Object.assign.
    if !is_js_receiver(source.deref_object()) {
        return just(
            !is_string(source.deref_object())
                || cast::<String, Object, _, Tagged<String>>(source.deref_object()).length() == 0,
        );
    }
    // If the target is deprecated, the object will be updated on first store. If
    // the source for that store equals the target, this will invalidate the
    // cached representation of the source. Preventively upgrade the target.
    // Do this on each iteration since any property load could cause deprecation.
    if target.map().is_deprecated() {
        JSObject::migrate_instance(isolate, cast::<JSObject, JSReceiver, _, _>(target));
    }
    let map = <DirectHandle<Map>>::with_object(
        cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(source.deref_object()).map(),
        isolate,
    );
    if !is_js_object_map(map.deref()) {
        return just(false);
    }
    if !map.only_has_simple_properties() {
        return just(false);
    }
    let from = cast::<JSObject, Object, _, DirectHandle<JSObject>>(source);
    if from.elements().base.base.ne(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base.base) {
        return just(false);
    }
    // We should never try to copy properties from an object itself.
    check_implies!(
        !use_set,
        !target.is_identical_to_direct_handle(from),
        c"!use_set implies !target.is_identical_to(from)"
    );
    let mut stable = true;
    // Process symbols last and only do that if we found symbols.
    let mut has_symbol = false;
    let mut process_symbol_only = false;
    loop {
        let range = map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let _inner_scope = rt::scoped(HandleScope::new(isolate));
                // The descriptor array is not cached on purpose since it has to stay in
                // sync with map->instance_descriptors to avoid it from being pruned.
                let next_key = <DirectHandle<Name>>::with_object(map.instance_descriptors().get_key(i), isolate);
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
                let mut prop_value = DirectHandle::<Object, Handle<Object>>::new();
                // Directly decode from the descriptor array if |from| did not change
                // shape.
                if stable {
                    // DCHECK_EQ(from->map(), *map);
                    let details = map.instance_descriptors().get_details(i);
                    if !details.is_enumerable() {
                        break 'next;
                    }
                    if matches!(details.kind(), PropertyKind::Data) {
                        let _cmp = matches!(details.location(), PropertyLocation::Field);
                        rt::check!(_cmp, v8_fatal, c"details.location() == PropertyLocation::kField");
                        let representation = details.representation();
                        let index = FieldIndex::for_details(map.deref(), details);
                        prop_value = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(
                            JSObject::fast_property_at(isolate, from, representation, index),
                        );
                    } else {
                        rt::local!(
                            it = LookupIterator::construct(
                                isolate,
                                DirectHandle::from_direct_handle_js_object(from),
                                next_key,
                                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                            )
                        );
                        assign_return_on_exception_5!(prop_value.p(), Object::get_property(it, false));
                        stable = from.map().base.base.eq(map.deref().base.base);
                    }
                } else {
                    // If the map did change, do a slower lookup. We are still guaranteed
                    // that the object has a simple shape, and that the key is a name.
                    rt::local!(
                        it = LookupIterator::construct_with_lookup_start_object(
                            isolate,
                            DirectHandle::from_direct_handle_js_object(from),
                            next_key,
                            DirectHandle::from_direct_handle_js_object(from),
                            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                        )
                    );
                    if !it.is_found() {
                        break 'next;
                    }
                    rt::dcheck!(
                        matches!(it.state(), LookupIteratorState::DATA)
                            || matches!(it.state(), LookupIteratorState::ACCESSOR)
                    );
                    if !it.is_enumerable() {
                        break 'next;
                    }
                    assign_return_on_exception_5!(prop_value.p(), Object::get_property(it, false));
                }
                if use_set {
                    // The lookup will walk the prototype chain, so we have to be careful
                    // to treat any key correctly for any receiver/holder.
                    rt::local!(key = PropertyKey::construct_direct_handle(isolate, next_key));
                    rt::local!(
                        it = LookupIterator::construct_with_key(
                            isolate,
                            DirectHandle::from_direct_handle_js_receiver(target),
                            *key,
                            LookupIteratorConfiguration::DEFAULT
                        )
                    );
                    let result =
                        Object::set_property(it, prop_value, StoreOrigin::Named, just(ShouldThrow::ThrowOnError));
                    if result.is_nothing() {
                        return result;
                    }
                    if stable {
                        stable = from.map().base.base.eq(map.deref().base.base);
                    }
                } else {
                    // No element indexes should get here or the exclusion check may
                    // yield false negatives for type mismatch.
                    if !excluded_properties.empty()
                        && has_excluded_property(excluded_properties, DirectHandle::from_direct_handle_name(next_key))
                    {
                        break 'next;
                    }
                    // 4a ii 2. Perform ? CreateDataProperty(target, nextKey, propValue).
                    // This is an OWN lookup, so constructing a named-mode LookupIterator
                    // from {next_key} is safe.
                    check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, target, next_key, prop_value, just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, target, next_key, prop_value, Just(kThrowOnError)) .FromJust()");
                }
            }
            begin.inc();
        }
        if matches!(mode, PropertiesEnumerationMode::EnumerationOrder) {
            if process_symbol_only || !has_symbol {
                return just(true);
            }
            if has_symbol {
                process_symbol_only = true;
            }
        } else {
            rt::dcheck!(matches!(mode, PropertiesEnumerationMode::PropertyAdditionOrder));
            return just(true);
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
        isolate: Ptr<Isolate>,
        target: DirectHandle<Self>,
        source: DirectHandle<Object, Handle<Object>>,
        mode: PropertiesEnumerationMode,
        excluded_properties: Vector<DirectHandle<Object, Handle<Object>>>,
        use_set: bool,
    ) -> Maybe<bool> {
        let fast_assign = self::fast_assign(isolate, target, source, mode, excluded_properties, use_set);
        if fast_assign.is_nothing() {
            return nothing::<bool>();
        }
        if fast_assign.from_just() {
            return just(true);
        }
        let from = Object::to_object_object_direct_handle(isolate, source, Ptr::null()).to_handle_checked();
        // 3b. Let keys be ? from.[[OwnPropertyKeys]]().
        let mut keys = <DirectHandle<FixedArray>>::new();
        if !KeyAccumulator::get_keys_isolate(
            isolate,
            from,
            KeyCollectionMode::OwnOnly,
            ALL_PROPERTIES,
            GetKeysConversion::KeepNumbers,
            false,
            false,
        )
        .to_direct_handle_direct_handle_ptr(keys.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if !from.has_fast_properties() && target.has_fast_properties() {
            let target_instance_type = target.map().instance_type();
            // Exclude remote objects (they don't have local properties anyway).
            if is_js_object(target_instance_type)
                && !is_js_global_proxy(target_instance_type)
                && !(is_js_special_api_object(target_instance_type)
                    && !target.get_creation_context().base.base.base.base.base.has_value())
            {
                // Convert to slow properties if we're guaranteed to overflow the number
                // of descriptors.
                let source_length: i32 = if is_js_global_object_heap_object(from.deref().base) {
                    cast::<JSGlobalObject, Self, _, Tagged<JSGlobalObject>>(from.deref()).global_dictionary(ACQUIRE_LOAD).number_of_enumerable_properties::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionaryShape>()
                } else {
                    from.property_dictionary().number_of_enumerable_properties::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, BaseShape<DirectHandle<Name>>>()
                };
                if source_length > MAX_NUMBER_OF_DESCRIPTORS {
                    JSObject::normalize_properties(
                        isolate,
                        cast::<JSObject, Self, _, _>(target),
                        PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                        source_length,
                        c"Copying data properties".p(),
                    );
                }
            }
        }
        // 4. Repeat for each element nextKey of keys in List order,
        let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
        for i in 0..keys_len {
            let next_key = DirectHandle::<Object, Handle<Object>>::with_object_object(keys.get(i), isolate);
            if !excluded_properties.empty() && has_excluded_property(excluded_properties, next_key) {
                continue;
            }
            // 4a i. Let desc be ? from.[[GetOwnProperty]](nextKey).
            let mut desc = PropertyDescriptor::new();
            let found = Self::get_own_property_descriptor_isolate(isolate, from, next_key, desc.p());
            if found.is_nothing() {
                return nothing::<bool>();
            }
            // 4a ii. If desc is not undefined and desc.[[Enumerable]] is true, then
            if found.from_just() && desc.enumerable() {
                // 4a ii 1. Let propValue be ? Get(from, nextKey).
                let mut prop_value = DirectHandle::<Object, Handle<Object>>::new();
                if !Runtime::get_object_property(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(from),
                    next_key,
                    DirectHandle::new(),
                    Ptr::null(),
                )
                .to_direct_handle_ptr(prop_value.p())
                {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
                if use_set {
                    // 4c ii 2. Let status be ? Set(to, nextKey, propValue, true).
                    let mut status = DirectHandle::<Object, Handle<Object>>::new();
                    if !Runtime::set_object_property(
                        isolate,
                        DirectHandle::from_direct_handle_js_receiver(target),
                        next_key,
                        prop_value,
                        StoreOrigin::MaybeKeyed,
                        just(ShouldThrow::ThrowOnError),
                    )
                    .to_direct_handle_ptr(status.p())
                    {
                        rt::dcheck!(isolate.has_exception());
                        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                    }
                } else {
                    // 4a ii 2. Perform ! CreateDataProperty(target, nextKey, propValue).
                    rt::local!(PropertyKey, key = PropertyKey::construct_direct_handle_2::<Object>(isolate, next_key));
                    check!(Ptr::to(&mut Self::create_data_property_property_key(isolate, target, *key, prop_value, just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, target, key, prop_value, Just(kThrowOnError)) .FromJust()");
                }
            }
        }
        just(true)
    }

    pub unsafe fn class_name(&self) -> Tagged<String> {
        let roots = get_read_only_roots();
        if is_heap_object::<
            JSFunctionOrBoundFunctionOrWrappedFunction,
            CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction,
        >(self.p().cast())
        {
            return Tagged::from_tagged_internalized_string(roots.function_string());
        }
        if is_heap_object::<JSArgumentsObject, CastTraitsJSArgumentsObject>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.arguments_string());
        }
        if is_heap_object::<JSArray, CastTraitsJSArray>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.array_string());
        }
        if is_heap_object::<JSArrayBuffer, CastTraitsJSArrayBuffer>(self.p().cast()) {
            if *cast_ptr::<JSArrayBuffer, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                .is_shared()
                .to_ref()
            {
                return Tagged::from_tagged_internalized_string(roots.shared_array_buffer_string());
            }
            return Tagged::from_tagged_internalized_string(roots.array_buffer_string());
        }
        if is_heap_object::<JSArrayIterator, CastTraitsJSArrayIterator>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.array_iterator_string());
        }
        if is_heap_object::<JSDate, CastTraitsJSDate>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.date_string());
        }
        if is_js_error_heap_object_ptr(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.error_string());
        }
        if is_heap_object::<JSGeneratorObject, CastTraitsJSGeneratorObject>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.generator_string());
        }
        if is_heap_object::<JSMap, CastTraitsJSMap>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.map_string());
        }
        if is_heap_object::<JSMapIterator, CastTraitsJSMapIterator>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.map_iterator_string());
        }
        if is_heap_object::<JSProxy, CastTraitsJSProxy>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(if self.map().is_callable() {
                roots.function_string()
            } else {
                roots.object_string()
            });
        }
        if is_heap_object::<JSRegExp, CastTraitsJSRegExp>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.regexp_string());
        }
        if is_heap_object::<JSSet, CastTraitsJSSet>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.set_string());
        }
        if is_heap_object::<JSSetIterator, CastTraitsJSSetIterator>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.set_iterator_string());
        }
        if is_heap_object::<JSTypedArray, CastTraitsJSTypedArray>(self.p().cast()) {
            if matches!(self.map().elements_kind(), ElementsKind::UINT8_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.uint8_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::INT8_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.int8_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::UINT16_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.uint16_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::INT16_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.int16_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::UINT32_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.uint32_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::INT32_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.int32_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::BIGUINT64_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.big_uint64_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::BIGINT64_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.bigint64_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::UINT8_CLAMPED_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.uint8_clamped_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::FLOAT32_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.float32_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::FLOAT64_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.float64_array_string());
            }
            if matches!(self.map().elements_kind(), ElementsKind::FLOAT16_ELEMENTS) {
                return Tagged::from_tagged_internalized_string(roots.float16_array_string());
            }
        }
        if is_heap_object::<JSPrimitiveWrapper, CastTraitsJSPrimitiveWrapper>(self.p().cast()) {
            let value = cast_ptr::<JSPrimitiveWrapper, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                .value()
                .base;
            if is_boolean(value) {
                return Tagged::from_tagged_internalized_string(roots.boolean_string());
            }
            if is_string(value) {
                return Tagged::from_tagged_internalized_string(roots.string_string());
            }
            if is_number(value) {
                return Tagged::from_tagged_internalized_string(roots.number_string());
            }
            if is_bigint(value) {
                return Tagged::from_tagged_internalized_string(roots.bigint_string());
            }
            if is_symbol(value) {
                return Tagged::from_tagged_internalized_string(roots.symbol_string());
            }
            if is_script(value) {
                return Tagged::from_tagged_internalized_string(roots.script_string());
            }
            unreachable!();
        }
        if is_heap_object::<JSWeakMap, CastTraitsJSWeakMap>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.weak_map_string());
        }
        if is_heap_object::<JSWeakSet, CastTraitsJSWeakSet>(self.p().cast()) {
            return Tagged::from_tagged_internalized_string(roots.weak_set_string());
        }
        if is_shared(TaggedObject::from_heap_object(self.p().cast())) {
            if is_heap_object::<WasmObject, CastTraitsWasmObject>(self.p().cast()) {
                return Tagged::from_tagged_internalized_string(roots.object_string());
            }
            // Other shared values are primitives.
            unreachable!();
        }
        Tagged::from_tagged_internalized_string(roots.object_string())
    }
}

pub unsafe fn get_constructor_helper(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
) -> pair<MaybeDirectHandle<JSFunction>, DirectHandle<String>> {
    // If the object was instantiated simply with base == new.target, the
    // constructor on the map provides the most accurate name.
    // Don't provide the info for prototypes, since their constructors are
    // reclaimed and replaced by Object in optimize_as_prototype.
    if !is_js_proxy_heap_object(receiver.deref().base)
        && receiver.map().new_target_is_base()
        && !receiver.map().is_prototype_map()
    {
        let maybe_constructor =
            DirectHandle::<Object, Handle<Object>>::with_object_object(receiver.map().get_constructor(), isolate);
        if is_js_function(maybe_constructor.deref_object()) {
            let constructor = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(maybe_constructor);
            let name = JSFunction::get_debug_name(isolate, constructor, AllowAllocation::new(false));
            if name.length() != 0
                && !name.arrow().arrow().arrow().equals(Tagged::from_tagged_internalized_string(
                    ReadOnlyRoots::from_isolate(isolate).object_string(),
                ))
            {
                return pair::<MaybeDirectHandle<JSFunction>, DirectHandle<String>>::from_pair(make_pair::<
                    Handle_2<JSFunction>,
                    Ptr<DirectHandle<String>>,
                    _,
                    _,
                    _,
                    _,
                >(
                    indirect_handle_with_isolate(constructor, isolate),
                    name,
                ));
            }
        } else if is_function_template_info(maybe_constructor.deref_object()) {
            let function_template =
                cast::<FunctionTemplateInfo, Object, _, DirectHandle<FunctionTemplateInfo>>(maybe_constructor);
            if !is_undefined(function_template.class_name().base) {
                return pair::from_pair_3::<_, _, JSFunction>(make_pair::<
                    MaybeHandle<JSFunction>,
                    Handle_2<String>,
                    _,
                    _,
                    MaybeHandle<JSFunction>,
                    Handle_2<String>,
                >(
                    MaybeHandle::<JSFunction>::new(),
                    handle::<_, Handle_2<String>>(
                        cast::<String, Union<String, Undefined>, _, Tagged<String>>(function_template.class_name()),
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
        while !it.is_at_end() {
            {
                let current = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(it);
                rt::local!(
                    it_to_string_tag = LookupIterator::construct_with_lookup_start_object(
                        isolate,
                        DirectHandle::from_direct_handle_js_receiver(receiver),
                        DirectHandle::from_handle_symbol(isolate.factory().to_string_tag_symbol()),
                        DirectHandle::from_direct_handle_js_receiver(current),
                        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                    )
                );
                let maybe_to_string_tag = JSReceiver::get_data_property(it_to_string_tag, AllowAllocation::new(false));
                if is_string(maybe_to_string_tag.deref_object()) {
                    return pair::from_pair_3::<_, _, JSFunction>(make_pair::<
                        MaybeHandle<JSFunction>,
                        Handle_2<String>,
                        _,
                        _,
                        MaybeHandle<JSFunction>,
                        Handle_2<String>,
                    >(
                        MaybeHandle::<JSFunction>::new(),
                        cast::<String, Object, _, Handle_2<String>>(maybe_to_string_tag),
                    ));
                }
                // If current object is a hidden prototype then the most accurate name
                // is the class name of its constructor's template.
                if is_hidden_prototype {
                    let maybe_constructor = DirectHandle::<Object, Handle<Object>>::with_object_object(
                        current.map().get_constructor(),
                        isolate,
                    );
                    if is_function_template_info(maybe_constructor.deref_object()) {
                        let function_template =
                            cast::<FunctionTemplateInfo, Object, _, DirectHandle<FunctionTemplateInfo>>(
                                maybe_constructor,
                            );
                        if !is_undefined(function_template.class_name().base) {
                            return pair::from_pair_3::<_, _, JSFunction>(make_pair::<
                                MaybeHandle<JSFunction>,
                                Handle_2<String>,
                                _,
                                _,
                                MaybeHandle<JSFunction>,
                                Handle_2<String>,
                            >(
                                MaybeHandle::<JSFunction>::new(),
                                handle::<_, Handle_2<String>>(
                                    cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                        function_template.class_name(),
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
                if !receiver.is_identical_to_direct_handle(current) {
                    rt::local!(
                        it_constructor = LookupIterator::construct_with_lookup_start_object(
                            isolate,
                            DirectHandle::from_direct_handle_js_receiver(receiver),
                            DirectHandle::from_handle_internalized_string(isolate.factory().constructor_string()),
                            DirectHandle::from_direct_handle_js_receiver(current),
                            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                        )
                    );
                    let maybe_constructor = JSReceiver::get_data_property(it_constructor, AllowAllocation::new(false));
                    if is_js_function(maybe_constructor.deref_object()) {
                        let constructor = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(maybe_constructor);
                        let name = SharedFunctionInfo::debug_name(
                            isolate,
                            direct_handle_tagged(constructor.shared(), isolate),
                            AllowAllocation::new(false),
                        );
                        if name.length() != 0
                            && !name.arrow().arrow().equals(Tagged::from_tagged_internalized_string(
                                ReadOnlyRoots::from_isolate(isolate).object_string(),
                            ))
                        {
                            return pair::<MaybeDirectHandle<JSFunction>, DirectHandle<String>>::from_pair_string(
                                make_pair::<Ptr<Handle_2<JSFunction>>, Ptr<Handle_2<String>>, _, _, _, _>(
                                    constructor,
                                    name,
                                ),
                            );
                        }
                    }
                }
                is_hidden_prototype = is_js_global_proxy_heap_object(current.deref().base);
            }
            it.advance_ignoring_proxies();
        }
    }
    pair::from_pair_3::<_, _, JSFunction>(make_pair::<
        MaybeHandle<JSFunction>,
        Handle_2<String>,
        _,
        _,
        MaybeHandle<JSFunction>,
        Handle_2<String>,
    >(
        MaybeHandle::<JSFunction>::new(),
        handle::<_, Handle_2<String>>(receiver.class_name(), isolate),
    ))
}

impl JSReceiver {
    /// Returns the constructor (the function that was used to instantiate the
    /// object).
    pub unsafe fn get_constructor(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSFunction> {
        get_constructor_helper(isolate, receiver).first
    }

    /// Returns the constructor name (the (possibly inferred) name of the function
    /// that was used to instantiate the object), if any. If a FunctionTemplate is
    /// used to instantiate the object, the class_name of the FunctionTemplate is
    /// returned instead.
    pub unsafe fn get_constructor_name(isolate: Ptr<Isolate>, receiver: DirectHandle<Self>) -> DirectHandle<String> {
        get_constructor_helper(isolate, receiver).second
    }

    pub unsafe fn get_creation_context_slow(map: Tagged<Map>) -> Tagged<NativeContext> {
        // Currently only WasmCustomMaps use this slow path.

        rt::dcheck!(is_wasm_custom_map_heap_object(map.base));
        cast::<WasmCustomMap, Map, _, Tagged<WasmCustomMap>>(map).native_context_for_wrapper()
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
                // DCHECK(current->map()->is_constructor());
                let instance_type = current.map().instance_type();
                if is_js_proxy(instance_type) {
                    let proxy = cast::<JSProxy, Self, _, Tagged<JSProxy>>(current);
                    if proxy.is_revoked() {
                        throw_new_error!(
                            isolate,
                            new_type_error_with_args_string_handle(
                                MessageTemplate::ProxyRevoked,
                                isolate
                                    .factory()
                                    .new_string_from_ascii_checked(c"GetFunctionRealm".p(), AllocationType::Young)
                            )
                        );
                    }
                    current = cast::<Self, JSPrototype, _, Tagged<Self>>(proxy.target());
                    break 'next;
                }
                if instance_type::is_js_function(instance_type) {
                    let function = cast::<JSFunction, Self, _, Tagged<JSFunction>>(current);
                    return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                        NativeContext,
                        _,
                        Handle_2<NativeContext>,
                    >(
                        function.native_context(), isolate
                    ));
                }
                if is_js_bound_function(instance_type) {
                    let function = cast::<JSBoundFunction, Self, _, Tagged<JSBoundFunction>>(current);
                    current.assign::<JSCallable, _>(function.bound_target_function());
                    break 'next;
                }
                if is_js_wrapped_function(instance_type) {
                    let function = cast::<JSWrappedFunction, Self, _, Tagged<JSWrappedFunction>>(current);
                    current.assign::<JSCallable, _>(function.wrapped_target_function());
                    break 'next;
                }
                let object = cast::<JSObject, Self, _, Tagged<JSObject>>(current);
                rt::dcheck!(!is_js_function_heap_object(object.base));
                return object.get_creation_context_with_isolate(isolate);
            }
        }
    }

    pub unsafe fn get_context_for_microtask(mut receiver: DirectHandle<Self>) -> MaybeHandle<NativeContext> {
        let isolate = Isolate::Current();
        while is_js_bound_function_heap_object(receiver.deref().base) || is_js_proxy_heap_object(receiver.deref().base)
        {
            if is_js_bound_function_heap_object(receiver.deref().base) {
                receiver = <DirectHandle<Self>>::from_direct_handle_js_callable(direct_handle_tagged(
                    cast::<JSBoundFunction, Self, _, DirectHandle<JSBoundFunction>>(receiver).bound_target_function(),
                    isolate,
                ));
            } else if is_js_proxy_heap_object(receiver.deref().base) {
                let target = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    TaggedObject::from_tagged_impl(
                        cast::<JSProxy, Self, _, DirectHandle<JSProxy>>(receiver).target().base.base,
                    ),
                    isolate,
                );
                if !is_js_receiver(target.deref_object()) {
                    return MaybeHandle::new();
                }
                receiver = cast::<Self, Object, _, DirectHandle<Self>>(target);
            } else {
                // DCHECK(is_js_generator_object(*receiver));
                return MaybeHandle::from_handle(handle::<_, Handle_2<NativeContext>>(
                    cast::<JSGeneratorObject, Self, _, DirectHandle<JSGeneratorObject>>(receiver)
                        .context()
                        .native_context(),
                    isolate,
                ));
            }
        }
        if !is_js_function_heap_object(receiver.deref().base) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(handle::<_, Handle_2<NativeContext>>(
            cast::<JSFunction, Self, _, DirectHandle<JSFunction>>(receiver).native_context(),
            isolate,
        ))
    }

    pub unsafe fn get_property_attributes(it: Ptr<LookupIterator>) -> Maybe<u32> {
        loop {
            'next: {
                match it.state() {
                    LookupIteratorState::TRANSITION | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::JSPROXY => return JSProxy::get_property_attributes(it),
                    LookupIteratorState::WASM_OBJECT => return just(ABSENT),
                    LookupIteratorState::INTERCEPTOR => {
                        let result = JSObject::get_property_attributes_with_interceptor(it);
                        if result.is_nothing() {
                            return result;
                        }
                        if result.from_just() != ABSENT {
                            return result;
                        }
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if it.has_access() {
                            break 'next;
                        }
                        return JSObject::get_property_attributes_with_failed_access_check(it);
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => return just(ABSENT),
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            let holder =
                                it.get_holder::<JSDeferredModuleNamespace, Handle_2<JSDeferredModuleNamespace>>();
                            JSDeferredModuleNamespace::evaluate_module_sync(it.isolate(), holder);
                            let isolate = it.isolate();
                            if isolate.has_exception() {
                                return Maybe::<u32>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
                            }
                        }
                    }
                    LookupIteratorState::ACCESSOR => {
                        if is_js_module_namespace(it.get_holder::<Object, Handle<Object>>().deref_object()) {
                            return JSModuleNamespace::get_property_attributes(it);
                        } else {
                            return just(it.property_attributes());
                        }
                    }
                    LookupIteratorState::DATA => return just(it.property_attributes()),
                    LookupIteratorState::NOT_FOUND => return just(ABSENT),
                }
            }
            it.next();
        }
    }
}

pub unsafe fn set_hash_and_update_properties(
    properties: TaggedUnion<Union3<SwissNameDictionary, FixedArrayBase, PropertyArray>>,
    hash: i32,
) -> TaggedUnionSwissNameDictionary {
    rt::dcheck!(PropertyArray::NO_HASH_SENTINEL != hash);
    // DCHECK(PropertyArray::HashField::is_valid(hash));
    let roots = get_read_only_roots();
    if properties.base.base.eq(roots.empty_fixed_array().base.base.base)
        || properties.base.base.eq(roots.empty_property_array().base.base.base)
        || properties.base.base.eq(roots.empty_property_dictionary().base.base.base)
        || properties.base.base.eq(roots.empty_swiss_property_dictionary().base.base.base)
    {
        return TaggedUnionSwissNameDictionary::from_tagged_smi(Smi::from_int(hash));
    }
    if is_property_array_heap_object(properties.base) {
        cast::<PropertyArray, Union3<SwissNameDictionary, FixedArrayBase, PropertyArray>, _, Tagged<PropertyArray>>(
            properties,
        )
        .set_hash(hash);
        // DCHECK_LT(0, Cast<PropertyArray>(properties)->length().value());
        return TaggedUnionSwissNameDictionary::from_tagged_union(properties);
    }
    if is_global_dictionary(properties.base) {
        cast::<GlobalDictionary, Union3<SwissNameDictionary, FixedArrayBase, PropertyArray>, _, Tagged<GlobalDictionary>>(properties).set_hash::<{ BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::OBJECT_HASH_INDEX }>(hash);
        return TaggedUnionSwissNameDictionary::from_tagged_union(properties);
    }
    rt::dcheck!(is_property_dictionary_heap_object(properties.base));
    cast::<NameDictionary, Union3<SwissNameDictionary, FixedArrayBase, PropertyArray>, _, Tagged<NameDictionary>>(
        properties,
    )
    .set_hash::<{ BaseNameDictionary::<NameDictionary, NameDictionaryShape>::OBJECT_HASH_INDEX }>(hash);
    TaggedUnionSwissNameDictionary::from_tagged_union(properties)
}

pub unsafe fn get_identity_hash_helper(object: Tagged<JSReceiver>) -> i32 {
    let properties = object.raw_properties_or_hash();
    if is_smi_object(properties.base) {
        return Smi::to_int(properties.base);
    }
    let mut properties_object =
        cast::<HeapObject, Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>, _, TaggedHeapObject>(
            properties,
        );
    let properties_object_map = properties_object.map_word(RELAXED_LOAD);
    if properties_object_map.is_forwarding_address() {
        properties_object = properties_object_map.to_forwarding_address(properties_object);
        rt::dcheck!(!properties_object.arrow().map_word(RELAXED_LOAD).is_forwarding_address());
    }
    if is_property_array_heap_object(properties_object) {
        return cast::<PropertyArray, HeapObject, _, Tagged<PropertyArray>>(properties_object).hash();
    }
    if is_property_dictionary_heap_object(properties_object) {
        return cast::<NameDictionary, HeapObject, _, Tagged<NameDictionary>>(properties_object)
            .hash::<{ BaseNameDictionary::<NameDictionary, NameDictionaryShape>::OBJECT_HASH_INDEX }>();
    }
    if is_global_dictionary(properties_object) {
        return cast::<GlobalDictionary, HeapObject, _, Tagged<GlobalDictionary>>(properties_object)
            .hash::<{ BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::OBJECT_HASH_INDEX }>();
    }
    PropertyArray::NO_HASH_SENTINEL
}

impl JSReceiver {
    pub unsafe fn set_identity_hash(&self, hash: i32) {
        rt::dcheck!(PropertyArray::NO_HASH_SENTINEL != hash);
        // DCHECK(PropertyArray::HashField::is_valid(hash));
        let existing_properties = cast::<
            Union3<SwissNameDictionary, FixedArrayBase, PropertyArray>,
            Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>,
            _,
            TaggedUnion<Union3<SwissNameDictionary, FixedArrayBase, PropertyArray>>,
        >(self.raw_properties_or_hash());
        let new_properties = set_hash_and_update_properties(existing_properties, hash);
        self.set_raw_properties_or_hash_relaxed_store_tag(
            new_properties,
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Sets the properties backing store and makes sure any existing hash is moved
    /// to the new properties store. To clear out the properties store, pass in the
    /// empty_fixed_array(), the hash will be maintained in this case as well.
    pub unsafe fn set_properties(
        &self,
        properties: TaggedUnion<Union3<SwissNameDictionary, FixedArrayBase, PropertyArray>>,
    ) {
        // DCHECK_IMPLIES(is_property_array(properties) && Cast<PropertyArray>(properties)->length().value() == 0,
        //     properties == get_read_only_roots().empty_property_array());
        let hash = get_identity_hash_helper(Tagged::from_ptr(self.p()));
        let mut new_properties = TaggedUnionSwissNameDictionary::from_tagged_union(properties);
        // TODO(cbruni): Make get_identity_hash_helper return a bool so that we
        // don't have to manually compare against NO_HASH_SENTINEL.
        if hash != PropertyArray::NO_HASH_SENTINEL {
            new_properties = set_hash_and_update_properties(properties, hash);
        }
        self.set_raw_properties_or_hash_relaxed_store_tag(
            new_properties,
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn get_identity_hash(&self) -> TaggedObject {
        let hash = get_identity_hash_helper(Tagged::from_ptr(self.p()));
        if hash == PropertyArray::NO_HASH_SENTINEL {
            return TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base);
        }
        TaggedObject::from_tagged_impl(Smi::from_int(hash).base)
    }

    /// Retrieves a permanent object identity hash code. May create and store a
    /// hash code if needed and none exists.
    pub unsafe fn create_identity_hash(isolate: Ptr<Isolate>, key: Tagged<Self>) -> TaggedSmi {
        let hash = isolate.generate_identity_hash(<BitField<i32, 10, 20>>::MAX);
        rt::dcheck!(PropertyArray::NO_HASH_SENTINEL != hash);
        key.set_identity_hash(hash);
        Smi::from_int(hash)
    }

    pub unsafe fn get_or_create_identity_hash(&self, isolate: Ptr<Isolate>) -> TaggedSmi {
        let hash = get_identity_hash_helper(Tagged::from_ptr(self.p()));
        if hash != PropertyArray::NO_HASH_SENTINEL {
            return Smi::from_int(hash);
        }
        Self::create_identity_hash(isolate, Tagged::from_ptr(self.p()))
    }

    /// Deletes an existing named property in a normalized object.
    pub unsafe fn delete_normalized_property(object: DirectHandle<Self>, entry: InternalIndex) {
        // DCHECK(!object->has_fast_properties());
        let isolate = Isolate::Current();
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        rt::dcheck!(entry.is_found());
        if is_js_global_object_heap_object(object.deref().base) {
            // If we have a global object, invalidate the cell and remove it from the
            // global object's dictionary.
            let mut dictionary = <DirectHandle<GlobalDictionary>>::with_object(
                cast::<JSGlobalObject, Self, _, Tagged<JSGlobalObject>>(object.deref()).global_dictionary(ACQUIRE_LOAD),
                isolate,
            );
            let cell = <DirectHandle<PropertyCell>>::with_object(dictionary.cell_at(entry), isolate);
            let original_details = cell.property_details();
            let original_value = DirectHandle::<Object, Handle<Object>>::with_object_object(cell.value(), isolate);
            let new_dictionary = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::delete_entry_global_dictionary_shape_direct_handle(isolate, dictionary, entry);
            cast::<JSGlobalObject, Self, _, Tagged<JSGlobalObject>>(object.deref()).set_global_dictionary(
                new_dictionary.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            cell.clear_and_invalidate(isolate);
            PropertyCell::invalidate_cached_property_if_needed(
                isolate,
                new_dictionary,
                original_details,
                original_value,
            );
        } else {
            let mut dictionary = <DirectHandle<NameDictionary>>::with_object(object.property_dictionary(), isolate);
            dictionary = Dictionary::<NameDictionary, NameDictionaryShape>::delete_entry::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >(isolate, dictionary, entry);
            object.set_properties(TaggedUnion::from_tagged(dictionary.deref()));
        }
        if object.map().is_prototype_map() {
            // Invalidate prototype validity cell as this may invalidate transitioning
            // store IC handlers.
            JSObject::invalidate_prototype_chains(object.map());
        }
    }

    pub unsafe fn delete_property(it: Ptr<LookupIterator>, language_mode: LanguageMode) -> Maybe<bool> {
        it.update_protector(MaybeDirectHandle::new(), MaybeDirectHandle::new());
        let isolate = it.isolate();
        if matches!(it.state(), LookupIteratorState::JSPROXY) {
            return JSProxy::delete_property_or_element(
                it.get_holder::<JSProxy, Handle_2<JSProxy>>(),
                it.get_name(),
                language_mode,
            );
        }
        if heap_object::is_js_proxy(it.get_receiver().deref().base) {
            if !matches!(it.state(), LookupIteratorState::NOT_FOUND) {
                rt::dcheck!(matches!(it.state(), LookupIteratorState::DATA));
                // DCHECK(it->name()->is_any_private());
                it.delete();
            }
            return just(true);
        }
        loop {
            'next: {
                match it.state() {
                    LookupIteratorState::JSPROXY
                    | LookupIteratorState::TRANSITION
                    | LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        unreachable!();
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        return_failure!(
                            isolate,
                            ShouldThrow::ThrowOnError,
                            new_type_error(MessageTemplate::WasmObjectsAreOpaque)
                        );
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if it.has_access() {
                            break 'next;
                        }
                        if isolate
                            .report_failed_access_check(it.get_holder::<JSObject, Handle_2<JSObject>>())
                            .is_empty()
                        {
                            return nothing::<bool>();
                        }
                        unreachable!();
                    }
                    LookupIteratorState::INTERCEPTOR => {
                        // TODO(https://crbug.com/348660658): replace language mode
                        // parameter with Maybe<ShouldThrow> and use get_should_throw() here.
                        let should_throw: ShouldThrow =
                            if is_sloppy(language_mode) { ShouldThrow::DontThrow } else { ShouldThrow::ThrowOnError };
                        let mut result = InterceptorResult::False;
                        if !JSObject::delete_property_with_interceptor(it, should_throw).to(result.p()) {
                            // An exception was thrown in the interceptor. Propagate.
                            return nothing::<bool>();
                        }
                        match result {
                            InterceptorResult::False => {
                                // Throw type_error if necessary in case the callback failed
                                // to delete the property.
                                return_failure!(
                                    isolate,
                                    should_throw,
                                    new_type_error_with_2_args_js_any_direct_handle_name(
                                        MessageTemplate::StrictCannotDeleteProperty,
                                        it.get_name(),
                                        it.get_receiver()
                                    )
                                );
                            }
                            InterceptorResult::True => return just(true),
                            InterceptorResult::NotIntercepted => {
                                // Proceed lookup.
                            }
                        }
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => return just(true),
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            let holder =
                                it.get_holder::<JSDeferredModuleNamespace, Handle_2<JSDeferredModuleNamespace>>();
                            JSDeferredModuleNamespace::evaluate_module_sync(it.isolate(), holder);
                            let isolate_2 = it.isolate();
                            if isolate_2.has_exception() {
                                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                            }
                        }
                    }
                    LookupIteratorState::DATA | LookupIteratorState::ACCESSOR => {
                        let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
                        if !it.is_configurable()
                            || (is_js_typed_array_heap_object(holder.deref().base)
                                && it.is_element_with_object(Tagged::from_tagged(holder.deref())))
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
                            return_failure!(
                                isolate,
                                should_throw,
                                new_type_error_with_2_args_js_any_direct_handle_name(
                                    MessageTemplate::StrictCannotDeleteProperty,
                                    it.get_name(),
                                    it.get_receiver()
                                )
                            );
                        }
                        it.delete();
                        return just(true);
                    }
                    LookupIteratorState::NOT_FOUND => return just(true),
                }
            }
            it.next();
        }
    }

    pub unsafe fn delete_element(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        index: u32,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                index as usize,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::delete_property(it, language_mode)
    }

    pub unsafe fn delete_property_isolate(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                name,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::delete_property(it, language_mode)
    }

    pub unsafe fn delete_property_or_element(
        isolate: Ptr<Isolate>,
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
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        key: PropertyKey,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                key,
                DirectHandle::from_direct_handle_js_receiver(object),
                LookupIteratorConfiguration::OWN
            )
        );
        Self::delete_property(it, language_mode)
    }

    /// ES6 19.1.2.4
    pub unsafe fn define_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Object, Handle<Object>>,
        mut key: DirectHandle<Object, Handle<Object>>,
        attributes: Handle<Object>,
    ) -> TaggedObject {
        // 1. If Type(O) is not Object, throw a TypeError exception.
        if !is_js_receiver(object.deref_object()) {
            let fun_name = <DirectHandle<String>>::from_handle(
                isolate.factory().internalize_utf8_string(string_view::of(c"Object.defineProperty")),
            );
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_direct_handle(MessageTemplate::CalledOnNonObject, fun_name)
            );
        }
        // 2. Let key be ToPropertyKey(P).
        // 3. ReturnIfAbrupt(key).
        assign_return_failure_on_exception_5!(isolate, key.p(), Object::to_property_key(isolate, key));
        // 4. Let desc be ToPropertyDescriptor(Attributes).
        // 5. ReturnIfAbrupt(desc).
        let mut desc = PropertyDescriptor::new();
        if !PropertyDescriptor::to_property_descriptor(isolate, cast::<JSAny, Object, _, _>(attributes), desc.p()) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // 6. Let success be DefinePropertyOrThrow(O,key, desc).
        let success = Self::define_own_property(
            isolate,
            cast::<Self, Object, _, _>(object),
            key,
            desc.p(),
            just(ShouldThrow::ThrowOnError),
        );
        // 7. ReturnIfAbrupt(success).
        maybe_return!(
            success,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        check!(success.from_just(), c"success.FromJust()");
        // 8. Return O.
        object.deref_object()
    }

    /// ES6 19.1.2.3.1
    pub unsafe fn define_properties(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Object, Handle<Object>>,
        properties: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        // 1. If Type(O) is not Object, throw a TypeError exception.
        if !is_js_receiver(object.deref_object()) {
            let fun_name = <DirectHandle<String>>::from_handle(
                isolate.factory().internalize_utf8_string(string_view::of(c"Object.defineProperties")),
            );
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_direct_handle(MessageTemplate::CalledOnNonObject, fun_name)
            );
        }
        // 2. Let props be ToObject(Properties).
        // 3. ReturnIfAbrupt(props).
        let mut props = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            props.p(),
            Object::to_object_object_direct_handle(isolate, properties, Ptr::null())
        );
        // 4. Let keys be props.[[OwnPropertyKeys]]().
        // 5. ReturnIfAbrupt(keys).
        let mut keys = <DirectHandle<FixedArray>>::new();
        if !KeyAccumulator::get_keys_isolate(
            isolate,
            props,
            KeyCollectionMode::OwnOnly,
            ALL_PROPERTIES,
            GetKeysConversion::KeepNumbers,
            false,
            false,
        )
        .to_direct_handle_direct_handle_ptr(keys.p())
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. Let descriptors be an empty List.s
        let capacity = *Ptr::to(&mut keys.ulength()).value_move();
        rt::scoped!(vector<PropertyDescriptor, allocator<PropertyDescriptor>>, descriptors = vector::<PropertyDescriptor, allocator<PropertyDescriptor>>::with_n(capacity as usize));
        let mut descriptors_index: usize = 0;
        // 7. Repeat for each element nextKey of keys in List order,
        for i in 0..capacity {
            let next_key = DirectHandle::<JSAny, Handle<JSAny>>::with_object(
                cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(keys.get(i)),
                isolate,
            );
            // 7a. Let propDesc be props.[[GetOwnProperty]](nextKey).
            // 7b. ReturnIfAbrupt(propDesc).
            rt::local!(PropertyKey, key = PropertyKey::construct_direct_handle_2::<JSAny>(isolate, next_key));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(props),
                    *key,
                    LookupIteratorConfiguration::OWN
                )
            );
            let maybe = Self::get_property_attributes(it);
            if maybe.is_nothing() {
                return MaybeDirectHandle::new();
            }
            let attrs = maybe.from_just();
            // 7c. If propDesc is not undefined and propDesc.[[Enumerable]] is true:
            if attrs == ABSENT {
                continue;
            }
            if (attrs & DONT_ENUM) as i32 != 0 {
                continue;
            }
            // 7c i. Let descObj be Get(props, nextKey).
            // 7c ii. ReturnIfAbrupt(descObj).
            let mut desc_obj = Handle::<JSAny>::new();
            if !cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Object::get_property(it, false)).to_2(desc_obj.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // 7c iii. Let desc be ToPropertyDescriptor(descObj).
            let success =
                PropertyDescriptor::to_property_descriptor(isolate, desc_obj, descriptors.index_mut(descriptors_index));
            // 7c iv. ReturnIfAbrupt(desc).
            if !success {
                return MaybeDirectHandle::new();
            }
            // 7c v. Append the pair (a two element List) consisting of nextKey and
            //       desc to the end of descriptors.
            descriptors.index_mut(descriptors_index).set_name(next_key);
            descriptors_index = descriptors_index.wrapping_add(1);
        }
        // 8. For each pair from descriptors in list order,
        for i in 0..descriptors_index {
            let desc = descriptors.index_mut(i);
            // 8a. Let P be the first element of pair.
            // 8b. Let desc be the second element of pair.
            // 8c. Let status be DefinePropertyOrThrow(O, P, desc).
            let status = Self::define_own_property(
                isolate,
                cast::<Self, Object, _, _>(object),
                DirectHandle::from_direct_handle_js_any(desc.name()),
                desc,
                just(ShouldThrow::ThrowOnError),
            );
            // 8d. ReturnIfAbrupt(status).
            if status.is_nothing() {
                return MaybeDirectHandle::new();
            }
            check!(status.from_just(), c"status.FromJust()");
        }
        // 9. Return o.
        MaybeDirectHandle::from_direct_handle_2(object)
    }

    /// "virtual" dispatcher to the correct [[define_own_property]] implementation.
    pub unsafe fn define_own_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        key: DirectHandle<Object, Handle<Object>>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if is_js_array_heap_object(object.deref().base) {
            return JSArray::define_own_property(isolate, cast::<JSArray, Self, _, _>(object), key, desc, should_throw);
        }
        if is_js_proxy_heap_object(object.deref().base) {
            return JSProxy::define_own_property(isolate, cast::<JSProxy, Self, _, _>(object), key, desc, should_throw);
        }
        if is_js_typed_array_heap_object(object.deref().base) {
            return JSTypedArray::define_own_property(
                isolate,
                cast::<JSTypedArray, Self, _, _>(object),
                key,
                desc,
                should_throw,
            );
        }
        if is_js_module_namespace_heap_object(object.deref().base) {
            return JSModuleNamespace::define_own_property(
                isolate,
                cast::<JSModuleNamespace, Self, _, _>(object),
                key,
                desc,
                should_throw,
            );
        }
        if is_wasm_object_heap_object(object.deref().base) {
            return_failure!(isolate, ShouldThrow::ThrowOnError, new_type_error(MessageTemplate::WasmObjectsAreOpaque));
        }
        // ordinary_define_own_property, by virtue of calling
        // define_own_property_ignore_attributes, can handle arguments
        // (https://tc39.es/ecma262/#sec-arguments-exotic-objects-defineownproperty-p-desc).
        Self::ordinary_define_own_property(isolate, cast::<JSObject, Self, _, _>(object), key, desc, should_throw)
    }

    /// ES6 9.1.6.1
    pub unsafe fn ordinary_define_own_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSObject>,
        key: DirectHandle<Object, Handle<Object>>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        rt::dcheck!(is_name(key.deref_object()) || is_number(key.deref_object())); // |key| is a PropertyKey.
        rt::local!(PropertyKey, lookup_key = PropertyKey::construct_direct_handle_2::<Object>(isolate, key));
        Self::ordinary_define_own_property_property_key(isolate, object, lookup_key, desc, should_throw)
    }
}

pub unsafe fn get_property_with_interceptor_internal(
    it: Ptr<LookupIterator>,
    interceptor: DirectHandle<InterceptorInfo>,
    done: Ptr<bool>,
) -> MaybeHandle<JSAny> {
    *done.m() = false;
    let isolate = it.isolate();
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !interceptor.has_getter() {
        return MaybeHandle::from_handle(isolate.factory().undefined_value());
    }
    let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
    rt::object!(args = PropertyCallbackArguments::construct(isolate, it.get_holder_for_api()));
    let result: DirectHandle<JSAny, Handle<JSAny>> = if it.is_element_with_object(Tagged::from_tagged(holder.deref())) {
        args.call_indexed_getter(isolate, interceptor, it.array_index())
    } else {
        args.call_named_getter(isolate, interceptor, it.name())
    };
    // An exception was thrown in the interceptor. Propagate.
    if isolate.has_exception() {
        return MaybeHandle::from_null_maybe_handle_type(*NULL_MAYBE_HANDLE_STATIC.p());
    }
    if result.is_null() {
        return MaybeHandle::from_handle(isolate.factory().undefined_value());
    }
    *done.m() = true;
    // Rebox handle before return
    MaybeHandle::from_handle_2(handle::<_, Handle<JSAny>>(result.deref(), isolate))
}

pub unsafe fn get_property_attributes_with_interceptor_internal(
    it: Ptr<LookupIterator>,
    interceptor: DirectHandle<InterceptorInfo>,
) -> Maybe<u32> {
    let isolate = it.isolate();
    // Make sure that the top context does not change when doing
    // callbacks or interceptor calls.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
    // DCHECK_IMPLIES(!it->is_element(*holder) && IsSymbol(*it->name()), interceptor->can_intercept_symbols());
    rt::object!(args = PropertyCallbackArguments::construct(isolate, it.get_holder_for_api()));
    if interceptor.has_query() {
        let result: DirectHandle<Object, Handle<Object>> =
            if it.is_element_with_object(Tagged::from_tagged(holder.deref())) {
                args.call_indexed_query(isolate, interceptor, it.array_index())
            } else {
                args.call_named_query(isolate, interceptor, it.name())
            };
        // An exception was thrown in the interceptor. Propagate.
        if isolate.has_exception() {
            return nothing::<PropertyAttributes>();
        }
        if !result.is_null() {
            let mut value: i32 = 0;
            check!(Object::to_int32_object(result.deref_object(), value.p()), c"Object::ToInt32(*result, &value)");
            rt::dcheck!(!((value & !(ALL_ATTRIBUTES_MASK as i32)) != 0) || value == ABSENT as i32);
            // In case of absent property side effects are not allowed.
            // TODO(ishell): PropertyAttributes::ABSENT is not exposed in the Api,
            // so it can't be officially returned. We should fix the tests instead.
            return just(value as PropertyAttributes);
        }
    } else if interceptor.has_getter() {
        // TODO(verwaest): Use get_property_with_interceptor?
        let result: DirectHandle<Object, Handle<Object>> =
            if it.is_element_with_object(Tagged::from_tagged(holder.deref())) {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(args.call_indexed_getter(
                    isolate,
                    interceptor,
                    it.array_index(),
                ))
            } else {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(args.call_named_getter(
                    isolate,
                    interceptor,
                    it.name(),
                ))
            };
        // An exception was thrown in the interceptor. Propagate.
        if isolate.has_exception() {
            return nothing::<PropertyAttributes>();
        }
        if !result.is_null() {
            return just(DONT_ENUM);
        }
    }
    just(ABSENT)
}

pub unsafe fn set_property_with_interceptor_internal(
    it: Ptr<LookupIterator>,
    interceptor: DirectHandle<InterceptorInfo>,
    should_throw: Maybe<ShouldThrow>,
    value: DirectHandle<Object, Handle<Object>>,
) -> Maybe<InterceptorResult> {
    let isolate = it.isolate();
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !interceptor.has_setter() {
        return just(InterceptorResult::NotIntercepted);
    }
    let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
    rt::object!(
        args = PropertyCallbackArguments::construct_with_should_throw(isolate, it.get_holder_for_api(), should_throw)
    );
    let intercepted: Intercepted = if it.is_element_with_object(Tagged::from_tagged(holder.deref())) {
        args.call_indexed_setter(isolate, interceptor, it.array_index(), value)
    } else {
        args.call_named_setter(isolate, interceptor, it.name(), value)
    };
    args.get_boolean_return_value(isolate, intercepted, c"Setter".p(), false)
}

pub unsafe fn define_property_with_interceptor_internal(
    it: Ptr<LookupIterator>,
    interceptor: DirectHandle<InterceptorInfo>,
    should_throw: Maybe<ShouldThrow>,
    desc: Ptr<PropertyDescriptor>,
) -> Maybe<InterceptorResult> {
    let isolate = it.isolate();
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !interceptor.has_definer() {
        return just(InterceptorResult::NotIntercepted);
    }
    let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
    let p = rt::operator_new(size_of::<v8_object::PropertyDescriptor>()).cast::<v8_object::PropertyDescriptor>();
    p.construct();
    rt::scoped!(unique_ptr<v8_object::PropertyDescriptor, default_delete<v8_object::PropertyDescriptor>>, descriptor = unique_ptr::<v8_object::PropertyDescriptor, default_delete<v8_object::PropertyDescriptor>>::with_ptr(p));
    if PropertyDescriptor::is_accessor_descriptor(desc) {
        let mut getter = DirectHandle::<Object, Handle<Object>>::from_handle_smi_union_2(desc.get());
        if !getter.is_null() && is_function_template_info(getter.deref_object()) {
            if !ApiNatives::instantiate_function(
                isolate,
                cast::<FunctionTemplateInfo, Object, _, _>(getter),
                MaybeDirectHandle::new(),
            )
            .to_direct_handle_js_function(getter.p())
            {
                rt::dcheck!(isolate.has_exception());
                return Maybe::<InterceptorResult>::from_null_maybe_type_interceptor_result(NULL_MAYBE);
            }
        }
        let mut setter = DirectHandle::<Object, Handle<Object>>::from_handle_smi_union_2(desc.set());
        if !setter.is_null() && is_function_template_info(setter.deref_object()) {
            if !ApiNatives::instantiate_function(
                isolate,
                cast::<FunctionTemplateInfo, Object, _, _>(setter),
                MaybeDirectHandle::new(),
            )
            .to_direct_handle_js_function(setter.p())
            {
                rt::dcheck!(isolate.has_exception());
                return Maybe::<InterceptorResult>::from_null_maybe_type_interceptor_result(NULL_MAYBE);
            }
        }
        descriptor.reset::<(), (), (), ()>({
            let p_2 =
                rt::operator_new(size_of::<v8_object::PropertyDescriptor>()).cast::<v8_object::PropertyDescriptor>();
            p_2.construct_with_get(Utils::to_local_object(getter), Utils::to_local_object(setter));
            p_2
        });
    } else if PropertyDescriptor::is_data_descriptor(desc) {
        if desc.has_writable() {
            descriptor.reset::<(), (), (), ()>({
                let p_2 = rt::operator_new(size_of::<v8_object::PropertyDescriptor>())
                    .cast::<v8_object::PropertyDescriptor>();
                p_2.construct_with_value_and_writable(Utils::to_local_js_any(desc.value()), desc.writable());
                p_2
            });
        } else {
            descriptor.reset::<(), (), (), ()>({
                let p_2 = rt::operator_new(size_of::<v8_object::PropertyDescriptor>())
                    .cast::<v8_object::PropertyDescriptor>();
                p_2.construct_with_value(Utils::to_local_js_any(desc.value()));
                p_2
            });
        }
    }
    if desc.has_enumerable() {
        descriptor.set_enumerable(desc.enumerable());
    }
    if desc.has_configurable() {
        descriptor.set_configurable(desc.configurable());
    }
    rt::object!(
        args = PropertyCallbackArguments::construct_with_should_throw(isolate, it.get_holder_for_api(), should_throw)
    );
    let intercepted: Intercepted = if it.is_element_with_object(Tagged::from_tagged(holder.deref())) {
        args.call_indexed_definer(isolate, interceptor, it.array_index(), descriptor.deref())
    } else {
        args.call_named_definer(isolate, interceptor, it.name(), descriptor.deref())
    };
    args.get_boolean_return_value(isolate, intercepted, c"Definer".p(), false)
}

pub unsafe fn perform_access_check(it: Ptr<LookupIterator>) -> Maybe<bool> {
    let isolate = it.isolate();
    while matches!(it.state(), LookupIteratorState::ACCESS_CHECK) {
        if !it.has_access() {
            if isolate.report_failed_access_check(it.get_holder::<JSObject, Handle_2<JSObject>>()).is_empty() {
                return nothing::<bool>();
            }
            unreachable!();
        }
        it.next();
    }
    just(true)
}

impl JSReceiver {
    /// ES6 9.1.6.1
    pub unsafe fn ordinary_define_own_property_property_key(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSObject>,
        key: Ptr<PropertyKey>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN
            )
        );
        // Deal with access checks first.
        maybe_return!(perform_access_check(it), nothing::<bool>());
        // 1. Let current be O.[[GetOwnProperty]](P).
        // 2. ReturnIfAbrupt(current).
        let mut current = PropertyDescriptor::new();
        maybe_return!(Self::get_own_property_descriptor(it, current.p()), nothing::<bool>());
        // TODO(jkummerow/verwaest): It would be nice if we didn't have to reset
        // the iterator every time. Currently, the reasons why we need it are because
        // get_own_property_descriptor can have side effects, namely:
        // - Interceptors
        // - Accessors (which might change the holder's map)
        it.restart();
        // Skip over the access check after restarting -- we've already checked it.
        while matches!(it.state(), LookupIteratorState::ACCESS_CHECK) {
            rt::dcheck!(it.has_access());
            it.next();
        }
        // Handle interceptor.
        if matches!(it.state(), LookupIteratorState::INTERCEPTOR) {
            if it.holder_is_receiver_or_hidden_prototype() {
                let mut result = InterceptorResult::False;
                if !define_property_with_interceptor_internal(it, it.get_interceptor(), should_throw, desc)
                    .to(result.p())
                {
                    // An exception was thrown in the interceptor. Propagate.
                    return nothing::<bool>();
                }
                match result {
                    InterceptorResult::False => {
                        // Throw type_error if necessary in case the callback failed
                        // to define the property.
                        return Object::cannot_create_property(
                            isolate,
                            it.get_receiver(),
                            DirectHandle::from_direct_handle_name(it.get_name()),
                            should_throw,
                        );
                    }
                    InterceptorResult::True => return just(true),
                    InterceptorResult::NotIntercepted => {
                        // Proceed lookup.
                    }
                }
                // We need to restart the lookup in case the interceptor ran with side
                // effects.
                it.restart();
            }
        }
        // 3. Let extensible be the value of the [[Extensible]] internal slot of O.
        let extensible = JSObject::is_extensible(isolate, object);
        Self::validate_and_apply_property_descriptor(
            isolate,
            it,
            extensible,
            desc,
            current.p(),
            should_throw,
            DirectHandle::new(),
        )
    }

    /// ES6 9.1.6.2
    pub unsafe fn is_compatible_property_descriptor(
        isolate: Ptr<Isolate>,
        extensible: bool,
        desc: Ptr<PropertyDescriptor>,
        current: Ptr<PropertyDescriptor>,
        property_name: DirectHandle<Name>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // 1. Return ValidateAndApplyPropertyDescriptor(undefined, undefined,
        //    Extensible, Desc, Current).
        Self::validate_and_apply_property_descriptor(
            isolate,
            Ptr::null(),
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
    pub unsafe fn validate_and_apply_property_descriptor(
        isolate: Ptr<Isolate>,
        it: Ptr<LookupIterator>,
        extensible: bool,
        desc: Ptr<PropertyDescriptor>,
        current: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
        property_name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        // We either need a LookupIterator, or a property name.
        // DCHECK((it == nullptr) != property_name.is_null());
        let desc_is_data_descriptor = PropertyDescriptor::is_data_descriptor(desc);
        let desc_is_accessor_descriptor = PropertyDescriptor::is_accessor_descriptor(desc);
        let desc_is_generic_descriptor = PropertyDescriptor::is_generic_descriptor(desc);
        // 1. (Assert)
        // 2. If current is undefined, then
        if current.is_empty() {
            // 2a. If extensible is false, return false.
            if !extensible {
                return_failure!(
                    isolate,
                    get_should_throw(isolate, should_throw),
                    new_type_error_with_args_name_direct_handle(
                        MessageTemplate::DefineDisallowed,
                        (if !it.is_null() { it.get_name() } else { property_name })
                    )
                );
            }
            // 2c. If IsGenericDescriptor(Desc) or IsDataDescriptor(Desc) is true, then:
            // (This is equivalent to !is_accessor_descriptor(desc).)
            rt::dcheck!((desc_is_generic_descriptor || desc_is_data_descriptor) == !desc_is_accessor_descriptor);
            if !desc_is_accessor_descriptor {
                // 2c i. If O is not undefined, create an own data property named P of
                // object O whose [[Value]], [[Writable]], [[Enumerable]] and
                // [[Configurable]] attribute values are described by Desc. If the value
                // of an attribute field of Desc is absent, the attribute of the newly
                // created property is set to its default value.
                if !it.is_null() {
                    if !desc.has_writable() {
                        desc.set_writable(false);
                    }
                    if !desc.has_enumerable() {
                        desc.set_enumerable(false);
                    }
                    if !desc.has_configurable() {
                        desc.set_configurable(false);
                    }
                    let value = DirectHandle::<Object, Handle<Object>>::from_handle(if desc.has_value() {
                        Handle::<Object>::from_handle_js_any(desc.value())
                    } else {
                        cast::<Object, Undefined, _, Handle<Object>>(isolate.factory().undefined_value())
                    });
                    let result = JSObject::define_own_property_ignore_attributes_object_direct_handle(
                        it,
                        value,
                        desc.to_attributes(),
                        AccessorInfoHandling::DONT_FORCE_FIELD,
                        EnforceDefineSemantics::Set,
                    );
                    if result.is_null() {
                        return nothing::<bool>();
                    }
                }
            } else {
                // 2d. Else Desc must be an accessor Property Descriptor,
                rt::dcheck!(desc_is_accessor_descriptor);
                // 2d i. If O is not undefined, create an own accessor property named P
                // of object O whose [[Get]], [[Set]], [[Enumerable]] and
                // [[Configurable]] attribute values are described by Desc. If the value
                // of an attribute field of Desc is absent, the attribute of the newly
                // created property is set to its default value.
                if !it.is_null() {
                    if !desc.has_enumerable() {
                        desc.set_enumerable(false);
                    }
                    if !desc.has_configurable() {
                        desc.set_configurable(false);
                    }
                    let getter = DirectHandle::<Object, Handle<Object>>::from_handle(if desc.has_get() {
                        Handle::<Object>::from_handle_smi_union_4(desc.get())
                    } else {
                        cast::<Object, Null, _, Handle<Object>>(isolate.factory().null_value())
                    });
                    let setter = DirectHandle::<Object, Handle<Object>>::from_handle(if desc.has_set() {
                        Handle::<Object>::from_handle_smi_union_4(desc.set())
                    } else {
                        cast::<Object, Null, _, Handle<Object>>(isolate.factory().null_value())
                    });
                    let result =
                        JSObject::define_own_accessor_ignore_attributes(it, getter, setter, desc.to_attributes());
                    if result.is_null() {
                        return nothing::<bool>();
                    }
                }
            }
            // 2e. Return true.
            return just(true);
        }
        // 3. If every field in Desc is absent, return true. (This also has a shortcut
        // not in the spec: if every field value matches the current value, return.)
        if (!desc.has_enumerable() || desc.enumerable() == current.enumerable())
            && (!desc.has_configurable() || desc.configurable() == current.configurable())
            && !desc.has_value()
            && (!desc.has_writable() || (current.has_writable() && current.writable() == desc.writable()))
            && (!desc.has_get()
                || (current.has_get() && Object::same_value(current.get().deref().base, desc.get().deref().base)))
            && (!desc.has_set()
                || (current.has_set() && Object::same_value(current.set().deref().base, desc.set().deref().base)))
        {
            return just(true);
        }
        // 4. If current.[[Configurable]] is false, then
        if !current.configurable() {
            // 4a. If Desc.[[Configurable]] is present and its value is true, return
            // false.
            if desc.has_configurable() && desc.configurable() {
                return_failure!(
                    isolate,
                    get_should_throw(isolate, should_throw),
                    new_type_error_with_args_name_direct_handle(
                        MessageTemplate::RedefineDisallowed,
                        (if !it.is_null() { it.get_name() } else { property_name })
                    )
                );
            }
            // 4b. If Desc.[[Enumerable]] is present and
            // ! SameValue(Desc.[[Enumerable]], current.[[Enumerable]]) is false, return
            // false.
            if desc.has_enumerable() && desc.enumerable() != current.enumerable() {
                return_failure!(
                    isolate,
                    get_should_throw(isolate, should_throw),
                    new_type_error_with_args_name_direct_handle(
                        MessageTemplate::RedefineDisallowed,
                        (if !it.is_null() { it.get_name() } else { property_name })
                    )
                );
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
            if !current.configurable() {
                return_failure!(
                    isolate,
                    get_should_throw(isolate, should_throw),
                    new_type_error_with_args_name_direct_handle(
                        MessageTemplate::RedefineDisallowed,
                        (if !it.is_null() { it.get_name() } else { property_name })
                    )
                );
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
            if !current.configurable() && !current.writable() {
                // 7a i. If Desc.[[Writable]] is present and Desc.[[Writable]] is true,
                // return false.
                if desc.has_writable() && desc.writable() {
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error_with_args_name_direct_handle(
                            MessageTemplate::RedefineDisallowed,
                            (if !it.is_null() { it.get_name() } else { property_name })
                        )
                    );
                }
                // 7a ii. If Desc.[[Value]] is present and SameValue(Desc.[[Value]],
                // current.[[Value]]) is false, return false.
                if desc.has_value() {
                    // We'll succeed applying the property, but the value is already the
                    // same and the property is read-only, so skip actually writing the
                    // property. Otherwise we may try to e.g., write to frozen elements.
                    if Object::same_value(desc.value().deref().base, current.value().deref().base) {
                        return just(true);
                    }
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error_with_args_name_direct_handle(
                            MessageTemplate::RedefineDisallowed,
                            (if !it.is_null() { it.get_name() } else { property_name })
                        )
                    );
                }
            }
        } else {
            // 8. Else,
            // 8a. Assert: ! IsAccessorDescriptor(current) and
            // ! is_accessor_descriptor(Desc) are both true.
            rt::dcheck!(PropertyDescriptor::is_accessor_descriptor(current) && desc_is_accessor_descriptor);
            // 8b. If current.[[Configurable]] is false, then:
            if !current.configurable() {
                // 8a i. If Desc.[[Set]] is present and SameValue(Desc.[[Set]],
                // current.[[Set]]) is false, return false.
                if desc.has_set() && !Object::same_value(desc.set().deref().base, current.set().deref().base) {
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error_with_args_name_direct_handle(
                            MessageTemplate::RedefineDisallowed,
                            (if !it.is_null() { it.get_name() } else { property_name })
                        )
                    );
                }
                // 8a ii. If Desc.[[Get]] is present and SameValue(Desc.[[Get]],
                // current.[[Get]]) is false, return false.
                if desc.has_get() && !Object::same_value(desc.get().deref().base, current.get().deref().base) {
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error_with_args_name_direct_handle(
                            MessageTemplate::RedefineDisallowed,
                            (if !it.is_null() { it.get_name() } else { property_name })
                        )
                    );
                }
            }
        }
        // 9. If O is not undefined, then:
        if !it.is_null() {
            // 9a. For each field of Desc that is present, set the corresponding
            // attribute of the property named P of object O to the value of the field.
            let mut attrs = NONE;
            if desc.has_enumerable() {
                attrs = attrs | if desc.enumerable() { NONE } else { DONT_ENUM };
            } else {
                attrs = attrs | if current.enumerable() { NONE } else { DONT_ENUM };
            }
            if desc.has_configurable() {
                attrs = attrs | if desc.configurable() { NONE } else { DONT_DELETE };
            } else {
                attrs = attrs | if current.configurable() { NONE } else { DONT_DELETE };
            }
            if desc_is_data_descriptor || (desc_is_generic_descriptor && current_is_data_descriptor) {
                if desc.has_writable() {
                    attrs = attrs | if desc.writable() { NONE } else { READ_ONLY };
                } else {
                    attrs = attrs | if current.writable() { NONE } else { READ_ONLY };
                }
                let value = DirectHandle::<Object, Handle<Object>>::from_handle(if desc.has_value() {
                    Handle::<Object>::from_handle_js_any(desc.value())
                } else if current.has_value() {
                    Handle::<Object>::from_handle_js_any(current.value())
                } else {
                    cast::<Object, Undefined, _, Handle<Object>>(isolate.factory().undefined_value())
                });
                return JSObject::define_own_property_ignore_attributes_object(
                    it,
                    value,
                    attrs,
                    should_throw,
                    AccessorInfoHandling::DONT_FORCE_FIELD,
                    EnforceDefineSemantics::Set,
                    StoreOrigin::Named,
                    if current.has_value() {
                        MaybeDirectHandle::<Object>::from_handle_js_any(current.value())
                    } else {
                        MaybeDirectHandle::<Object>::new()
                    },
                );
            } else {
                rt::dcheck!(
                    desc_is_accessor_descriptor
                        || (desc_is_generic_descriptor && PropertyDescriptor::is_accessor_descriptor(current))
                );
                let getter = DirectHandle::<Object, Handle<Object>>::from_handle(if desc.has_get() {
                    Handle::<Object>::from_handle_smi_union_4(desc.get())
                } else if current.has_get() {
                    Handle::<Object>::from_handle_smi_union_4(current.get())
                } else {
                    cast::<Object, Null, _, Handle<Object>>(isolate.factory().null_value())
                });
                let setter = DirectHandle::<Object, Handle<Object>>::from_handle(if desc.has_set() {
                    Handle::<Object>::from_handle_smi_union_4(desc.set())
                } else if current.has_set() {
                    Handle::<Object>::from_handle_smi_union_4(current.set())
                } else {
                    cast::<Object, Null, _, Handle<Object>>(isolate.factory().null_value())
                });
                let result = JSObject::define_own_accessor_ignore_attributes(it, getter, setter, attrs);
                if result.is_null() {
                    return nothing::<bool>();
                }
            }
        }
        // 10. Return true.
        just(true)
    }

    /// ES6 7.3.4 (when passed kDontThrow)
    pub unsafe fn create_data_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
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
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        key: PropertyKey,
        value: DirectHandle<Object, Handle<Object>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if !is_js_receiver(object.deref().base) {
            return Object::cannot_create_property(
                isolate,
                object,
                DirectHandle::from_direct_handle_name(key.get_name(isolate)),
                should_throw,
            );
        }
        Self::create_data_property_property_key(isolate, cast::<Self, JSAny, _, _>(object), key, value, should_throw)
    }

    pub unsafe fn create_data_property_property_key(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        key: PropertyKey,
        value: DirectHandle<Object, Handle<Object>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if is_js_object_heap_object(object.deref().base) {
            // Shortcut.
            return JSObject::create_data_property(
                isolate,
                cast::<JSObject, Self, _, _>(object),
                key,
                value,
                should_throw,
            );
        }
        let mut new_desc = PropertyDescriptor::new();
        new_desc.set_value(cast::<JSAny, Object, _, _>(value));
        new_desc.set_writable(true);
        new_desc.set_enumerable(true);
        new_desc.set_configurable(true);
        Self::define_own_property(
            isolate,
            object,
            DirectHandle::from_direct_handle_name(key.get_name(isolate)),
            new_desc.p(),
            should_throw,
        )
    }

    /// Add private fields to the receiver, ignoring extensibility and the
    /// traps. The caller should check that the private field does not already
    /// exist on the receiver before calling this method.
    pub unsafe fn add_private_field(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Object, Handle<Object>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = it.isolate();
        loop {
            match it.state() {
                LookupIteratorState::WASM_OBJECT => {
                    return_failure!(
                        isolate,
                        ShouldThrow::ThrowOnError,
                        new_type_error(MessageTemplate::WasmObjectsAreOpaque)
                    );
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
                    if !it.has_access() {
                        if it
                            .isolate()
                            .report_failed_access_check(it.get_holder::<JSObject, Handle_2<JSObject>>())
                            .is_empty()
                        {
                            return nothing::<bool>();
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
            it.next();
        }
    }

    pub unsafe fn get_own_property_descriptor_isolate(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        key: DirectHandle<Object, Handle<Object>>,
        desc: Ptr<PropertyDescriptor>,
    ) -> Maybe<bool> {
        rt::dcheck!(is_name(key.deref_object()) || is_number(key.deref_object())); // |key| is a PropertyKey.
        rt::local!(PropertyKey, lookup_key = PropertyKey::construct_direct_handle_2::<Object>(isolate, key));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                *lookup_key,
                LookupIteratorConfiguration::OWN
            )
        );
        Self::get_own_property_descriptor(it, desc)
    }
}

pub unsafe fn get_property_descriptor_with_interceptor(
    it: Ptr<LookupIterator>,
    desc: Ptr<PropertyDescriptor>,
) -> Maybe<bool> {
    let mut interceptor = <DirectHandle<InterceptorInfo>>::new();
    while matches!(it.state(), LookupIteratorState::ACCESS_CHECK) {
        if it.has_access() {
            it.next();
        } else {
            interceptor = it.get_interceptor_for_failed_access_check();
            if interceptor.is_null() {
                it.restart();
                return just(false);
            }
            check!(!interceptor.is_null(), c"!interceptor.is_null()");
            break;
        }
    }
    if matches!(it.state(), LookupIteratorState::INTERCEPTOR) {
        interceptor = it.get_interceptor();
    }
    if interceptor.is_null() {
        return just(false);
    }
    let isolate = it.isolate();
    if !interceptor.has_descriptor() {
        return just(false);
    }
    let holder = it.get_holder::<JSObject, Handle_2<JSObject>>();
    rt::object!(args = PropertyCallbackArguments::construct(isolate, it.get_holder_for_api()));
    let result: Handle<JSAny> = if it.is_element_with_object(Tagged::from_tagged(holder.deref())) {
        args.call_indexed_descriptor(isolate, interceptor, it.array_index())
    } else {
        args.call_named_descriptor(isolate, interceptor, it.name())
    };
    // An exception was thrown in the interceptor. Propagate.
    if isolate.has_exception() {
        return nothing::<bool>();
    }
    if !result.is_null() {
        // Request was successfully intercepted, try to set the property
        // descriptor.
        let is_descriptor = PropertyDescriptor::to_property_descriptor(isolate, result, desc);
        return if is_descriptor { just(true) } else { nothing::<bool>() };
    }
    it.next();
    just(false)
}

impl JSReceiver {
    /// ES6 9.1.5.1
    /// Returns true on success, false if the property didn't exist, nothing if
    /// an exception was thrown.
    pub unsafe fn get_own_property_descriptor(it: Ptr<LookupIterator>, desc: Ptr<PropertyDescriptor>) -> Maybe<bool> {
        let isolate = it.isolate();
        // "Virtual" dispatch.
        if it.is_found() && is_js_proxy_heap_object(it.get_holder::<Self, Handle_2<Self>>().deref().base) {
            return JSProxy::get_own_property_descriptor(
                isolate,
                it.get_holder::<JSProxy, Handle_2<JSProxy>>(),
                it.get_name(),
                desc,
            );
        }
        let intercepted = get_property_descriptor_with_interceptor(it, desc);
        maybe_return!(intercepted, nothing::<bool>());
        if intercepted.from_just() {
            return just(true);
        }
        // Request was not intercepted, continue as normal.
        // 1. (Assert)
        // 2. If O does not have an own property with key P, return undefined.
        let maybe = Self::get_property_attributes(it);
        maybe_return!(maybe, nothing::<bool>());
        let attrs = maybe.from_just();
        if attrs == ABSENT {
            return just(false);
        }
        rt::dcheck!(!isolate.has_exception());
        // 3. Let D be a newly created Property Descriptor with no fields.
        rt::dcheck!(desc.is_empty());
        // 4. Let X be O's own property whose key is P.
        let mut accessors = DirectHandle::<Object, Handle<Object>>::new();
        if matches!(it.state(), LookupIteratorState::ACCESSOR) {
            accessors = LookupIterator::get_accessors(it.raw());
        }
        // 5. If X is a data property, then
        if accessors.is_null() || !is_accessor_pair(accessors.deref_object()) {
            // 5a. Set D.[[Value]] to the value of X's [[Value]] attribute.
            let maybe_value: MaybeHandle<JSAny> = if accessors.is_null() {
                cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Object::get_property(it, false))
            } else {
                Object::get_property_with_accessor_with_info(it, cast::<AccessorInfo, Object, _, _>(accessors))
            };
            let mut value = DirectHandle::<JSAny, Handle<JSAny>>::new();
            if !maybe_value.to_handle_direct_handle_direct_handle_ptr(value.p()) {
                rt::dcheck!(isolate.has_exception());
                return nothing::<bool>();
            }
            desc.set_value(value);
            // 5b. Set D.[[Writable]] to the value of X's [[Writable]] attribute
            desc.set_writable((attrs & READ_ONLY) == 0);
        } else {
            // 6. Else X is an accessor property, so
            let accessor_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(accessors);
            let holder_realm = <DirectHandle<NativeContext>>::with_object(
                *Ptr::to(&mut it.get_holder::<Self, Handle_2<Self>>().get_creation_context()).value_move(),
                isolate,
            );
            // 6a. Set D.[[Get]] to the value of X's [[Get]] attribute.
            desc.set_get(DirectHandle::from_handle_js_any(AccessorPair::get_component(
                isolate,
                holder_realm,
                accessor_pair,
                AccessorComponent::ACCESSOR_GETTER,
            )));
            // 6b. Set D.[[Set]] to the value of X's [[Set]] attribute.
            desc.set_set(DirectHandle::from_handle_js_any(AccessorPair::get_component(
                isolate,
                holder_realm,
                accessor_pair,
                AccessorComponent::ACCESSOR_SETTER,
            )));
        }
        // 7. Set D.[[Enumerable]] to the value of X's [[Enumerable]] attribute.
        desc.set_enumerable((attrs & DONT_ENUM) == 0);
        // 8. Set D.[[Configurable]] to the value of X's [[Configurable]] attribute.
        desc.set_configurable((attrs & DONT_DELETE) == 0);
        // 9. Return D.
        rt::dcheck!(PropertyDescriptor::is_accessor_descriptor(desc) != PropertyDescriptor::is_data_descriptor(desc));
        just(true)
    }

    /// ES6 7.3.14 (when passed kDontThrow)
    /// 'level' must be SEALED or FROZEN.
    pub unsafe fn set_integrity_level(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Self>,
        level_: PropertyAttributes,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        rt::dcheck!(level_ == SEALED || level_ == FROZEN);
        if is_js_object_heap_object(receiver.deref().base) {
            let object = cast::<JSObject, Self, _, DirectHandle<JSObject>>(receiver);
            if !object.has_sloppy_arguments_elements() && !is_js_module_namespace_heap_object(object.deref().base) {
                // Fast path.
                // Prevent memory leaks by not adding unnecessary transitions.
                let test = JSObject::test_integrity_level(isolate, object, level_);
                maybe_return!(test, nothing::<bool>());
                if test.from_just() {
                    return test;
                }
                if level_ == SEALED {
                    return JSObject::prevent_extensions_with_transition::<{ DONT_DELETE }>(
                        isolate,
                        object,
                        should_throw,
                    );
                } else {
                    return JSObject::prevent_extensions_with_transition::<{ FROZEN }>(isolate, object, should_throw);
                }
            }
        }
        maybe_return!(Self::prevent_extensions(isolate, receiver, should_throw), nothing::<bool>());
        let mut keys = <DirectHandle<FixedArray>>::new();
        if !Self::own_property_keys(isolate, receiver).to(keys.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        let mut no_conf = PropertyDescriptor::new();
        no_conf.set_configurable(false);
        let mut no_conf_no_write = PropertyDescriptor::new();
        no_conf_no_write.set_configurable(false);
        no_conf_no_write.set_writable(false);
        let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
        if level_ == SEALED {
            for i in 0..keys_len {
                let key = DirectHandle::<Object, Handle<Object>>::with_object_object(keys.get(i), isolate);
                maybe_return!(
                    Self::define_own_property(isolate, receiver, key, no_conf.p(), just(ShouldThrow::ThrowOnError)),
                    nothing::<bool>()
                );
            }
            return just(true);
        }
        for i in 0..keys_len {
            let key = DirectHandle::<Object, Handle<Object>>::with_object_object(keys.get(i), isolate);
            let mut current_desc = PropertyDescriptor::new();
            let owned = Self::get_own_property_descriptor_isolate(isolate, receiver, key, current_desc.p());
            maybe_return!(owned, nothing::<bool>());
            if owned.from_just() {
                let mut desc = *if PropertyDescriptor::is_accessor_descriptor(current_desc.p()) {
                    no_conf.p()
                } else {
                    no_conf_no_write.p()
                };
                maybe_return!(
                    Self::define_own_property(isolate, receiver, key, desc.p(), just(ShouldThrow::ThrowOnError)),
                    nothing::<bool>()
                );
            }
        }
        just(true)
    }
}

pub unsafe fn generic_test_integrity_level(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    level_: PropertyAttributes,
) -> Maybe<bool> {
    rt::dcheck!(level_ == SEALED || level_ == FROZEN);
    let extensible = JSReceiver::is_extensible(isolate, receiver);
    maybe_return!(extensible, nothing::<bool>());
    if extensible.from_just() {
        return just(false);
    }
    let mut keys = <DirectHandle<FixedArray>>::new();
    if !JSReceiver::own_property_keys(isolate, receiver).to(keys.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
    for i in 0..keys_len {
        let key = DirectHandle::<Object, Handle<Object>>::with_object_object(keys.get(i), isolate);
        let mut current_desc = PropertyDescriptor::new();
        let owned = JSReceiver::get_own_property_descriptor_isolate(isolate, receiver, key, current_desc.p());
        maybe_return!(owned, nothing::<bool>());
        if owned.from_just() {
            if current_desc.configurable() {
                return just(false);
            }
            if level_ == FROZEN && PropertyDescriptor::is_data_descriptor(current_desc.p()) && current_desc.writable() {
                return just(false);
            }
        }
    }
    just(true)
}

impl JSReceiver {
    /// ES6 7.3.15
    /// 'level' must be SEALED or FROZEN.
    pub unsafe fn test_integrity_level(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Self>,
        level_: PropertyAttributes,
    ) -> Maybe<bool> {
        if !is_custom_elements_receiver_map(receiver.map()) {
            return JSObject::test_integrity_level(isolate, cast::<JSObject, Self, _, _>(receiver), level_);
        }
        generic_test_integrity_level(isolate, receiver, level_)
    }

    /// ES6 [[PreventExtensions]] (when passed kDontThrow)
    pub unsafe fn prevent_extensions(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if is_js_proxy_heap_object(object.deref().base) {
            return JSProxy::prevent_extensions(cast::<JSProxy, Self, _, _>(object), should_throw);
        }
        if is_wasm_object_heap_object(object.deref().base) {
            return_failure!(isolate, ShouldThrow::ThrowOnError, new_type_error(MessageTemplate::WasmObjectsAreOpaque));
        }
        // DCHECK(is_js_object(*object));
        JSObject::prevent_extensions(isolate, cast::<JSObject, Self, _, _>(object), should_throw)
    }

    pub unsafe fn is_extensible(isolate: Ptr<Isolate>, object: DirectHandle<Self>) -> Maybe<bool> {
        if is_js_proxy_heap_object(object.deref().base) {
            return JSProxy::is_extensible(cast::<JSProxy, Self, _, _>(object));
        }
        if is_wasm_object_heap_object(object.deref().base) {
            return just(false);
        }
        just(JSObject::is_extensible(isolate, cast::<JSObject, Self, _, _>(object)))
    }

    /// ES6 section 7.1.1 ToPrimitive
    pub unsafe fn to_primitive_direct_handle(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeDirectHandle<Object> {
        let mut exotic_to_prim = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(
            exotic_to_prim.p(),
            Object::get_method(
                isolate,
                receiver,
                DirectHandle::from_handle_symbol(isolate.factory().to_primitive_symbol())
            )
        );
        if !is_undefined_object(exotic_to_prim.deref_object()) {
            let mut hint_string = DirectHandle::<Object, Handle<Object>>::from_direct_handle(
                isolate.factory().to_primitive_hint_string(hint),
            );
            let mut result = DirectHandle::<Object, Handle<Object>>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_2!(
                result.p(),
                Execution::call(
                    isolate,
                    exotic_to_prim,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    Vector::with_data(hint_string.p(), 1)
                )
            );
            if is_primitive(result.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_2(result);
            }
            throw_new_error!(isolate, new_type_error(MessageTemplate::CannotConvertToPrimitive));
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
        isolate: Ptr<Isolate>,
        receiver: Handle_2<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeHandle<Object> {
        let mut exotic_to_prim = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(
            isolate,
            DirectHandle::from_handle(receiver),
            DirectHandle::from_handle_symbol(isolate.factory().to_primitive_symbol()),
        )
        .to_direct_handle_ptr(exotic_to_prim.p())
        {
            // DCHECK((isolate)->has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_undefined_object(exotic_to_prim.deref_object()) {
            let mut hint_string = DirectHandle::<Object, Handle<Object>>::from_direct_handle(
                isolate.factory().to_primitive_hint_string(hint),
            );
            let mut result = Handle::<Object>::new();
            if !Execution::call(
                isolate,
                exotic_to_prim,
                DirectHandle::from_handle_js_receiver(receiver),
                Vector::with_data(hint_string.p(), 1),
            )
            .to_2(result.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if is_primitive(result.deref_object()) {
                return MaybeHandle::from_handle_2(result);
            }
            throw_new_error_2!(isolate, new_type_error(MessageTemplate::CannotConvertToPrimitive));
        }
        Self::ordinary_to_primitive_handle(
            isolate,
            DirectHandle::from_handle(receiver),
            if matches!(hint, ToPrimitiveHint::String) {
                OrdinaryToPrimitiveHint::String
            } else {
                OrdinaryToPrimitiveHint::Number
            },
        )
    }

    /// ES6 section 7.1.1.1 OrdinaryToPrimitive
    pub unsafe fn ordinary_to_primitive_direct_handle(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Self>,
        hint: OrdinaryToPrimitiveHint,
    ) -> MaybeDirectHandle<Object> {
        let mut method_names = rt::room!([DirectHandle<String>; 2]);
        rt::construct_array(method_names.p().cast::<DirectHandle<String>>(), rt::len(method_names.p()), |e_1| {
            *e_1.m() = <DirectHandle<String>>::new()
        });
        match hint {
            OrdinaryToPrimitiveHint::Number => {
                method_names[0] =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().value_of_string());
                method_names[1] =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().to_string_string());
            }
            OrdinaryToPrimitiveHint::String => {
                method_names[0] =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().to_string_string());
                method_names[1] =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().value_of_string());
            }
        }
        for name in rt::values_in(method_names.p()) {
            let mut method = DirectHandle::<Object, Handle<Object>>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_2!(
                method.p(),
                Self::get_property(isolate, receiver, DirectHandle::from_direct_handle(name))
            );
            if is_callable(method.deref_object()) {
                let mut result = DirectHandle::<Object, Handle<Object>>::new();
                // DCHECK((isolate)->has_exception());
                assign_return_on_exception_2!(
                    result.p(),
                    Execution::call(
                        isolate,
                        method,
                        DirectHandle::from_direct_handle_js_receiver(receiver),
                        Vector::new()
                    )
                );
                if is_primitive(result.deref_object()) {
                    return MaybeDirectHandle::from_direct_handle_2(result);
                }
            }
        }
        throw_new_error!(isolate, new_type_error(MessageTemplate::CannotConvertToPrimitive));
    }

    pub unsafe fn ordinary_to_primitive_handle(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Self>,
        hint: OrdinaryToPrimitiveHint,
    ) -> MaybeHandle<Object> {
        let mut method_names = rt::room!([DirectHandle<String>; 2]);
        rt::construct_array(method_names.p().cast::<DirectHandle<String>>(), rt::len(method_names.p()), |e_1| {
            *e_1.m() = <DirectHandle<String>>::new()
        });
        match hint {
            OrdinaryToPrimitiveHint::Number => {
                method_names[0] =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().value_of_string());
                method_names[1] =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().to_string_string());
            }
            OrdinaryToPrimitiveHint::String => {
                method_names[0] =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().to_string_string());
                method_names[1] =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().value_of_string());
            }
        }
        for name in rt::values_in(method_names.p()) {
            let mut method = DirectHandle::<Object, Handle<Object>>::new();
            if !Self::get_property(isolate, receiver, DirectHandle::from_direct_handle(name))
                .to_direct_handle(method.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if is_callable(method.deref_object()) {
                let mut result = Handle::<Object>::new();
                if !Execution::call(
                    isolate,
                    method,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    Vector::new(),
                )
                .to_2(result.p())
                {
                    // DCHECK((isolate)->has_exception());
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
                if is_primitive(result.deref_object()) {
                    return MaybeHandle::from_handle_2(result);
                }
            }
        }
        throw_new_error_2!(isolate, new_type_error(MessageTemplate::CannotConvertToPrimitive));
    }
}

pub unsafe fn fast_get_own_values_or_entries(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    get_entries: bool,
    result: Ptr<Handle_2<FixedArray>>,
) -> Maybe<bool> {
    let map = <DirectHandle<Map>>::with_object(
        cast::<JSReceiver, JSReceiver, _, Tagged<JSReceiver>>(receiver.deref()).map(),
        isolate,
    );
    if !is_js_object_map(map.deref()) {
        return just(false);
    }
    if !map.only_has_simple_properties() {
        return just(false);
    }
    let object = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(receiver.deref()),
        isolate,
    );
    let descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
    let number_of_own_descriptors = map.number_of_own_descriptors() as u32;
    let number_of_own_elements = object.get_elements_accessor().get_capacity(object.deref(), object.elements());
    if number_of_own_elements.wrapping_add(number_of_own_descriptors as usize) > FixedArray::MAX_LENGTH as usize {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_range_error(MessageTemplate::InvalidArrayLength).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return nothing::<bool>();
    }
    // The static cast is safe after the range check right above.
    let values_or_entries = isolate.factory().new_fixed_array(
        number_of_own_descriptors.wrapping_add(number_of_own_elements as u32),
        AllocationType::Young,
        AllocationHint::new(),
    );
    let mut count: u32 = 0;
    if object.elements().base.base.ne(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base.base) {
        maybe_return!(
            object.get_elements_accessor().collect_values_or_entries(
                isolate,
                object,
                DirectHandle::from_handle(values_or_entries),
                number_of_own_elements as u32,
                get_entries,
                count.p(),
                ENUMERABLE_STRINGS
            ),
            nothing::<bool>()
        );
    }
    // We may have already lost stability, if collect_values_or_entries had
    // side-effects.
    let mut stable = map.deref().base.base.eq(object.map().base.base);
    if stable {
        descriptors.set_value_(map.instance_descriptors());
    }
    let range = InternalIndexRange::new(number_of_own_descriptors as usize);
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let index = begin.deref();
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            let next_key = <DirectHandle<Name>>::with_object(descriptors.get_key(index), isolate);
            if !is_string_heap_object(next_key.deref().base) {
                break 'next;
            }
            let mut prop_value = DirectHandle::<Object, Handle<Object>>::new();
            // Directly decode from the descriptor array if |from| did not change shape.
            if stable {
                // DCHECK_EQ(object->map(), *map);
                // DCHECK_EQ(*descriptors, map->instance_descriptors());
                let details = descriptors.get_details(index);
                if !details.is_enumerable() {
                    break 'next;
                }
                if matches!(details.kind(), PropertyKind::Data) {
                    if matches!(details.location(), PropertyLocation::Descriptor) {
                        prop_value = direct_handle_tagged::<Object, _, Handle<Object>>(
                            descriptors.get_strong_value(index),
                            isolate,
                        );
                    } else {
                        let representation = details.representation();
                        let field_index = FieldIndex::for_details(map.deref(), details);
                        prop_value = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(
                            JSObject::fast_property_at(isolate, object, representation, field_index),
                        );
                    }
                } else {
                    rt::local!(
                        it = LookupIterator::construct(
                            isolate,
                            DirectHandle::from_direct_handle_js_object(object),
                            next_key,
                            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                        )
                    );
                    rt::dcheck!(matches!(it.state(), LookupIteratorState::ACCESSOR));
                    assign_return_on_exception_5!(prop_value.p(), Object::get_property(it, false));
                    stable = object.map().base.base.eq(map.deref().base.base);
                    descriptors.set_value_(map.instance_descriptors());
                }
            } else {
                // If the map did change, do a slower lookup. We are still guaranteed that
                // the object has a simple shape, and that the key is a name.
                rt::local!(
                    it = LookupIterator::construct(
                        isolate,
                        DirectHandle::from_direct_handle_js_object(object),
                        next_key,
                        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                    )
                );
                if !it.is_found() {
                    break 'next;
                }
                rt::dcheck!(
                    matches!(it.state(), LookupIteratorState::DATA)
                        || matches!(it.state(), LookupIteratorState::ACCESSOR)
                );
                if !it.is_enumerable() {
                    break 'next;
                }
                assign_return_on_exception_5!(prop_value.p(), Object::get_property(it, false));
            }
            if get_entries {
                prop_value =
                    make_entry_pair_object(isolate, DirectHandle::from_direct_handle_name(next_key), prop_value);
            }
            values_or_entries.set_value(count, prop_value.deref_object(), DEFAULT_MODE);
            count = count.wrapping_add(1);
        }
        begin.inc();
    }
    // DCHECK_LE(count, values_or_entries->ulength().value());
    *result.m() = FixedArray::right_trim_or_empty_handle(isolate, values_or_entries, count);
    just(true)
}

pub unsafe fn get_own_values_or_entries(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSReceiver>,
    filter: PropertyFilter,
    try_fast_path: bool,
    get_entries: bool,
) -> MaybeDirectHandle<FixedArray> {
    let mut values_or_entries = Handle_2::<FixedArray>::new();
    if try_fast_path && filter == ENUMERABLE_STRINGS {
        let fast_values_or_entries =
            fast_get_own_values_or_entries(isolate, object, get_entries, values_or_entries.p());
        if fast_values_or_entries.is_nothing() {
            return MaybeDirectHandle::new();
        }
        if fast_values_or_entries.from_just() {
            return MaybeDirectHandle::from_handle::<FixedArray, _>(values_or_entries);
        }
    }
    let key_filter = filter & !ONLY_ENUMERABLE;
    let mut keys = <DirectHandle<FixedArray>>::new();
    if !KeyAccumulator::get_keys_isolate(
        isolate,
        object,
        KeyCollectionMode::OwnOnly,
        key_filter,
        GetKeysConversion::ConvertToString,
        false,
        false,
    )
    .to_direct_handle_direct_handle_ptr(keys.p())
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
    values_or_entries = isolate.factory().new_fixed_array(keys_len, AllocationType::Young, AllocationHint::new());
    let mut length: u32 = 0;
    for i in 0..keys_len {
        let key = <DirectHandle<Name>>::with_object(cast::<Name, Object, _, Tagged<Name>>(keys.get(i)), isolate);
        if (filter & ONLY_ENUMERABLE) as i32 != 0 {
            let mut descriptor = PropertyDescriptor::new();
            let did_get_descriptor = JSReceiver::get_own_property_descriptor_isolate(
                isolate,
                object,
                DirectHandle::from_direct_handle_name(key),
                descriptor.p(),
            );
            maybe_return!(did_get_descriptor, MaybeDirectHandle::<FixedArray>::new());
            if !did_get_descriptor.from_just() || !descriptor.enumerable() {
                continue;
            }
        }
        let mut value = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_on_exception_2!(
            value.p(),
            Object::get_property_or_element(isolate, DirectHandle::from_direct_handle_js_receiver(object), key)
        );
        if get_entries {
            let entry_storage = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                2,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            entry_storage.set_value(0, TaggedObject::from_tagged_impl(key.deref().base.base), DEFAULT_MODE);
            entry_storage.set_value(1, value.deref_object(), DEFAULT_MODE);
            value = DirectHandle::<Object, Handle<Object>>::from_handle_js_array(
                isolate.factory().new_js_array_with_elements_u32(
                    DirectHandle::from_direct_handle_fixed_array(entry_storage),
                    ElementsKind::PACKED_ELEMENTS,
                    2,
                    AllocationType::Young,
                ),
            );
        }
        values_or_entries.set_value(length, value.deref_object(), DEFAULT_MODE);
        length = length.wrapping_add(1);
    }
    // DCHECK_LE(length, values_or_entries->ulength().value());
    MaybeDirectHandle::from_handle::<FixedArray, _>(FixedArray::right_trim_or_empty_handle(
        isolate,
        values_or_entries,
        length,
    ))
}

impl JSReceiver {
    pub unsafe fn get_own_values(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        filter: PropertyFilter,
        try_fast_path: bool,
    ) -> MaybeDirectHandle<FixedArray> {
        get_own_values_or_entries(isolate, object, filter, try_fast_path, false)
    }

    pub unsafe fn get_own_entries(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        filter: PropertyFilter,
        try_fast_path: bool,
    ) -> MaybeDirectHandle<FixedArray> {
        get_own_values_or_entries(isolate, object, filter, try_fast_path, true)
    }

    pub unsafe fn set_prototype(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        value: DirectHandle<Object, Handle<Object>>,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if is_wasm_object_heap_object(object.deref().base) {
            return_failure_2!(isolate, should_throw, new_type_error(MessageTemplate::WasmObjectsAreOpaque));
        }
        if is_js_proxy_heap_object(object.deref().base) {
            if !is_js_receiver(value.deref_object()) && !is_null_object(value.deref_object()) {
                return_failure!(
                    isolate,
                    should_throw,
                    new_type_error_with_args_object_direct_handle(MessageTemplate::ProtoObjectOrNull, value)
                );
            }
            return JSProxy::set_prototype(
                isolate,
                cast::<JSProxy, Self, _, _>(object),
                cast::<JSPrototype, Object, _, _>(value),
                from_javascript,
                should_throw,
            );
        }
        JSObject::set_prototype(isolate, cast::<JSObject, Self, _, _>(object), value, from_javascript, should_throw)
    }

    pub unsafe fn has_proxy_in_prototype(&self, isolate: Ptr<Isolate>) -> bool {
        {
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    isolate,
                    Tagged::from_ptr(self.p()),
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !iter.is_at_end() {
                if is_js_proxy_heap_object(iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base) {
                    return true;
                }
                iter.advance_ignoring_proxies();
            }
        }
        false
    }

    /// TC39 "Dynamic Code Brand Checks"
    pub unsafe fn is_code_like(&self, isolate: Ptr<Isolate>) -> bool {
        let maybe_constructor = self.map().get_constructor();
        if !is_js_function(maybe_constructor) {
            return false;
        }
        if !cast::<JSFunction, Object, _, Tagged<JSFunction>>(maybe_constructor).shared().is_api_function() {
            return false;
        }
        let instance_template = TaggedObject::from_tagged_impl(
            cast::<JSFunction, Object, _, Tagged<JSFunction>>(maybe_constructor)
                .shared()
                .api_func_data()
                .get_instance_template()
                .base
                .base,
        );
        if is_undefined_object(instance_template) {
            return false;
        }
        cast::<ObjectTemplateInfo, Object, _, Tagged<ObjectTemplateInfo>>(instance_template).code_like()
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
        // DCHECK(IsConstructor(*constructor));
        // DCHECK(IsConstructor(*new_target));
        // DCHECK(!constructor->has_initial_map() ||
        //     !InstanceTypeChecker::is_js_function(constructor->initial_map()->instance_type()));
        let mut initial_map = <DirectHandle<Map>>::new();
        if !JSFunction::get_derived_map(isolate, constructor, new_target)
            .to_direct_handle_direct_handle_ptr(initial_map.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // DCHECK(!initial_map->is_dictionary_map());
        let result = isolate.factory().new_js_object_from_map(
            initial_map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(site),
            new_js_object_type,
        );
        MaybeHandle::from_handle(result)
    }

    pub unsafe fn new_with_map(
        isolate: Ptr<Isolate>,
        initial_map: DirectHandle<Map>,
        site: DirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> MaybeDirectHandle<Self> {
        // DCHECK(!initial_map->is_dictionary_map());
        let result = <DirectHandle<Self>>::from_handle(isolate.factory().new_js_object_from_map(
            initial_map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(site),
            new_js_object_type,
        ));
        MaybeDirectHandle::from_direct_handle(result)
    }

    /// 9.1.12 object_create ( proto [ , internalSlotsList ] )
    /// Notice: This is NOT 19.1.2.2 Object.create ( O, Properties )
    pub unsafe fn object_create(
        isolate: Ptr<Isolate>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) -> MaybeDirectHandle<Self> {
        // Generate the map with the specified {prototype} based on the Object
        // function's initial map from the current native context.
        let map = Map::get_object_create_map(isolate, prototype);
        // Actually allocate the object.
        MaybeDirectHandle::from_handle::<Self, _>(isolate.factory().new_fast_or_slow_js_object_from_map(map))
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
                DirectHandle::from_direct_handle_js_array(array),
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
                DirectHandle::from_direct_handle_js_array(array),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        let _cmp = matches!(it.state(), LookupIteratorState::ACCESSOR);
        rt::check!(_cmp, v8_fatal, c"LookupIterator::ACCESSOR == it.state()");
        it.is_read_only()
    }
}

impl JSObject {
    #[inline(never)]
    pub unsafe fn make_elements_writable(isolate: Ptr<Isolate>, object: DirectHandle<Self>) {
        let raw_elems = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(object.elements());
        let elems = <DirectHandle<FixedArray>>::with_object(raw_elems, isolate);
        let writable_elems = <DirectHandle<FixedArray>>::from_handle(isolate.factory().copy_fixed_array_with_map(
            elems,
            DirectHandle::from_handle(isolate.factory().fixed_array_map()),
            AllocationType::Young,
        ));
        object.set_elements(Tagged::from_tagged(writable_elems.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

/// For FATAL in JSObject::get_header_size
pub unsafe fn non_api_instance_type_to_string(instance_type: InstanceType) -> Ptr<i8> {
    rt::dcheck!(!is_js_api_object(instance_type));
    match instance_type {
        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => return c"INTERNALIZED_TWO_BYTE_STRING_TYPE".p(),
        instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            return c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p();
        }
        instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => return c"INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
        instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            return c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p();
        }
        instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            return c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p();
        }
        instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            return c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p();
        }
        instance_types::SEQ_TWO_BYTE_STRING_TYPE => return c"SEQ_TWO_BYTE_STRING_TYPE".p(),
        instance_types::CONS_TWO_BYTE_STRING_TYPE => return c"CONS_TWO_BYTE_STRING_TYPE".p(),
        instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => return c"EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
        instance_types::SLICED_TWO_BYTE_STRING_TYPE => return c"SLICED_TWO_BYTE_STRING_TYPE".p(),
        instance_types::THIN_TWO_BYTE_STRING_TYPE => return c"THIN_TWO_BYTE_STRING_TYPE".p(),
        instance_types::SEQ_ONE_BYTE_STRING_TYPE => return c"SEQ_ONE_BYTE_STRING_TYPE".p(),
        instance_types::CONS_ONE_BYTE_STRING_TYPE => return c"CONS_ONE_BYTE_STRING_TYPE".p(),
        instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => return c"EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
        instance_types::SLICED_ONE_BYTE_STRING_TYPE => return c"SLICED_ONE_BYTE_STRING_TYPE".p(),
        instance_types::THIN_ONE_BYTE_STRING_TYPE => return c"THIN_ONE_BYTE_STRING_TYPE".p(),
        instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => return c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
        instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => return c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
        instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => return c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".p(),
        instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => return c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
        instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => return c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".p(),
        instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => return c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
        instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            return c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p();
        }
        instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            return c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p();
        }
        instance_types::SYMBOL_TYPE => return c"SYMBOL_TYPE".p(),
        instance_types::BIG_INT_BASE_TYPE => return c"BIG_INT_BASE_TYPE".p(),
        instance_types::HEAP_NUMBER_TYPE => return c"HEAP_NUMBER_TYPE".p(),
        instance_types::ODDBALL_TYPE => return c"ODDBALL_TYPE".p(),
        instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => return c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".p(),
        instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => return c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".p(),
        instance_types::ASYNC_RESUME_TASK_TYPE => return c"ASYNC_RESUME_TASK_TYPE".p(),
        instance_types::CALLABLE_TASK_TYPE => return c"CALLABLE_TASK_TYPE".p(),
        instance_types::CALLBACK_TASK_TYPE => return c"CALLBACK_TASK_TYPE".p(),
        instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => return c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".p(),
        instance_types::LOAD_HANDLER_TYPE => return c"LOAD_HANDLER_TYPE".p(),
        instance_types::STORE_HANDLER_TYPE => return c"STORE_HANDLER_TYPE".p(),
        instance_types::ACCESS_CHECK_INFO_TYPE => return c"ACCESS_CHECK_INFO_TYPE".p(),
        instance_types::ACCESSOR_PAIR_TYPE => return c"ACCESSOR_PAIR_TYPE".p(),
        instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => return c"ALIASED_ARGUMENTS_ENTRY_TYPE".p(),
        instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => return c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".p(),
        instance_types::ASYNC_GENERATOR_REQUEST_TYPE => return c"ASYNC_GENERATOR_REQUEST_TYPE".p(),
        instance_types::BREAK_POINT_TYPE => return c"BREAK_POINT_TYPE".p(),
        instance_types::BREAK_POINT_INFO_TYPE => return c"BREAK_POINT_INFO_TYPE".p(),
        instance_types::BYTECODE_WRAPPER_TYPE => return c"BYTECODE_WRAPPER_TYPE".p(),
        instance_types::CALL_SITE_INFO_TYPE => return c"CALL_SITE_INFO_TYPE".p(),
        instance_types::CLASS_BOILERPLATE_TYPE => return c"CLASS_BOILERPLATE_TYPE".p(),
        instance_types::CLASS_POSITIONS_TYPE => return c"CLASS_POSITIONS_TYPE".p(),
        instance_types::CODE_WRAPPER_TYPE => return c"CODE_WRAPPER_TYPE".p(),
        instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => return c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".p(),
        instance_types::ENUM_CACHE_TYPE => return c"ENUM_CACHE_TYPE".p(),
        instance_types::ERROR_STACK_DATA_TYPE => return c"ERROR_STACK_DATA_TYPE".p(),
        instance_types::FEEDBACK_CELL_TYPE => return c"FEEDBACK_CELL_TYPE".p(),
        instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => return c"FOR_IN_ENUMERATOR_HOLDER_TYPE".p(),
        instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => return c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".p(),
        instance_types::MODULE_REQUEST_TYPE => return c"MODULE_REQUEST_TYPE".p(),
        instance_types::PROMISE_CAPABILITY_TYPE => return c"PROMISE_CAPABILITY_TYPE".p(),
        instance_types::PROMISE_REACTION_TYPE => return c"PROMISE_REACTION_TYPE".p(),
        instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => return c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".p(),
        instance_types::PROTOTYPE_INFO_TYPE => return c"PROTOTYPE_INFO_TYPE".p(),
        instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => return c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".p(),
        instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => return c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".p(),
        instance_types::REG_EXP_DATA_WRAPPER_TYPE => return c"REG_EXP_DATA_WRAPPER_TYPE".p(),
        instance_types::SCRIPT_TYPE => return c"SCRIPT_TYPE".p(),
        instance_types::SCRIPT_OR_MODULE_TYPE => return c"SCRIPT_OR_MODULE_TYPE".p(),
        instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => return c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".p(),
        instance_types::STACK_FRAME_INFO_TYPE => return c"STACK_FRAME_INFO_TYPE".p(),
        instance_types::STACK_TRACE_INFO_TYPE => return c"STACK_TRACE_INFO_TYPE".p(),
        instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => return c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".p(),
        instance_types::TUPLE2_TYPE => return c"TUPLE2_TYPE".p(),
        instance_types::WASM_EXCEPTION_TAG_TYPE => return c"WASM_EXCEPTION_TAG_TYPE".p(),
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
            return c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".p();
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            return c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".p();
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
            return c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".p();
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
            return c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".p();
        }
        instance_types::REG_EXP_DATA_TYPE => return c"REG_EXP_DATA_TYPE".p(),
        instance_types::ATOM_REG_EXP_DATA_TYPE => return c"ATOM_REG_EXP_DATA_TYPE".p(),
        instance_types::IR_REG_EXP_DATA_TYPE => return c"IR_REG_EXP_DATA_TYPE".p(),
        instance_types::WASM_FUNCTION_DATA_TYPE => return c"WASM_FUNCTION_DATA_TYPE".p(),
        instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => return c"WASM_CAPI_FUNCTION_DATA_TYPE".p(),
        instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => return c"WASM_EXPORTED_FUNCTION_DATA_TYPE".p(),
        instance_types::BYTECODE_ARRAY_TYPE => return c"BYTECODE_ARRAY_TYPE".p(),
        instance_types::CODE_TYPE => return c"CODE_TYPE".p(),
        instance_types::DEBUG_INFO_TYPE => return c"DEBUG_INFO_TYPE".p(),
        instance_types::INTERPRETER_DATA_TYPE => return c"INTERPRETER_DATA_TYPE".p(),
        instance_types::WASM_DISPATCH_TABLE_TYPE => return c"WASM_DISPATCH_TABLE_TYPE".p(),
        instance_types::WASM_INTERNAL_FUNCTION_TYPE => return c"WASM_INTERNAL_FUNCTION_TYPE".p(),
        instance_types::WASM_SUSPENDER_OBJECT_TYPE => return c"WASM_SUSPENDER_OBJECT_TYPE".p(),
        instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => return c"WASM_TRUSTED_INSTANCE_DATA_TYPE".p(),
        instance_types::PROTECTED_FIXED_ARRAY_TYPE => return c"PROTECTED_FIXED_ARRAY_TYPE".p(),
        instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => return c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".p(),
        instance_types::TRUSTED_BYTE_ARRAY_TYPE => return c"TRUSTED_BYTE_ARRAY_TYPE".p(),
        instance_types::TRUSTED_FIXED_ARRAY_TYPE => return c"TRUSTED_FIXED_ARRAY_TYPE".p(),
        instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => return c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".p(),
        instance_types::INSTRUCTION_STREAM_TYPE => return c"INSTRUCTION_STREAM_TYPE".p(),
        instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => return c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".p(),
        instance_types::TRUSTED_FOREIGN_TYPE => return c"TRUSTED_FOREIGN_TYPE".p(),
        instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => return c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".p(),
        instance_types::WASM_IMPORT_DATA_TYPE => return c"WASM_IMPORT_DATA_TYPE".p(),
        instance_types::MAP_TYPE => return c"MAP_TYPE".p(),
        instance_types::WASM_CUSTOM_MAP_TYPE => return c"WASM_CUSTOM_MAP_TYPE".p(),
        instance_types::FOREIGN_TYPE => return c"FOREIGN_TYPE".p(),
        instance_types::FIXED_ARRAY_TYPE => return c"FIXED_ARRAY_TYPE".p(),
        instance_types::HASH_TABLE_TYPE => return c"HASH_TABLE_TYPE".p(),
        instance_types::EPHEMERON_HASH_TABLE_TYPE => return c"EPHEMERON_HASH_TABLE_TYPE".p(),
        instance_types::GLOBAL_DICTIONARY_TYPE => return c"GLOBAL_DICTIONARY_TYPE".p(),
        instance_types::NAME_DICTIONARY_TYPE => return c"NAME_DICTIONARY_TYPE".p(),
        instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => return c"NAME_TO_INDEX_HASH_TABLE_TYPE".p(),
        instance_types::NUMBER_DICTIONARY_TYPE => return c"NUMBER_DICTIONARY_TYPE".p(),
        instance_types::REGISTERED_SYMBOL_TABLE_TYPE => return c"REGISTERED_SYMBOL_TABLE_TYPE".p(),
        instance_types::SIMPLE_NAME_DICTIONARY_TYPE => return c"SIMPLE_NAME_DICTIONARY_TYPE".p(),
        instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => return c"SIMPLE_NUMBER_DICTIONARY_TYPE".p(),
        instance_types::ORDERED_HASH_MAP_TYPE => return c"ORDERED_HASH_MAP_TYPE".p(),
        instance_types::ORDERED_HASH_SET_TYPE => return c"ORDERED_HASH_SET_TYPE".p(),
        instance_types::ORDERED_NAME_DICTIONARY_TYPE => return c"ORDERED_NAME_DICTIONARY_TYPE".p(),
        instance_types::WEAK_FIXED_ARRAY_TYPE => return c"WEAK_FIXED_ARRAY_TYPE".p(),
        instance_types::TRANSITION_ARRAY_TYPE => return c"TRANSITION_ARRAY_TYPE".p(),
        instance_types::BYTE_ARRAY_TYPE => return c"BYTE_ARRAY_TYPE".p(),
        instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => return c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".p(),
        instance_types::FIXED_DOUBLE_ARRAY_TYPE => return c"FIXED_DOUBLE_ARRAY_TYPE".p(),
        instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => return c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".p(),
        instance_types::REG_EXP_MATCH_INFO_TYPE => return c"REG_EXP_MATCH_INFO_TYPE".p(),
        instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => return c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".p(),
        instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => return c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".p(),
        instance_types::AWAIT_CONTEXT_TYPE => return c"AWAIT_CONTEXT_TYPE".p(),
        instance_types::BLOCK_CONTEXT_TYPE => return c"BLOCK_CONTEXT_TYPE".p(),
        instance_types::CATCH_CONTEXT_TYPE => return c"CATCH_CONTEXT_TYPE".p(),
        instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => return c"DEBUG_EVALUATE_CONTEXT_TYPE".p(),
        instance_types::EVAL_CONTEXT_TYPE => return c"EVAL_CONTEXT_TYPE".p(),
        instance_types::FUNCTION_CONTEXT_TYPE => return c"FUNCTION_CONTEXT_TYPE".p(),
        instance_types::MODULE_CONTEXT_TYPE => return c"MODULE_CONTEXT_TYPE".p(),
        instance_types::NATIVE_CONTEXT_TYPE => return c"NATIVE_CONTEXT_TYPE".p(),
        instance_types::SCRIPT_CONTEXT_TYPE => return c"SCRIPT_CONTEXT_TYPE".p(),
        instance_types::WITH_CONTEXT_TYPE => return c"WITH_CONTEXT_TYPE".p(),
        instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => return c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".p(),
        instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => return c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".p(),
        instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => return c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".p(),
        instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => return c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".p(),
        instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => return c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".p(),
        instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => return c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".p(),
        instance_types::TURBOFAN_BITSET_TYPE_TYPE => return c"TURBOFAN_BITSET_TYPE_TYPE".p(),
        instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => return c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".p(),
        instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
            return c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".p();
        }
        instance_types::TURBOFAN_RANGE_TYPE_TYPE => return c"TURBOFAN_RANGE_TYPE_TYPE".p(),
        instance_types::TURBOFAN_UNION_TYPE_TYPE => return c"TURBOFAN_UNION_TYPE_TYPE".p(),
        instance_types::SMALL_ORDERED_HASH_MAP_TYPE => return c"SMALL_ORDERED_HASH_MAP_TYPE".p(),
        instance_types::SMALL_ORDERED_HASH_SET_TYPE => return c"SMALL_ORDERED_HASH_SET_TYPE".p(),
        instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => return c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".p(),
        instance_types::FUNCTION_TEMPLATE_INFO_TYPE => return c"FUNCTION_TEMPLATE_INFO_TYPE".p(),
        instance_types::OBJECT_TEMPLATE_INFO_TYPE => return c"OBJECT_TEMPLATE_INFO_TYPE".p(),
        instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => return c"DICTIONARY_TEMPLATE_INFO_TYPE".p(),
        instance_types::SOURCE_TEXT_MODULE_TYPE => return c"SOURCE_TEXT_MODULE_TYPE".p(),
        instance_types::SYNTHETIC_MODULE_TYPE => return c"SYNTHETIC_MODULE_TYPE".p(),
        instance_types::ACCESSOR_INFO_TYPE => return c"ACCESSOR_INFO_TYPE".p(),
        instance_types::ALLOCATION_SITE_TYPE => return c"ALLOCATION_SITE_TYPE".p(),
        instance_types::ARRAY_LIST_TYPE => return c"ARRAY_LIST_TYPE".p(),
        instance_types::CELL_TYPE => return c"CELL_TYPE".p(),
        instance_types::CONTEXT_CELL_TYPE => return c"CONTEXT_CELL_TYPE".p(),
        instance_types::COVERAGE_INFO_TYPE => return c"COVERAGE_INFO_TYPE".p(),
        instance_types::CPP_GCMANAGED_BASE_TYPE => return c"CPP_GCMANAGED_BASE_TYPE".p(),
        instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => return c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".p(),
        instance_types::DESCRIPTOR_ARRAY_TYPE => return c"DESCRIPTOR_ARRAY_TYPE".p(),
        instance_types::DOUBLE_STRING_CACHE_TYPE => return c"DOUBLE_STRING_CACHE_TYPE".p(),
        instance_types::EMBEDDER_DATA_ARRAY_TYPE => return c"EMBEDDER_DATA_ARRAY_TYPE".p(),
        instance_types::FEEDBACK_METADATA_TYPE => return c"FEEDBACK_METADATA_TYPE".p(),
        instance_types::FEEDBACK_VECTOR_TYPE => return c"FEEDBACK_VECTOR_TYPE".p(),
        instance_types::FILLER_TYPE => return c"FILLER_TYPE".p(),
        instance_types::FREE_SPACE_TYPE => return c"FREE_SPACE_TYPE".p(),
        instance_types::HASH_SEED_WRAPPER_TYPE => return c"HASH_SEED_WRAPPER_TYPE".p(),
        instance_types::HOLE_TYPE => return c"HOLE_TYPE".p(),
        instance_types::INTERCEPTOR_INFO_TYPE => return c"INTERCEPTOR_INFO_TYPE".p(),
        instance_types::MEGA_DOM_HANDLER_TYPE => return c"MEGA_DOM_HANDLER_TYPE".p(),
        instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => return c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".p(),
        instance_types::PREPARSE_DATA_TYPE => return c"PREPARSE_DATA_TYPE".p(),
        instance_types::PROPERTY_ARRAY_TYPE => return c"PROPERTY_ARRAY_TYPE".p(),
        instance_types::PROPERTY_CELL_TYPE => return c"PROPERTY_CELL_TYPE".p(),
        instance_types::SCOPE_INFO_TYPE => return c"SCOPE_INFO_TYPE".p(),
        instance_types::SCRIPT_CONTEXT_TABLE_TYPE => return c"SCRIPT_CONTEXT_TABLE_TYPE".p(),
        instance_types::SHARED_FUNCTION_INFO_TYPE => return c"SHARED_FUNCTION_INFO_TYPE".p(),
        instance_types::SORT_STATE_TYPE => return c"SORT_STATE_TYPE".p(),
        instance_types::SWISS_NAME_DICTIONARY_TYPE => return c"SWISS_NAME_DICTIONARY_TYPE".p(),
        instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => return c"UNINITIALIZED_HEAP_NUMBER_TYPE".p(),
        instance_types::WASM_CONTINUATION_OBJECT_TYPE => return c"WASM_CONTINUATION_OBJECT_TYPE".p(),
        instance_types::WASM_FAST_API_CALL_DATA_TYPE => return c"WASM_FAST_API_CALL_DATA_TYPE".p(),
        instance_types::WASM_FUNC_REF_TYPE => return c"WASM_FUNC_REF_TYPE".p(),
        instance_types::WASM_NULL_TYPE => return c"WASM_NULL_TYPE".p(),
        instance_types::WASM_RESUME_DATA_TYPE => return c"WASM_RESUME_DATA_TYPE".p(),
        instance_types::WASM_STACK_OBJECT_TYPE => return c"WASM_STACK_OBJECT_TYPE".p(),
        instance_types::WASM_STRING_VIEW_ITER_TYPE => return c"WASM_STRING_VIEW_ITER_TYPE".p(),
        instance_types::WASM_TYPE_INFO_TYPE => return c"WASM_TYPE_INFO_TYPE".p(),
        instance_types::WEAK_ARRAY_LIST_TYPE => return c"WEAK_ARRAY_LIST_TYPE".p(),
        instance_types::WEAK_CELL_TYPE => return c"WEAK_CELL_TYPE".p(),
        instance_types::WASM_ARRAY_TYPE => return c"WASM_ARRAY_TYPE".p(),
        instance_types::WASM_STRUCT_TYPE => return c"WASM_STRUCT_TYPE".p(),
        instance_types::JS_PROXY_TYPE => return c"JS_PROXY_TYPE".p(),
        instance_types::JS_OBJECT_TYPE => return c"JS_OBJECT_TYPE".p(),
        instance_types::JS_MODULE_NAMESPACE_TYPE => return c"JS_MODULE_NAMESPACE_TYPE".p(),
        instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => return c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".p(),
        instance_types::JS_GLOBAL_OBJECT_TYPE => return c"JS_GLOBAL_OBJECT_TYPE".p(),
        instance_types::JS_GLOBAL_PROXY_TYPE => return c"JS_GLOBAL_PROXY_TYPE".p(),
        instance_types::JS_SPECIAL_API_OBJECT_TYPE => return c"JS_SPECIAL_API_OBJECT_TYPE".p(),
        instance_types::JS_PRIMITIVE_WRAPPER_TYPE => return c"JS_PRIMITIVE_WRAPPER_TYPE".p(),
        instance_types::JS_API_OBJECT_TYPE => return c"JS_API_OBJECT_TYPE".p(),
        instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE => return c"JS_LAST_DUMMY_API_OBJECT_TYPE".p(),
        instance_types::JS_DATA_VIEW_TYPE => return c"JS_DATA_VIEW_TYPE".p(),
        instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => return c"JS_RAB_GSAB_DATA_VIEW_TYPE".p(),
        instance_types::JS_TYPED_ARRAY_TYPE => return c"JS_TYPED_ARRAY_TYPE".p(),
        instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => return c"JS_DETACHED_TYPED_ARRAY_TYPE".p(),
        instance_types::JS_ARRAY_BUFFER_TYPE => return c"JS_ARRAY_BUFFER_TYPE".p(),
        instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => return c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".p(),
        instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE => return c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".p(),
        instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            return c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".p();
        }
        instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::JS_ARRAY_CONSTRUCTOR_TYPE => return c"JS_ARRAY_CONSTRUCTOR_TYPE".p(),
        instance_types::JS_PROMISE_CONSTRUCTOR_TYPE => return c"JS_PROMISE_CONSTRUCTOR_TYPE".p(),
        instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE => return c"JS_REG_EXP_CONSTRUCTOR_TYPE".p(),
        instance_types::JS_CLASS_CONSTRUCTOR_TYPE => return c"JS_CLASS_CONSTRUCTOR_TYPE".p(),
        instance_types::JS_BOUND_FUNCTION_TYPE => return c"JS_BOUND_FUNCTION_TYPE".p(),
        instance_types::JS_WRAPPED_FUNCTION_TYPE => return c"JS_WRAPPED_FUNCTION_TYPE".p(),
        instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE => return c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".p(),
        instance_types::JS_ITERATOR_PROTOTYPE_TYPE => return c"JS_ITERATOR_PROTOTYPE_TYPE".p(),
        instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE => return c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".p(),
        instance_types::JS_OBJECT_PROTOTYPE_TYPE => return c"JS_OBJECT_PROTOTYPE_TYPE".p(),
        instance_types::JS_PROMISE_PROTOTYPE_TYPE => return c"JS_PROMISE_PROTOTYPE_TYPE".p(),
        instance_types::JS_REG_EXP_PROTOTYPE_TYPE => return c"JS_REG_EXP_PROTOTYPE_TYPE".p(),
        instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE => return c"JS_SET_ITERATOR_PROTOTYPE_TYPE".p(),
        instance_types::JS_SET_PROTOTYPE_TYPE => return c"JS_SET_PROTOTYPE_TYPE".p(),
        instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE => return c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".p(),
        instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE => return c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".p(),
        instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => return c"JS_ITERATOR_CONCAT_HELPER_TYPE".p(),
        instance_types::JS_ITERATOR_DROP_HELPER_TYPE => return c"JS_ITERATOR_DROP_HELPER_TYPE".p(),
        instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => return c"JS_ITERATOR_FILTER_HELPER_TYPE".p(),
        instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => return c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".p(),
        instance_types::JS_ITERATOR_MAP_HELPER_TYPE => return c"JS_ITERATOR_MAP_HELPER_TYPE".p(),
        instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => return c"JS_ITERATOR_TAKE_HELPER_TYPE".p(),
        instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => return c"JS_ITERATOR_ZIP_HELPER_TYPE".p(),
        instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => return c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".p(),
        instance_types::JS_MAP_KEY_ITERATOR_TYPE => return c"JS_MAP_KEY_ITERATOR_TYPE".p(),
        instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => return c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".p(),
        instance_types::JS_MAP_VALUE_ITERATOR_TYPE => return c"JS_MAP_VALUE_ITERATOR_TYPE".p(),
        instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => return c"JS_SET_KEY_VALUE_ITERATOR_TYPE".p(),
        instance_types::JS_SET_VALUE_ITERATOR_TYPE => return c"JS_SET_VALUE_ITERATOR_TYPE".p(),
        instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => return c"JS_DISPOSABLE_STACK_BASE_TYPE".p(),
        instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => return c"JS_ASYNC_DISPOSABLE_STACK_TYPE".p(),
        instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => return c"JS_SYNC_DISPOSABLE_STACK_TYPE".p(),
        instance_types::JS_GENERATOR_OBJECT_TYPE => return c"JS_GENERATOR_OBJECT_TYPE".p(),
        instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => return c"JS_ASYNC_FUNCTION_OBJECT_TYPE".p(),
        instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => return c"JS_ASYNC_GENERATOR_OBJECT_TYPE".p(),
        instance_types::JS_MAP_TYPE => return c"JS_MAP_TYPE".p(),
        instance_types::JS_SET_TYPE => return c"JS_SET_TYPE".p(),
        instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => return c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".p(),
        instance_types::JS_PROMISE_TYPE => return c"JS_PROMISE_TYPE".p(),
        instance_types::JS_WEAK_MAP_TYPE => return c"JS_WEAK_MAP_TYPE".p(),
        instance_types::JS_WEAK_SET_TYPE => return c"JS_WEAK_SET_TYPE".p(),
        instance_types::JS_ARGUMENTS_OBJECT_TYPE => return c"JS_ARGUMENTS_OBJECT_TYPE".p(),
        instance_types::JS_ARRAY_TYPE => return c"JS_ARRAY_TYPE".p(),
        instance_types::JS_ARRAY_ITERATOR_TYPE => return c"JS_ARRAY_ITERATOR_TYPE".p(),
        instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => return c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".p(),
        instance_types::JS_COLLATOR_TYPE => return c"JS_COLLATOR_TYPE".p(),
        instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE => return c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".p(),
        instance_types::JS_DATE_TYPE => return c"JS_DATE_TYPE".p(),
        instance_types::JS_DATE_TIME_FORMAT_TYPE => return c"JS_DATE_TIME_FORMAT_TYPE".p(),
        instance_types::JS_DISPLAY_NAMES_TYPE => return c"JS_DISPLAY_NAMES_TYPE".p(),
        instance_types::JS_DURATION_FORMAT_TYPE => return c"JS_DURATION_FORMAT_TYPE".p(),
        instance_types::JS_ERROR_TYPE => return c"JS_ERROR_TYPE".p(),
        instance_types::JS_EXTERNAL_OBJECT_TYPE => return c"JS_EXTERNAL_OBJECT_TYPE".p(),
        instance_types::JS_FINALIZATION_REGISTRY_TYPE => return c"JS_FINALIZATION_REGISTRY_TYPE".p(),
        instance_types::JS_LIST_FORMAT_TYPE => return c"JS_LIST_FORMAT_TYPE".p(),
        instance_types::JS_LOCALE_TYPE => return c"JS_LOCALE_TYPE".p(),
        instance_types::JS_MESSAGE_OBJECT_TYPE => return c"JS_MESSAGE_OBJECT_TYPE".p(),
        instance_types::JS_NUMBER_FORMAT_TYPE => return c"JS_NUMBER_FORMAT_TYPE".p(),
        instance_types::JS_PLURAL_RULES_TYPE => return c"JS_PLURAL_RULES_TYPE".p(),
        instance_types::JS_RAW_JSON_TYPE => return c"JS_RAW_JSON_TYPE".p(),
        instance_types::JS_REG_EXP_TYPE => return c"JS_REG_EXP_TYPE".p(),
        instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => return c"JS_REG_EXP_STRING_ITERATOR_TYPE".p(),
        instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => return c"JS_RELATIVE_TIME_FORMAT_TYPE".p(),
        instance_types::JS_SEGMENT_ITERATOR_TYPE => return c"JS_SEGMENT_ITERATOR_TYPE".p(),
        instance_types::JS_SEGMENTER_TYPE => return c"JS_SEGMENTER_TYPE".p(),
        instance_types::JS_SEGMENTS_TYPE => return c"JS_SEGMENTS_TYPE".p(),
        instance_types::JS_SHADOW_REALM_TYPE => return c"JS_SHADOW_REALM_TYPE".p(),
        instance_types::JS_STRING_ITERATOR_TYPE => return c"JS_STRING_ITERATOR_TYPE".p(),
        instance_types::JS_TEMPORAL_DURATION_TYPE => return c"JS_TEMPORAL_DURATION_TYPE".p(),
        instance_types::JS_TEMPORAL_INSTANT_TYPE => return c"JS_TEMPORAL_INSTANT_TYPE".p(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => return c"JS_TEMPORAL_PLAIN_DATE_TYPE".p(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => return c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".p(),
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => return c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".p(),
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => return c"JS_TEMPORAL_PLAIN_TIME_TYPE".p(),
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => return c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".p(),
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => return c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".p(),
        instance_types::JS_V8_BREAK_ITERATOR_TYPE => return c"JS_V8_BREAK_ITERATOR_TYPE".p(),
        instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => return c"JS_VALID_ITERATOR_WRAPPER_TYPE".p(),
        instance_types::JS_WEAK_REF_TYPE => return c"JS_WEAK_REF_TYPE".p(),
        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => return c"WASM_CUSTOM_MAP_WRAPPER_TYPE".p(),
        instance_types::WASM_EXCEPTION_PACKAGE_TYPE => return c"WASM_EXCEPTION_PACKAGE_TYPE".p(),
        instance_types::WASM_GLOBAL_OBJECT_TYPE => return c"WASM_GLOBAL_OBJECT_TYPE".p(),
        instance_types::WASM_INSTANCE_OBJECT_TYPE => return c"WASM_INSTANCE_OBJECT_TYPE".p(),
        instance_types::WASM_MEMORY_OBJECT_TYPE => return c"WASM_MEMORY_OBJECT_TYPE".p(),
        instance_types::WASM_MODULE_OBJECT_TYPE => return c"WASM_MODULE_OBJECT_TYPE".p(),
        instance_types::WASM_SUSPENDING_OBJECT_TYPE => return c"WASM_SUSPENDING_OBJECT_TYPE".p(),
        instance_types::WASM_TABLE_OBJECT_TYPE => return c"WASM_TABLE_OBJECT_TYPE".p(),
        instance_types::WASM_TAG_OBJECT_TYPE => return c"WASM_TAG_OBJECT_TYPE".p(),
        instance_types::WASM_VALUE_OBJECT_TYPE => return c"WASM_VALUE_OBJECT_TYPE".p(),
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
                fatal!(c"unexpected instance type: %s\n".p(), non_api_instance_type_to_string(type_))
            }
        }
    }

    // LINT.ThenChange()

    /// Used from Object::get_property().
    pub unsafe fn get_property_with_failed_access_check(it: Ptr<LookupIterator>) -> MaybeHandle<JSAny> {
        let isolate = it.isolate();
        let checked = it.get_holder::<Self, Handle_2<Self>>();
        let interceptor = it.get_interceptor_for_failed_access_check();
        if !interceptor.is_null() {
            let mut result = Handle::<JSAny>::new();
            let mut done = false;
            if !get_property_with_interceptor_internal(it, interceptor, done.p()).to_2(result.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if done {
                return MaybeHandle::from_handle_2(result);
            }
        }
        // Cross-Origin [[Get]] of Well-Known Symbols does not throw, and returns
        // undefined.
        let name = it.get_name();
        if is_symbol_heap_object(name.deref().base)
            && cast::<Symbol, Name, _, Tagged<Symbol>>(name.deref()).is_well_known_symbol()
        {
            return MaybeHandle::from_handle(it.factory().undefined_value());
        }
        return_on_exception_2!(isolate.report_failed_access_check(checked));
        unreachable!()
    }

    pub unsafe fn get_property_attributes_with_failed_access_check(it: Ptr<LookupIterator>) -> Maybe<u32> {
        let isolate = it.isolate();
        let checked = it.get_holder::<Self, Handle_2<Self>>();
        let interceptor = it.get_interceptor_for_failed_access_check();
        if !interceptor.is_null() {
            let result = get_property_attributes_with_interceptor_internal(it, interceptor);
            if isolate.has_exception() {
                return nothing::<PropertyAttributes>();
            }
            if result.from_maybe(Ptr::to(&mut ABSENT)) != ABSENT {
                return result;
            }
        }
        if isolate.report_failed_access_check(checked).is_empty() {
            return nothing::<PropertyAttributes>();
        }
        unreachable!()
    }

    pub unsafe fn set_property_with_failed_access_check(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Object, Handle<Object>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = it.isolate();
        let checked = it.get_holder::<Self, Handle_2<Self>>();
        let interceptor = it.get_interceptor_for_failed_access_check();
        if !interceptor.is_null() {
            let mut result = InterceptorResult::False;
            if !set_property_with_interceptor_internal(it, interceptor, should_throw, value).to(result.p()) {
                // An exception was thrown in the interceptor. Propagate.
                return nothing::<bool>();
            }
            match result {
                InterceptorResult::False => {
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error_with_2_args_js_any_direct_handle_name(
                            MessageTemplate::StrictCannotSetProperty,
                            it.get_name(),
                            it.get_receiver()
                        )
                    );
                }
                InterceptorResult::True => return just(true),
                InterceptorResult::NotIntercepted => {
                    // Fall through to report failed access check.
                }
            }
        }
        if isolate.report_failed_access_check(checked).is_empty() {
            return nothing::<bool>();
        }
        unreachable!()
    }

    /// Sets the property value in a normalized object given (key, value, details).
    /// Handles the special representation of JS global objects.
    pub unsafe fn set_normalized_property(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        mut details: PropertyDetails,
    ) -> Maybe<bool> {
        rt::dcheck!(!JSReceiver::has_fast_properties(&object));
        // DCHECK(is_unique_name(*name));
        let isolate = Isolate::Current();
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        let hash = name.hash();
        if is_js_global_object_heap_object(object.deref().base) {
            let global_obj = cast::<JSGlobalObject, Self, _, DirectHandle<JSGlobalObject>>(object);
            let mut dictionary =
                <DirectHandle<GlobalDictionary>>::with_object(global_obj.global_dictionary(ACQUIRE_LOAD), isolate);
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let entry = dictionary.find_entry_read_only_roots::<DirectHandle<Name>, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, GlobalDictionaryShape>(roots, name, hash as i32);
            if entry.is_not_found() {
                // DCHECK_IMPLIES(global_obj->map()->is_prototype_map(), !global_obj->map()->is_prototype_validity_cell_valid());
                let cell_type: PropertyCellType = if is_undefined_object(value.deref_object()) {
                    PropertyCellType::Undefined
                } else {
                    PropertyCellType::Constant
                };
                details = details.set_cell_type(cell_type);
                let cell = isolate.factory().new_property_cell(name, details, value, AllocationType::Old);
                if !BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::add::<
                    { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                    GlobalDictionaryShape,
                    GlobalDictionaryShape,
                    (),
                    0,
                    0,
                    0,
                    { MAX_CAPACITY_2 },
                >(
                    isolate, dictionary, name, DirectHandle::from_handle_property_cell(cell), details, Ptr::null()
                )
                .to(dictionary.p())
                {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
                global_obj.set_global_dictionary(
                    dictionary.deref(),
                    RELEASE_STORE,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                PropertyCell::prepare_for_and_set_value(isolate, dictionary, entry, value, details);
                // DCHECK_EQ(dictionary->cell_at(entry)->value(), *value);
            }
        } else {
            let mut dictionary = <DirectHandle<NameDictionary>>::with_object(object.property_dictionary(), isolate);
            let entry = dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, name);
            if entry.is_not_found() {
                // DCHECK_IMPLIES(object->map()->is_prototype_map(), !object->map()->is_prototype_validity_cell_valid());
                if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    BaseShape<DirectHandle<Name>>,
                    BaseDictionaryShape<DirectHandle<Name>>,
                    NameDictionaryShape,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionary::ENTRY_DETAILS_INDEX },
                    { MAX_CAPACITY },
                >(isolate, dictionary, name, value, details, Ptr::null())
                .to(dictionary.p())
                {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
                object.set_properties(TaggedUnion::from_tagged(dictionary.deref()));
            } else {
                let original_details = dictionary.details_at_name_dictionary(entry);
                let enumeration_index = original_details.dictionary_index();
                rt::dcheck!(enumeration_index > 0);
                details = details.set_index(enumeration_index);
                dictionary.set_entry::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }, { HAS_DETAILS }, BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, TaggedObject::from_tagged_impl(name.deref().base.base), value.deref_object(), details);
            }
            // TODO(pthier): Add flags to swiss dictionaries.
            if name.is_interesting(isolate) {
                dictionary.set_may_have_interesting_properties(true);
            }
        }
        just(true)
    }

    pub unsafe fn set_normalized_element(
        object: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) {
        // DCHECK_EQ(object->get_elements_kind(), DICTIONARY_ELEMENTS);
        let isolate = Isolate::Current();
        let mut dictionary = <DirectHandle<NumberDictionary>>::with_object(
            cast::<NumberDictionary, FixedArrayBase, _, Tagged<NumberDictionary>>(object.elements()),
            isolate,
        );
        dictionary = NumberDictionary::set_direct_handle(isolate, dictionary, index, value, object, details);
        object.set_elements(Tagged::from_tagged(dictionary.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Dispatched behavior.
    pub unsafe fn js_object_short_print(&self, accumulator: Ptr<StringStream>) {
        match self.map().instance_type() {
            instance_types::JS_ARRAY_TYPE => {
                let length: f64 = if is_undefined_object(
                    cast_ptr::<JSArray, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).length().base,
                ) {
                    0.0
                } else {
                    Object::number_value(
                        cast_ptr::<JSArray, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).length(),
                    )
                };
                (*accumulator).add_with_args_string_view_u32(string_view::of(c"<JSArray[%u]>"), rt::f64_to_u32(length));
            }
            instance_types::JS_BOUND_FUNCTION_TYPE => {
                let bound_function =
                    cast_ptr::<JSBoundFunction, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
                (*accumulator).add(string_view::of(c"<JSBoundFunction"));
                (*accumulator).add_with_args::<Ptr<rt::c_void>>(
                    string_view::of(c" (BoundTargetFunction %p)>"),
                    Ptr::new(bound_function.bound_target_function().base.base.ptr() as *mut rt::c_void),
                );
            }
            instance_types::JS_WEAK_MAP_TYPE => {
                (*accumulator).add(string_view::of(c"<JSWeakMap>"));
            }
            instance_types::JS_WEAK_SET_TYPE => {
                (*accumulator).add(string_view::of(c"<JSWeakSet>"));
            }
            instance_types::JS_REG_EXP_TYPE => {
                let isolate = Isolate::Current();
                (*accumulator).add(string_view::of(c"<JSRegExp"));
                let regexp = cast_ptr::<JSRegExp, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
                (*accumulator).add(string_view::of(c" "));
                cast::<String, String, _, Tagged<String>>(regexp.source(IsolateForSandbox::from_isolate(isolate)))
                    .string_short_print(accumulator);
                (*accumulator).add(string_view::of(c">"));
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
                let function = cast_ptr::<JSFunction, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
                rt::scoped!(
                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                    fun_name = function.shared().debug_name_c_str()
                );
                if *fun_name.index(0) != 0 {
                    (*accumulator).add(string_view::of(c"<JSFunction "));
                    (*accumulator).add(string_view::from_value(fun_name.get()));
                } else {
                    (*accumulator).add(string_view::of(c"<JSFunction"));
                }
                if V8_FLAGS.trace_file_names.to_value() {
                    let mut script = <Tagged<Script>>::new();
                    if try_cast::<
                        Script,
                        HeapObject,
                        _,
                        _,
                        CastTraitsImpl<Script>,
                        CastTraitsScript,
                        (),
                        _,
                        CastTraitsScript,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(function.shared().script(), script.p())
                    {
                        let source_name = script.name();
                        let mut str_ = <Tagged<String>>::new();
                        if try_cast::<
                            String,
                            Object,
                            _,
                            _,
                            CastTraitsImpl<String>,
                            CastTraitsString,
                            (),
                            _,
                            CastTraitsString,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(source_name, str_.p())
                        {
                            if str_.length() > 0 {
                                (*accumulator).add(string_view::of(c" <"));
                                accumulator.put_string(str_);
                                (*accumulator).add(string_view::of(c">"));
                            }
                        }
                    }
                }
                (*accumulator).add_with_args::<Ptr<rt::c_void>>(
                    string_view::of(c" (sfi = %p)"),
                    Ptr::new(function.shared().base.base.ptr() as *mut rt::c_void),
                );
                accumulator.put(b'>' as i8);
            }
            instance_types::JS_GENERATOR_OBJECT_TYPE => {
                (*accumulator).add(string_view::of(c"<JSGenerator>"));
            }
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => {
                (*accumulator).add(string_view::of(c"<JSAsyncFunctionObject>"));
            }
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => {
                (*accumulator).add(string_view::of(c"<JS AsyncGenerator>"));
            }
            instance_types::JS_MESSAGE_OBJECT_TYPE => {
                (*accumulator).add(string_view::of(c"<JSMessageObject>"));
            }
            instance_types::JS_EXTERNAL_OBJECT_TYPE => {
                (*accumulator).add(string_view::of(c"<JSExternalObject>"));
            }
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => {
                (*accumulator).add(string_view::of(c"<CppHeapExternalObject>"));
            }
            instance_types::CPP_GCMANAGED_BASE_TYPE => {
                (*accumulator).add(string_view::of(c"<CppGCManagedBase>"));
            }
            _ => {
                let map_of_this = self.map();
                let constructor = map_of_this.get_constructor();
                let mut printed = false;
                let is_global_proxy = is_heap_object::<JSGlobalProxy, CastTraitsJSGlobalProxy>(self.base.base.p());
                if is_js_function(constructor) {
                    let sfi = cast::<JSFunction, Object, _, Tagged<JSFunction>>(constructor).shared();
                    let constructor_name = sfi.name();
                    if constructor_name.length() > 0 {
                        (*accumulator).add(if is_global_proxy {
                            string_view::of(c"<GlobalObject ")
                        } else {
                            string_view::of(c"<")
                        });
                        accumulator.put_string(constructor_name);
                        (*accumulator).add_with_args_tagged::<Ptr<i8>, _, Map>(
                            string_view::of(c" %smap = %p"),
                            if map_of_this.is_deprecated() { c"deprecated-".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                            map_of_this,
                        );
                        printed = true;
                    }
                } else if is_function_template_info(constructor) {
                    (*accumulator).add(string_view::of(c"<RemoteObject>"));
                    printed = true;
                }
                if !printed {
                    (*accumulator).add(string_view::of(c"<JS"));
                    if is_global_proxy {
                        (*accumulator).add(string_view::of(c"GlobalProxy"));
                    } else if is_heap_object::<JSGlobalObject, CastTraitsJSGlobalObject>(self.base.base.p()) {
                        (*accumulator).add(string_view::of(c"GlobalObject"));
                    } else {
                        (*accumulator).add(string_view::of(c"Object"));
                    }
                }
                if is_heap_object::<JSPrimitiveWrapper, CastTraitsJSPrimitiveWrapper>(self.base.base.p()) {
                    (*accumulator).add(string_view::of(c" value = "));
                    short_print_string_stream(
                        cast_ptr::<JSPrimitiveWrapper, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                            .value()
                            .base,
                        accumulator,
                    );
                }
                accumulator.put(b'>' as i8);
            }
        }
    }

    pub unsafe fn print_elements_transition(
        file: Ptr<IOFILE>,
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
                            print_str(os.cast(), c"elements transition [".p()),
                            elements_kind_to_string(from_kind),
                        ),
                        c" -> ".p(),
                    ),
                    elements_kind_to_string(to_kind),
                ),
                c"] in ".p(),
            );
            JavaScriptFrame::print_top(Isolate::Current(), file, false, true);
            printf_io_file(file, c" for ".p(), rt::va!());
            short_print(object.deref().base.base, file);
            printf_io_file(file, c" from ".p(), rt::va!());
            short_print(from_elements.deref().base.base, file);
            printf_io_file(file, c" to ".p(), rt::va!());
            short_print(to_elements.deref().base.base, file);
            printf_io_file(file, c"\n".p(), rt::va!());
        }
    }

    pub unsafe fn print_instance_migration(&self, file: Ptr<IOFILE>, original_map: Tagged<Map>, new_map: Tagged<Map>) {
        if new_map.is_dictionary_map() {
            printf_io_file(file, c"[migrating to slow]\n".p(), rt::va!());
            return;
        }
        printf_io_file(file, c"[migrating]".p(), rt::va!());
        let o = original_map.instance_descriptors();
        let n = new_map.instance_descriptors();
        let range = original_map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let o_r = o.get_details(i).representation();
            let n_r = n.get_details(i).representation();
            let name = o.get_key(i);
            if is_string_heap_object(name.base) {
                cast::<String, Name, _, Tagged<String>>(name).print_on(file);
            } else {
                printf_io_file(file, c"{symbol %p}".p(), rt::va!(Ptr::new(name.base.base.ptr() as *mut rt::c_void)));
            }
            if !o_r.equals(n_r) {
                printf_io_file(file, c":%s->%s ".p(), rt::va!(o_r.mnemonic(), n_r.mnemonic()));
            } else if matches!(o.get_details(i).location(), PropertyLocation::Descriptor)
                && matches!(n.get_details(i).location(), PropertyLocation::Field)
            {
                printf_io_file(file, c" ".p(), rt::va!());
            }
            begin.inc();
        }
        if original_map.elements_kind() != new_map.elements_kind() {
            printf_io_file(
                file,
                c"elements_kind[%i->%i]".p(),
                rt::va!(original_map.elements_kind() as i32, new_map.elements_kind() as i32),
            );
        }
        printf_io_file(file, c"\n".p(), rt::va!());
    }

    pub unsafe fn is_unmodified_api_object(o: FullObjectSlot) -> bool {
        let object = o.deref();
        if HeapObject::is_smi_object(object) {
            return false;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        let map = heap_object.map();
        if !is_js_object_map_(map) {
            return false;
        }
        if !Self::is_droppable_api_object(map) {
            return false;
        }
        let maybe_constructor = map.get_constructor();
        if !is_js_function(maybe_constructor) {
            return false;
        }
        let js_object = cast::<Self, Object, _, Tagged<Self>>(object);
        if *Ptr::to(&mut js_object.elements().ulength()).value_move() != 0 {
            return false;
        }
        // Check that the object is not a key in a WeakMap (over-approximation).
        if !is_undefined_object(js_object.get_identity_hash()) {
            return false;
        }
        let constructor = cast::<JSFunction, Object, _, Tagged<JSFunction>>(maybe_constructor);
        constructor.initial_map().base.base.eq(map.base.base)
    }

    pub unsafe fn update_prototype_user_registration(
        old_map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        isolate: Ptr<Isolate>,
    ) {
        // DCHECK(old_map->is_prototype_map());
        // DCHECK(new_map->is_prototype_map());
        let was_registered = Self::unregister_prototype_user(old_map, isolate);
        if old_map.map().base.base.ne(new_map.map().base.base) {
            // Only JSGlobalProxy maps can change their meta_map (upon navigation,
            // detachment, or remote context reinitialization). Clear the cached
            // object_create_map so it is not reused across native contexts.
            // DCHECK(is_js_global_proxy_map(*old_map));
            // DCHECK(is_js_global_proxy_map(*new_map));
            let mut proto_info = <Tagged<PrototypeInfo>>::new();
            if old_map.try_get_prototype_info(proto_info.p()) {
                proto_info.clear_object_create_map();
            }
        }
        new_map.set_prototype_info(old_map.prototype_info(), RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        old_map.set_prototype_info(
            TaggedUnionPrototypeInfo::from_tagged_smi(Smi::zero()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if V8_FLAGS.trace_prototype_users.to_value() {
            printf(
                c"Moving prototype_info %p from map %p to map %p.\n".p(),
                rt::va!(
                    Ptr::new(new_map.prototype_info().base.base.ptr() as *mut rt::c_void),
                    Ptr::new(old_map.ptr() as *mut rt::c_void),
                    Ptr::new(new_map.ptr() as *mut rt::c_void)
                ),
            );
        }
        if was_registered {
            if new_map.has_prototype_info() {
                // The new map isn't registered with its prototype yet; reflect this fact
                // in the PrototypeInfo it just inherited from the old map.
                cast::<PrototypeInfo, Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, _, Tagged<PrototypeInfo>>(new_map.prototype_info()).set_registry_slot(PrototypeInfo::UNREGISTERED);
            }
            Self::lazy_register_prototype_user(new_map, isolate);
        }
    }

    /// Updates prototype chain tracking information when an object changes its
    /// map from |old_map| to |new_map|.
    pub unsafe fn notify_map_change(old_map: DirectHandle<Map>, new_map: DirectHandle<Map>, isolate: Ptr<Isolate>) {
        if !old_map.is_prototype_map() {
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
pub unsafe fn migrate_fast_to_fast(isolate: Ptr<Isolate>, object: DirectHandle<JSObject>, new_map: DirectHandle<Map>) {
    let old_map = <DirectHandle<Map>>::with_object(object.map(), isolate);
    // In case of a regular transition.
    if new_map.get_back_pointer().base.eq(old_map.deref().base.base) {
        // If the map does not add named properties, simply set the map.
        if old_map.number_of_own_descriptors() == new_map.number_of_own_descriptors() {
            object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
            return;
        }
        // If the map adds a new Descriptor property, simply set the map.
        let details = new_map.get_last_descriptor_details();
        if matches!(details.location(), PropertyLocation::Descriptor) {
            object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
            return;
        }
        // Check if we still have space in the {object}, in which case we
        // can also simply set the map (modulo a special case for mutable
        // double boxes).
        let index = FieldIndex::for_details(new_map.deref(), details);
        if index.is_inobject()
            || (index.outobject_array_index() as u32) < *Ptr::to(&mut object.property_array().length()).value_move()
        {
            // Allocate HeapNumbers for double fields.
            if index.is_double() {
                let mut value = isolate.factory().new_uninitialized_heap_number();
                object.fast_property_at_put(
                    index,
                    TaggedObject::from_tagged_impl(value.deref().base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
            return;
        }
        // This migration is a transition from a map that has run out of property
        // space. Extend the backing store.
        let grow_by = new_map.unused_property_fields().wrapping_add(1);
        let old_storage = <DirectHandle<PropertyArray>>::with_object(object.property_array(), isolate);
        rt::dcheck!(grow_by >= 0);
        let new_storage = isolate.factory().copy_property_array_and_grow(old_storage, grow_by as u32);
        // Properly initialize newly added property.
        let mut value: DirectHandle<Object, Handle<Object>> = if details.representation().is_double() {
            DirectHandle::<Object, Handle<Object>>::from_handle_uninitialized_heap_number(
                isolate.factory().new_uninitialized_heap_number(),
            )
        } else {
            DirectHandle::<Object, Handle<Object>>::from_handle_uninitialized_hole(
                isolate.factory().uninitialized_value(),
            )
        };
        rt::dcheck!(matches!(details.location(), PropertyLocation::Field));
        rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
        rt::dcheck!(!index.is_inobject()); // Must be a backing store index.
        new_storage.set(index.outobject_array_index(), value.deref_object());
        // From here on we cannot fail and we shouldn't GC anymore.
        // Set the new property value and do the map transition.
        object.set_properties(TaggedUnion::from_tagged(new_storage.deref()));
        object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
        return;
    }
    let mut old_number_of_fields: i32 = 0;
    let number_of_fields = new_map.number_of_fields(ConcurrencyMode::Synchronous);
    let inobject = new_map.get_in_object_properties();
    let unused = new_map.unused_property_fields();
    // Nothing to do if no functions were converted to fields and no smis were
    // converted to doubles.
    if !old_map.instances_need_rewriting_i32(
        new_map.deref(),
        number_of_fields,
        inobject,
        unused,
        old_number_of_fields.p(),
        ConcurrencyMode::Synchronous,
    ) {
        object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
        return;
    }
    let total_size = number_of_fields.wrapping_add(unused);
    let external = total_size.wrapping_sub(inobject);
    rt::dcheck!(external >= 0);
    let array = isolate.factory().new_property_array(external as u32, AllocationType::Young);
    // We use this array to temporarily store the inobject properties.
    rt::dcheck!(inobject >= 0);
    let inobject_props = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        inobject as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let old_descriptors = <DirectHandle<DescriptorArray>>::with_object(old_map.instance_descriptors(), isolate);
    let new_descriptors = <DirectHandle<DescriptorArray>>::with_object(new_map.instance_descriptors(), isolate);
    let old_nof = old_map.number_of_own_descriptors();
    let new_nof = new_map.number_of_own_descriptors();
    // This method only supports generalizing instances to at least the same
    // number of properties.
    rt::dcheck!(old_nof <= new_nof);
    let range = InternalIndexRange::new(old_nof as usize);
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let details = new_descriptors.get_details(i);
            if !matches!(details.location(), PropertyLocation::Field) {
                break 'next;
            }
            rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
            let old_details = old_descriptors.get_details(i);
            let old_representation = old_details.representation();
            let representation = details.representation();
            let mut value: Handle<UnionStringHoleUninitializedHeapNumber>;
            if matches!(old_details.location(), PropertyLocation::Descriptor) {
                if matches!(old_details.kind(), PropertyKind::Accessor) {
                    // In case of Accessor -> Data property reconfiguration, the property
                    // must already be prepared for data of certain type.
                    rt::dcheck!(!details.representation().is_none());
                    if details.representation().is_double() {
                        value = Handle::<UnionStringHoleUninitializedHeapNumber>::from_handle(
                            isolate.factory().new_uninitialized_heap_number(),
                        );
                    } else {
                        value = Handle::<UnionStringHoleUninitializedHeapNumber>::from_handle(
                            isolate.factory().uninitialized_value(),
                        );
                    }
                } else {
                    rt::dcheck!(matches!(old_details.kind(), PropertyKind::Data));
                    value = Handle::<UnionStringHoleUninitializedHeapNumber>::from_handle_js_any(handle(
                        cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(old_descriptors.get_strong_value(i)),
                        isolate,
                    ));
                    rt::dcheck!(!old_representation.is_double() && !representation.is_double());
                }
            } else {
                rt::dcheck!(matches!(old_details.location(), PropertyLocation::Field));
                let index = FieldIndex::for_details(old_map.deref(), old_details);
                value = Handle::<UnionStringHoleUninitializedHeapNumber>::from_handle_js_any(handle(
                    object.raw_fast_property_at(index),
                    isolate,
                ));
                if !old_representation.is_double() && representation.is_double() {
                    // DCHECK_IMPLIES(old_representation.is_none(), is_uninitialized_hole(*value));
                    value = Object::new_storage_for(isolate, value, representation);
                } else if old_representation.is_double() && !representation.is_double() {
                    if is_uninitialized_heap_number(value.deref().base) {
                        value = Handle::<UnionStringHoleUninitializedHeapNumber>::from_handle(
                            isolate.factory().uninitialized_value(),
                        );
                    } else {
                        value = Handle::<UnionStringHoleUninitializedHeapNumber>::from_handle_js_any(
                            Object::wrap_for_read_young(
                                isolate,
                                cast::<JSAny, UnionStringHoleUninitializedHeapNumber, _, _>(value),
                                old_representation,
                            ),
                        );
                    }
                }
            }
            // DCHECK(!(representation.is_double() && is_smi(*value)));
            let target_offset = new_descriptors.get_offset_in_words(i);
            if details.is_in_object() {
                let target_index = target_offset.wrapping_sub(new_map.get_in_object_properties_start_in_words() as i32);
                inobject_props.set_value(target_index as u32, value.deref().base, DEFAULT_MODE);
            } else {
                let target_index = PropertyArray::offset_in_words_to_index(target_offset);
                array.set(target_index, value.deref().base);
            }
        }
        begin.inc();
    }
    let range_2 = InternalIndexRange::with_max(old_nof as usize, new_nof as usize);
    let begin_2 = range_2.begin();
    let end_2 = range_2.end();
    while begin_2.ne(end_2) {
        'next: {
            let i = begin_2.deref();
            let details = new_descriptors.get_details(i);
            if !matches!(details.location(), PropertyLocation::Field) {
                break 'next;
            }
            rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
            let mut value: DirectHandle<Object, Handle<Object>> = if details.representation().is_double() {
                DirectHandle::<Object, Handle<Object>>::from_handle_uninitialized_heap_number(
                    isolate.factory().new_uninitialized_heap_number(),
                )
            } else {
                DirectHandle::<Object, Handle<Object>>::from_handle_uninitialized_hole(
                    isolate.factory().uninitialized_value(),
                )
            };
            let target_offset = new_descriptors.get_offset_in_words(i);
            if details.is_in_object() {
                let target_index = target_offset.wrapping_sub(new_map.get_in_object_properties_start_in_words() as i32);
                inobject_props.set_value(target_index as u32, value.deref_object(), DEFAULT_MODE);
            } else {
                let target_index = PropertyArray::offset_in_words_to_index(target_offset);
                array.set(target_index, value.deref_object());
            }
        }
        begin_2.inc();
    }
    // From here on we cannot fail and we shouldn't GC anymore.
    let heap = isolate.heap_mut();
    // Copy (real) inobject properties. If necessary, stop at number_of_fields to
    // avoid overwriting |one_pointer_filler_map|.
    let limit = inobject.min(number_of_fields);
    for i in 0..limit {
        let index = FieldIndex::for_property_index(new_map.deref(), i, Representation::tagged());
        let mut value = inobject_props.get(i as u32);
        object.fast_property_at_put(index, value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
    object.set_properties(TaggedUnion::from_tagged(array.deref()));
    // Create filler object past the new instance size.
    let old_instance_size = old_map.instance_size();
    let new_instance_size = new_map.instance_size();
    let instance_size_delta = old_instance_size.wrapping_sub(new_instance_size);
    rt::dcheck!(instance_size_delta >= 0);
    if instance_size_delta > 0 {
        heap.notify_object_size_change(
            object.deref().base,
            old_instance_size,
            new_instance_size,
            ClearRecordedSlots::new(true),
        );
    }
    // We are storing the new map using release store after creating a filler for
    // the left-over space to avoid races with the sweeper thread.
    object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
}

pub unsafe fn migrate_fast_to_slow(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    new_map: DirectHandle<Map>,
    expected_additional_properties: i32,
) {
    // The global object is always normalized.
    // DCHECK(!is_js_global_object(*object));
    // JSGlobalProxy must never be normalized
    // DCHECK(!is_js_global_proxy(*object));
    // DCHECK_IMPLIES(new_map->is_prototype_map(), !new_map->is_prototype_validity_cell_valid());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let map = <DirectHandle<Map>>::with_object(object.map(), isolate);
    // Allocate new content.
    let real_size = map.number_of_own_descriptors();
    let mut property_count = real_size;
    if expected_additional_properties > 0 {
        property_count = property_count.wrapping_add(expected_additional_properties);
    } else {
        // Make space for two more properties.
        let initial_capacity = NameDictionary::INITIAL_CAPACITY;
        property_count = property_count.wrapping_add(initial_capacity);
    }
    let mut dictionary = isolate.factory().new_name_dictionary(property_count);
    let descs = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
    let range = InternalIndexRange::new(real_size as usize);
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        let details = descs.get_details(i);
        let key = <DirectHandle<Name>>::with_object(descs.get_key(i), isolate);
        let mut value: DirectHandle<Object, Handle<Object>>;
        if matches!(details.location(), PropertyLocation::Field) {
            let index = FieldIndex::for_details(map.deref(), details);
            if matches!(details.kind(), PropertyKind::Data) {
                value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
                    object.raw_fast_property_at(index),
                    isolate,
                ));
                if details.representation().is_double() {
                    if is_uninitialized_heap_number(value.deref_object()) {
                        // This might happen when we are migrating a half-initialized
                        // object literal in order to replace this property with an
                        // accessor pair.
                        value = DirectHandle::<Object, Handle<Object>>::from_handle_uninitialized_hole(
                            isolate.factory().uninitialized_value(),
                        );
                    } else {
                        rt::dcheck!(is_heap_number(value.deref_object()));
                        let old_value = cast::<HeapNumber, Object, _, DirectHandle<HeapNumber>>(value).value();
                        value = DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(
                            isolate.factory().new_heap_number_young(old_value),
                        );
                    }
                }
            } else {
                rt::dcheck!(matches!(details.kind(), PropertyKind::Accessor));
                value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
                    object.raw_fast_property_at(index),
                    isolate,
                ));
            }
        } else {
            rt::dcheck!(matches!(details.location(), PropertyLocation::Descriptor));
            value = direct_handle_tagged::<Object, _, Handle<Object>>(descs.get_strong_value(i), isolate);
        }
        // DCHECK(!value.is_null());
        let constness = PropertyConstness::Mutable;
        let d = PropertyDetails::with_kind_and_constness(details.kind(), details.attributes(), constness, 0);
        dictionary = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
            { MAX_CAPACITY },
        >(isolate, dictionary, key, value, d, Ptr::null())
        .to_handle_checked();
        begin.inc();
    }
    // Copy the next enumeration index from instance descriptor.
    dictionary.set_next_enumeration_index(real_size.wrapping_add(1));
    // TODO(pthier): Add flags to swiss dictionaries.
    dictionary.set_may_have_interesting_properties(map.may_have_interesting_properties());
    // From here on we cannot fail and we shouldn't GC anymore.
    let heap = isolate.heap_mut();
    // Resize the object in the heap if necessary.
    let old_instance_size = map.instance_size();
    let new_instance_size = new_map.instance_size();
    let instance_size_delta = old_instance_size.wrapping_sub(new_instance_size);
    rt::dcheck!(instance_size_delta >= 0);
    if instance_size_delta > 0 {
        heap.notify_object_size_change(
            object.deref().base,
            old_instance_size,
            new_instance_size,
            ClearRecordedSlots::new(true),
        );
    }
    // We are storing the new map using release store after creating a filler for
    // the left-over space to avoid races with the sweeper thread.
    object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
    object.set_properties(TaggedUnion::from_tagged(dictionary.deref()));
    // Ensure that in-object space of slow-mode object does not contain random
    // garbage.
    let inobject_properties = new_map.get_in_object_properties();
    if inobject_properties != 0 {
        for i in 0..inobject_properties {
            let index = FieldIndex::for_property_index(new_map.deref(), i, Representation::tagged());
            object.fast_property_at_put(
                index,
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
}

impl JSObject {
    pub unsafe fn migrate_to_map(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        new_map: DirectHandle<Map>,
        expected_additional_properties: i32,
    ) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        if object.map().base.base.eq(new_map.deref().base.base) {
            return;
        }
        let old_map = <DirectHandle<Map>>::with_object(object.map(), isolate);
        Self::notify_map_change(old_map, new_map, isolate);
        if old_map.is_dictionary_map() {
            // For slow-to-fast migrations JSObject::migrate_slow_to_fast()
            // must be used instead.
            check!(new_map.is_dictionary_map(), c"new_map->is_dictionary_map()");
            // Slow-to-slow migration is trivial.
            object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
        } else if !new_map.is_dictionary_map() {
            migrate_fast_to_fast(isolate, object, new_map);
            if old_map.is_prototype_map() {
                // DCHECK(!old_map->is_stable());
                // DCHECK(new_map->is_stable());
                // DCHECK(new_map->owns_descriptors());
                // DCHECK(old_map->owns_descriptors());
                // Transfer ownership to the new map. Keep the descriptor pointer of the
                // old map intact because the concurrent marker might be iterating the
                // object with the old map.
                old_map.set_owns_descriptors(false);
                // DCHECK(old_map->is_abandoned_prototype_map());
                // Ensure that no transition was inserted for prototype migrations.
                // DCHECK_EQ(0, TransitionsAccessor(isolate, *old_map).number_of_transitions());
                // DCHECK(IsUndefined(new_map->get_back_pointer()));
                // DCHECK(object->map() != *old_map);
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
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        proto: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) {
        // object.__proto__ = proto;
        let old_map = <DirectHandle<Map>>::with_object(object.map(), isolate);
        let new_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            old_map,
            c"ForceSetPrototype".p(),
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
        isolate: Ptr<Isolate>,
        global_proxy: DirectHandle<Self>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
        constructor: DirectHandleFunctionTemplateInfo,
        reason: Ptr<i8>,
    ) {
        // NOTE: Turbofan's JSNativeContextSpecialization and Maglev depend on
        // detach_global or navigation causing a map change.
        let old_map = <DirectHandle<Map>>::with_object(global_proxy.map(), isolate);
        let new_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            old_map,
            reason,
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        // Detach the new map from the native context (by using the contextless
        // meta_map) before migrating so update_prototype_user_registration detects the
        // context change and clears the cached object_create_map in PrototypeInfo.
        new_map.set_map(isolate, Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).meta_map()));
        new_map.set_constructor(
            TaggedObject::from_tagged_impl(constructor.deref_2().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_isolate(isolate, new_map, prototype, true);
        JSObject::migrate_to_map(isolate, DirectHandle::from_direct_handle_js_global_proxy(global_proxy), new_map, 0);
    }
}

impl JSObject {
    // DCHECK_EQ(LookupIterator::INTERCEPTOR, it->state());
    pub unsafe fn set_property_with_interceptor(
        it: Ptr<LookupIterator>,
        should_throw: Maybe<ShouldThrow>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Maybe<InterceptorResult> {
        set_property_with_interceptor_internal(it, it.get_interceptor(), should_throw, value)
    }

    /// Returns a new map with all transitions dropped from the object's current
    /// map and the ElementsKind set.
    pub unsafe fn get_elements_transition_map(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        to_kind: ElementsKind,
    ) -> DirectHandle<Map> {
        let map = <DirectHandle<Map>>::with_object(object.map(), isolate);
        Map::transition_elements_to(isolate, map, to_kind)
    }

    /// Extend the receiver with a single fast property appeared first in the
    /// passed map. This also extends the property backing store if necessary.
    pub unsafe fn allocate_storage_for_map(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        mut map: DirectHandle<Map>,
    ) {
        // DCHECK(object->map()->get_in_object_properties() == map->get_in_object_properties());
        let obj_kind = object.map().elements_kind();
        let map_kind = map.elements_kind();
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
            rt::local!(t = MapUpdater::construct(isolate, map));
            map = t.reconfigure_elements_kind(to_kind);
        }
        let number_of_fields = map.number_of_fields(ConcurrencyMode::Synchronous);
        let inobject = map.get_in_object_properties();
        let unused = map.unused_property_fields();
        let total_size = number_of_fields.wrapping_add(unused);
        let external = total_size.wrapping_sub(inobject);
        // Allocate mutable double boxes if necessary. It is always necessary if we
        // have external properties, but is also necessary if we only have inobject
        // properties but don't unbox double fields.

        let descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
        rt::dcheck!(inobject >= 0);
        let storage = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            inobject as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        rt::dcheck!(external >= 0);
        let array = isolate.factory().new_property_array(external as u32, AllocationType::Young);
        let range = map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let details = descriptors.get_details(i);
                let representation = details.representation();
                if !representation.is_double() {
                    break 'next;
                }
                let index = FieldIndex::for_details(map.deref(), details);
                let box_ = isolate.factory().new_uninitialized_heap_number();
                if index.is_inobject() {
                    storage.set_value(
                        index.property_index() as u32,
                        TaggedObject::from_tagged_impl(box_.deref().base.base),
                        DEFAULT_MODE,
                    );
                } else {
                    array.set(index.outobject_array_index(), TaggedObject::from_tagged_impl(box_.deref().base.base));
                }
            }
            begin.inc();
        }
        object.set_properties(TaggedUnion::from_tagged(array.deref()));
        for i in 0..inobject {
            let index = FieldIndex::for_property_index(map.deref(), i, Representation::tagged());
            let value = storage.get(i as u32);
            object.fast_property_at_put(index, value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        object.set_map_isolate::<Isolate>(isolate, map.deref(), RELEASE_STORE);
    }

    /// Migrates the given object to a map whose field representations are the
    /// lowest upper bound of all known representations for that field.
    pub unsafe fn migrate_instance(isolate: Ptr<Isolate>, object: DirectHandle<Self>) {
        let original_map = Handle_2::with_object(object.map(), isolate);
        let map = Map::update(isolate, DirectHandle::from_handle(original_map));
        map.set_is_migration_target(true);
        Self::migrate_to_map(isolate, object, map, 0);
        if V8_FLAGS.trace_migration.to_value() {
            object.print_instance_migration(*stdout.p(), original_map.deref(), map.deref());
        }
    }

    /// Migrates the given object only if the target map is already available,
    /// or returns false if such a map is not yet available.
    pub unsafe fn try_migrate_instance(isolate: Ptr<Isolate>, object: DirectHandle<Self>) -> bool {
        rt::object!(no_deoptimization = DisallowDeoptimization::construct_with_isolate(isolate));
        let original_map = Handle_2::with_object(object.map(), isolate);
        let mut new_map = <DirectHandle<Map>>::new();
        if !Map::try_update(isolate, original_map).to_handle_direct_handle(new_map.p()) {
            return false;
        }
        Self::migrate_to_map(isolate, object, new_map, 0);
        if V8_FLAGS.trace_migration.to_value() && original_map.deref().base.base.ne(object.map().base.base) {
            object.print_instance_migration(*stdout.p(), original_map.deref(), object.map());
        }
        true
    }
}

pub unsafe fn try_fast_add_data_property(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object, Handle<Object>>,
    attributes: PropertyAttributes,
) -> bool {
    // DCHECK(is_unique_name(*name));
    if is_special_receiver_map(object.map()) {
        return false;
    }
    let map = Ptr::to(&mut TransitionsAccessor::new(isolate, object.map(), false)).search_transition(
        name.deref(),
        PropertyKind::Data,
        attributes,
    );
    if map.base.is_null() {
        return false;
    }
    // DCHECK(!map->is_dictionary_map());
    let mut new_map = <DirectHandle<Map>>::with_object(map, isolate);
    if map.is_deprecated() {
        new_map = Map::update(isolate, new_map);
        if new_map.is_dictionary_map() {
            return false;
        }
    }
    let descriptor = new_map.last_added();
    new_map = Map::prepare_for_data_property(isolate, new_map, descriptor, PropertyConstness::Const, value);
    if new_map.is_dictionary_map() {
        return false;
    }
    JSObject::migrate_to_map(isolate, object, new_map, 0);
    // TODO(leszeks): Avoid re-loading the property details, which we already
    // loaded in prepare_for_data_property.
    let details = new_map.instance_descriptors().get_details(descriptor);
    object.write_to_field(descriptor, details, value.deref_object());
    true
}

impl JSObject {
    pub unsafe fn add_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        mut name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) {
        name = isolate.factory().internalize_name_name_2(name);
        if try_fast_add_data_property(isolate, object, name, value, attributes) {
            return;
        }
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                name,
                DirectHandle::from_direct_handle_js_object(object),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        let _cmp = !matches!(it.state(), LookupIteratorState::ACCESS_CHECK);
        rt::check!(_cmp, v8_fatal, c"LookupIterator::ACCESS_CHECK != it.state()");
        check!(Object::add_data_property(it, value, attributes, just(ShouldThrow::ThrowOnError), StoreOrigin::Named, EnforceDefineSemantics::Set).is_just(), c"Object::AddDataProperty(&it, value, attributes, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
    }

    /// {name} must be a UTF-8 encoded, null-terminated string.
    pub unsafe fn add_property_str(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: Ptr<i8>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) {
        Self::add_property(
            isolate,
            object,
            DirectHandle::from_handle_string(isolate.factory().internalize_utf8_string(string_view::from_value(name))),
            value,
            attributes,
        );
    }

    /// Reconfigures a property to a data property with attributes, even if it is not
    /// reconfigurable.
    /// Requires a LookupIterator that does not look at the prototype chain beyond
    /// hidden prototypes.
    pub unsafe fn define_own_property_ignore_attributes_object(
        it: Ptr<LookupIterator>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
        should_throw: Maybe<ShouldThrow>,
        handling: AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
        store_origin: StoreOrigin,
        old_value: MaybeDirectHandle<Object>,
    ) -> Maybe<bool> {
        it.update_protector(MaybeDirectHandle::from_direct_handle_2(value), old_value);
        loop {
            match it.state() {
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
                    if !it.has_access() {
                        let isolate = it.isolate();
                        if isolate.report_failed_access_check(it.get_holder::<Self, Handle_2<Self>>()).is_empty() {
                            return nothing::<bool>();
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
                        descriptor.set_configurable((attributes & DONT_DELETE) == 0);
                        descriptor.set_enumerable((attributes & DONT_ENUM) == 0);
                        descriptor.set_writable((attributes & READ_ONLY) == 0);
                        descriptor.set_value(cast::<JSAny, Object, _, _>(value));
                        if !define_property_with_interceptor_internal(
                            it,
                            it.get_interceptor(),
                            should_throw,
                            descriptor.p(),
                        )
                        .to(result.p())
                        {
                            // An exception was thrown in the interceptor. Propagate.
                            return nothing::<bool>();
                        }
                    } else if matches!(handling, AccessorInfoHandling::DONT_FORCE_FIELD) {
                        if !Self::set_property_with_interceptor(it, should_throw, value).to(result.p()) {
                            // An exception was thrown in the interceptor. Propagate.
                            return nothing::<bool>();
                        }
                    } else {
                        result = InterceptorResult::NotIntercepted;
                    }
                    match result {
                        InterceptorResult::False => {
                            // Throw type_error if necessary in case the callback failed
                            // to define the property.
                            return Object::cannot_create_property(
                                it.isolate(),
                                it.get_receiver(),
                                DirectHandle::from_direct_handle_name(it.get_name()),
                                should_throw,
                            );
                        }
                        InterceptorResult::True => return just(true),
                        InterceptorResult::NotIntercepted => {
                            // Proceed lookup.
                        }
                    }
                    if matches!(semantics, EnforceDefineSemantics::Define) {
                        it.restart();
                        let can_define =
                            Self::check_if_can_define_as_configurable(it.isolate(), it, value, should_throw);
                        if can_define.is_nothing() || !can_define.from_just() {
                            return can_define;
                        }
                    }
                    // The interceptor declined to handle the operation, so proceed defining
                    // own property without the interceptor.
                    let isolate = it.isolate();
                    let receiver = it.get_receiver();
                    rt::local!(
                        own_lookup = LookupIterator::construct_with_key(
                            isolate,
                            receiver,
                            it.get_key(),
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
                        MaybeDirectHandle::new(),
                    );
                }
                LookupIteratorState::ACCESSOR => {
                    let accessors = LookupIterator::get_accessors(it.raw());
                    // Special handling for AccessorInfo, which behaves like a data
                    // property.
                    if is_accessor_info(accessors.deref_object())
                        && matches!(handling, AccessorInfoHandling::DONT_FORCE_FIELD)
                    {
                        let current_attributes = it.property_attributes();
                        // Ensure the context isn't changed after calling into accessors.
                        // Update the attributes before calling the setter. The setter may
                        // later change the shape of the property.
                        if current_attributes != attributes {
                            if it.transition_to_accessor_pair(accessors, attributes).is_empty() {
                                rt::dcheck!(it.isolate().has_exception());
                                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                            }
                        }
                        return Object::set_property_with_accessor(
                            it,
                            cast::<AccessorInfo, Object, _, _>(accessors),
                            value,
                            should_throw,
                        );
                    }
                    it.reconfigure_data_property(value, attributes);
                    return just(true);
                }
                LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                    return Object::redefine_incompatible_property(
                        it.isolate(),
                        DirectHandle::from_direct_handle_name(it.get_name()),
                        value,
                        should_throw,
                    );
                }
                LookupIteratorState::DATA => {
                    // Regular property update if the attributes match.
                    if it.property_attributes() == attributes {
                        return Object::set_data_property(it, value);
                    }
                    // The non-matching attribute case for JSTypedArrays has already been
                    // handled by JSTypedArray::define_own_property.
                    // DCHECK(!it->is_element() || !Cast<JSObject>(it->get_receiver()) ->has_typed_array_or_rab_gsab_typed_array_elements());
                    // Reconfigure the data property if the attributes mismatch.
                    it.reconfigure_data_property(value, attributes);
                    return just(true);
                }
                LookupIteratorState::NOT_FOUND => {
                    return Object::add_data_property(it, value, attributes, should_throw, store_origin, semantics);
                }
            }
            it.next();
        }
    }

    pub unsafe fn set_own_property_ignore_attributes(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        rt::dcheck!(!is_the_hole_object(value.deref_object()));
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                Isolate::Current(),
                DirectHandle::from_direct_handle_js_object(object),
                name,
                DirectHandle::from_direct_handle_js_object(object),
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
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        // DCHECK(!is_js_typed_array(*object));
        let isolate = Isolate::Current();
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                index,
                DirectHandle::from_direct_handle_js_object(object),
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
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                *key,
                DirectHandle::from_direct_handle_js_object(object),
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
    pub unsafe fn get_property_attributes_with_interceptor(it: Ptr<LookupIterator>) -> Maybe<u32> {
        get_property_attributes_with_interceptor_internal(it, it.get_interceptor())
    }

    pub unsafe fn normalize_properties_bool(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
        expected_additional_properties: i32,
        use_cache: bool,
        reason: Ptr<i8>,
    ) {
        if !object.has_fast_properties() {
            return;
        }
        let map = <DirectHandle<Map>>::with_object(object.map(), isolate);
        let new_map = <DirectHandle<Map>>::from_handle(Map::normalize_elements_kind(
            isolate,
            map,
            map.elements_kind(),
            DirectHandle::new(),
            mode,
            use_cache,
            reason,
        ));
        Self::migrate_to_map(isolate, object, new_map, expected_additional_properties);
    }

    pub unsafe fn migrate_slow_to_fast(object: DirectHandle<Self>, mut unused_property_fields: i32, reason: Ptr<i8>) {
        let isolate = Isolate::Current();
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        if object.has_fast_properties() {
            return;
        }
        // DCHECK(!is_js_global_object(*object));
        let factory = isolate.factory();
        let dictionary =
            direct_handle_tagged::<NameDictionary, _, Handle_2<NameDictionary>>(object.property_dictionary(), isolate);
        let number_of_elements = dictionary.number_of_elements() as i32;
        // Make sure we preserve dictionary representation if there are too many
        // descriptors.
        if number_of_elements > MAX_NUMBER_OF_DESCRIPTORS {
            return;
        }
        let iteration_order = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
        >(isolate, dictionary);
        let iteration_length = dictionary.number_of_elements() as i32;
        let mut number_of_fields: i32 = 0;
        // Compute the length of the instance descriptor.
        for i in 0..iteration_length {
            let mut kind = PropertyKind::Data;
            let index = InternalIndex::new(Smi::to_int(iteration_order.get(i as u32)) as usize);
            // DCHECK(dictionary->is_key(roots, dictionary->KeyAt(index)));
            kind = dictionary.details_at_name_dictionary(index).kind();
            if matches!(kind, PropertyKind::Data) {
                number_of_fields = number_of_fields.wrapping_add(1);
            }
        }
        let old_map = <DirectHandle<Map>>::with_object(object.map(), isolate);
        let inobject_props = old_map.get_in_object_properties();
        // Allocate new map.
        let new_map = <DirectHandle<Map>>::from_handle(Map::copy_drop_descriptors(isolate, old_map));
        // We should not only set this bit if we need to. We should not retain the
        // old bit because turning a map into dictionary always sets this bit.
        new_map
            .set_may_have_interesting_properties(new_map.has_named_interceptor() || new_map.is_access_check_needed());
        new_map.set_is_dictionary_map(false);
        Self::notify_map_change(old_map, new_map, isolate);
        if number_of_elements == 0 {
            rt::dcheck!(unused_property_fields <= inobject_props);
            // Transform the object.
            new_map.set_in_object_unused_property_fields(inobject_props);
            object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
            object.set_properties(TaggedUnion::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(isolate).empty_fixed_array(),
            ));
            // Check that it really works.
            rt::dcheck!(JSReceiver::has_fast_properties(&object));
            if V8_FLAGS.log_maps.to_value() {
                log!(isolate, map_event(c"SlowToFast".p(), old_map, new_map, reason));
            }
            return;
        }
        // Allocate the instance descriptor.
        let descriptors = <DirectHandle<DescriptorArray>>::from_handle(DescriptorArray::allocate_isolate(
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
        let fields = factory.new_property_array(number_of_allocated_fields as u32, AllocationType::Young);
        let is_transitionable_elements_kind = is_transitionable_fast_elements_kind(old_map.elements_kind());
        // Fill in the instance descriptor and the fields.
        let instance_size_in_words = new_map.instance_size_in_words();
        let mut field_storage =
            FieldStorageLocation::first(new_map.get_in_object_properties_start_in_words(), instance_size_in_words);
        let mut descriptor_index: i32 = 0;
        for i in 0..iteration_length {
            let mut details = PropertyDetails::empty(PropertyCellType::NO_CELL);
            let index = InternalIndex::new(Smi::to_int(iteration_order.get(i as u32)) as usize);
            let k = dictionary.name_at(index);
            let value = dictionary.value_at(index);
            details = dictionary.details_at_name_dictionary(index);
            // Dictionary keys are internalized upon insertion.
            // TODO(jkummerow): Turn this into a DCHECK if it's not hit in the wild.
            check!(is_unique_name_name(k), c"IsUniqueName(k)");
            let key = <DirectHandle<Name>>::with_object(k, isolate);
            // Properly mark the {new_map} if the {key} is an "interesting symbol".
            if key.is_interesting(isolate) {
                new_map.set_may_have_interesting_properties(true);
            }
            rt::dcheck!(matches!(details.location(), PropertyLocation::Field));
            rt::dcheck!(!!false || matches!(details.constness(), PropertyConstness::Mutable));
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
                *d.m() = Descriptor::data_field(
                    key,
                    field_storage,
                    details.attributes(),
                    constness,
                    Representation::tagged(),
                    Ptr::to(&mut MaybeObjectDirectHandle::with_object(
                        DirectHandle::<Object, Handle<Object>>::from_direct_handle_field_type(
                            FieldType::any_with_isolate(isolate),
                        ),
                    )),
                );
            } else {
                rt::dcheck!(matches!(details.kind(), PropertyKind::Accessor));
                *d.m() = Descriptor::accessor_constant(key, direct_handle_tagged(value, isolate), details.attributes());
            }
            details = d.get_details();
            if matches!(details.location(), PropertyLocation::Field) {
                if field_storage.is_in_object {
                    object.in_object_property_put_at_offset(
                        field_storage.offset_in_words as i32 * TAGGED_SIZE,
                        value,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    let property_array_index =
                        PropertyArray::offset_in_words_to_index(field_storage.offset_in_words as i32);
                    fields.set(property_array_index, value);
                }
                field_storage = field_storage.next(instance_size_in_words, details.field_width_in_words());
            }
            descriptors.set(InternalIndex::new(descriptor_index as usize), d);
            descriptor_index = descriptor_index.wrapping_add(1);
        }
        rt::dcheck!(descriptor_index == number_of_elements);
        descriptors.sort();
        new_map.initialize_descriptors(descriptors.deref());
        if number_of_allocated_fields == 0 {
            new_map.set_in_object_unused_property_fields(unused_property_fields);
        } else {
            new_map.set_out_of_object_unused_property_fields(unused_property_fields);
        }
        if V8_FLAGS.log_maps.to_value() {
            log!(isolate, map_event(c"SlowToFast".p(), old_map, new_map, reason));
        }
        // Transform the object.
        object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
        object.set_properties(TaggedUnion::from_tagged(fields.deref()));
        // DCHECK(is_js_object(*object));
        // Check that it really works.
        rt::dcheck!(JSReceiver::has_fast_properties(&object));
    }

    pub unsafe fn require_slow_elements(&self, dictionary: Tagged<NumberDictionary>) {
        // DCHECK_NE(dictionary, ReadOnlyRoots(Isolate::Current()).empty_slow_element_dictionary());
        if dictionary.requires_slow_elements() {
            return;
        }
        dictionary.set_requires_slow_elements();
        if self.map().is_prototype_map() {
            // If this object is a prototype (the callee will check), invalidate any
            // prototype chains involving it.
            Self::invalidate_prototype_chains(self.map());
        }
    }

    pub unsafe fn normalize_elements(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
    ) -> DirectHandle<NumberDictionary> {
        // DCHECK(!object->has_typed_array_or_rab_gsab_typed_array_elements());
        let is_sloppy_arguments = object.has_sloppy_arguments_elements();
        let elements = object.elements();
        if is_sloppy_arguments {
            elements.assign::<Union<FixedArray, NumberDictionary>, _>(
                cast::<SloppyArgumentsElements, FixedArrayBase, _, Tagged<SloppyArgumentsElements>>(elements)
                    .arguments(),
            );
        }
        if is_number_dictionary_heap_object(elements.base) {
            return direct_handle_tagged(
                cast::<NumberDictionary, FixedArrayBase, _, Tagged<NumberDictionary>>(elements),
                isolate,
            );
        }
        // DCHECK(object->has_smi_or_object_elements() || object->has_double_elements() || object->HasFastArgumentsElements()
        //     || object->has_fast_string_wrapper_elements() || object->HasSealedElements() ||
        //     object->HasNonextensibleElements());
        let dictionary = object.get_elements_accessor().normalize(isolate, object);
        // Switch to using the dictionary as the backing storage for elements.
        let target_kind: ElementsKind = if is_sloppy_arguments {
            ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS
        } else if object.has_fast_string_wrapper_elements() {
            ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
        } else {
            ElementsKind::DICTIONARY_ELEMENTS
        };
        let new_map = Self::get_elements_transition_map(isolate, object, target_kind);
        // Set the new map first to satisfy the elements type assert in
        // set_elements().
        Self::migrate_to_map(isolate, object, new_map, 0);
        if is_sloppy_arguments {
            cast::<SloppyArgumentsElements, FixedArrayBase, _, Tagged<SloppyArgumentsElements>>(object.elements())
                .set_arguments(TaggedUnion::from_tagged(dictionary.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            object.set_elements(Tagged::from_tagged(dictionary.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // DCHECK(object->has_dictionary_elements() || object->has_slow_arguments_elements() ||
        //     object->has_slow_string_wrapper_elements());
        dictionary
    }

    pub unsafe fn delete_property_with_interceptor(
        it: Ptr<LookupIterator>,
        should_throw: ShouldThrow,
    ) -> Maybe<InterceptorResult> {
        let isolate = it.isolate();
        // Make sure that the top context does not change when doing callbacks or
        // interceptor calls.
        rt::dcheck!(matches!(it.state(), LookupIteratorState::INTERCEPTOR));
        let interceptor = it.get_interceptor();
        if !interceptor.has_deleter() {
            return just(InterceptorResult::NotIntercepted);
        }
        let holder = it.get_holder::<Self, Handle_2<Self>>();
        rt::object!(
            args = PropertyCallbackArguments::construct_with_should_throw(
                isolate,
                it.get_holder_for_api(),
                just_copy(should_throw)
            )
        );
        let intercepted: Intercepted = if it.is_element_with_object(Tagged::from_tagged(holder.deref())) {
            args.call_indexed_deleter(isolate, interceptor, it.array_index())
        } else {
            args.call_named_deleter(isolate, interceptor, it.name())
        };
        args.get_boolean_return_value(isolate, intercepted, c"Deleter".p(), false)
    }

    /// Adds or reconfigures a property to attributes NONE. It will fail when it
    /// cannot.
    pub unsafe fn create_data_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        key: PropertyKey,
        value: DirectHandle<Object, Handle<Object>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if !key.is_element() {
            if try_fast_add_data_property(isolate, object, key.name(), value, NONE) {
                return just(true);
            }
        }
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                key,
                LookupIteratorConfiguration::OWN
            )
        );
        let can_define = Self::check_if_can_define_as_configurable(isolate, it, value, should_throw);
        if can_define.is_nothing() || !can_define.from_just() {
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
            return nothing::<bool>();
        }
        just(true)
    }
}

pub unsafe fn test_dictionary_properties_integrity_level<
    Dictionary: Copy,
    T: Copy,
    const N: i32,
    const M: i32,
    U: Copy,
>(
    dict: Tagged<Dictionary>,
    roots: ReadOnlyRoots,
    level_: PropertyAttributes,
) -> bool
where
    dictionary::Dictionary<Dictionary, T>: DetailsAt + ValueAt,
{
    // DCHECK(level == SEALED || level == FROZEN);
    let range = dict.arrow().cast::<HashTableBase>().iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let mut key = TaggedObject::new();
            if !dict.arrow().cast::<HashTable<Dictionary, T>>().to_key_read_only_roots::<N, M, BaseShape<U>>(
                roots,
                i,
                key.p(),
            ) {
                break 'next;
            }
            if Object::filter_key(key, ALL_PROPERTIES) {
                break 'next;
            }
            let details = <dictionary::Dictionary<Dictionary, T> as DetailsAt>::details_at(
                &dict.arrow().cast::<dictionary::Dictionary<Dictionary, T>>(),
                i,
            );
            if details.is_configurable() {
                return false;
            }
            if level_ == FROZEN
                && (matches!(details.kind(), PropertyKind::Data)
                    || is_accessor_info(<dictionary::Dictionary<Dictionary, T> as ValueAt>::value_at(
                        &dict.arrow().cast::<dictionary::Dictionary<Dictionary, T>>(),
                        i,
                    )))
                && !details.is_read_only()
            {
                return false;
            }
        }
        begin.inc();
    }
    true
}

pub unsafe fn test_fast_properties_integrity_level(map: Tagged<Map>, level_: PropertyAttributes) -> bool {
    rt::dcheck!(level_ == SEALED || level_ == FROZEN);
    rt::dcheck!(!is_custom_elements_receiver_map(map));
    // DCHECK(!map->is_dictionary_map());
    let descriptors = map.instance_descriptors();
    let range = map.iterate_own_descriptors();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            if descriptors.get_key(i).is_any_private() {
                break 'next;
            }
            let details = descriptors.get_details(i);
            if details.is_configurable() {
                return false;
            }
            if level_ == FROZEN
                && (matches!(details.kind(), PropertyKind::Data) || is_accessor_info(descriptors.get_strong_value(i)))
                && !details.is_read_only()
            {
                return false;
            }
        }
        begin.inc();
    }
    true
}

pub unsafe fn test_properties_integrity_level(object: Tagged<JSObject>, level_: PropertyAttributes) -> bool {
    rt::dcheck!(!is_custom_elements_receiver_map(HeapObject::map(&object)));
    if object.has_fast_properties() {
        return test_fast_properties_integrity_level(object.map(), level_);
    }
    test_dictionary_properties_integrity_level::<
        _,
        NameDictionaryShape,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        DirectHandle<Name>,
    >(object.property_dictionary(), get_read_only_roots(), level_)
}

pub unsafe fn test_elements_integrity_level(
    isolate: Ptr<Isolate>,
    object: Tagged<JSObject>,
    level_: PropertyAttributes,
) -> bool {
    // DCHECK(!object->has_sloppy_arguments_elements());
    let kind = object.get_elements_kind();
    if is_dictionary_elements_kind(kind) {
        return test_dictionary_properties_integrity_level::<
            _,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            u32,
        >(
            cast::<NumberDictionary, FixedArrayBase, _, Tagged<NumberDictionary>>(object.elements()),
            get_read_only_roots(),
            level_,
        );
    }
    if is_typed_array_or_rab_gsab_typed_array_elements_kind(kind) {
        if level_ == FROZEN
            && cast::<JSArrayBufferView, JSObject, _, Tagged<JSArrayBufferView>>(object).byte_length() > 0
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
    accessor.number_of_elements(isolate, object) == 0
}

// DCHECK(!is_custom_elements_receiver_map(object->map()));
pub unsafe fn fast_test_integrity_level(
    isolate: Ptr<Isolate>,
    object: Tagged<JSObject>,
    level_: PropertyAttributes,
) -> bool {
    !object.map().is_extensible()
        && test_elements_integrity_level(isolate, object, level_)
        && test_properties_integrity_level(object, level_)
}

impl JSObject {
    pub unsafe fn test_integrity_level(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        level_: PropertyAttributes,
    ) -> Maybe<bool> {
        if !is_custom_elements_receiver_map(object.map()) && !object.has_sloppy_arguments_elements() {
            return just(fast_test_integrity_level(isolate, object.deref(), level_));
        }
        generic_test_integrity_level(isolate, cast::<JSReceiver, Self, _, _>(object), level_)
    }

    pub unsafe fn prevent_extensions(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if !object.has_sloppy_arguments_elements() {
            return Self::prevent_extensions_with_transition::<{ NONE }>(isolate, object, should_throw);
        }
        if is_access_check_needed_heap_object(object.deref().base)
            && !isolate.may_access(DirectHandle::from_handle(isolate.native_context()), object)
        {
            if isolate.report_failed_access_check(object).is_empty() {
                return nothing::<bool>();
            }
            unreachable!();
        }
        if !object.map().is_extensible() {
            return just(true);
        }
        if is_js_global_proxy_heap_object(object.deref().base) {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(object),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NULL
                )
            );
            if iter.is_at_end() {
                return just(true);
            }
            // DCHECK(is_js_global_object(*PrototypeIterator::get_current(iter)));
            return Self::prevent_extensions(
                isolate,
                PrototypeIterator::get_current_with_iterator::<Self, Handle_2<Self>>(iter),
                should_throw,
            );
        }
        if object.map().has_named_interceptor() || object.map().has_indexed_interceptor() {
            return_failure_2!(isolate, should_throw, new_type_error(MessageTemplate::CannotPreventExt));
        }
        // DCHECK(!object->has_typed_array_or_rab_gsab_typed_array_elements());
        // Normalize fast elements.
        let dictionary = Self::normalize_elements(isolate, object);
        // DCHECK(object->has_dictionary_elements() || object->has_slow_arguments_elements());
        // Make sure that we never go back to fast case.
        if dictionary.deref().base.base.ne(ReadOnlyRoots::from_isolate(isolate)
            .empty_slow_element_dictionary()
            .base
            .base
            .base)
        {
            object.require_slow_elements(dictionary.deref());
        }
        // Do a map transition, other objects with this map may still
        // be extensible.
        // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
        let new_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            direct_handle_tagged(object.map(), isolate),
            c"PreventExtensions".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        new_map.set_is_extensible(false);
        Self::migrate_to_map(isolate, object, new_map, 0);
        // DCHECK(!object->map()->is_extensible());
        just(true)
    }

    pub unsafe fn is_extensible(isolate: Ptr<Isolate>, object: DirectHandle<Self>) -> bool {
        if is_access_check_needed_heap_object(object.deref().base)
            && !isolate.may_access(DirectHandle::from_handle(isolate.native_context()), object)
        {
            return true;
        }
        if is_js_global_proxy_heap_object(object.deref().base) {
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    isolate,
                    Tagged::from_tagged(object.deref()),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NULL
                )
            );
            if iter.is_at_end() {
                return false;
            }
            // DCHECK(is_js_global_object(iter.get_current()));
            return iter.get_current::<Self, Tagged<Self>>().map().is_extensible();
        }
        object.map().is_extensible()
    }

    pub unsafe fn read_from_options_bag(
        options: DirectHandle<Object, Handle<Object>>,
        option_name: DirectHandle<String>,
        isolate: Ptr<Isolate>,
    ) -> MaybeDirectHandle<Object> {
        if is_js_receiver(options.deref_object()) {
            let js_options = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(options);
            return MaybeDirectHandle::from_maybe_handle(JSReceiver::get_property(
                isolate,
                js_options,
                DirectHandle::from_direct_handle(option_name),
            ));
        }
        MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value())
    }

    pub unsafe fn apply_attributes_to_dictionary_global_dictionary(
        isolate: Ptr<Isolate>,
        roots: ReadOnlyRoots,
        dictionary: DirectHandle<GlobalDictionary>,
        attributes: PropertyAttributes,
    ) {
        let range = dictionary.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !dictionary.to_key_read_only_roots::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionaryShape>(roots, i, k.p()) {
                    break 'next;
                }
                if Object::filter_key(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details = dictionary.details_at(i);
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes & READ_ONLY) as i32 != 0 && matches!(details.kind(), PropertyKind::Accessor) {
                    let v = dictionary.value_at(i);
                    if is_accessor_pair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.copy_add_attributes(property_attributes_from_int(attrs));
                dictionary.details_at_put::<GlobalDictionaryShape, (), 0, 0, 0>(i, details);
            }
            begin.inc();
        }
    }
}

pub unsafe fn create_element_dictionary(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
) -> DirectHandle<NumberDictionary> {
    let mut new_element_dictionary = <DirectHandle<NumberDictionary>>::new();
    if !object.has_typed_array_or_rab_gsab_typed_array_elements()
        && !object.has_dictionary_elements()
        && !object.has_slow_string_wrapper_elements()
    {
        let length: u32 = if is_js_array_heap_object(object.deref().base) {
            Smi::to_uint(cast::<JSArray, JSObject, _, DirectHandle<JSArray>>(object).length().base)
        } else {
            *Ptr::to(&mut object.elements().ulength()).value_move()
        };
        new_element_dictionary = if length == 0 {
            <DirectHandle<NumberDictionary>>::from_handle(isolate.factory().empty_slow_element_dictionary())
        } else {
            object.get_elements_accessor().normalize(isolate, object)
        };
    }
    new_element_dictionary
}

impl JSObject {
    /// Access fast-case object properties at index.
    pub unsafe fn fast_property_at(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        representation: Representation,
        index: FieldIndex,
    ) -> Handle<JSAny> {
        let raw_value = Handle::with_object(object.raw_fast_property_at(index), isolate);
        Object::wrap_for_read_young(isolate, raw_value, representation)
    }

    /// Access property in dictionary mode object at the given dictionary index.
    pub unsafe fn dictionary_property_at(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        dict_index: InternalIndex,
    ) -> Handle<Object> {
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        let dict = object.property_dictionary();
        handle(dict.value_at(dict_index), isolate)
    }

    /// Same as above, but it will return {} if we would be reading out of the
    /// bounds of the object or if the dictionary is pending allocation. Use this
    /// version for concurrent access.
    pub unsafe fn dictionary_property_at_js_object(
        object: DirectHandle<Self>,
        dict_index: InternalIndex,
        heap: Ptr<Heap>,
    ) -> optional_3<TaggedObject> {
        let backing_store = object.raw_properties_or_hash_with_tag(RELAXED_LOAD);
        if !HeapObject::is_heap_object_smi(backing_store) {
            return optional_3::new();
        }
        if heap.is_pending_allocation(cast::<
            HeapObject,
            Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>,
            _,
            _,
        >(backing_store))
        {
            return optional_3::new();
        }
        if !is_property_dictionary(backing_store.base) {
            return optional_3::new();
        }
        let maybe_obj = cast::<NameDictionary, Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>, _, Tagged<NameDictionary>>(backing_store).try_value_at::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(dict_index);
        if !maybe_obj.to_bool() {
            return optional_3::new();
        }
        optional_3::from_value_2(*maybe_obj.value_mut())
    }

    /// TODO(cbruni/jkummerow): Consider moving this into elements.cc.
    pub unsafe fn has_enumerable_elements(&self) -> bool {
        // TODO(cbruni): cleanup
        let object = Tagged::from_ptr(self.p());
        match object.get_elements_kind() {
            ElementsKind::PACKED_SMI_ELEMENTS
            | ElementsKind::PACKED_ELEMENTS
            | ElementsKind::PACKED_FROZEN_ELEMENTS
            | ElementsKind::PACKED_SEALED_ELEMENTS
            | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                let length: u32 = if is_js_array_heap_object(object.base) {
                    Smi::to_uint(cast::<JSArray, Self, _, Tagged<JSArray>>(object).length().base)
                } else {
                    *Ptr::to(&mut object.elements().ulength()).value_move()
                };
                length > 0
            }
            ElementsKind::HOLEY_SMI_ELEMENTS
            | ElementsKind::HOLEY_FROZEN_ELEMENTS
            | ElementsKind::HOLEY_SEALED_ELEMENTS
            | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS => {
                let elements = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(object.elements());
                let length: u32 = if is_js_array_heap_object(object.base) {
                    Smi::to_uint(cast::<JSArray, Self, _, Tagged<JSArray>>(object).length().base)
                } else {
                    *Ptr::to(&mut elements.ulength()).value_move()
                };
                let isolate = Isolate::Current();
                for i in 0..length {
                    if !elements.is_the_hole(isolate, i) {
                        return true;
                    }
                }
                false
            }
            ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                let length: u32 = if is_js_array_heap_object(object.base) {
                    Smi::to_uint(cast::<JSArray, Self, _, Tagged<JSArray>>(object).length().base)
                } else {
                    *Ptr::to(&mut object.elements().ulength()).value_move()
                };
                // Zero-length arrays would use the empty FixedArray...
                if length == 0 {
                    return false;
                }
                // ...so only cast to FixedDoubleArray otherwise.
                let elements = cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(object.elements());
                for i in 0..length {
                    if !elements.is_the_hole(i) {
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
                let byte_length = cast::<JSTypedArray, Self, _, Tagged<JSTypedArray>>(object).byte_length();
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
                let length = cast::<JSTypedArray, Self, _, Tagged<JSTypedArray>>(object).get_length();
                length > 0
            }
            ElementsKind::DICTIONARY_ELEMENTS => {
                let elements = cast::<NumberDictionary, FixedArrayBase, _, Tagged<NumberDictionary>>(object.elements());
                elements.number_of_enumerable_properties::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, BaseShape<u32>>() > 0
            }
            ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
                // We're approximating non-empty arguments objects here.
                true
            }
            ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS => {
                if cast::<String, JSAny, _, Tagged<String>>(
                    cast::<JSPrimitiveWrapper, Self, _, Tagged<JSPrimitiveWrapper>>(object).value(),
                )
                .length()
                    > 0
                {
                    return true;
                }
                *Ptr::to(&mut object.elements().ulength()).value_move() > 0
            }
            ElementsKind::WASM_ARRAY_ELEMENTS => unimplemented!(),
            ElementsKind::NO_ELEMENTS => false,
        }
    }

    pub unsafe fn define_own_accessor_ignore_attributes_js_object(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        getter: DirectHandle<Object, Handle<Object>>,
        setter: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        Self::define_own_accessor_ignore_attributes(it, getter, setter, attributes)
    }

    pub unsafe fn define_own_accessor_ignore_attributes(
        it: Ptr<LookupIterator>,
        getter: DirectHandle<Object, Handle<Object>>,
        setter: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = it.isolate();
        it.update_protector(MaybeDirectHandle::new(), MaybeDirectHandle::new());
        maybe_return_null!(perform_access_check(it));
        let object = cast::<Self, JSAny, _, DirectHandle<Self>>(it.get_receiver());
        // Ignore accessors on typed arrays.
        if it.is_element() && object.has_typed_array_or_rab_gsab_typed_array_elements() {
            return MaybeDirectHandle::from_handle::<Undefined, _>(it.factory().undefined_value());
        }
        rt::dcheck!(
            is_callable(getter.deref_object())
                || is_undefined_object(getter.deref_object())
                || is_null_object(getter.deref_object())
                || is_function_template_info(getter.deref_object())
        );
        rt::dcheck!(
            is_callable(setter.deref_object())
                || is_undefined_object(setter.deref_object())
                || is_null_object(setter.deref_object())
                || is_function_template_info(setter.deref_object())
        );
        return_on_exception!(it.transition_to_accessor_property(getter, setter, attributes));
        MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value())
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
                DirectHandle::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        // Ignore accessors on typed arrays.
        if it.is_element() && object.has_typed_array_or_rab_gsab_typed_array_elements() {
            rt::dcheck!(!matches!(it.state(), LookupIteratorState::ACCESS_CHECK));
            return MaybeDirectHandle::from_handle::<Undefined, _>(it.factory().undefined_value());
        }
        let can_define = Self::check_if_can_define_as_configurable(
            isolate,
            it,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(info),
            nothing::<ShouldThrow>(),
        );
        maybe_return_null!(can_define);
        if !can_define.from_just() {
            return MaybeDirectHandle::from_handle::<Undefined, _>(it.factory().undefined_value());
        }
        maybe_return!(
            it.transition_to_accessor_pair(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(info),
                attributes
            ),
            MaybeDirectHandle::<Object>::new()
        );
        MaybeDirectHandle::from_direct_handle_js_object(object)
    }

    /// Check if a data property can be created on the object. It will fail with
    /// an error when it cannot.
    pub unsafe fn check_if_can_define_as_configurable(
        isolate: Ptr<Isolate>,
        it: Ptr<LookupIterator>,
        value: DirectHandle<Object, Handle<Object>>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // DCHECK(is_js_object(*it->get_receiver()));
        // Deal with access checks first.
        maybe_return!(perform_access_check(it), nothing::<bool>());
        if it.is_found() {
            let attributes = JSReceiver::get_property_attributes(it);
            maybe_return!(attributes, nothing::<bool>());
            if attributes.from_just() != ABSENT {
                if (attributes.from_just() & DONT_DELETE) != 0 {
                    return_failure!(
                        isolate,
                        get_should_throw(isolate, should_throw),
                        new_type_error_with_args_name_direct_handle(MessageTemplate::RedefineDisallowed, it.get_name())
                    );
                }
                return just(true);
            }
            // Property does not exist, check object extensibility.
        }
        if !Self::is_extensible(isolate, cast::<Self, JSAny, _, _>(it.get_receiver())) {
            return_failure!(
                isolate,
                get_should_throw(isolate, should_throw),
                new_type_error_with_args_name_direct_handle(MessageTemplate::DefineDisallowed, it.get_name())
            );
        }
        just(true)
    }

    pub unsafe fn slow_reverse_lookup(&self, value: TaggedObject) -> TaggedObject {
        if self.has_fast_properties() {
            let descs = self.map().instance_descriptors();
            let value_is_number = is_number(value);
            let range = self.map().iterate_own_descriptors();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let i = begin.deref();
                let details = descs.get_details(i);
                if matches!(details.location(), PropertyLocation::Field) {
                    rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
                    let field_index = FieldIndex::for_details(self.map(), details);
                    let property = self.raw_fast_property_at(field_index).base;
                    if field_index.is_double() {
                        rt::dcheck!(is_heap_number(property));
                        if value_is_number
                            && cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(property).value()
                                == Object::number_value(cast::<Number, Object, _, _>(value))
                        {
                            return TaggedObject::from_tagged_impl(descs.get_key(i).base.base);
                        }
                    } else if property.eq(value.base) {
                        return TaggedObject::from_tagged_impl(descs.get_key(i).base.base);
                    }
                } else if matches!(details.kind(), PropertyKind::Data) {
                    if descs.get_strong_value(i).eq(value.base) {
                        return TaggedObject::from_tagged_impl(descs.get_key(i).base.base);
                    }
                }
                begin.inc();
            }
            TaggedObject::from_tagged_impl(get_read_only_roots().undefined_value().base.base.base)
        } else if is_heap_object::<JSGlobalObject, CastTraitsJSGlobalObject>(self.base.base.p()) {
            cast_ptr::<JSGlobalObject, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                .global_dictionary(ACQUIRE_LOAD)
                .slow_reverse_lookup_global_dictionary(value)
        } else {
            self.property_dictionary().slow_reverse_lookup::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, DirectHandle<Name>>(value)
        }
    }

    /// To be passed to PrototypeUsers::compact.
    pub unsafe fn prototype_registry_compaction_callback(value: TaggedHeapObject, old_index: i32, new_index: i32) {
        // DCHECK(is_map(value) && Cast<Map>(value)->is_prototype_map());
        let map = cast::<Map, HeapObject, _, Tagged<Map>>(value);
        // DCHECK(is_prototype_info(map->prototype_info()));
        let proto_info =
            cast::<PrototypeInfo, Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, _, Tagged<PrototypeInfo>>(
                map.prototype_info(),
            );
        // DCHECK_EQ(old_index, proto_info->registry_slot());
        proto_info.set_registry_slot(new_index);
    }

    pub unsafe fn make_prototypes_fast(
        receiver: DirectHandle<Object, Handle<Object>>,
        where_to_start: WhereToStart,
        isolate: Ptr<Isolate>,
    ) {
        if !is_js_receiver(receiver.deref_object()) {
            return;
        }
        rt::local!(
            iter = PrototypeIterator::construct(
                isolate,
                cast::<JSReceiver, Object, _, _>(receiver),
                where_to_start,
                WhereToEnd::END_AT_NULL
            )
        );
        while !iter.is_at_end() {
            'next: {
                let current = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_prototype(
                    PrototypeIterator::get_current_with_iterator::<JSPrototype, Handle<JSPrototype>>(iter),
                );
                if is_wasm_object(current.deref_object()) {
                    break 'next;
                }
                if !is_js_object_that_can_be_tracked_as_prototype(current.deref_object()) {
                    return;
                }
                let current_obj = cast::<Self, Object, _, DirectHandle<Self>>(current);
                let current_map = current_obj.map();
                if current_map.is_prototype_map() {
                    // If the map is already marked as should be fast, we're done. Its
                    // prototypes will have been marked already as well.
                    if current_map.should_be_fast_prototype_map() {
                        return;
                    }
                    let map = <DirectHandle<Map>>::with_object(current_map, isolate);
                    Map::set_should_be_fast_prototype_map(map, true, isolate);
                    Self::optimize_as_prototype(current_obj, true);
                }
            }
            iter.advance();
        }
    }
}

pub unsafe fn prototype_benefits_from_normalization(object: Tagged<JSObject>) -> bool {
    if !object.has_fast_properties() {
        return false;
    }
    if is_js_global_proxy_heap_object(object.base) {
        return false;
    }
    // TODO(v8:11248) make bootstrapper create dict mode prototypes, too?
    if Isolate::Current().bootstrapper().is_active() {
        return false;
    }
    !object.map().is_prototype_map() || !object.map().should_be_fast_prototype_map()
}

impl JSObject {
    pub unsafe fn optimize_as_prototype(object: DirectHandle<Self>, enable_setup_mode: bool) {
        // DCHECK(is_js_object_that_can_be_tracked_as_prototype(*object));
        if is_js_global_object_heap_object(object.deref().base) {
            return;
        }
        let isolate = Isolate::Current();
        let mut closure_info = <DirectHandle<PrototypeSharedClosureInfo>>::new();
        if V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
            let mut tagged_closure_info = <Tagged<PrototypeSharedClosureInfo>>::new();
            if object.map().try_get_prototype_shared_closure_info(tagged_closure_info.p()) {
                closure_info = direct_handle_tagged::<
                    PrototypeSharedClosureInfo,
                    _,
                    Handle_2<PrototypeSharedClosureInfo>,
                >(tagged_closure_info, isolate);
            }
        }
        if object.map().is_prototype_map() {
            if enable_setup_mode && prototype_benefits_from_normalization(object.deref()) {
                // This is the only way prototype_benefits_from_normalization can be true:
                // DCHECK(!object->map()->should_be_fast_prototype_map());
                // First normalize to ensure all JSFunctions are DATA_CONSTANT.
                let use_cache = true;
                Self::normalize_properties_bool(
                    isolate,
                    object,
                    PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
                    0,
                    use_cache,
                    c"NormalizeAsPrototype".p(),
                );
            }
            if !false && object.map().should_be_fast_prototype_map() && !object.has_fast_properties() {
                Self::migrate_slow_to_fast(object, 0, c"OptimizeAsPrototype".p());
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
                        c"NormalizeAndCopyAsPrototype".p(),
                    );
                    // A new map was created.
                    // DCHECK_NE(*old_map, object->map());
                    direct_handle_tagged::<Map, _, Handle_2<Map>>(object.map(), isolate)
                } else {
                    <DirectHandle<Map>>::from_handle(Map::copy(
                        isolate,
                        direct_handle_tagged(object.map(), isolate),
                        c"CopyAsPrototype".p(),
                        TransitionKindFlag::SPECIAL_TRANSITION,
                    ))
                };
            new_map.set_is_prototype_map(true);
            // Replace the pointer to the exact constructor with the Object function
            // from the same context if undetectable from JS. This is to avoid keeping
            // memory alive unnecessarily.
            let maybe_constructor = new_map.get_constructor_raw();
            if is_js_function(maybe_constructor) {
                let constructor = cast::<JSFunction, Object, _, Tagged<JSFunction>>(maybe_constructor);
                if !constructor.shared().is_api_function() {
                    let context = constructor.native_context();
                    let object_function = context.object_function();
                    new_map.set_constructor(
                        TaggedObject::from_tagged_impl(object_function.base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
            Self::migrate_to_map(isolate, object, new_map, 0);
        }
        if V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() {
            if !closure_info.is_null() {
                let mut proto_info = <Tagged<PrototypeInfo>>::new();
                if try_cast_tagged_union::<PrototypeInfo, _, _, _, CastTraitsPrototypeInfo, _>(
                    object.map().prototype_info(),
                    proto_info.p(),
                ) {
                    proto_info.set_prototype_shared_closure_info(
                        TaggedUnion::from_tagged(closure_info.deref()),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
    }

    pub unsafe fn reoptimize_if_prototype(object: DirectHandle<Self>) {
        let map = object.map();
        if !map.is_prototype_map() {
            return;
        }
        if !map.should_be_fast_prototype_map() {
            return;
        }
        Self::optimize_as_prototype(object, true);
    }

    pub unsafe fn lazy_register_prototype_user(user: DirectHandle<Map>, isolate: Ptr<Isolate>) {
        // Contract: In line with invalidate_prototype_chains()'s requirements,
        // leaf maps don't need to register as users, only prototypes do.

        // DCHECK(user->is_prototype_map() || is_any_wasm_object_map(*user));
        let mut current_user = user;
        let mut current_user_info = Map::get_or_create_prototype_info_map(user, isolate);
        let iter = PrototypeIterator::new_direct_handle(isolate, user, WhereToEnd::END_AT_NULL);
        'outer: while !iter.is_at_end() {
            'next: {
                // Walk up the prototype chain as far as links haven't been registered yet.
                if current_user_info.registry_slot() != PrototypeInfo::UNREGISTERED {
                    break 'outer;
                }
                let maybe_proto = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_prototype(
                    PrototypeIterator::get_current_with_iterator::<JSPrototype, Handle<JSPrototype>>(iter.p()),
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
                let proto = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(maybe_proto);
                let proto_info = Map::get_or_create_prototype_info(proto, isolate);
                let maybe_registry = Handle::<Object>::with_object_object(proto_info.prototype_users().base, isolate);
                let registry: Handle_2<WeakArrayList> = if HeapObject::is_smi_object(maybe_registry.deref_object()) {
                    Handle_2::from_handle_read_only(handle::<_, Handle<ReadOnly<WeakArrayList>>>(
                        ReadOnlyRoots::from_heap(isolate.heap_mut()).empty_weak_array_list(),
                        isolate,
                    ))
                } else {
                    cast::<WeakArrayList, Object, _, Handle_2<WeakArrayList>>(maybe_registry)
                };
                let mut slot: i32 = 0;
                let new_array = PrototypeUsers::add(isolate, registry, current_user, slot.p());
                current_user_info.set_registry_slot(slot);
                if !maybe_registry.is_identical_to_handle_base(new_array.base) {
                    proto_info.set_prototype_users(
                        TaggedUnion::from_tagged(new_array.deref()),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                if V8_FLAGS.trace_prototype_users.to_value() {
                    printf(
                        c"Registering %p as a user of prototype %p (map=%p).\n".p(),
                        rt::va!(
                            Ptr::new(current_user.ptr() as *mut rt::c_void),
                            Ptr::new(proto.ptr() as *mut rt::c_void),
                            Ptr::new(proto.map().base.base.ptr() as *mut rt::c_void)
                        ),
                    );
                }
                current_user = direct_handle_tagged::<Map, _, Handle_2<Map>>(proto.map(), isolate);
                current_user_info = proto_info;
            }
            iter.advance();
        }
    }

    /// Can be called regardless of whether |user| was actually registered with
    /// |prototype|. Returns true when there was a registration.
    pub unsafe fn unregister_prototype_user(user: DirectHandle<Map>, isolate: Ptr<Isolate>) -> bool {
        // DCHECK(user->is_prototype_map());
        // If it doesn't have a PrototypeInfo, it was never registered.
        if !user.has_prototype_info() {
            return false;
        }
        // DCHECK(is_prototype_info(user->prototype_info()));
        // If it had no prototype before, see if it had users that might expect
        // registration.
        if !is_any_object_that_can_be_tracked_as_prototype_heap_object(user.prototype().base) {
            let users = cast::<
                PrototypeInfo,
                Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>,
                _,
                Tagged<PrototypeInfo>,
            >(user.prototype_info())
            .prototype_users()
            .base;
            return is_weak_array_list(users);
        }
        let prototype = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(user.prototype()),
            isolate,
        );
        let user_info = Map::get_or_create_prototype_info_map(user, isolate);
        let slot = user_info.registry_slot();
        if slot == PrototypeInfo::UNREGISTERED {
            return false;
        }
        // DCHECK(prototype->map()->is_prototype_map() || is_any_wasm_object_map(prototype->map()));
        let maybe_proto_info = prototype.map().prototype_info().base;
        // User knows its registry slot, prototype info and user registry must exist.
        rt::dcheck!(is_prototype_info(maybe_proto_info));
        let proto_info = <DirectHandle<PrototypeInfo>>::with_object(
            cast::<PrototypeInfo, Object, _, Tagged<PrototypeInfo>>(maybe_proto_info),
            isolate,
        );
        let prototype_users = <DirectHandle<WeakArrayList>>::with_object(
            cast::<WeakArrayList, Union<Smi, WeakArrayList>, _, Tagged<WeakArrayList>>(proto_info.prototype_users()),
            isolate,
        );
        rt::dcheck!(slot >= 0);
        // DCHECK_EQ(prototype_users->Get(static_cast<uint32_t>(slot)), MakeWeak(*user));
        PrototypeUsers::mark_slot_empty(prototype_users.deref(), slot);
        if V8_FLAGS.trace_prototype_users.to_value() {
            printf(
                c"Unregistering %p as a user of prototype %p.\n".p(),
                rt::va!(Ptr::new(user.ptr() as *mut rt::c_void), Ptr::new(prototype.ptr() as *mut rt::c_void)),
            );
        }
        true
    }
}

/// This function must be kept in sync with
/// AccessorAssembler::invalidate_validity_cell_if_prototype() which does pre-checks
/// before jumping here.
pub unsafe fn invalidate_one_prototype_validity_cell_internal(map: Tagged<Map>) {
    // DCHECK(map->is_prototype_map() || is_any_wasm_object_map(map));
    if V8_FLAGS.trace_prototype_users.to_value() {
        printf(
            c"Invalidating prototype map %p 's cell\n".p(),
            rt::va!(Ptr::new(map.base.base.ptr() as *mut rt::c_void)),
        );
    }
    let maybe_cell = map.prototype_validity_cell(RELAXED_LOAD).base;
    if maybe_cell.ne(Map::NO_VALIDITY_CELL_SENTINEL.base) {
        // Just set the value; the cell will be replaced lazily.
        let cell = cast::<Cell, Object, _, Tagged<Cell>>(maybe_cell);
        if cell.maybe_value().ne(Map::PROTOTYPE_CHAIN_INVALID.base) {
            cell.set_maybe_value(
                TaggedUnion::from_tagged_cleared_weak_value(Map::PROTOTYPE_CHAIN_INVALID),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
    }
    let mut prototype_info = <Tagged<PrototypeInfo>>::new();
    if map.try_get_prototype_info(prototype_info.p()) {
        prototype_info.set_prototype_chain_enum_cache(
            TaggedUnionFixedArray::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Previously created non-existent data handlers might no longer be valid,
        // ensure they are re-created if necessary.
        for i in 0..CachedHandlerIndex::CachedHandlerCount as i32 {
            prototype_info.set_cached_handler(
                i,
                TaggedUnion::from_tagged_smi(Smi::zero()),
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
        if !map.try_get_prototype_info(proto_info.p()) {
            return;
        }
        if !is_weak_array_list(proto_info.prototype_users().base) {
            return;
        }
        let prototype_users =
            cast::<WeakArrayList, Union<Smi, WeakArrayList>, _, Tagged<WeakArrayList>>(proto_info.prototype_users());
        let prototype_users_len = *Ptr::to(&mut prototype_users.length()).value_move();
        // For now, only maps register themselves as users.
        for i in PrototypeUsers::FIRST_INDEX as u32..prototype_users_len {
            let mut heap_object = TaggedHeapObject::new();
            if prototype_users.get(i).get_heap_object_if_weak_weak(heap_object.p()) && is_map_heap_object(heap_object) {
                // Walk the prototype chain (backwards, towards leaf objects) if
                // necessary.
                if next_map.base.is_null() {
                    next_map = cast::<Map, HeapObject, _, Tagged<Map>>(heap_object);
                } else {
                    invalidate_prototype_chains_internal(cast::<Map, HeapObject, _, _>(heap_object));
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
    pub unsafe fn invalidate_prototype_validity_cell(global: Tagged<JSGlobalObject>) {
        invalidate_one_prototype_validity_cell_internal(global.map());
    }

    /// Set the object's prototype (only JSReceiver and null are allowed values).
    pub unsafe fn set_prototype(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        value_obj: DirectHandle<Object, Handle<Object>>,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if from_javascript {
            if is_access_check_needed_heap_object(object.deref().base)
                && !isolate.may_access(DirectHandle::from_handle(isolate.native_context()), object)
            {
                if isolate.report_failed_access_check(object).is_empty() {
                    return nothing::<bool>();
                }
                unreachable!();
            }
            // DCHECK(!is_access_check_needed(*object));
        }
        // Silently ignore the change if value is not a JSReceiver or null.
        // SpiderMonkey behaves this way.
        let mut value = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
        if !try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImplUnion<JSPrototype>,
            (),
            CastTraitsImpl<JSReceiver>,
            CastTraitsJSReceiver,
            CastTraitsImpl<Null>,
            CastTraitsNull,
        >(value_obj, value.p())
        {
            return just(true);
        }
        let mut all_extensible = object.map().is_extensible();
        let mut real_receiver = object;
        if from_javascript {
            // Find the first object in the chain whose prototype object is not
            // hidden.
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(real_receiver),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NON_HIDDEN
                )
            );
            while !iter.is_at_end() {
                // Casting to JSObject is fine because hidden prototypes are never
                // JSProxies.
                real_receiver = PrototypeIterator::get_current_with_iterator::<Self, Handle_2<Self>>(iter);
                iter.advance();
                all_extensible = all_extensible && real_receiver.map().is_extensible();
            }
        }
        let map = <DirectHandle<Map>>::with_object(real_receiver.map(), isolate);
        // Nothing to do if prototype is already set.
        if map.prototype().base.base.eq(value.deref_2().base.base) {
            return just(true);
        }
        let immutable_proto = map.is_immutable_proto();
        if immutable_proto {
            let msg: DirectHandle<Object, Handle<Object>> = if is_js_object_prototype(object.deref().base) {
                // is [[Object.prototype]]
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(
                    isolate.factory().object_prototype_string(),
                )
            } else {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(object)
            };
            return_failure!(
                isolate,
                should_throw,
                new_type_error_with_args_object_direct_handle(MessageTemplate::ImmutablePrototypeSet, msg)
            );
        }
        // From 6.1.7.3 Invariants of the Essential Internal Methods
        //
        // [[SetPrototypeOf]] ( V )
        // * ...
        // * If target is non-extensible, [[SetPrototypeOf]] must return false,
        //   unless V is the SameValue as the target's observed [[GetPrototypeOf]]
        //   value.
        if !all_extensible {
            return_failure!(
                isolate,
                should_throw,
                new_type_error_with_args_js_object(MessageTemplate::NonExtensibleProto, object)
            );
        }
        // Before we can set the prototype we need to be sure prototype cycles are
        // prevented.  It is sufficient to validate that the receiver is not in the
        // new prototype chain.
        let mut receiver = <Tagged<JSReceiver>>::new();
        if try_cast_tagged_union::<JSReceiver, _, _, _, CastTraitsJSReceiver, _>(value.deref_2(), receiver.p()) {
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    isolate,
                    receiver,
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !iter.is_at_end() {
                if iter.get_current::<JSReceiver, Tagged<JSReceiver>>().base.base.eq(object.deref().base.base) {
                    // Cycle detected.
                    return_failure_2!(isolate, should_throw, new_type_error(MessageTemplate::CyclicProto));
                }
                iter.advance();
            }
        }
        // Set the new prototype of the object.

        isolate.update_protectors_on_set_prototype(real_receiver, DirectHandle::from_direct_handle_js_prototype(value));
        let new_map: DirectHandle<Map> = {
            rt::local!(t = MapUpdater::construct(isolate, map));
            <DirectHandle<Map>>::from_handle(t.apply_prototype_transition(value))
        };
        // DCHECK(new_map->prototype() == *value);
        Self::migrate_to_map(isolate, real_receiver, new_map, 0);
        // DCHECK_IMPLIES(!new_map->is_dictionary_map() && !map->is_deprecated() &&
        //     !IsUndefined(new_map->get_back_pointer()), size == object->Size());
        just(true)
    }

    /// Makes the object prototype immutable
    /// Never called from JavaScript
    pub unsafe fn set_immutable_proto(isolate: Ptr<Isolate>, object: DirectHandle<Self>) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        let map = <DirectHandle<Map>>::with_object(object.map(), isolate);
        // Nothing to do if prototype is already set.
        if map.is_immutable_proto() {
            return;
        }
        let new_map = Map::transition_to_immutable_proto(isolate, map);
        object.set_map_isolate::<Isolate>(isolate, new_map.deref(), RELEASE_STORE);
    }

    pub unsafe fn ensure_can_contain_elements_java_script_arguments(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        args: Ptr<JavaScriptArguments>,
        arg_count: u32,
        mode: EnsureElementsMode,
    ) {
        Self::ensure_can_contain_elements(
            isolate,
            object,
            FullObjectSlot::with_ptr_ptr(args.address_of_arg_at(0)),
            arg_count,
            mode,
        );
    }

    pub unsafe fn validate_elements(isolate: Ptr<Isolate>, object: Tagged<Self>) {}

    /// Would we convert a fast elements array to dictionary mode given
    /// an access at key?
    pub unsafe fn would_convert_to_slow_elements(&self, index: u32) -> bool {
        if !self.has_fast_elements() {
            return false;
        }
        let capacity = *Ptr::to(&mut self.elements().ulength()).value_move();
        let mut new_capacity: u32 = 0;
        should_convert_to_slow_elements_js_object(Tagged::from_ptr(self.p()), capacity, index, new_capacity.p())
    }
}

pub unsafe fn should_convert_to_fast_elements(
    object: Tagged<JSObject>,
    dictionary: Tagged<NumberDictionary>,
    index: u32,
    new_capacity: Ptr<u32>,
) -> bool {
    // If properties with non-standard attributes or accessors were added, we
    // cannot go back to fast elements.
    if dictionary.requires_slow_elements() {
        return false;
    }
    // Adding a property with this index will require slow elements.
    if index >= Smi::MAX_VALUE as u32 {
        return false;
    }
    if is_js_array_heap_object(object.base) {
        let length = cast::<JSArray, JSObject, _, Tagged<JSArray>>(object).length().base;
        if !is_smi_object(length) {
            return false;
        }
        *new_capacity.m() = Smi::to_int(length) as u32;
    } else if is_js_arguments_object_heap_object(object.base) {
        return false;
    } else {
        *new_capacity.m() = dictionary.max_number_key().wrapping_add(1);
    }
    *new_capacity.m() = (index + 1).max(*new_capacity);
    let dictionary_size =
        dictionary.capacity().wrapping_mul(HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE as u32);
    // Turn fast if the dictionary only saves 50% space.
    2u32.wrapping_mul(dictionary_size) >= *new_capacity
}

pub unsafe fn best_fitting_fast_elements_kind(object: Tagged<JSObject>) -> ElementsKind {
    if !object.map().can_have_fast_transitionable_elements_kind() {
        return ElementsKind::HOLEY_ELEMENTS;
    }
    if object.has_sloppy_arguments_elements() {
        return ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS;
    }
    if object.has_string_wrapper_elements() {
        return ElementsKind::FAST_STRING_WRAPPER_ELEMENTS;
    }
    // DCHECK(object->has_dictionary_elements());
    let dictionary = object.element_dictionary();
    let mut kind = ElementsKind::HOLEY_SMI_ELEMENTS;
    let range = dictionary.iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let mut key = TaggedObject::new();
            if !dictionary.to_key_read_only_roots::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, BaseShape<u32>>(get_read_only_roots(), i, key.p()) {
                break 'next;
            }
            if is_number(key) {
                let value = dictionary.value_at(i);
                if !is_number(value) {
                    return ElementsKind::HOLEY_ELEMENTS;
                }
                if !is_smi_object(value) {
                    if !V8_FLAGS.unbox_double_arrays.to_value() {
                        return ElementsKind::HOLEY_ELEMENTS;
                    }
                    kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                }
            }
        }
        begin.inc();
    }
    kind
}

impl JSObject {
    pub unsafe fn add_data_element(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> Maybe<bool> {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // DCHECK(object->map()->is_extensible());
        let mut old_length: u32 = 0;
        let mut new_capacity: u32 = 0;
        if is_js_array_heap_object(object.deref().base) {
            check!(
                Object::to_array_length(
                    cast::<JSArray, Self, _, Tagged<JSArray>>(object.deref()).length().base,
                    old_length.p()
                ),
                c"Object::ToArrayLength(Cast<JSArray>(*object)->length(), &old_length)"
            );
        }
        let mut kind = object.get_elements_kind();
        let elements = object.elements();
        let mut dictionary_kind = ElementsKind::DICTIONARY_ELEMENTS;
        if is_sloppy_arguments_elements_kind(kind) {
            elements.assign::<Union<FixedArray, NumberDictionary>, _>(
                cast::<SloppyArgumentsElements, FixedArrayBase, _, Tagged<SloppyArgumentsElements>>(elements)
                    .arguments(),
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
                cast::<NumberDictionary, FixedArrayBase, _, _>(elements),
                index,
                new_capacity.p(),
            ) {
                best_fitting_fast_elements_kind(object.deref())
            } else {
                dictionary_kind
            };
        } else if should_convert_to_slow_elements_js_object(
            object.deref(),
            *Ptr::to(&mut elements.ulength()).value_move(),
            index,
            new_capacity.p(),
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
        maybe_return!((*accessor).add(isolate, object, index, value, attributes, new_capacity), nothing::<bool>());
        if is_js_array_heap_object(object.deref().base) && index >= old_length {
            let new_length = DirectHandle::<Number, Handle<Number>>::from_handle(
                isolate.factory().new_number_from_uint_young(index.wrapping_add(1)),
            );
            cast::<JSArray, Self, _, Tagged<JSArray>>(object.deref())
                .set_length_number(new_length.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        just(true)
    }

    pub unsafe fn transition_elements_kind(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        mut to_kind: ElementsKind,
    ) {
        let from_kind = object.get_elements_kind();
        if is_holey_elements_kind(from_kind) {
            to_kind = get_holey_elements_kind(to_kind);
        }
        if from_kind == to_kind {
            return;
        }
        // This method should never be called for any other case.
        rt::dcheck!(is_fast_elements_kind(from_kind) || is_nonextensible_elements_kind(from_kind));
        rt::dcheck!(is_fast_elements_kind(to_kind) || is_nonextensible_elements_kind(to_kind));
        rt::dcheck!(!matches!(from_kind, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND));
        Self::update_allocation_site::<{ AllocationSiteUpdateMode::Update as i32 }>(isolate, object, to_kind);
        if object.elements().base.base.eq(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base.base)
            || is_double_elements_kind(from_kind) == is_double_elements_kind(to_kind)
        {
            // No change is needed to the elements() buffer, the transition
            // only requires a map change.
            let new_map = Self::get_elements_transition_map(isolate, object, to_kind);
            Self::migrate_to_map(isolate, object, new_map, 0);
            if FlagValues::TRACE_ELEMENTS_TRANSITIONS.to_value() {
                let elms = <DirectHandle<FixedArrayBase>>::with_object(object.elements(), isolate);
                Self::print_elements_transition(*stdout.p(), object, from_kind, elms, to_kind, elms);
            }
        } else {
            rt::dcheck!(
                (is_smi_elements_kind(from_kind) && is_double_elements_kind(to_kind))
                    || (is_double_elements_kind(from_kind) && is_object_elements_kind(to_kind))
            );
            let c = *Ptr::to(&mut object.elements().ulength()).value_move();
            if ElementsAccessor::for_kind(to_kind).grow_capacity_and_convert(isolate, object, c).is_nothing() {
                // TODO(victorgomes): Temporarily forcing a fatal error here in case of
                // overflow, until all users of TransitionElementsKind can handle
                // exceptions.
                fatal!(c"Fatal JavaScript invalid size error when transitioning elements kind");
            }
        }
    }
}

pub unsafe fn holey_elements_usage_fixed_array(object: Tagged<JSObject>, store: Tagged<FixedArray>) -> u32 {
    let isolate = Isolate::Current();
    let limit: u32 = if is_js_array_heap_object(object.base) {
        Smi::to_uint(cast::<JSArray, JSObject, _, Tagged<JSArray>>(object).length().base)
    } else {
        *Ptr::to(&mut store.ulength()).value_move()
    };
    let mut used: u32 = 0;
    for i in 0..limit {
        if !store.is_the_hole(isolate, i) {
            used = used.wrapping_add(1);
        }
    }
    used
}

pub unsafe fn holey_elements_usage_fixed_double_array(
    object: Tagged<JSObject>,
    store: Tagged<FixedDoubleArray>,
) -> u32 {
    let isolate = Isolate::Current();
    let limit: u32 = if is_js_array_heap_object(object.base) {
        Smi::to_uint(cast::<JSArray, JSObject, _, Tagged<JSArray>>(object).length().base)
    } else {
        *Ptr::to(&mut store.ulength()).value_move()
    };
    let mut used: u32 = 0;
    for i in 0..limit {
        if !store.is_the_hole_isolate(isolate, i) {
            used = used.wrapping_add(1);
        }
    }
    used
}

impl JSObject {
    /// Gets the number of currently used elements.
    pub unsafe fn get_fast_elements_usage(&self) -> u32 {
        let store = self.elements();
        let on = self.get_elements_kind();
        match on {
            ElementsKind::PACKED_SMI_ELEMENTS
            | ElementsKind::PACKED_DOUBLE_ELEMENTS
            | ElementsKind::PACKED_ELEMENTS
            | ElementsKind::PACKED_FROZEN_ELEMENTS
            | ElementsKind::PACKED_SEALED_ELEMENTS
            | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS => {
                if is_heap_object::<JSArray, CastTraitsJSArray>(self.base.base.p()) {
                    Smi::to_uint(
                        cast_ptr::<JSArray, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                            .length()
                            .base,
                    )
                } else {
                    *Ptr::to(&mut store.ulength()).value_move()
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
                    store.assign::<Union<FixedArray, NumberDictionary>, _>(
                        cast::<SloppyArgumentsElements, FixedArrayBase, _, Tagged<SloppyArgumentsElements>>(store)
                            .arguments(),
                    );
                }
                holey_elements_usage_fixed_array(
                    Tagged::from_ptr(self.p()),
                    cast::<FixedArray, FixedArrayBase, _, _>(store),
                )
            }
            ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                if *Ptr::to(&mut self.elements().ulength()).value_move() == 0 {
                    return 0;
                }
                holey_elements_usage_fixed_double_array(
                    Tagged::from_ptr(self.p()),
                    cast::<FixedDoubleArray, FixedArrayBase, _, _>(store),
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
    // DCHECK_EQ(LookupIterator::INTERCEPTOR, it->state());
    pub unsafe fn get_property_with_interceptor(it: Ptr<LookupIterator>, done: Ptr<bool>) -> MaybeHandle<JSAny> {
        get_property_with_interceptor_internal(it, it.get_interceptor(), done)
    }

    /// Support functions for v8 api (needed for correct interceptor behavior).
    pub unsafe fn has_real_named_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        JSReceiver::has_property(it)
    }

    pub unsafe fn has_real_element_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        index: u32,
    ) -> Maybe<bool> {
        rt::local!(
            it = LookupIterator::construct_with_index_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                index as usize,
                DirectHandle::from_direct_handle_js_object(object),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        JSReceiver::has_property(it)
    }

    pub unsafe fn has_real_named_callback_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_object(object),
                *key,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        let maybe_result = JSReceiver::get_property_attributes(it);
        if maybe_result.is_just() {
            just(matches!(it.state(), LookupIteratorState::ACCESSOR))
        } else {
            nothing::<bool>()
        }
    }
}

impl JSGlobalObject {
    pub unsafe fn invalidate_property_cell(global: DirectHandle<Self>, name: DirectHandle<Name>) {
        let isolate = Isolate::Current();
        // Regardless of whether the property is there or not invalidate
        // Load/StoreGlobalICs that load/store through global object's prototype.
        JSObject::invalidate_prototype_validity_cell(global.deref());
        rt::dcheck!(!JSReceiver::has_fast_properties(&global));
        let dictionary = direct_handle_tagged::<GlobalDictionary, _, Handle_2<GlobalDictionary>>(
            global.global_dictionary(ACQUIRE_LOAD),
            isolate,
        );
        let entry = dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, GlobalDictionaryShape, BaseNameDictionaryShape>(isolate, name);
        if entry.is_not_found() {
            return;
        }
        let cell = <DirectHandle<PropertyCell>>::with_object(dictionary.cell_at(entry), isolate);
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(cell.value(), isolate);
        let mut details = cell.property_details();
        details = details.set_cell_type(PropertyCellType::Mutable);
        PropertyCell::invalidate_and_replace_entry(isolate, dictionary, entry, details, value);
    }

    /// https://tc39.es/ecma262/#sec-hasrestrictedglobalproperty
    pub unsafe fn has_restricted_global_property(
        isolate: Ptr<Isolate>,
        global: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        let mut config = LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR;
        if global.has_named_interceptor() && global.get_named_interceptor().has_dont_delete_property() {
            config = LookupIteratorConfiguration::OWN;
        }
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_global_object(global),
                name,
                DirectHandle::from_direct_handle_js_global_object(global),
                config
            )
        );
        let maybe = JSReceiver::get_property_attributes(it);
        if maybe.is_nothing() {
            return nothing::<bool>();
        }
        // Global var and function bindings (except those that are introduced by
        // non-strict direct eval) are non-configurable and are therefore restricted
        // global properties.
        just((maybe.from_just() & DONT_DELETE) != 0)
    }
}

impl JSDate {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        constructor: DirectHandle<JSFunction>,
        new_target: DirectHandle<JSReceiver>,
        mut tv: f64,
    ) -> MaybeDirectHandle<Self> {
        let mut result = <DirectHandle<Self>>::new();
        if !cast::<Self, JSObject, _, MaybeHandle<Self>>(JSObject::make(
            constructor,
            new_target,
            DirectHandle::new(),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ))
        .to_direct_handle_direct_handle_ptr(result.p())
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if DateCache::try_time_clip(tv.p()) {
            result.arrow().arrow().arrow().set_value_isolate(isolate, tv);
        } else {
            result.set_nan_value();
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the time value (UTC) identifying the current time in milliseconds.
    pub unsafe fn current_time_value(isolate: Ptr<Isolate>) -> isize {
        if V8_FLAGS.log_timer_events.to_value() {
            log!(isolate, current_time_event());
        }
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return 4;
        }
        // According to ECMA-262, section 15.9.1, page 117, the precision of
        // the number in a Date object representing a particular instant in
        // time is milliseconds. Therefore, we floor the result of getting
        // the OS time.
        V8::get_current_platform().current_clock_time_milliseconds()
    }

    /// Returns the date field with the specified index.
    /// See FieldIndex for the list of date fields.
    /// Arguments and result are raw Address values because this is called
    /// via ExternalReference.
    /// {raw_date} is a tagged Object pointer.
    /// {smi_index} is a tagged Smi.
    /// The return value is a tagged Object pointer.
    pub unsafe fn get_field(isolate: Ptr<Isolate>, raw_object: usize, smi_index: usize) -> usize {
        // Called through call_c_function.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let object = TaggedObject::with_usize(raw_object);
        let index = TaggedSmi::with_ptr(smi_index);
        cast::<Self, Object, _, Tagged<Self>>(object)
            .do_get_field(isolate, JSDateFieldIndex::from_raw(index.value() as u32))
            .ptr()
    }

    pub unsafe fn do_get_field(&self, isolate: Ptr<Isolate>, index: JSDateFieldIndex) -> TaggedObject {
        let date_cache = isolate.date_cache();
        if (index as i32) < JSDateFieldIndex::FIRST_UNCACHED_FIELD as i32 {
            let stamp = self.cache_stamp().base;
            if stamp.ne(isolate.date_cache_stamp().base) && HeapObject::is_smi_object(stamp) {
                // Since the stamp is not NaN, the value is also not NaN.
                let local_time_ms = date_cache.to_local(rt::f64_to_isize(self.value()));
                self.set_cached_fields(isolate, local_time_ms, date_cache);
            }
            match index {
                JSDateFieldIndex::Year => return self.year().base,
                JSDateFieldIndex::Month => return self.month().base,
                JSDateFieldIndex::Day => return self.day().base,
                JSDateFieldIndex::Weekday => return self.weekday().base,
                JSDateFieldIndex::Hour => return self.hour().base,
                JSDateFieldIndex::Minute => return self.min().base,
                JSDateFieldIndex::Second => return self.sec().base,
                _ => {
                    unreachable!();
                }
            }
        }
        if index as i32 >= JSDateFieldIndex::FIRST_UTC_FIELD as i32 {
            return self.get_utc_field(index, self.value(), date_cache);
        }
        let time = self.value();
        if isnan_f64(time) {
            return TaggedObject::from_tagged_impl(get_read_only_roots().nan_value().base.base.base);
        }
        let local_time_ms = date_cache.to_local(rt::f64_to_isize(time));
        let days = DateCache::days_from_time(local_time_ms);
        if matches!(index, JSDateFieldIndex::Days) {
            return TaggedObject::from_tagged_impl(Smi::from_int(days).base);
        }
        let time_in_day_ms = DateCache::time_in_day(local_time_ms, days);
        if matches!(index, JSDateFieldIndex::Millisecond) {
            return TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms % 1000).base);
        }
        rt::dcheck!(matches!(index, JSDateFieldIndex::TimeInDay));
        TaggedObject::from_tagged_impl(Smi::from_int(time_in_day_ms).base)
    }

    pub unsafe fn get_utc_field(
        &self,
        index: JSDateFieldIndex,
        value: f64,
        date_cache: Ptr<DateCache>,
    ) -> TaggedObject {
        rt::dcheck!(index as i32 >= JSDateFieldIndex::FIRST_UTC_FIELD as i32);
        if isnan_f64(value) {
            return TaggedObject::from_tagged_impl(get_read_only_roots().nan_value().base.base.base);
        }
        let time_ms: isize = rt::f64_to_isize(value);
        if matches!(index, JSDateFieldIndex::TimezoneOffset) {
            return TaggedObject::from_tagged_impl(Smi::from_int(date_cache.timezone_offset_ms(time_ms)).base);
        }
        let days = DateCache::days_from_time(time_ms);
        if matches!(index, JSDateFieldIndex::WeekdayUTC) {
            return TaggedObject::from_tagged_impl(Smi::from_int(date_cache.weekday(days)).base);
        }
        if index as i32 <= JSDateFieldIndex::DayUTC as i32 {
            let mut year: i32 = 0;
            let mut month: i32 = 0;
            let mut day: i32 = 0;
            date_cache.year_month_day_from_days(days, year.p(), month.p(), day.p());
            if matches!(index, JSDateFieldIndex::YearUTC) {
                return TaggedObject::from_tagged_impl(Smi::from_int(year).base);
            }
            if matches!(index, JSDateFieldIndex::MonthUTC) {
                return TaggedObject::from_tagged_impl(Smi::from_int(month).base);
            }
            rt::dcheck!(matches!(index, JSDateFieldIndex::DayUTC));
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

    pub unsafe fn set_value_isolate(&self, isolate: Ptr<Isolate>, value: f64) {
        self.set_value(value);
        let date_cache = isolate.date_cache();
        // Since the stamp is not NaN, the value is also not NaN.
        let local_time_ms = date_cache.to_local(rt::f64_to_isize(value));
        self.set_cached_fields(isolate, local_time_ms, date_cache);
    }

    pub unsafe fn set_nan_value(&self) {
        self.set_value(f64::NAN);
        let nan = Tagged::from_tagged_read_only(get_read_only_roots().nan_value());
        self.set_cache_stamp(TaggedUnion::from_tagged(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_year(TaggedUnion::from_tagged(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_month(TaggedUnion::from_tagged(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_day(TaggedUnion::from_tagged(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_hour(TaggedUnion::from_tagged(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_min(TaggedUnion::from_tagged(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_sec(TaggedUnion::from_tagged(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_weekday(TaggedUnion::from_tagged(nan), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    pub unsafe fn update_fields_after_deserialization(&self, isolate: Ptr<Isolate>) {
        let time = self.value();
        if isnan_f64(time) {
            // In this case all the cached fields are set to NaNs, thus no updates
            // necessary.
            return;
        }
        let date_cache = isolate.date_cache();
        let local_time_ms = date_cache.to_local(rt::f64_to_isize(time));
        self.set_cached_fields(isolate, local_time_ms, date_cache);
    }

    /// Computes and caches the cacheable fields of the date.
    #[inline]
    pub unsafe fn set_cached_fields(&self, isolate: Ptr<Isolate>, local_time_ms: isize, date_cache: Ptr<DateCache>) {
        let days = DateCache::days_from_time(local_time_ms);
        let time_in_day_ms = DateCache::time_in_day(local_time_ms, days);
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        date_cache.year_month_day_from_days(days, year.p(), month.p(), day.p());
        let weekday = date_cache.weekday(days);
        let hour = time_in_day_ms / (60 * 60 * 1000);
        let min = time_in_day_ms / (60 * 1000) % 60;
        let sec = time_in_day_ms / 1000 % 60;
        self.set_cache_stamp(
            TaggedUnion::from_tagged_smi(isolate.get_date_cache_stamp_and_record_usage()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        self.set_year(TaggedUnion::from_tagged_smi(Smi::from_int(year)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_month(TaggedUnion::from_tagged_smi(Smi::from_int(month)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_day(TaggedUnion::from_tagged_smi(Smi::from_int(day)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_weekday(TaggedUnion::from_tagged_smi(Smi::from_int(weekday)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_hour(TaggedUnion::from_tagged_smi(Smi::from_int(hour)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_min(TaggedUnion::from_tagged_smi(Smi::from_int(min)), WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.set_sec(TaggedUnion::from_tagged_smi(Smi::from_int(sec)), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }
}

impl JSMessageObject {
    pub unsafe fn initialize_source_positions(isolate: Ptr<Isolate>, message: DirectHandle<Self>) {
        // DCHECK(!message->did_ensure_source_positions_available());
        Script::init_line_ends(isolate, direct_handle_tagged(message.script(), isolate));
        if message.shared_info().eq(Smi::from_int(-1).base) {
            message.set_shared_info(
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        // DCHECK(IsSharedFunctionInfo(message->shared_info()));
        // DCHECK_GE(message->bytecode_offset().value(), FUNCTION_ENTRY_BYTECODE_OFFSET);
        let shared_info = Handle_2::with_object(
            cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(message.shared_info()),
            isolate,
        );
        let mut is_compiled_scope = IsCompiledScope::new();
        SharedFunctionInfo::ensure_bytecode_array_available(
            isolate,
            shared_info,
            is_compiled_scope.p(),
            CreateSourcePositions::new(true),
        );
        SharedFunctionInfo::ensure_source_positions_available(isolate, DirectHandle::from_handle(shared_info));
        // DCHECK(shared_info->has_bytecode_array());
        let position = shared_info.abstract_code(isolate).source_position(isolate, message.bytecode_offset().value());
        rt::dcheck!(position >= 0);
        message.set_start_position(position);
        message.set_end_position(position.wrapping_add(1));
        message
            .set_shared_info(TaggedObject::from_tagged_impl(Smi::zero().base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn get_line_number(&self) -> i32 {
        rt::dcheck!(self.did_ensure_source_positions_available());
        if self.start_position() == -1 {
            return Message::NO_LINE_NUMBER_INFO;
        }
        // DCHECK(script()->has_line_ends());
        <DirectHandle<Script>>::with_object(self.script(), Isolate::Current());
        let mut info = ScriptPositionInfo::new();
        if !self.script().get_position_info(self.start_position(), info.p(), OffsetFlag::WithOffset) {
            return Message::NO_LINE_NUMBER_INFO;
        }
        info.line.wrapping_add(1)
    }

    pub unsafe fn get_column_number(&self) -> i32 {
        rt::dcheck!(self.did_ensure_source_positions_available());
        if self.start_position() == -1 {
            return -1;
        }
        // DCHECK(script()->has_line_ends());
        <DirectHandle<Script>>::with_object(self.script(), Isolate::Current());
        let mut info = ScriptPositionInfo::new();
        if !self.script().get_position_info(self.start_position(), info.p(), OffsetFlag::WithOffset) {
            return -1;
        }
        // Note: No '+1' in contrast to get_line_number.
        info.column
    }

    pub unsafe fn get_source(&self) -> Tagged<String> {
        let script_object = self.script();
        if script_object.has_valid_source() {
            let source = TaggedObject::from_tagged_impl(script_object.source().base.base);
            if is_string(source) {
                return cast::<String, Object, _, _>(source);
            }
        }
        Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(Isolate::Current()).empty_string())
    }

    /// Returns the source code line containing the given source
    /// position, or the empty string if the position is invalid.
    /// ensure_source_positions_available must have been called before calling this.
    pub unsafe fn get_source_line(&self) -> DirectHandle<String> {
        let isolate = Isolate::Current();
        if matches!(self.script().type_(), ScriptType::Wasm) {
            return DirectHandle::from_handle_internalized_string(isolate.factory().empty_string());
        }
        let mut info = ScriptPositionInfo::new();
        rt::dcheck!(self.did_ensure_source_positions_available());
        // DCHECK(script()->has_line_ends());
        if !self.script().get_position_info(self.start_position(), info.p(), OffsetFlag::WithOffset) {
            return DirectHandle::from_handle_internalized_string(isolate.factory().empty_string());
        }
        let src = Handle_2::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(self.script().source()),
            isolate,
        );
        DirectHandle::from_handle(isolate.factory().new_sub_string_handle(
            src,
            info.line_start as u32,
            info.line_end as u32,
        ))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/js_objects.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
