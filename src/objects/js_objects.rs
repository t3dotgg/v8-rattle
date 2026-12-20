// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-objects-inl.h, src/objects/js-objects.cc, src/objects/js-objects.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::stdout;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{
    ExternalPointerTag, TagRange, kFirstExternalTypeTag, kHeapObjectTag, kLastExternalTypeTag,
};
use crate::include::v8_maybe::{
    Maybe, kNullMaybe, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137, v8_Nothing_135_f3b17,
};
use crate::include::v8_message::Message;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_platform::Platform;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::Intercepted;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_PropertyDescriptor_e0e2f;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_Tagged_NativeContext};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_8f24};
use crate::lib::__vector::vector::vector_PropertyDescriptor;
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::{AllowAllocationTag, ClearRecordedSlotsTag, CreateSourcePositionsTag, HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::atomicops::Relaxed_Store_i32;
use crate::src::base::bit_field::BitField_i32_10_20;
use crate::src::base::logging::{
    FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_a50cb,
    base_CmpNEImpl_T_T_425_6be21, kUnimplementedCodeMessage,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::common::assert_scope::{
    AllowJSObjectModification, AllowSideEffectsInInterruptHandler, DisallowDeoptimization, DisallowJavascriptExecution,
};
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, InterceptorResult, LanguageMode, NewJSObjectType, OrdinaryToPrimitiveHint,
    PropertiesEnumerationMode, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, ShouldThrow, StoreOrigin,
    ToPrimitiveHint, WhereToStart, allocation_type, concurrency_mode, interceptor_result, is_sloppy, kAcquireLoad,
    kCppHeapPointerSlotSize, kDontThrow, kEmbedderDataSlotSize, kEmbedderDataSlotSizeInTaggedSlots, kEnumerationOrder,
    kMaxUInt32, kRelaxedLoad, kRelaxedStore, kReleaseStore, kStartAtPrototype, kStartAtReceiver, kTaggedSize,
    kTaggedSizeLog2, kThrowOnError, new_js_object_type, ordinary_to_primitive_hint, store_origin, to_primitive_hint,
};
use crate::src::common::message_template::{MessageTemplate, MessageTemplateFromInt, message_template};
use crate::src::date::date::DateCache;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::JavaScriptFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSPrototype, DirectHandle_Number, DirectHandle_Union_FunctionTemplateInfo_Null, Handle,
    HandleScope, direct_handle_Object, handle_Object, indirect_handle_Isolate_ptr,
    internal_direct_handle_T_Isolate_ptr_140_5390d, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_direct_handle_T_Isolate_ptr_140_b792d, internal_handle_T_Isolate_ptr_72_3c72b,
    internal_handle_T_Isolate_ptr_72_9e799, internal_handle_T_Isolate_ptr_72_a2e4f,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeDirectHandle_JSPrototype, MaybeHandle, MaybeObjectDirectHandle, kNullMaybeHandle_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::{AllocationSite, AllocationSiteCache};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{
    Cast_569, Cast_HeapObject_Object_Tagged, Is_JSArgumentsObject, Is_JSArray, Is_JSArrayBuffer, Is_JSArrayIterator,
    Is_JSDate, Is_JSGeneratorObject, Is_JSGlobalObject, Is_JSGlobalProxy, Is_JSMap, Is_JSMapIterator,
    Is_JSPrimitiveWrapper, Is_JSProxy, Is_JSRegExp, Is_JSSet, Is_JSSetIterator, Is_JSTypedArray, Is_JSWeakMap,
    Is_JSWeakSet, Is_WasmObject, Is_d493, TryCast_JSPrototype_Object_DirectHandle,
    TryCast_JSReceiver_JSPrototype_Tagged, TryCast_PrototypeInfo_7a39, TryCast_Script_HeapObject_Tagged,
    TryCast_String__Object_Tagged, internal_Cast_T_SourceLocation_520_00f89, internal_Cast_T_SourceLocation_520_1f0eb,
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_97cd9, internal_Cast_T_SourceLocation_520_a53cd,
    internal_Cast_T_SourceLocation_520_bf315, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5, internal_UncheckedCast_Tagged_Object_244_822fb,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary, Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
    NumberDictionary, NumberDictionaryShape,
};
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessor_vtable};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, DICTIONARY_ELEMENTS, ElementsKind, ElementsKindToString,
    FAST_SLOPPY_ARGUMENTS_ELEMENTS, FAST_STRING_WRAPPER_ELEMENTS, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    GetHoleyElementsKind, GetMoreGeneralElementsKind, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS,
    HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS, HOLEY_SMI_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS,
    INT8_ELEMENTS, IsDictionaryElementsKind, IsDoubleElementsKind, IsFastElementsKind, IsFrozenElementsKind,
    IsHoleyElementsKind, IsNonextensibleElementsKind, IsObjectElementsKind, IsSealedElementsKind,
    IsSloppyArgumentsElementsKind, IsSlowArgumentsElementsKind, IsSmiElementsKind, IsSmiOrObjectElementsKind,
    IsStringWrapperElementsKind, IsTransitionableFastElementsKind, IsTypedArrayOrRabGsabTypedArrayElementsKind,
    NO_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_FROZEN_ELEMENTS, PACKED_NONEXTENSIBLE_ELEMENTS,
    PACKED_SEALED_ELEMENTS, PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, SLOW_SLOPPY_ARGUMENTS_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
    WASM_ARRAY_ELEMENTS,
};
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, WeakArrayList, kDefaultMode};
use crate::src::objects::fixed_array_base::{FixedArrayBase, kMaxFixedArrayCapacity};
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo, IsAccessorPair, IsBigInt, IsFunctionTemplateInfo, IsGlobalDictionary,
    IsJSArgumentsObject_Tagged_HeapObject, IsJSArray_Tagged_HeapObject, IsJSBoundFunction_Tagged_HeapObject,
    IsJSDeferredModuleNamespace_Tagged_HeapObject, IsJSError_HeapObject_ptr, IsJSFunction,
    IsJSFunction_Tagged_HeapObject, IsJSGlobalObject_Tagged_HeapObject, IsJSGlobalProxy_Tagged_HeapObject,
    IsJSModuleNamespace, IsJSModuleNamespace_Tagged_HeapObject, IsJSObjectPrototype, IsJSObject_Tagged_HeapObject,
    IsJSProxy, IsJSProxy_Tagged_HeapObject, IsJSReceiver, IsJSTypedArray_Tagged_HeapObject, IsMap_Tagged_HeapObject,
    IsNumberDictionary_Tagged_HeapObject, IsPropertyArray_Tagged_HeapObject, IsPropertyDictionary,
    IsPropertyDictionary_Tagged_HeapObject, IsScript, IsSharedFunctionInfo, IsString, IsString_Tagged_HeapObject,
    IsSymbol, IsSymbol_Tagged_HeapObject, IsUninitializedHeapNumber, IsUninitializedHeapNumber_Tagged_HeapObject,
    IsWasmObject, IsWasmObject_Tagged_HeapObject, IsWeakArrayList,
};
use crate::src::objects::hole::UninitializedHole;
use crate::src::objects::instance_type::{
    InstanceType, IsJSAPIObjectWithEmbedderSlots_InstanceType, IsJSApiObject_InstanceType,
    IsJSBoundFunction_InstanceType, IsJSFunction_InstanceType, IsJSGlobalProxy_InstanceType, IsJSObject, IsJSObjectMap,
    IsJSObjectWithEmbedderSlots_InstanceType, IsJSObject_InstanceType, IsJSProxy_InstanceType,
    IsJSSpecialApiObject_InstanceType, IsJSSpecialObject_InstanceType, IsJSWrappedFunction_InstanceType,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{JSMap, JSSet, JSWeakMap, JSWeakSet};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_display_names::JSDisplayNames;
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype, JSWrappedFunction,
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
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::{IsMetaMap, IsPrimitive, Map};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::{IsUniqueName, Name, Symbol};
use crate::src::objects::object_predicates::{
    IsAnyObjectThatCanBeTrackedAsPrototype, IsAnyObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject,
    IsJSObjectThatCanBeTrackedAsPrototype, IsNumber, IsShared, IsSmi_Tagged_Object,
};
use crate::src::objects::objects::{
    ACCESSOR_GETTER, ACCESSOR_SETTER, ALLOW_CONVERTED_DOUBLE_ELEMENTS, ALLOW_COPIED_DOUBLE_ELEMENTS,
    CLEAR_INOBJECT_PROPERTIES, DONT_ALLOW_DOUBLE_ELEMENTS, EnforceDefineSemantics, EnsureElementsMode, GetShouldThrow,
    IsAccessCheckNeeded_Tagged_HeapObject, IsCallable, IsCustomElementsReceiverMap, IsSpecialReceiverMap,
    KEEP_INOBJECT_PROPERTIES, MakeEntryPair_DirectHandle_Object, Object, PropertyNormalizationMode, SKIP_WRITE_BARRIER,
    SPECIAL_TRANSITION, ShortPrint_StringStream_ptr, UPDATE_WRITE_BARRIER, WriteBarrierMode, enforce_define_semantics,
    kVariableSizeSentinel,
};
use crate::src::objects::objects_body_descriptors::JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor;
use crate::src::objects::oddball::{IsBoolean, Null, Undefined};
use crate::src::objects::oddball_predicates::{
    IsNull, IsNullOrUndefined, IsNull_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject,
    IsUninitializedHole,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, ALL_PROPERTIES, DONT_DELETE, DONT_ENUM, ENUMERABLE_STRINGS, FROZEN, FieldStorageLocation, NONE,
    ONLY_ENUMERABLE, PropertyAttributes, PropertyAttributesFromInt, PropertyCellType, PropertyConstness,
    PropertyDetails, PropertyFilter, READ_ONLY, Representation, SEALED, kFirstInobjectPropertyOffsetBitCount,
    kMaxNumberOfDescriptors, property_cell_type, property_constness, property_kind, property_location,
};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::prototype_info::{PrototypeInfo, PrototypeUsers};
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag, script_type};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::slots::{
    FullObjectSlot, SlotBase_CompressedObjectSlot_u32_4, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_4d82c,
    internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    ReadOnly, Tagged_803d, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Number, Tagged_Object, Tagged_Smi,
    Tagged_Union_Smi_LoadHandler, Tagged_Union_Smi_WeakArrayList, Tagged_Union_StackTraceInfo_TheHole, Tagged_faf3,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedField_JSAny, TaggedField_Object, TaggedField_Object_12, TaggedField_Object_16, TaggedMember_9463,
    TaggedMember_FixedArrayBase, TaggedMember_JSAny, TaggedMember_JSGlobalProxy, TaggedMember_JSReceiver,
    TaggedMember_Number, TaggedMember_Object, TaggedMember_Script, TaggedMember_Smi, TaggedMember_String_,
    TaggedMember_Union_Smi_SharedFunctionInfo, TaggedMember_Union_StackTraceInfo_TheHole, UnalignedDoubleMember,
};
use crate::src::objects::tagged_impl::{ShortPrint__IO_FILE_ptr, TaggedImpl};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{
    JSAny, JSCallable, Union_Smi_4234, Union_Smi_FixedArray_Undefined, Union_Smi_HeapNumber_0f9f,
    Union_Smi_HeapNumber_7edb, Union_Smi_b316, Union_e133, internal_Union_e13b5,
};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::{
    InitExternalPointerField_ExternalPointerTag, ReadExternalPointerField_ExternalPointerTagRange,
    internal_ExternalPointerMember_b9afb,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{PrintF, PrintF__IO_FILE_ptr};
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmCustomMapWrapper, WasmGlobalObject, WasmInstanceObject, WasmMemoryObject, WasmModuleObject,
    WasmStackObject, WasmSuspendingObject, WasmTableObject, WasmTagObject,
};
use rt::offset_of;

impl JSObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn elements(this: *const Self) -> internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject> {
        (*this).elements_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn elements_RelaxedLoadTag(
        this: *const Self,
        p1: RelaxedLoadTag,
    ) -> internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject> {
        TaggedMember_FixedArrayBase::internal_Relaxed_Load_const_4fbeb(&raw const (*this).elements_)
    }

    #[inline]
    pub unsafe fn set_elements(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArrayBase::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_c13ad(
            &raw mut (*this).elements_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn GetProperty_DirectHandle_Name(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> MaybeHandle<Object> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(receiver),
            name,
            DirectHandle::<JSAny>::new_T_669::<Self>(receiver),
            LookupIterator::DEFAULT,
        );
        if !LookupIterator::IsFound(it) {
            return MaybeHandle::<Object>::new_T_39::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    LookupIterator::factory(it) as *mut FactoryBase<Factory>
                ),
            );
        }
        Object::GetProperty(it, false)
    }

    #[inline]
    pub unsafe fn GetElement(isolate: *mut Isolate, receiver: DirectHandle<Self>, index: u32) -> MaybeHandle<Object> {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(receiver),
            index as usize,
            DirectHandle::<JSAny>::new_T_669::<Self>(receiver),
            LookupIterator::DEFAULT,
        );
        if !LookupIterator::IsFound(it) {
            return MaybeHandle::<Object>::new_T_39::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    LookupIterator::factory(it) as *mut FactoryBase<Factory>
                ),
            );
        }
        Object::GetProperty(it, false)
    }

    #[inline]
    pub unsafe fn GetDataProperty_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> Handle<Object> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            name,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR,
        );
        if !LookupIterator::IsFound(it) {
            return Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        Self::GetDataProperty(it, allow_allocation)
    }

    /// Get the first non-hidden prototype.
    #[inline]
    pub unsafe fn GetPrototype(isolate: *mut Isolate, receiver: DirectHandle<Self>) -> MaybeDirectHandle_JSPrototype {
        // We don't expect access checks to be needed on JSProxy objects.
        rt::local!(iter, PrototypeIterator);
        PrototypeIterator::ctor_DirectHandle_JSReceiver(
            iter,
            isolate,
            receiver,
            kStartAtReceiver,
            PrototypeIterator::END_AT_NON_HIDDEN,
        );
        loop {
            if !PrototypeIterator::AdvanceFollowingProxies(iter) {
                return MaybeDirectHandle_JSPrototype::new();
            }
            if PrototypeIterator::IsAtEnd(iter) {
                break;
            }
        }
        MaybeDirectHandle_JSPrototype::new_T_259::<internal_Union_e13b5<Self, Null>>(
            PrototypeIterator::GetCurrent_PrototypeIterator_ref::<internal_Union_e13b5<Self, Null>>(iter),
        )
    }

    #[inline]
    pub unsafe fn GetProperty(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        name: *const i8,
    ) -> MaybeHandle<Object> {
        let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
        ));
        Self::GetProperty_DirectHandle_Name(isolate, receiver, DirectHandle::<Name>::new_T_669::<String_>(str_))
    }

    /// ES6 [[OwnPropertyKeys]] (modulo return type)
    #[inline]
    pub unsafe fn OwnPropertyKeys(isolate: *mut Isolate, object: DirectHandle<Self>) -> MaybeDirectHandle<FixedArray> {
        MaybeDirectHandle::<FixedArray>::internal_new_T_271_1b3f5(KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            object,
            key_collection_mode::kOwnOnly,
            ALL_PROPERTIES,
            get_keys_conversion::kConvertToString,
            false,
            false,
        ))
    }
}

impl JSObject {
    /// Utility used by many Array builtins and runtime functions
    #[inline]
    pub unsafe fn PrototypeHasNoElements(
        isolate: *mut Isolate,
        object: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
    ) -> bool {
        let mut prototype = internal_Cast_T_SourceLocation_520_97cd9::<internal_Union_e13b5<JSReceiver, Null>>(
            Map::prototype(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let null = roots.null_value().base.base;
        let empty_fixed_array = internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<
            FixedArray,
        >(roots.empty_fixed_array());
        let empty_slow_element_dictionary =
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<NumberDictionary>(
                roots.empty_slow_element_dictionary(),
            );
        while prototype.base.op_ne::<1>(null.base) {
            let map = HeapObject::map(prototype.op_arrow());
            if IsCustomElementsReceiverMap(map) {
                return false;
            }
            let elements = Self::elements(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Self>(
                    prototype,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            if elements.base.base.op_ne::<1>(empty_fixed_array.base.base)
                && elements.base.base.op_ne::<1>(empty_slow_element_dictionary.base.base)
            {
                return false;
            }
            prototype = internal_Cast_T_SourceLocation_520_97cd9::<internal_Union_e13b5<JSReceiver, Null>>(
                Map::prototype(map.op_arrow()),
                SourceLocation::CurrentIfDebug(),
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
    pub unsafe fn raw_properties_or_hash(this: *const Self) -> internal_Tagged_351e1<Union_Smi_b316, Tagged_Object> {
        (*this).properties_or_hash_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_raw_properties_or_hash(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_9463::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).properties_or_hash_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_properties_or_hash_RelaxedLoadTag(
        this: *const Self,
        tag: RelaxedLoadTag,
    ) -> internal_Tagged_351e1<Union_Smi_b316, Tagged_Object> {
        TaggedMember_9463::internal_Relaxed_Load_const_9bd37(&raw const (*this).properties_or_hash_)
    }

    #[inline]
    pub unsafe fn set_raw_properties_or_hash_RelaxedStoreTag(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>,
        p2: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_9463::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_b1fd5(
            &raw mut (*this).properties_or_hash_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn GetTransitionedElementsKind_CompressedObjectSlot(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        mut elements: CompressedObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        if current_kind == HOLEY_ELEMENTS {
            return current_kind;
        }
        let mut target_kind = current_kind;
        let mut is_holey = IsHoleyElementsKind(current_kind);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let end = elements.base.internal_op_add_u32_const_c2153(count);
        while elements.base.op_lt(end.base) {
            let current = elements.op_deref();
            if current.base.op_eq::<1>(the_hole.base) {
                is_holey = true;
                target_kind = GetHoleyElementsKind(target_kind);
            } else if IsUndefined(current) {
                if mode == ALLOW_CONVERTED_DOUBLE_ELEMENTS {
                    if IsSmiElementsKind(target_kind) {
                        target_kind = HOLEY_DOUBLE_ELEMENTS;
                    } else if target_kind == PACKED_DOUBLE_ELEMENTS {
                        target_kind = HOLEY_DOUBLE_ELEMENTS;
                    }
                } else if is_holey {
                    if IsSmiElementsKind(target_kind) {
                        return HOLEY_ELEMENTS;
                    }
                } else {
                    target_kind = PACKED_ELEMENTS;
                }
            } else if !HeapObject::IsSmi_Object(current) {
                if mode == ALLOW_CONVERTED_DOUBLE_ELEMENTS && IsNumber(current) {
                    if IsSmiElementsKind(target_kind) {
                        if is_holey {
                            target_kind = HOLEY_DOUBLE_ELEMENTS;
                        } else {
                            target_kind = PACKED_DOUBLE_ELEMENTS;
                        }
                    }
                } else if is_holey {
                    return HOLEY_ELEMENTS;
                } else {
                    target_kind = PACKED_ELEMENTS;
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut elements as *mut SlotBase_CompressedObjectSlot_u32_4,
            );
        }
        target_kind
    }

    #[inline]
    pub unsafe fn GetTransitionedElementsKind_FullObjectSlot(
        isolate: *mut Isolate,
        current_kind: ElementsKind,
        mut elements: FullObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) -> ElementsKind {
        if current_kind == HOLEY_ELEMENTS {
            return current_kind;
        }
        let mut target_kind = current_kind;
        let mut is_holey = IsHoleyElementsKind(current_kind);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let end = elements.base.internal_op_add_u32_const_8235e(count);
        while elements.base.op_lt(end.base) {
            let current = elements.op_deref();
            if current.base.op_eq::<1>(the_hole.base) {
                is_holey = true;
                target_kind = GetHoleyElementsKind(target_kind);
            } else if IsUndefined(current) {
                if mode == ALLOW_CONVERTED_DOUBLE_ELEMENTS {
                    if IsSmiElementsKind(target_kind) {
                        target_kind = HOLEY_DOUBLE_ELEMENTS;
                    } else if target_kind == PACKED_DOUBLE_ELEMENTS {
                        target_kind = HOLEY_DOUBLE_ELEMENTS;
                    }
                } else if is_holey {
                    if IsSmiElementsKind(target_kind) {
                        return HOLEY_ELEMENTS;
                    }
                } else {
                    target_kind = PACKED_ELEMENTS;
                }
            } else if !HeapObject::IsSmi_Object(current) {
                if mode == ALLOW_CONVERTED_DOUBLE_ELEMENTS && IsNumber(current) {
                    if IsSmiElementsKind(target_kind) {
                        if is_holey {
                            target_kind = HOLEY_DOUBLE_ELEMENTS;
                        } else {
                            target_kind = PACKED_DOUBLE_ELEMENTS;
                        }
                    }
                } else if is_holey {
                    return HOLEY_ELEMENTS;
                } else {
                    target_kind = PACKED_ELEMENTS;
                }
            }
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut elements as *mut SlotBase_FullObjectSlot_usize_8,
            );
        }
        target_kind
    }

    /// Makes sure that this object can contain the specified elements.
    /// TSlot here is either ObjectSlot or FullObjectSlot.
    #[inline]
    pub unsafe fn EnsureCanContainElements_CompressedObjectSlot(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        objects: CompressedObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) {
        let current_kind = Self::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let target_kind =
            Self::GetTransitionedElementsKind_CompressedObjectSlot(isolate, current_kind, objects, count, mode);
        if target_kind != current_kind {
            Self::TransitionElementsKind(isolate, object, target_kind);
        }
    }

    #[inline]
    pub unsafe fn EnsureCanContainElements_FullObjectSlot(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        objects: FullObjectSlot,
        count: u32,
        mode: EnsureElementsMode,
    ) {
        let current_kind = Self::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let target_kind = Self::GetTransitionedElementsKind_FullObjectSlot(isolate, current_kind, objects, count, mode);
        if target_kind != current_kind {
            Self::TransitionElementsKind(isolate, object, target_kind);
        }
    }

    #[inline]
    pub unsafe fn EnsureCanContainElements_DirectHandle_FixedArrayBase(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        elements: DirectHandle<FixedArrayBase>,
        length: u32,
        mut mode: EnsureElementsMode,
    ) {
        let roots = GetReadOnlyRoots();
        if HeapObject::map(elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            .base
            .base
            .op_ne::<1>(roots.fixed_double_array_map().base.base.base)
        {
            if mode == ALLOW_COPIED_DOUBLE_ELEMENTS {
                mode = DONT_ALLOW_DOUBLE_ELEMENTS;
            }
            let objects = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfFirstElement_const_04709(
                internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            );
            Self::EnsureCanContainElements_CompressedObjectSlot(isolate, object, objects, length, mode);
            return;
        }
        if Self::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == HOLEY_SMI_ELEMENTS {
            Self::TransitionElementsKind(isolate, object, HOLEY_DOUBLE_ELEMENTS);
        } else if Self::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == PACKED_SMI_ELEMENTS
        {
            let double_array = internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedDoubleArray>(
                elements,
                SourceLocation::CurrentIfDebug(),
            );
            for i in 0..length {
                if FixedDoubleArray::is_the_hole(double_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i)
                {
                    Self::TransitionElementsKind(isolate, object, HOLEY_DOUBLE_ELEMENTS);
                    return;
                }
            }
            Self::TransitionElementsKind(isolate, object, PACKED_DOUBLE_ELEMENTS);
        }
    }

    #[inline]
    pub unsafe fn SetMapAndElements(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        new_map: DirectHandle<Map>,
        value: DirectHandle<FixedArrayBase>,
    ) {
        Self::MigrateToMap(isolate, object, new_map, 0);
        Self::set_elements(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            value.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn initialize_elements(this: *mut Self) {
        let elements = Map::GetInitialElements(HeapObject::map(&raw const (*this).base.base).op_arrow());
        Self::set_elements(this, elements, SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn GetIndexedInterceptor(
        this: *const Self,
    ) -> internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject> {
        Map::GetIndexedInterceptor(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }

    /// Retrieve interceptors.
    #[inline]
    pub unsafe fn GetNamedInterceptor(this: *const Self) -> internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject> {
        Map::GetNamedInterceptor(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }

    #[inline]
    pub unsafe fn GetHeaderSize(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> i32 {
        // Check for the most common kind of JavaScript object before
        // falling into the generic switch. This speeds up the internal
        // field operations considerably on average.
        let instance_type = Map::instance_type(map.op_arrow());
        if instance_type == instance_types::JS_OBJECT_TYPE {
            Self::kHeaderSize
        } else {
            Self::GetHeaderSize_InstanceType(instance_type)
        }
    }

    #[inline]
    pub unsafe fn GetEmbedderFieldsStartOffset_Tagged_Map(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> i32 {
        // Embedder fields are located after the object header.
        Self::GetHeaderSize(map)
    }

    #[inline]
    pub unsafe fn GetEmbedderFieldsStartOffset(this: *mut Self) -> i32 {
        Self::GetEmbedderFieldsStartOffset_Tagged_Map(HeapObject::map(&raw const (*this).base.base))
    }

    #[inline]
    pub unsafe fn MayHaveEmbedderFields_Tagged_Map(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
        let instance_type = Map::instance_type(map.op_arrow());
        // TODO(v8) It'd be nice if all objects with embedder data slots inherited
        // from JSObjectJSAPIObjectWithEmbedderSlotsWithEmbedderSlots, but this is
        // currently not possible due to instance_type constraints.
        IsJSObjectWithEmbedderSlots_InstanceType(instance_type)
            || IsJSAPIObjectWithEmbedderSlots_InstanceType(instance_type)
            || IsJSSpecialObject_InstanceType(instance_type)
    }

    #[inline]
    pub unsafe fn MayHaveEmbedderFields(this: *const Self) -> bool {
        Self::MayHaveEmbedderFields_Tagged_Map(HeapObject::map(&raw const (*this).base.base))
    }

    #[inline]
    pub unsafe fn GetEmbedderFieldCount_Tagged_Map(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> i32 {
        // We inline some code from Map::instance_size and Map::GetInObjectProperties
        // here, to avoid reading the map's instance size field twice.
        // See https://crbug.com/355120682.
        let instance_size_in_words = Map::instance_size_in_words(map.op_arrow());
        let instance_size = instance_size_in_words.wrapping_shl(kTaggedSizeLog2 as u32);
        if instance_size == kVariableSizeSentinel {
            return 0;
        }
        // Embedder fields are located after the object header, whereas in-object
        // properties are located at the end of the object. We don't have to round up
        // the header size here because division by kEmbedderDataSlotSizeInTaggedSlots
        // will swallow potential padding in case of (kTaggedSize !=
        // kSystemPointerSize) anyway.
        let in_object_properties =
            instance_size_in_words.wrapping_sub(Map::GetInObjectPropertiesStartInWords(map.op_arrow()) as i32);
        instance_size
            .wrapping_sub(Self::GetEmbedderFieldsStartOffset_Tagged_Map(map))
            .wrapping_shr(kTaggedSizeLog2 as u32)
            .wrapping_sub(in_object_properties)
            / kEmbedderDataSlotSizeInTaggedSlots
    }

    #[inline]
    pub unsafe fn GetEmbedderFieldCount(this: *const Self) -> i32 {
        Self::GetEmbedderFieldCount_Tagged_Map(HeapObject::map(&raw const (*this).base.base))
    }

    #[inline]
    pub unsafe fn GetEmbedderFieldOffset(this: *mut Self, index: i32) -> i32 {
        Self::GetEmbedderFieldsStartOffset(this).wrapping_add(kEmbedderDataSlotSize.wrapping_mul(index))
    }

    #[inline]
    pub unsafe fn GetEmbedderField(this: *mut Self, index: i32) -> Tagged_Object {
        EmbedderDataSlot::new(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), index).load_tagged()
    }

    #[inline]
    pub unsafe fn SetEmbedderField_Tagged_Object(this: *mut Self, index: i32, value: Tagged_Object) {
        EmbedderDataSlot::store_tagged(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), index, value);
    }

    #[inline]
    pub unsafe fn SetEmbedderField(this: *mut Self, index: i32, value: Tagged_Smi) {
        EmbedderDataSlot::store_smi(
            &mut EmbedderDataSlot::new(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), index),
            value,
        );
    }

    /// Returns true if this object is an Api object which can, if unmodified, be
    /// dropped during minor GC because the embedder can recreate it again later.
    #[inline]
    pub unsafe fn IsDroppableApiObject(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
        let instance_type = Map::instance_type(map.op_arrow());
        IsJSApiObject_InstanceType(instance_type) || instance_type == instance_types::JS_SPECIAL_API_OBJECT_TYPE
    }

    // Access fast-case object properties at index. The use of these routines
    // is needed to correctly distinguish between properties stored in-object and
    // properties stored in the properties array.

    /// Type system violation: the declared return type Tagged<JSAny> is incorrect.
    /// Property slots can also hold non-JSAny values such as the Hole sentinel
    /// (`uninitialized_value` during MigrateFastToFast) and class metadata Structs
    /// (e.g. ClassPositions, AccessorPair, AccessorInfo). The legacy code
    /// reinterpret-loaded the slot as JSAny without validation; callers dispatch
    /// on the descriptor's PropertyKind to know what they actually got.
    /// TODO(jgruber): Change this to return
    /// Tagged<UnionOf<JSAny, Hole, ClassPositions, AccessorPair, AccessorInfo>>
    /// (or Tagged<Object>) and update the ~50 callers to Cast<JSAny> (or
    /// whatever narrower type they actually expect) at the use site.
    #[inline]
    pub unsafe fn RawFastPropertyAt(
        this: *const Self,
        index: FieldIndex,
    ) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        if index.is_inobject() {
            TaggedField_JSAny::internal_Relaxed_Load_Tagged_HeapObject_i32_a9f93(
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
                index.offset(),
            )
        } else {
            internal_UncheckedCast_Tagged_Object_244_822fb::<JSAny>(PropertyArray::get(
                JSReceiver::property_array(this as *const JSReceiver).op_arrow(),
                index.outobject_array_index(),
            ))
        }
    }

    /// See comment in the body of the method to understand the conditions
    /// in which this method is meant to be used, and what guarantees it
    /// provides against invalid reads from another thread during object
    /// mutation.
    #[inline]
    pub unsafe fn RawInobjectPropertyAt(
        this: *const Self,
        original_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        index: FieldIndex,
    ) -> __Cr_optional_15d95<Tagged_Object> {
        rt::check!(index.is_inobject(), V8_Fatal, c"index.is_inobject()");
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
        let maybe_tagged_object = TaggedField_Object::Acquire_Load(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            index.offset(),
        );
        if original_map
            .base
            .base
            .op_ne::<1>(HeapObject::map_AcquireLoadTag(&raw const (*this).base.base, kAcquireLoad).base.base)
        {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(maybe_tagged_object)
    }

    #[inline]
    pub unsafe fn RawFastInobjectPropertyAtPut(
        this: *mut Self,
        index: FieldIndex,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        let offset = index.offset();
        TaggedField_Object::Relaxed_Store_Tagged_HeapObject_i32_Tagged_Object(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base, offset),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn FastPropertyAtPut(this: *mut Self, index: FieldIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        if index.is_inobject() {
            Self::RawFastInobjectPropertyAtPut(this, index, value, mode);
        } else {
            PropertyArray::set(
                JSReceiver::property_array(this as *const JSReceiver).op_arrow(),
                index.outobject_array_index(),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn WriteToField(
        this: *mut Self,
        descriptor: InternalIndex,
        details: PropertyDetails,
        value: Tagged_Object,
    ) {
        let index = FieldIndex::ForDetails(HeapObject::map(&raw const (*this).base.base), details);
        if details.representation().IsDouble() {
            let box_ = internal_Cast_T_SourceLocation_520_1f0eb::<
                JSAny,
                internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>,
            >(Self::RawFastPropertyAt(this, index), SourceLocation::CurrentIfDebug());
            if IsUninitializedHole(value) {
                // Leave the uninitialized heap number box intact.
                return;
            }
            // Manipulating the signaling NaN used for the hole and uninitialized
            // double field sentinel in C++, e.g. with base::bit_cast or
            // value()/set_value(), will change its value on ia32 (the x87 stack is used
            // to return values and stores to the stack silently clear the signalling
            // bit).
            let bits: usize = if HeapObject::IsSmi_Object(value) {
                base_bit_cast_T_144_2b5b3::<f64, usize>(&(Smi::ToInt(value) as f64))
            } else {
                HeapNumber::value_as_bits(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            };
            if IsUninitializedHeapNumber_Tagged_HeapObject(box_.base) {
                UninitializedHeapNumber::set_value_as_bits(
                    internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>,
                        UninitializedHeapNumber,
                    >(box_, SourceLocation::CurrentIfDebug())
                    .op_arrow(),
                    bits,
                );
                let isolate = Isolate::Current();
                HeapObject::set_map_safe_transition_no_write_barrier(
                    box_.base.op_arrow(),
                    isolate,
                    internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).heap_number_map(),
                    ),
                    kRelaxedStore,
                );
            } else {
                HeapNumber::set_value_as_bits(
                    internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>,
                        HeapNumber,
                    >(box_, SourceLocation::CurrentIfDebug())
                    .op_arrow(),
                    bits,
                );
            }
        } else {
            Self::FastPropertyAtPut(this, index, value, UPDATE_WRITE_BARRIER);
        }
    }

    /// Access to in object properties.
    #[inline]
    pub unsafe fn GetInObjectPropertyOffset(this: *mut Self, index: i32) -> i32 {
        Map::GetInObjectPropertyOffset(HeapObject::map(&raw const (*this).base.base).op_arrow(), index)
    }

    #[inline]
    pub unsafe fn InObjectPropertyAtOffset(this: *mut Self, offset: i32) -> Tagged_Object {
        TaggedField_Object::internal_load_Tagged_HeapObject_i32_07ce6(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            offset,
        )
    }

    #[inline]
    pub unsafe fn InObjectPropertyPutAtIndex(
        this: *mut Self,
        index: i32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) -> Tagged_Object {
        // Adjust for the number of properties stored in the object.
        Self::InObjectPropertyPutAtOffset(this, Self::GetInObjectPropertyOffset(this, index), value, mode)
    }

    #[inline]
    pub unsafe fn InObjectPropertyPutAtOffset(
        this: *mut Self,
        offset: i32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) -> Tagged_Object {
        TaggedField_Object::store_Tagged_HeapObject_i32_Tagged_Object(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base, offset),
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
    pub unsafe fn InitializeBody(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        start_offset: i32,
        is_slack_tracking_in_progress: bool,
        new_js_object_type: NewJSObjectType,
    ) {
        let size = Map::instance_size(map.op_arrow()) as u32;
        let mut current_offset = start_offset as u32;
        let undefined_filler = crate::static_roots::UndefinedValue;
        let filler_map = crate::static_roots::OnePointerFillerMap;
        // Fills memory at current offset and moves forward the offset.
        let FillMemoryTaggedUntil =
            JSObject_InitializeBody_Lambda { this_: this, current_offset: &raw mut current_offset, size };
        if new_js_object_type != new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper
            && Self::MayHaveEmbedderFields_Tagged_Map(map)
        {
            let embedder_field_start = Self::GetEmbedderFieldsStartOffset_Tagged_Map(map) as u32;
            // Fill start with references to the undefined value object.
            JSObject_InitializeBody_Lambda::call(
                &raw const FillMemoryTaggedUntil,
                embedder_field_start,
                undefined_filler,
            );
            // Initialize embedder data slots.
            let mut i: i32 = 0;
            while i < Self::GetEmbedderFieldCount_Tagged_Map(map) {
                // TODO(v8): consider initializing embedded data slots with Smi::zero().
                EmbedderDataSlot::Initialize(
                    &mut EmbedderDataSlot::new(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), i),
                    Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base),
                );
                current_offset = current_offset.wrapping_add(kEmbedderDataSlotSize as u32);
                i = i.wrapping_add(1);
            }
        }
        if is_slack_tracking_in_progress {
            let end_of_pre_allocated_offset =
                size.wrapping_sub(Map::UnusedPropertyFields(map.op_arrow()).wrapping_mul(kTaggedSize) as u32);
            // Fill pre allocated slots with references to the undefined value object.
            JSObject_InitializeBody_Lambda::call(
                &raw const FillMemoryTaggedUntil,
                end_of_pre_allocated_offset,
                undefined_filler,
            );
            // Fill the remainder with one word filler objects (ie just a map word)
            JSObject_InitializeBody_Lambda::call(&raw const FillMemoryTaggedUntil, size, filler_map);
        } else {
            JSObject_InitializeBody_Lambda::call(&raw const FillMemoryTaggedUntil, size, undefined_filler);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObject_InitializeBody_Lambda {
    pub this_: *mut JSObject,
    pub current_offset: *mut u32,
    pub size: u32,
}

impl JSObject_InitializeBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, end_offset: u32, filler: u32) {
        // TODO(442989225): This loop should ideally be just a MemsetTagged().
        // Unfortunately, this currently results in performance regressions.
        while *(*this).current_offset < end_offset {
            Relaxed_Store_i32(
                HeapObject::ptr(&raw const (*(*this).this_).base.base)
                    .wrapping_add(*(*this).current_offset as usize)
                    .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
                filler as i32,
            );
            *(*this).current_offset = (*(*this).current_offset).wrapping_add(kTaggedSize as u32);
        }
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
        handling: JSObject_AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeDirectHandle<Object> {
        if Self::DefineOwnPropertyIgnoreAttributes(
            it,
            value,
            attributes,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            handling,
            semantics,
            store_origin::kNamed,
            MaybeDirectHandle::<Object>::new(),
        )
        .v8_IsEmpty_const_ccf13()
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
    }

    #[inline]
    pub unsafe fn DefineOwnPropertyIgnoreAttributes_Object_Handle(
        it: *mut LookupIterator,
        value: Handle<Object>,
        attributes: PropertyAttributes,
        handling: JSObject_AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeHandle<Object> {
        if Self::DefineOwnPropertyIgnoreAttributes(
            it,
            DirectHandle::<Object>::internal_new_T_674_f08ef(value),
            attributes,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            handling,
            semantics,
            store_origin::kNamed,
            MaybeDirectHandle::<Object>::new(),
        )
        .v8_IsEmpty_const_ccf13()
        {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle::<Object>::new_T_39::<Object>(value)
    }

    #[inline]
    pub unsafe fn DefineOwnPropertyIgnoreAttributes_String__DirectHandle(
        it: *mut LookupIterator,
        value: DirectHandle<String_>,
        attributes: PropertyAttributes,
        handling: JSObject_AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
    ) -> MaybeDirectHandle<Object> {
        if Self::DefineOwnPropertyIgnoreAttributes(
            it,
            DirectHandle::<Object>::new_T_669::<String_>(value),
            attributes,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            handling,
            semantics,
            store_origin::kNamed,
            MaybeDirectHandle::<Object>::new(),
        )
        .v8_IsEmpty_const_ccf13()
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_259::<String_>(value)
    }
}

impl JSExternalObject {
    #[inline]
    pub unsafe fn value(this: *const Self, isolate: IsolateForSandbox, tag_range: TagRange) -> *mut rt::c_void {
        // Accessors take a runtime tag / tag_range (callers pick it dynamically
        // based on v8::External tag values); ExternalPointerMember's template
        // member variants require compile-time tags, so route through the
        // field_address-based free functions instead.
        let result = ReadExternalPointerField_ExternalPointerTagRange(
            internal_ExternalPointerMember_b9afb::storage_address(&raw const (*this).value_),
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
        InitExternalPointerField_ExternalPointerTag(
            this as usize,
            internal_ExternalPointerMember_b9afb::storage_address(&raw const (*this).value_),
            isolate,
            tag,
            initial_value as usize,
        );
    }
}

impl JSStringIterator {
    #[inline]
    pub unsafe fn set_string(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).string_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).index_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn set_sync_iterator(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSReceiver::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).sync_iterator_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(&raw mut (*this).next_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn value(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        (*this).value_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        value: internal_Tagged_351e1<JSAny, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSAny::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).value_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSDate {
    #[inline]
    pub unsafe fn value(this: *const Self) -> f64 { UnalignedDoubleMember::value(&raw const (*this).value_) }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, v: f64) { UnalignedDoubleMember::set_value(&raw mut (*this).value_, v); }

    #[inline]
    pub unsafe fn set_year(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).year_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn year(this: *const Self) -> Tagged_Number { (*this).year_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn month(this: *const Self) -> Tagged_Number { (*this).month_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn set_month(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).month_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> Tagged_Number { (*this).day_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn set_day(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).day_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_weekday(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).weekday_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn weekday(this: *const Self) -> Tagged_Number { (*this).weekday_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> Tagged_Number { (*this).hour_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn set_hour(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).hour_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn min(this: *const Self) -> Tagged_Number { (*this).min_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn set_min(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).min_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn sec(this: *const Self) -> Tagged_Number { (*this).sec_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn set_sec(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).sec_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cache_stamp(this: *const Self) -> Tagged_Number { (*this).cache_stamp_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn set_cache_stamp(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).cache_stamp_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSMessageObject {
    #[inline]
    pub unsafe fn DidEnsureSourcePositionsAvailable(this: *const Self) -> bool {
        Self::shared_info(this).base.op_eq::<1>(Smi::zero().base)
    }

    /// Initializes the source positions in the object if possible. Does nothing if
    /// called more than once. If called when stack space is exhausted, then the
    /// source positions will be not be set and calling it again when there is more
    /// stack space will not have any effect.
    #[inline]
    pub unsafe fn EnsureSourcePositionsAvailable(isolate: *mut Isolate, message: DirectHandle<Self>) {
        if !Self::DidEnsureSourcePositionsAvailable(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Self::InitializeSourcePositions(isolate, message);
        }
    }

    /// Gets the start and end positions for the message.
    /// EnsureSourcePositionsAvailable must have been called before calling these.
    #[inline]
    pub unsafe fn GetStartPosition(this: *const Self) -> i32 {
        // TODO(cbruni): make this DCHECK stricter (>= 0).
        Self::start_position(this)
    }

    #[inline]
    pub unsafe fn GetEndPosition(this: *const Self) -> i32 {
        // TODO(cbruni): make this DCHECK stricter (>= 0).
        Self::end_position(this)
    }

    /// [type]: the type of error message.
    #[inline]
    pub unsafe fn type_(this: *const Self) -> MessageTemplate { MessageTemplateFromInt(Self::raw_type(this)) }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: MessageTemplate) { Self::set_raw_type(this, value); }

    /// [shared]: optional SharedFunctionInfo that can be used to reconstruct the
    /// source position if not available when the message was generated.
    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> Tagged_Object {
        (*this).shared_info_.internal_load_const_8b84d().base
    }

    #[inline]
    pub unsafe fn set_shared_info(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_SharedFunctionInfo::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).shared_info_,
            &raw mut (*this).base.base.base,
            internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, SharedFunctionInfo>>(
                value,
                SourceLocation::CurrentIfDebug(),
            ),
            mode,
        );
    }

    /// [bytecode_offset]: optional offset using along with |shared| to generation
    /// source positions.
    #[inline]
    pub unsafe fn bytecode_offset(this: *const Self) -> Tagged_Smi {
        (*this).bytecode_offset_.internal_load_const_f32e3()
    }

    #[inline]
    pub unsafe fn set_bytecode_offset(this: *mut Self, value: Tagged_Smi) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).bytecode_offset_,
            &raw mut (*this).base.base.base,
            value,
            UPDATE_WRITE_BARRIER,
        );
    }

    /// [start_position]: the start position in the script for the error message.
    #[inline]
    pub unsafe fn start_position(this: *const Self) -> i32 {
        (*this).start_position_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_start_position(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).start_position_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// [end_position]: the end position in the script for the error message.
    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_end_position(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).end_position_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn error_level(this: *const Self) -> i32 { (*this).error_level_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_error_level(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).error_level_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).message_type_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).message_type_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn argument(this: *const Self) -> Tagged_Object { (*this).argument_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_argument(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(
            &raw mut (*this).argument_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> internal_Tagged_c3d49<Script, Tagged_HeapObject> {
        (*this).script_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_script(
        this: *mut Self,
        value: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Script::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).script_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn stack_trace(this: *const Self) -> Tagged_Union_StackTraceInfo_TheHole {
        (*this).stack_trace_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_stack_trace(this: *mut Self, value: Tagged_Union_StackTraceInfo_TheHole, mode: WriteBarrierMode) {
        TaggedMember_Union_StackTraceInfo_TheHole::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).stack_trace_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSObject {
    #[inline]
    pub unsafe fn GetElementsKind(this: *const Self) -> ElementsKind {
        let kind = Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow());
        kind
    }

    #[inline]
    pub unsafe fn GetElementsAccessor(this: *const Self) -> *mut ElementsAccessor {
        ElementsAccessor::ForKind(Self::GetElementsKind(this))
    }

    /// Returns true if an object has elements of PACKED_ELEMENTS or
    /// HOLEY_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn HasObjectElements(this: *const Self) -> bool { IsObjectElementsKind(Self::GetElementsKind(this)) }

    /// Returns true if an object has elements of PACKED_SMI_ELEMENTS or
    /// HOLEY_SMI_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn HasSmiElements(this: *const Self) -> bool { IsSmiElementsKind(Self::GetElementsKind(this)) }

    /// Returns true if an object has elements of PACKED_SMI_ELEMENTS,
    /// HOLEY_SMI_ELEMENTS, PACKED_ELEMENTS, or HOLEY_ELEMENTS.
    #[inline]
    pub unsafe fn HasSmiOrObjectElements(this: *const Self) -> bool {
        IsSmiOrObjectElementsKind(Self::GetElementsKind(this))
    }

    /// Returns true if an object has elements of PACKED_DOUBLE_ELEMENTS or
    /// HOLEY_DOUBLE_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn HasDoubleElements(this: *const Self) -> bool { IsDoubleElementsKind(Self::GetElementsKind(this)) }

    /// Returns true if an object has elements of HOLEY_SMI_ELEMENTS,
    /// HOLEY_DOUBLE_ELEMENTS, or HOLEY_ELEMENTS ElementsKind.
    #[inline]
    pub unsafe fn HasHoleyElements(this: *const Self) -> bool { IsHoleyElementsKind(Self::GetElementsKind(this)) }

    /// Returns true if an object has any of the "fast" elements kinds.
    #[inline]
    pub unsafe fn HasFastElements(this: *const Self) -> bool { IsFastElementsKind(Self::GetElementsKind(this)) }

    #[inline]
    pub unsafe fn HasDictionaryElements(this: *const Self) -> bool {
        IsDictionaryElementsKind(Self::GetElementsKind(this))
    }

    /// Returns true if an object has elements of PACKED_ELEMENTS
    #[inline]
    pub unsafe fn HasPackedElements(this: *const Self) -> bool { Self::GetElementsKind(this) == PACKED_ELEMENTS }

    #[inline]
    pub unsafe fn HasSlowArgumentsElements(this: *const Self) -> bool {
        IsSlowArgumentsElementsKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasSloppyArgumentsElements(this: *const Self) -> bool {
        IsSloppyArgumentsElementsKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasStringWrapperElements(this: *const Self) -> bool {
        IsStringWrapperElementsKind(Self::GetElementsKind(this))
    }

    #[inline]
    pub unsafe fn HasFastStringWrapperElements(this: *const Self) -> bool {
        Self::GetElementsKind(this) == FAST_STRING_WRAPPER_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasSlowStringWrapperElements(this: *const Self) -> bool {
        Self::GetElementsKind(this) == SLOW_STRING_WRAPPER_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasTypedArrayOrRabGsabTypedArrayElements(this: *const Self) -> bool {
        Map::has_typed_array_or_rab_gsab_typed_array_elements(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }

    #[inline]
    pub unsafe fn HasFixedBigInt64Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == BIGINT64_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedBigUint64Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == BIGUINT64_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedFloat16Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == FLOAT16_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedFloat32Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == FLOAT32_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedFloat64Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == FLOAT64_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedInt16Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == INT16_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedInt32Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == INT32_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedInt8Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == INT8_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedUint16Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == UINT16_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedUint32Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == UINT32_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedUint8ClampedElements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == UINT8_CLAMPED_ELEMENTS
    }

    #[inline]
    pub unsafe fn HasFixedUint8Elements(this: *const Self) -> bool {
        Map::elements_kind(HeapObject::map(&raw const (*this).base.base).op_arrow()) == UINT8_ELEMENTS
    }

    /// Lookup interceptors are used for handling properties controlled by host
    /// objects.
    #[inline]
    pub unsafe fn HasNamedInterceptor(this: *const Self) -> bool {
        Map::has_named_interceptor(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }

    #[inline]
    pub unsafe fn HasIndexedInterceptor(this: *const Self) -> bool {
        Map::has_indexed_interceptor(HeapObject::map(&raw const (*this).base.base).op_arrow())
    }
}

impl JSGlobalObject {
    #[inline]
    pub unsafe fn global_proxy(this: *const Self) -> internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject> {
        (*this).global_proxy_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_global_proxy(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSGlobalProxy::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).global_proxy_,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn global_proxy_for_api(this: *const Self) -> internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject> {
        (*this).global_proxy_for_api_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_global_proxy_for_api(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSGlobalProxy::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).global_proxy_for_api_,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn global_dictionary(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<GlobalDictionary, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_b316, GlobalDictionary>(
            TaggedMember_9463::internal_Acquire_Load_const_749db(
                &raw const (*this).base.base.base.base.properties_or_hash_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_global_dictionary(
        this: *mut Self,
        value: internal_Tagged_c3d49<GlobalDictionary, Tagged_HeapObject>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_9463::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_b31c3(
            &raw mut (*this).base.base.base.base.properties_or_hash_,
            &raw mut (*this).base.base.base.base.base,
            internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<FixedArrayBase>(
                internal_Cast_T_SourceLocation_520_d1ea1::<GlobalDictionary, FixedArrayBase>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_global_proxy(this: *const Self) -> Tagged_HeapObject {
        internal_Cast_T_SourceLocation_520_00f89::<JSGlobalProxy>(
            (*this).global_proxy_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl JSObject {
    /// Gets slow elements.
    #[inline]
    pub unsafe fn element_dictionary(this: *const Self) -> internal_Tagged_c3d49<NumberDictionary, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
            Self::elements(this),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn initialize_properties(this: *mut Self, isolate: *mut Isolate) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        if Map::is_dictionary_map(HeapObject::map(this as *const HeapObject).op_arrow()) {
            TaggedMember_9463::internal_store_no_write_barrier_T_9cb09(
                &raw mut (*this).properties_or_hash_,
                internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_d916f::<NameDictionary>(
                    roots.empty_property_dictionary(),
                ),
            );
        } else {
            TaggedMember_9463::internal_store_no_write_barrier_T_9cb09(
                &raw mut (*this).properties_or_hash_,
                internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_d916f::<FixedArray>(
                    roots.empty_fixed_array(),
                ),
            );
        }
    }

    /// Returns true if there is no slow (ie, dictionary) backing store.
    #[inline]
    pub unsafe fn HasFastProperties(this: *const Self) -> bool {
        Self::raw_properties_or_hash_RelaxedLoadTag(this, kRelaxedLoad);
        !Map::is_dictionary_map(HeapObject::map(this as *const HeapObject).op_arrow())
    }

    /// Gets slow properties for non-global objects (if
    /// v8_enable_swiss_name_dictionary is not set).
    #[inline]
    pub unsafe fn property_dictionary(this: *const Self) -> internal_Tagged_c3d49<NameDictionary, Tagged_HeapObject> {
        let prop = Self::raw_properties_or_hash(this);
        if HeapObject::IsSmi::<Union_Smi_b316>(prop) {
            return internal_Tagged_c3d49::<NameDictionary, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                NameDictionary,
            >(GetReadOnlyRoots().empty_property_dictionary());
        }
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_b316, NameDictionary>(
            prop,
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Returns the properties array backing store if it
    /// exists. Otherwise, returns an empty_property_array when there's a
    /// Smi (hash code) or an empty_fixed_array for a fast properties
    /// map.
    #[inline]
    pub unsafe fn property_array(this: *const Self) -> internal_Tagged_c3d49<PropertyArray, Tagged_HeapObject> {
        let prop = Self::raw_properties_or_hash(this);
        if HeapObject::IsSmi::<Union_Smi_b316>(prop)
            || prop.base.base.op_eq::<1>(GetReadOnlyRoots().empty_fixed_array().base.base.base)
        {
            return internal_Tagged_c3d49::<PropertyArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<PropertyArray>(
                GetReadOnlyRoots().empty_property_array(),
            );
        }
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_b316, PropertyArray>(
            prop,
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl JSObject {
    /// Requires: HasFastElements().
    #[inline]
    pub unsafe fn EnsureWritableFastElements(isolate: *mut Isolate, object: DirectHandle<Self>) {
        let raw_elems = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
            Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        if HeapObject::map(raw_elems.op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base)
        {
            Self::MakeElementsWritable(isolate, object);
        }
    }
}

impl JSReceiver {
    #[inline]
    pub unsafe fn GetCreationContext(this: *const Self) -> optional_Tagged_NativeContext {
        let meta_map = HeapObject::map(HeapObject::map(this as *const HeapObject).op_arrow() as *const HeapObject);
        if !IsMetaMap(meta_map) {
            return optional_Tagged_NativeContext::__Cr_new_T_389_124fd(Self::GetCreationContext_Slow(
                HeapObject::map(this as *const HeapObject),
            ));
        }
        let maybe_native_context = Map::native_context_or_null(meta_map.op_arrow());
        if IsNull(maybe_native_context) {
            return optional_Tagged_NativeContext::__Cr_new_0c043();
        }
        optional_Tagged_NativeContext::__Cr_new_T_389_124fd(internal_Cast_Tagged_Object_SourceLocation_520_19179::<
            NativeContext,
        >(
            maybe_native_context, SourceLocation::CurrentIfDebug()
        ))
    }

    #[inline]
    pub unsafe fn GetCreationContext_Isolate_ptr(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> MaybeDirectHandle<NativeContext> {
        let mut maybe_context = Self::GetCreationContext(this);
        if !maybe_context.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return MaybeDirectHandle::<NativeContext>::new();
        }
        MaybeDirectHandle::<NativeContext>::new_T_259::<NativeContext>(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
                *optional_Tagged_NativeContext::__Cr_value_f7c19(&raw mut maybe_context),
                isolate,
            ),
        )
    }

    #[inline]
    pub unsafe fn HasProperty_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        Self::HasPropertyOrElement(isolate, object, {
            rt::local!(v_1, PropertyKey);
            PropertyKey::ctor_DirectHandle(v_1, isolate, name);
            *v_1
        })
    }

    #[inline]
    pub unsafe fn HasElement(isolate: *mut Isolate, object: DirectHandle<Self>, index: u32) -> Maybe<bool> {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            index as usize,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::DEFAULT,
        );
        Self::HasProperty(it)
    }

    #[inline]
    pub unsafe fn HasPropertyOrElement(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: PropertyKey,
    ) -> Maybe<bool> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            key,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::DEFAULT,
        );
        Self::HasProperty(it)
    }

    #[inline]
    pub unsafe fn HasOwnProperty(isolate: *mut Isolate, object: DirectHandle<Self>, index: usize) -> Maybe<bool> {
        if IsJSObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            // Shortcut.
            rt::local!(it, LookupIterator);
            LookupIterator::ctor_DirectHandle_JSAny(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<Self>(object),
                index,
                DirectHandle::<JSAny>::new_T_669::<Self>(object),
                LookupIterator::OWN,
            );
            return Self::HasProperty(it);
        }
        let attributes = Self::GetOwnPropertyAttributes(isolate, object, index);
        if attributes.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        v8_Just_T_148_b0ff5::<bool>(Maybe::<u32>::v8_FromJust_const_fc48b(&raw const attributes) != ABSENT)
    }

    #[inline]
    pub unsafe fn GetPropertyAttributes_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<u32> {
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_DirectHandle(key, isolate, name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *key,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::DEFAULT,
        );
        Self::GetPropertyAttributes(it)
    }

    #[inline]
    pub unsafe fn GetOwnPropertyAttributes_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<u32> {
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_DirectHandle(key, isolate, name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *key,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN,
        );
        Self::GetPropertyAttributes(it)
    }

    #[inline]
    pub unsafe fn GetOwnPropertyAttributes(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        index: usize,
    ) -> Maybe<u32> {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            index,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN,
        );
        Self::GetPropertyAttributes(it)
    }
}

impl JSGlobalObject {
    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
        *optional_Tagged_NativeContext::__Cr_op_deref_cb595(&mut JSReceiver::GetCreationContext(
            &raw const (*this).base.base.base.base,
        ))
    }

    #[inline]
    pub unsafe fn IsDetached(this: *mut Self) -> bool {
        JSGlobalProxy::IsDetachedFrom(
            Self::global_proxy(this).op_arrow(),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
        )
    }
}

impl JSGlobalProxy {
    #[inline]
    pub unsafe fn IsDetachedFrom(
        this: *const Self,
        global: internal_Tagged_c3d49<JSGlobalObject, Tagged_HeapObject>,
    ) -> bool {
        Map::prototype(HeapObject::map(&raw const (*this).base.base.base.base.base).op_arrow())
            .base
            .base
            .op_ne::<1>(global.base.base)
    }

    #[inline]
    pub unsafe fn IsDetached(this: *const Self) -> bool {
        // Currently we expect a non-detached global proxy to have a non-null
        // hidden prototype.
        let is_detached = IsNull_Tagged_HeapObject(
            Map::prototype(HeapObject::map(&raw const (*this).base.base.base.base.base).op_arrow()).base,
        );
        is_detached
    }

    #[inline]
    pub unsafe fn SizeWithEmbedderFields(embedder_field_count: i32) -> i32 {
        Self::kHeaderSize.wrapping_add(embedder_field_count.wrapping_mul(kEmbedderDataSlotSize))
    }
}

impl JSIteratorResult {
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_12::store_Tagged_Object::<12>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kValueOffset as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> Tagged_Object {
        let value = TaggedField_Object_12::internal_load_Tagged_HeapObject_i32_bd42d::<12>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        );
        value
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> Tagged_Object {
        let value = TaggedField_Object_16::internal_load_Tagged_HeapObject_i32_bd42d::<16>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        );
        value
    }

    #[inline]
    pub unsafe fn set_done(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_16::store_Tagged_Object::<16>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kDoneOffset as i32),
            value,
            mode,
        );
    }
}

impl JSUint8ArraySetFromResult {
    #[inline]
    pub unsafe fn set_read(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_12::store_Tagged_Object::<12>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kReadOffset as i32),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_written(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedField_Object_16::store_Tagged_Object::<16>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base.base,
            HeapObject::RawMaybeWeakField(&raw const (*this).base.base.base, Self::kWrittenOffset as i32),
            value,
            mode,
        );
    }
}

/// If the fast-case backing storage takes up much more memory than a dictionary
/// backing storage would, the object should have slow elements.
/// static
#[inline]
pub unsafe fn ShouldConvertToSlowElements(used_elements: u32, new_capacity: u32) -> bool {
    let size_threshold = NumberDictionary::kPreferFastElementsSizeFactor
        .wrapping_mul(HashTableBase::ComputeCapacity(used_elements))
        .wrapping_mul(HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 as u32);
    size_threshold <= new_capacity
}

#[inline]
pub unsafe fn ShouldConvertToSlowElements_Tagged_JSObject(
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    capacity: u32,
    index: u32,
    new_capacity: *mut u32,
) -> bool {
    if index < capacity {
        *new_capacity = capacity;
        return false;
    }
    if index.wrapping_sub(capacity) >= JSObject::kMaxGap {
        return true;
    }
    *new_capacity = JSObject::NewElementsCapacity(index.wrapping_add(1));
    if *new_capacity <= JSObject::kMaxUncheckedOldFastElementsLength as u32
        || (*new_capacity <= JSObject::kMaxUncheckedFastElementsLength as u32
            && HeapLayout::InYoungGeneration_Tagged_HeapObject(object.base))
    {
        return false;
    }
    ShouldConvertToSlowElements(JSObject::GetFastElementsUsage(object.op_arrow()), *new_capacity)
}

impl JSReceiver {
    pub unsafe fn HasProperty(it: *mut LookupIterator) -> Maybe<bool> {
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::TRANSITION | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::JSPROXY => {
                        return JSProxy::HasProperty(
                            LookupIterator::isolate(it),
                            LookupIterator::GetHolder::<JSProxy>(it),
                            LookupIterator::GetName(it),
                        );
                    }
                    LookupIterator::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                        break 'next;
                    }
                    LookupIterator::INTERCEPTOR => {
                        let result = JSObject::GetPropertyAttributesWithInterceptor(it);
                        if result.v8_IsNothing_const_179c1() {
                            return v8_Nothing_135_9b137();
                        }
                        if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const result) != ABSENT {
                            return v8_Just_T_148_b0ff5::<bool>(true);
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if LookupIterator::HasAccess(it) {
                            break 'next;
                        }
                        let result = JSObject::GetPropertyAttributesWithFailedAccessCheck(it);
                        if result.v8_IsNothing_const_179c1() {
                            return v8_Nothing_135_9b137();
                        }
                        return v8_Just_T_148_b0ff5::<bool>(
                            Maybe::<u32>::v8_FromJust_const_fc48b(&raw const result) != ABSENT,
                        );
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        // TypedArray out-of-bounds access.
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    }
                    LookupIterator::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                            let holder = LookupIterator::GetHolder::<JSDeferredModuleNamespace>(it);
                            JSDeferredModuleNamespace::EvaluateModuleSync(LookupIterator::isolate(it), holder);
                            let isolate = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate) {
                                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                            }
                        }
                        JSModuleNamespace::MaybeCountMissingDefaultWithStarExport(it);
                        break 'next;
                    }
                    LookupIterator::ACCESSOR | LookupIterator::DATA => return v8_Just_T_148_b0ff5::<bool>(true),
                    LookupIterator::NOT_FOUND => return v8_Just_T_148_b0ff5::<bool>(false),
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    pub unsafe fn HasOwnProperty_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        if IsJSModuleNamespace_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            let mut desc = PropertyDescriptor::new();
            return Self::GetOwnPropertyDescriptor_Isolate_ptr(
                isolate,
                object,
                DirectHandle::<Object>::new_T_669::<Name>(name),
                &raw mut desc,
            );
        }
        if IsJSObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            // Shortcut.
            rt::local!(key, PropertyKey);
            PropertyKey::ctor_DirectHandle(key, isolate, name);
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<Self>(object),
                *key,
                LookupIterator::OWN,
            );
            return Self::HasProperty(it);
        }
        let attributes = Self::GetOwnPropertyAttributes_DirectHandle_Name(isolate, object, name);
        if attributes.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        v8_Just_T_148_b0ff5::<bool>(Maybe::<u32>::v8_FromJust_const_fc48b(&raw const attributes) != ABSENT)
    }

    pub unsafe fn GetDataProperty(
        it: *mut LookupIterator,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> Handle<Object> {
        loop {
            'next: {
                let on_1 = LookupIterator::state(it);
                match on_1 {
                    LookupIterator::INTERCEPTOR
                    | LookupIterator::TRANSITION
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK | LookupIterator::JSPROXY => {
                        if on_1 == LookupIterator::ACCESS_CHECK {
                            // Support calling this method without an active context, but refuse
                            // access to access-checked objects in that case.
                            if !Isolate::context(LookupIterator::isolate(it)).base.is_null()
                                && LookupIterator::HasAccess(it)
                            {
                                break 'next;
                            }
                        }
                        LookupIterator::NotFound(it);
                        return Handle::<Object>::new_T_172::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(
                                LookupIterator::isolate(it),
                            )
                                as *mut FactoryBase<Factory>),
                        );
                    }
                    LookupIterator::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                        break 'next;
                    }
                    LookupIterator::ACCESSOR => {
                        let accessors = LookupIterator::GetAccessors(it);
                        // Special handling for AccessorInfo, which behaves like a data
                        // property. Skip it when interrupt-handler side effects are disallowed
                        // (during non-kAnyEffect interrupts, where optimized code assumes no
                        // heap writes): even kHasNoSideEffect getters (JS-observable
                        // side-effect free) can mutate V8-internal object/map state — such as
                        // lazy FunctionPrototypeGetter, replace_on_access reconfiguring the
                        // holder, or error construction migrating slow Error prototypes when a
                        // getter throws (e.g. TDZ ModuleNamespaceEntryGetter).
                        if *StrongAlias::<AllowAllocationTag, bool>::to_bool_ref(&raw const allow_allocation)
                            && AllowSideEffectsInInterruptHandler::IsAllowed(LookupIterator::isolate(it))
                            && IsAccessorInfo(accessors.internal_op_deref_const_1a7e3())
                        {
                            let info = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorInfo>(
                                accessors,
                                SourceLocation::CurrentIfDebug(),
                            );
                            if AccessorInfo::getter_side_effect_type(
                                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ) == side_effect_type::kHasNoSideEffect
                            {
                                rt::local!(try_catch, TryCatch);
                                TryCatch::ctor(
                                    try_catch,
                                    LookupIterator::isolate(it) as *mut crate::include::v8_isolate::Isolate,
                                );
                                let _try_catch = rt::guard(try_catch);
                                TryCatch::SetVerbose(try_catch, false);
                                TryCatch::SetCaptureMessage(try_catch, false);
                                let mut result = Handle::<Object>::new();
                                if Object::GetPropertyWithAccessor_DirectHandle_AccessorInfo(it, info)
                                    .internal_ToHandle_T_const_64_87d7b::<Object>(&raw mut result)
                                {
                                    return result;
                                }
                            }
                        }
                        LookupIterator::NotFound(it);
                        return Handle::<Object>::new_T_172::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(
                                LookupIterator::isolate(it),
                            )
                                as *mut FactoryBase<Factory>),
                        );
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return Handle::<Object>::new_T_172::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(
                                LookupIterator::isolate(it),
                            )
                                as *mut FactoryBase<Factory>),
                        );
                    }
                    LookupIterator::DATA => return LookupIterator::GetDataValue(it, allow_allocation),
                    LookupIterator::NOT_FOUND => {
                        return Handle::<Object>::new_T_172::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(
                                LookupIterator::isolate(it),
                            )
                                as *mut FactoryBase<Factory>),
                        );
                    }
                    LookupIterator::MODULE_NAMESPACE => {
                        let ns = LookupIterator::GetHolder::<JSModuleNamespace>(it);
                        if IsJSDeferredModuleNamespace_Tagged_HeapObject(ns.internal_op_deref_const_6bcd5().base)
                            && JSDeferredModuleNamespace::TriggersEvaluation(it)
                        {
                            LookupIterator::NotFound(it);
                            return Handle::<Object>::new_T_172::<Undefined>(
                                FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(
                                    LookupIterator::isolate(it),
                                )
                                    as *mut FactoryBase<Factory>),
                            );
                        }
                        break 'next;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    /// Like GetDataProperty, but returns an empty handle (without throwing) if
    /// the lookup doesn't end at a data property, or if completing it would
    /// require calling an interceptor, a proxy trap or any getter other than a
    /// side-effect free AccessorInfo getter.
    pub unsafe fn TryGetDataProperty(it: *mut LookupIterator) -> MaybeHandle<Object> {
        let isolate = LookupIterator::isolate(it);
        let allow_side_effects = AllowSideEffectsInInterruptHandler::IsAllowed(isolate);
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::TRANSITION | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if LookupIterator::HasAccess(it) {
                            break 'next;
                        }
                        return MaybeHandle::<Object>::new();
                    }
                    LookupIterator::INTERCEPTOR | LookupIterator::JSPROXY => return MaybeHandle::<Object>::new(),
                    LookupIterator::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                        break 'next;
                    }
                    LookupIterator::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                            return MaybeHandle::<Object>::new();
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESSOR => {
                        if !allow_side_effects {
                            return MaybeHandle::<Object>::new();
                        }
                        // Only AccessorInfos can behave like data properties. Getters of
                        // AccessorPairs are never called, not even API functions declared
                        // side-effect free, as script can install them on arbitrary objects.
                        let accessors = LookupIterator::GetAccessors(it);
                        if !IsAccessorInfo(accessors.internal_op_deref_const_1a7e3()) {
                            return MaybeHandle::<Object>::new();
                        }
                        let info = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorInfo>(
                            accessors,
                            SourceLocation::CurrentIfDebug(),
                        );
                        if AccessorInfo::getter_side_effect_type(
                            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ) != side_effect_type::kHasNoSideEffect
                        {
                            return MaybeHandle::<Object>::new();
                        }
                        rt::local!(try_catch, TryCatch);
                        TryCatch::ctor(try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
                        let _try_catch = rt::guard(try_catch);
                        TryCatch::SetVerbose(try_catch, false);
                        TryCatch::SetCaptureMessage(try_catch, false);
                        let mut result = Handle::<Object>::new();
                        if !Object::GetPropertyWithAccessor_DirectHandle_AccessorInfo(it, info)
                            .internal_ToHandle_T_const_64_87d7b::<Object>(&raw mut result)
                        {
                            return MaybeHandle::<Object>::new();
                        }
                        return MaybeHandle::<Object>::new_T_39::<Object>(result);
                    }
                    LookupIterator::DATA => {
                        if !allow_side_effects {
                            let value = LookupIterator::GetDataValue(
                                it,
                                StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                            );
                            if IsSharedFunctionInfo(value.internal_op_deref_const_2e33d()) {
                                return MaybeHandle::<Object>::new();
                            }
                            return MaybeHandle::<Object>::new_T_39::<Object>(value);
                        }
                        // Unlike GetDataValue(), this also instantiates lazy closures.
                        return Object::GetProperty(it, false);
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND | LookupIterator::NOT_FOUND => {
                        return MaybeHandle::<Object>::new();
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    pub unsafe fn HasInPrototypeChain(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        proto: DirectHandle<Object>,
    ) -> Maybe<bool> {
        rt::local!(iter, PrototypeIterator);
        PrototypeIterator::ctor_DirectHandle_JSReceiver(
            iter,
            isolate,
            object,
            kStartAtReceiver,
            PrototypeIterator::END_AT_NULL,
        );
        loop {
            if !PrototypeIterator::AdvanceFollowingProxies(iter) {
                return v8_Nothing_135_9b137();
            }
            if PrototypeIterator::IsAtEnd(iter) {
                return v8_Just_T_148_b0ff5::<bool>(false);
            }
            if PrototypeIterator::GetCurrent_PrototypeIterator_ref::<internal_Union_e13b5<Self, Null>>(iter)
                .is_identical_to_711::<Object>(proto)
            {
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
        }
    }
}

pub unsafe fn CheckIsExtensibleWithPrivate(it: *mut LookupIterator, should_throw: Maybe<u32>) -> Maybe<bool> {
    let receiver = LookupIterator::GetStoreTarget::<JSReceiver>(it);
    let isolate = LookupIterator::isolate(it);
    let disallowed_message: MessageTemplate =
        if Name::IsPrivateBrand(LookupIterator::GetName(it).op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            message_template::kDefineDisallowedPrivateMethod
        } else {
            message_template::kDefineDisallowed
        };
    if IsJSProxy_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
        let proxy =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSProxy>(receiver, SourceLocation::CurrentIfDebug());
        if !JSProxy::IsRevoked(proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let handler = DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSReceiver>(
                    JSProxy::handler(proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let trap = DirectHandle::<Object>::internal_new_T_674_f08ef(JSReceiver::GetDataProperty_Isolate_ptr(
                isolate,
                handler,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_isExtensible_string_993ea(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(false),
            ));
            if !IsNullOrUndefined(trap.internal_op_deref_const_1a7e3()) {
                Isolate::CountUsage(
                    isolate,
                    crate::include::v8_isolate::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap,
                );
            }
        }
        if (*v8_flags.p()).js_nonextensible_applies_to_private.to_bool() {
            // PrivateFieldAdd / InitializeInstanceElements:
            // If ? IsExtensible(O) is false, throw a TypeError exception.
            let is_extensible = JSProxy::IsExtensible(proxy);
            if is_extensible.v8_IsEmpty_const_ccf13() {
                return v8_Nothing_135_9b137();
            }
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const is_extensible) {
                if GetShouldThrow(isolate, should_throw) == kDontThrow {
                    return v8_Just_T_148_b0ff5::<bool>(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                Isolate::factory(isolate),
                                disallowed_message,
                                LookupIterator::GetName(it),
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return v8_Nothing_135_9b137();
                }
            }
            // Calling JSProxy::IsExtensible invokes user JavaScript (the
            // isExtensible trap), which can re-entrantly install private fields
            // or mutate the proxy. Restart the iterator to verify that the
            // private field was not added during the trap.
            LookupIterator::Restart(it);
        }
        return v8_Just_T_148_b0ff5::<bool>(true);
    }
    let receiver_map =
        HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
    if Map::is_extensible(receiver_map.op_arrow()) {
        return v8_Just_T_148_b0ff5::<bool>(true);
    }
    if LookupIterator::state(it) == LookupIterator::NOT_FOUND {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kExtendingNonExtensibleWithPrivate);
    }
    if (*v8_flags.p()).js_nonextensible_applies_to_private.to_bool() {
        if GetShouldThrow(isolate, should_throw) == kDontThrow {
            return v8_Just_T_148_b0ff5::<bool>(false);
        } else {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                        Isolate::factory(isolate),
                        disallowed_message,
                        LookupIterator::GetName(it),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return v8_Nothing_135_9b137();
        }
    }
    v8_Just_T_148_b0ff5::<bool>(true)
}

impl JSReceiver {
    /// Check if private name property can be store on the object. It will return
    /// false with an error when it cannot but didn't throw, or a Nothing if
    /// it throws.
    pub unsafe fn CheckPrivateNameStore(it: *mut LookupIterator, is_define: bool) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        let name_string = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                Symbol::description(
                    internal_Cast_T_SourceLocation_520_cef79::<Name, Symbol>(
                        LookupIterator::GetName(it),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::MODULE_NAMESPACE
                    | LookupIterator::TRANSITION
                    | LookupIterator::INTERCEPTOR
                    | LookupIterator::JSPROXY
                    | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
                    | LookupIterator::ACCESSOR
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if !LookupIterator::HasAccess(it) {
                            if Isolate::ReportFailedAccessCheck(
                                isolate,
                                internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSObject>(
                                    LookupIterator::GetReceiver(it),
                                    SourceLocation::CurrentIfDebug(),
                                ),
                            )
                            .IsEmpty()
                            {
                                return v8_Nothing_135_9b137();
                            }
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        break 'next;
                    }
                    LookupIterator::WASM_OBJECT => {
                        if kThrowOnError == kDontThrow {
                            return v8_Just_T_148_b0ff5::<bool>(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError(
                                        Isolate::factory(isolate),
                                        message_template::kWasmObjectsAreOpaque,
                                    )
                                    .internal_op_deref_const_a21ff()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return v8_Nothing_135_9b137();
                        }
                    }
                    LookupIterator::DATA | LookupIterator::NOT_FOUND => {
                        if is_define {
                            if CheckIsExtensibleWithPrivate(it, v8_Nothing_135_f3b17()).v8_IsEmpty_const_ccf13() {
                                return v8_Nothing_135_9b137();
                            }
                            if LookupIterator::state(it) == LookupIterator::DATA {
                                let reinit_message: MessageTemplate = if Name::IsPrivateBrand(
                                    LookupIterator::GetName(it).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                ) {
                                    message_template::kInvalidPrivateBrandReinitialization
                                } else {
                                    message_template::kInvalidPrivateFieldReinitialization
                                };
                                if GetShouldThrow(isolate, v8_Nothing_135_f3b17()) == kDontThrow {
                                    return v8_Just_T_148_b0ff5::<bool>(false);
                                } else {
                                    Isolate::Throw(
                                        isolate,
                                        Tagged_Object::new_TaggedImpl_1_usize(
                                            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                                Isolate::factory(isolate),
                                                reinit_message,
                                                LookupIterator::GetName(it),
                                            )
                                            .internal_op_deref_const_a21ff()
                                            .base
                                            .base,
                                        ),
                                        std::ptr::null_mut::<MessageLocation>(),
                                        false,
                                    );
                                    return v8_Nothing_135_9b137();
                                }
                            }
                            return v8_Just_T_148_b0ff5::<bool>(true);
                        }
                        if LookupIterator::state(it) == LookupIterator::DATA {
                            return v8_Just_T_148_b0ff5::<bool>(true);
                        }
                        if GetShouldThrow(isolate, v8_Nothing_135_f3b17()) == kDontThrow {
                            return v8_Just_T_148_b0ff5::<bool>(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                                        Isolate::factory(isolate),
                                        message_template::kInvalidPrivateMemberWrite,
                                        name_string,
                                    )
                                    .internal_op_deref_const_a21ff()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return v8_Nothing_135_9b137();
                        }
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }
}

pub unsafe fn HasExcludedProperty(
    excluded_properties: base_Vector_02473<DirectHandle<Object>>,
    search_element: DirectHandle<Object>,
) -> bool {
    // TODO(gsathya): Change this to be a hashtable.
    for object in rt::values(excluded_properties.begin(), excluded_properties.end()) {
        if Object::SameValue(search_element.internal_op_deref_const_1a7e3(), object.internal_op_deref_const_1a7e3()) {
            return true;
        }
    }
    false
}

/// If direct handles are enabled, it is the responsibility of the caller to
/// ensure that the memory pointed to by `excluded_properties` is scanned
/// during CSS, e.g., it comes from a `DirectHandleVector<Object>`.
pub unsafe fn FastAssign(
    isolate: *mut Isolate,
    target: DirectHandle<JSReceiver>,
    source: DirectHandle<Object>,
    mode: PropertiesEnumerationMode,
    excluded_properties: base_Vector_02473<DirectHandle<Object>>,
    use_set: bool,
) -> Maybe<bool> {
    // Non-empty strings are the only non-JSReceivers that need to be handled
    // explicitly by Object.assign.
    if !IsJSReceiver(source.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<bool>(
            !IsString(source.internal_op_deref_const_1a7e3())
                || String_::length(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        source.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) == 0,
        );
    }
    // If the target is deprecated, the object will be updated on first store. If
    // the source for that store equals the target, this will invalidate the
    // cached representation of the source. Preventively upgrade the target.
    // Do this on each iteration since any property load could cause deprecation.
    if Map::is_deprecated(
        HeapObject::map(target.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
    ) {
        JSObject::MigrateInstance(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(target, SourceLocation::CurrentIfDebug()),
        );
    }
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
                source.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const HeapObject,
        ),
        isolate,
    );
    if !IsJSObjectMap(map.internal_op_deref_const_6bcd5()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    if !Map::OnlyHasSimpleProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    let from = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(source, SourceLocation::CurrentIfDebug());
    if JSObject::elements(from.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        .base
        .base
        .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
    {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    // We should never try to copy properties from an object itself.
    rt::check!(
        use_set || !target.is_identical_to_711::<JSObject>(from),
        V8_Fatal,
        c"!use_set implies !target.is_identical_to(from)"
    );
    let mut stable = true;
    // Process symbols last and only do that if we found symbols.
    let mut has_symbol = false;
    let mut process_symbol_only = false;
    loop {
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let _inner_scope = rt::scoped(HandleScope::new(isolate));
                // The descriptor array is not cached on purpose since it has to stay in
                // sync with map->instance_descriptors to avoid it from being pruned.
                let next_key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                    DescriptorArray::GetKey(
                        Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                        i,
                    ),
                    isolate,
                );
                if mode == kEnumerationOrder {
                    if IsSymbol_Tagged_HeapObject(next_key.internal_op_deref_const_6bcd5().base) {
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
                    let details = DescriptorArray::GetDetails(
                        Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                        i,
                    );
                    if !details.IsEnumerable() {
                        break 'next;
                    }
                    if details.kind() == property_kind::kData {
                        let _cmp = base_CmpEQImpl_T_T_424_a50cb(details.location(), property_location::kField);
                        rt::check!(_cmp, V8_Fatal, c"details.location() == PropertyLocation::kField");
                        let representation = details.representation();
                        let index = FieldIndex::ForDetails(map.internal_op_deref_const_6bcd5(), details);
                        prop_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(
                            JSObject::FastPropertyAt(isolate, from, representation, index),
                        );
                    } else {
                        rt::local!(it, LookupIterator);
                        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                            it,
                            isolate,
                            DirectHandle::<JSAny>::new_T_669::<JSObject>(from),
                            next_key,
                            LookupIterator::OWN_SKIP_INTERCEPTOR,
                        );
                        if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut prop_value) {
                            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                        }
                        stable = HeapObject::map(
                            from.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        )
                        .base
                        .base
                        .op_eq::<1>(map.internal_op_deref_const_6bcd5().base.base);
                    }
                } else {
                    // If the map did change, do a slower lookup. We are still guaranteed
                    // that the object has a simple shape, and that the key is a name.
                    rt::local!(it, LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                        it,
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<JSObject>(from),
                        next_key,
                        DirectHandle::<JSAny>::new_T_669::<JSObject>(from),
                        LookupIterator::OWN_SKIP_INTERCEPTOR,
                    );
                    if !LookupIterator::IsFound(it) {
                        break 'next;
                    }
                    if !LookupIterator::IsEnumerable(it) {
                        break 'next;
                    }
                    if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut prop_value) {
                        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                    }
                }
                if use_set {
                    // The lookup will walk the prototype chain, so we have to be careful
                    // to treat any key correctly for any receiver/holder.
                    rt::local!(key, PropertyKey);
                    PropertyKey::ctor_DirectHandle(key, isolate, next_key);
                    rt::local!(it, LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                        it,
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(target),
                        *key,
                        LookupIterator::DEFAULT,
                    );
                    let result = Object::SetProperty(
                        it,
                        prop_value,
                        store_origin::kNamed,
                        v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                    );
                    if result.v8_IsNothing_const_179c1() {
                        return result;
                    }
                    if stable {
                        stable = HeapObject::map(
                            from.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        )
                        .base
                        .base
                        .op_eq::<1>(map.internal_op_deref_const_6bcd5().base.base);
                    }
                } else {
                    // No element indexes should get here or the exclusion check may
                    // yield false negatives for type mismatch.
                    if !excluded_properties.empty()
                        && HasExcludedProperty(excluded_properties, DirectHandle::<Object>::new_T_669::<Name>(next_key))
                    {
                        break 'next;
                    }
                    // 4a ii 2. Perform ? CreateDataProperty(target, nextKey, propValue).
                    // This is an OWN lookup, so constructing a named-mode LookupIterator
                    // from {next_key} is safe.
                    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, target, next_key, prop_value, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, target, next_key, prop_value, Just(kThrowOnError)) .FromJust()");
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        if mode == kEnumerationOrder {
            if process_symbol_only || !has_symbol {
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
            if has_symbol {
                process_symbol_only = true;
            }
        } else {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
    }
}

impl JSReceiver {
    /// Reads all enumerable own properties of source and adds them to
    /// target, using either Set or CreateDataProperty depending on the
    /// use_set argument. This only copies values not present in the
    /// maybe_excluded_properties list.
    /// If direct handles are enabled, it is the responsibility of the caller to
    /// ensure that the memory pointed to by `excluded_properties` is scanned
    /// during CSS, e.g., it comes from a `DirectHandleVector<Object>`.
    pub unsafe fn SetOrCopyDataProperties(
        isolate: *mut Isolate,
        target: DirectHandle<Self>,
        source: DirectHandle<Object>,
        mode: PropertiesEnumerationMode,
        excluded_properties: base_Vector_02473<DirectHandle<Object>>,
        use_set: bool,
    ) -> Maybe<bool> {
        let fast_assign = FastAssign(isolate, target, source, mode, excluded_properties, use_set);
        if fast_assign.v8_IsNothing_const_179c1() {
            return v8_Nothing_135_9b137();
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const fast_assign) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let from = Object::ToObject_Object_DirectHandle(isolate, source, std::ptr::null::<i8>()).ToHandleChecked();
        // 3b. Let keys be ? from.[[OwnPropertyKeys]]().
        let mut keys = DirectHandle::<FixedArray>::new();
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            from,
            key_collection_mode::kOwnOnly,
            ALL_PROPERTIES,
            get_keys_conversion::kKeepNumbers,
            false,
            false,
        )
        .internal_To_T_const_85_50569(&raw mut keys)
        {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        if !Self::HasFastProperties(from.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && Self::HasFastProperties(target.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            let target_instance_type = Map::instance_type(
                HeapObject::map(target.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            );
            // Exclude remote objects (they don't have local properties anyway).
            if IsJSObject_InstanceType(target_instance_type)
                && !IsJSGlobalProxy_InstanceType(target_instance_type)
                && !(IsJSSpecialApiObject_InstanceType(target_instance_type)
                    && !Self::GetCreationContext(target.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .base
                        .base
                        .base
                        .base
                        .base
                        .__Cr_has_value_const_bef97())
            {
                // Convert to slow properties if we're guaranteed to overflow the number
                // of descriptors.
                let source_length: i32 = if IsJSGlobalObject_Tagged_HeapObject(
                    from.internal_op_deref_const_6bcd5().base,
                ) {
                    Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_NumberOfEnumerableProperties_3a246(
                        JSGlobalObject::global_dictionary(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSGlobalObject>(
                                from.internal_op_deref_const_6bcd5(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            kAcquireLoad,
                        )
                        .op_arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                    )
                } else {
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_NumberOfEnumerableProperties_38561::<
                        DirectHandle<Name>,
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                        { NameDictionary::kEntryDetailsIndex },
                    >(
                        Self::property_dictionary(from.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    )
                };
                if source_length > kMaxNumberOfDescriptors {
                    JSObject::NormalizeProperties(
                        isolate,
                        internal_Cast_T_SourceLocation_520_cef79::<Self, JSObject>(
                            target,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        CLEAR_INOBJECT_PROPERTIES,
                        source_length,
                        c"Copying data properties".as_ptr(),
                    );
                }
            }
        }
        // 4. Repeat for each element nextKey of keys in List order,
        let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..keys_len {
            let next_key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                isolate,
            );
            if !excluded_properties.empty() && HasExcludedProperty(excluded_properties, next_key) {
                continue;
            }
            // 4a i. Let desc be ? from.[[GetOwnProperty]](nextKey).
            let mut desc = PropertyDescriptor::new();
            let found = Self::GetOwnPropertyDescriptor_Isolate_ptr(isolate, from, next_key, &raw mut desc);
            if found.v8_IsNothing_const_179c1() {
                return v8_Nothing_135_9b137();
            }
            // 4a ii. If desc is not undefined and desc.[[Enumerable]] is true, then
            if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found)
                && PropertyDescriptor::enumerable(&raw const desc)
            {
                // 4a ii 1. Let propValue be ? Get(from, nextKey).
                let mut prop_value = DirectHandle::<Object>::new();
                if !Runtime::GetObjectProperty(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<Self>(from),
                    next_key,
                    DirectHandle::<JSAny>::new(),
                    std::ptr::null_mut::<bool>(),
                )
                .internal_To_T_const_289_0bbc7(&raw mut prop_value)
                {
                    return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                }
                if use_set {
                    // 4c ii 2. Let status be ? Set(to, nextKey, propValue, true).
                    let mut status = DirectHandle::<Object>::new();
                    if !Runtime::SetObjectProperty(
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<Self>(target),
                        next_key,
                        prop_value,
                        store_origin::kMaybeKeyed,
                        v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                    )
                    .internal_To_T_const_289_0bbc7(&raw mut status)
                    {
                        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                    }
                } else {
                    // 4a ii 2. Perform ! CreateDataProperty(target, nextKey, propValue).
                    rt::local!(key, PropertyKey);
                    PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(key, isolate, next_key);
                    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Self::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(isolate, target, *key, prop_value, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, target, key, prop_value, Just(kThrowOnError)) .FromJust()");
                }
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn class_name(this: *mut Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        let roots = GetReadOnlyRoots();
        if Is_d493(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.Function_string(),
            );
        }
        if Is_JSArgumentsObject(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.Arguments_string(),
            );
        }
        if Is_JSArray(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.Array_string(),
            );
        }
        if Is_JSArrayBuffer(this as *const HeapObject) {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
                Cast_569::<Self, JSArrayBuffer>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )) {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.SharedArrayBuffer_string());
            }
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.ArrayBuffer_string(),
            );
        }
        if Is_JSArrayIterator(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.ArrayIterator_string(),
            );
        }
        if Is_JSDate(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.Date_string(),
            );
        }
        if IsJSError_HeapObject_ptr(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.Error_string(),
            );
        }
        if Is_JSGeneratorObject(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.Generator_string(),
            );
        }
        if Is_JSMap(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.Map_string(),
            );
        }
        if Is_JSMapIterator(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.MapIterator_string(),
            );
        }
        if Is_JSProxy(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                if Map::is_callable(HeapObject::map(this as *const HeapObject).op_arrow()) {
                    roots.Function_string()
                } else {
                    roots.Object_string()
                },
            );
        }
        if Is_JSRegExp(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.RegExp_string(),
            );
        }
        if Is_JSSet(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.Set_string(),
            );
        }
        if Is_JSSetIterator(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.SetIterator_string(),
            );
        }
        if Is_JSTypedArray(this as *const HeapObject) {
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == UINT8_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Uint8Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == INT8_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Int8Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == UINT16_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Uint16Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == INT16_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Int16Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == UINT32_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Uint32Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == INT32_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Int32Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == BIGUINT64_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.BigUint64Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == BIGINT64_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.BigInt64Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == UINT8_CLAMPED_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Uint8ClampedArray_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == FLOAT32_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Float32Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == FLOAT64_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Float64Array_string());
            }
            if Map::elements_kind(HeapObject::map(this as *const HeapObject).op_arrow()) == FLOAT16_ELEMENTS {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Float16Array_string());
            }
        }
        if Is_JSPrimitiveWrapper(this as *const HeapObject) {
            let value = JSPrimitiveWrapper::value(
                Cast_569::<Self, JSPrimitiveWrapper>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .base;
            if IsBoolean(value) {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Boolean_string());
            }
            if IsString(value) {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.String_string());
            }
            if IsNumber(value) {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Number_string());
            }
            if IsBigInt(value) {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.BigInt_string());
            }
            if IsSymbol(value) {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Symbol_string());
            }
            if IsScript(value) {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Script_string());
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if Is_JSWeakMap(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.WeakMap_string(),
            );
        }
        if Is_JSWeakSet(this as *const HeapObject) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                roots.WeakSet_string(),
            );
        }
        if IsShared(Tagged_Object::new_HeapObject_ptr(this as *const HeapObject)) {
            if Is_WasmObject(this as *const HeapObject) {
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                    InternalizedString,
                >(roots.Object_string());
            }
            // Other shared values are primitives.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
            roots.Object_string(),
        )
    }
}

pub unsafe fn GetConstructorHelper(isolate: *mut Isolate, receiver: DirectHandle<JSReceiver>) -> pair_8f24 {
    // If the object was instantiated simply with base == new.target, the
    // constructor on the map provides the most accurate name.
    // Don't provide the info for prototypes, since their constructors are
    // reclaimed and replaced by Object in OptimizeAsPrototype.
    if !IsJSProxy_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
        && Map::new_target_is_base(
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
        && !Map::is_prototype_map(
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
    {
        let maybe_constructor = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Map::GetConstructor(
                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            isolate,
        );
        if IsJSFunction(maybe_constructor.internal_op_deref_const_1a7e3()) {
            let constructor = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
                maybe_constructor,
                SourceLocation::CurrentIfDebug(),
            );
            let name = JSFunction::GetDebugName(
                isolate,
                constructor,
                StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(false),
            );
            if String_::length(name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) != 0
                && !String_::Equals(
                    name.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).Object_string(),
                    ),
                )
            {
                return pair_8f24::new_235d(__Cr_make_pair_T_T_525_9be21::<Handle<JSFunction>, DirectHandle<String_>>(
                    indirect_handle_Isolate_ptr::<JSFunction>(constructor, isolate),
                    name,
                ));
            }
        } else if IsFunctionTemplateInfo(maybe_constructor.internal_op_deref_const_1a7e3()) {
            let function_template = internal_Cast_T_SourceLocation_520_cef79::<Object, FunctionTemplateInfo>(
                maybe_constructor,
                SourceLocation::CurrentIfDebug(),
            );
            if !IsUndefined_Tagged_HeapObject(
                FunctionTemplateInfo::class_name(
                    function_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base,
            ) {
                return pair_8f24::new_c70d(__Cr_make_pair_T_T_525_9be21::<MaybeHandle<JSFunction>, Handle<String_>>(
                    MaybeHandle::<JSFunction>::new(),
                    internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                            FunctionTemplateInfo::class_name(
                                function_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    ),
                ));
            }
        }
    }
    let mut is_hidden_prototype = false;
    {
        rt::local!(it, PrototypeIterator);
        PrototypeIterator::ctor_DirectHandle_JSReceiver(
            it,
            isolate,
            receiver,
            kStartAtReceiver,
            PrototypeIterator::END_AT_NULL,
        );
        while !PrototypeIterator::IsAtEnd(it) {
            {
                let current = PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSReceiver>(it);
                rt::local!(it_to_string_tag, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                    it_to_string_tag,
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                        FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(current),
                    LookupIterator::OWN_SKIP_INTERCEPTOR,
                );
                let maybe_to_string_tag = JSReceiver::GetDataProperty(
                    it_to_string_tag,
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(false),
                );
                if IsString(maybe_to_string_tag.internal_op_deref_const_2e33d()) {
                    return pair_8f24::new_c70d(
                        __Cr_make_pair_T_T_525_9be21::<MaybeHandle<JSFunction>, Handle<String_>>(
                            MaybeHandle::<JSFunction>::new(),
                            internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                                maybe_to_string_tag,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        ),
                    );
                }
                // If current object is a hidden prototype then the most accurate name
                // is the class name of its constructor's template.
                if is_hidden_prototype {
                    let maybe_constructor = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                        Map::GetConstructor(
                            HeapObject::map(
                                current.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            )
                            .op_arrow(),
                        ),
                        isolate,
                    );
                    if IsFunctionTemplateInfo(maybe_constructor.internal_op_deref_const_1a7e3()) {
                        let function_template = internal_Cast_T_SourceLocation_520_cef79::<Object, FunctionTemplateInfo>(
                            maybe_constructor,
                            SourceLocation::CurrentIfDebug(),
                        );
                        if !IsUndefined_Tagged_HeapObject(
                            FunctionTemplateInfo::class_name(
                                function_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            )
                            .base,
                        ) {
                            return pair_8f24::new_c70d(__Cr_make_pair_T_T_525_9be21::<
                                MaybeHandle<JSFunction>,
                                Handle<String_>,
                            >(
                                MaybeHandle::<JSFunction>::new(),
                                internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                                    internal_Cast_T_SourceLocation_520_31341::<
                                        internal_Union_e13b5<String_, Undefined>,
                                        String_,
                                    >(
                                        FunctionTemplateInfo::class_name(
                                            function_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        ),
                                        SourceLocation::CurrentIfDebug(),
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
                if !receiver.is_identical_to_711::<JSReceiver>(current) {
                    rt::local!(it_constructor, LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                        it_constructor,
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_constructor_string_80644(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(current),
                        LookupIterator::OWN_SKIP_INTERCEPTOR,
                    );
                    let maybe_constructor = JSReceiver::GetDataProperty(
                        it_constructor,
                        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(false),
                    );
                    if IsJSFunction(maybe_constructor.internal_op_deref_const_2e33d()) {
                        let constructor = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(
                            maybe_constructor,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let name = SharedFunctionInfo::DebugName(
                            isolate,
                            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                                JSFunction::shared(constructor.internal_op_arrow_const_e867b().op_arrow()),
                                isolate,
                            ),
                            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(false),
                        );
                        if String_::length(name.internal_op_arrow_const_e867b().op_arrow()) != 0
                            && !String_::Equals(
                                name.internal_op_arrow_const_e867b().op_arrow(),
                                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                                    InternalizedString,
                                >(
                                    ReadOnlyRoots::new_Isolate_ptr(isolate).Object_string()
                                ),
                            )
                        {
                            return pair_8f24::new_3378(__Cr_make_pair_T_T_525_9be21::<
                                Handle<JSFunction>,
                                Handle<String_>,
                            >(constructor, name));
                        }
                    }
                }
                is_hidden_prototype = IsJSGlobalProxy_Tagged_HeapObject(current.internal_op_deref_const_6bcd5().base);
            }
            PrototypeIterator::AdvanceIgnoringProxies(it);
        }
    }
    pair_8f24::new_c70d(__Cr_make_pair_T_T_525_9be21::<MaybeHandle<JSFunction>, Handle<String_>>(
        MaybeHandle::<JSFunction>::new(),
        internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
            JSReceiver::class_name(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
    ))
}

impl JSReceiver {
    /// Returns the constructor (the function that was used to instantiate the
    /// object).
    pub unsafe fn GetConstructor(isolate: *mut Isolate, receiver: DirectHandle<Self>) -> MaybeDirectHandle<JSFunction> {
        GetConstructorHelper(isolate, receiver).first
    }

    /// Returns the constructor name (the (possibly inferred) name of the function
    /// that was used to instantiate the object), if any. If a FunctionTemplate is
    /// used to instantiate the object, the class_name of the FunctionTemplate is
    /// returned instead.
    pub unsafe fn GetConstructorName(isolate: *mut Isolate, receiver: DirectHandle<Self>) -> DirectHandle<String_> {
        GetConstructorHelper(isolate, receiver).second
    }

    pub unsafe fn GetCreationContext_Slow(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
        // Currently only WasmCustomMaps use this slow path.

        WasmCustomMap::native_context_for_wrapper(
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, WasmCustomMap>(map, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
    }

    /// Unwraps the chain of potential function wrappers or JSProxy objects and
    /// return the leaf function's creation context.
    /// Throws TypeError in case there's a revoked JSProxy on the way.
    /// https://tc39.es/ecma262/#sec-getfunctionrealm
    pub unsafe fn GetFunctionRealm(receiver: DirectHandle<Self>) -> MaybeDirectHandle<NativeContext> {
        let isolate = Isolate::Current();
        // This is implemented as a loop because it's possible to construct very
        // long chains of bound functions or proxies where a recursive implementation
        // would run out of stack space.
        let mut current = receiver.internal_op_deref_const_6bcd5();
        loop {
            'next: {
                let instance_type =
                    Map::instance_type(HeapObject::map(current.op_arrow() as *const HeapObject).op_arrow());
                if IsJSProxy_InstanceType(instance_type) {
                    let proxy = internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSProxy>(
                        current,
                        SourceLocation::CurrentIfDebug(),
                    );
                    if JSProxy::IsRevoked(proxy.op_arrow()) {
                        let isolate_2 = isolate;
                        Isolate::Throw(isolate_2, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate_2), message_template::kProxyRevoked, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"GetFunctionRealm".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                        return MaybeDirectHandle::<NativeContext>::new_NullMaybeType(kNullMaybe);
                    }
                    current = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Null>, Self>(
                        JSProxy::target(proxy.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    break 'next;
                }
                if IsJSFunction_InstanceType(instance_type) {
                    let function = internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSFunction>(
                        current,
                        SourceLocation::CurrentIfDebug(),
                    );
                    return MaybeDirectHandle::<NativeContext>::new_T_259::<NativeContext>(
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
                            JSFunction::native_context(function.op_arrow()),
                            isolate,
                        ),
                    );
                }
                if IsJSBoundFunction_InstanceType(instance_type) {
                    let function = internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSBoundFunction>(
                        current,
                        SourceLocation::CurrentIfDebug(),
                    );
                    internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_32ee9::<JSCallable>(
                        &raw mut current,
                        JSBoundFunction::bound_target_function(function.op_arrow()),
                    );
                    break 'next;
                }
                if IsJSWrappedFunction_InstanceType(instance_type) {
                    let function = internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSWrappedFunction>(
                        current,
                        SourceLocation::CurrentIfDebug(),
                    );
                    internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_32ee9::<JSCallable>(
                        &raw mut current,
                        JSWrappedFunction::wrapped_target_function(function.op_arrow()),
                    );
                    break 'next;
                }
                let object = internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSObject>(
                    current,
                    SourceLocation::CurrentIfDebug(),
                );
                return Self::GetCreationContext_Isolate_ptr(object.op_arrow() as *const Self, isolate);
            }
        }
    }

    pub unsafe fn GetContextForMicrotask(mut receiver: DirectHandle<Self>) -> MaybeHandle<NativeContext> {
        let isolate = Isolate::Current();
        while IsJSBoundFunction_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
            || IsJSProxy_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
        {
            if IsJSBoundFunction_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
                receiver =
                    DirectHandle::<Self>::new_T_669::<JSCallable>(internal_direct_handle_T_Isolate_ptr_140_b792d::<
                        JSCallable,
                    >(
                        JSBoundFunction::bound_target_function(
                            internal_Cast_T_SourceLocation_520_cef79::<Self, JSBoundFunction>(
                                receiver,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                        ),
                        isolate,
                    ));
            } else if IsJSProxy_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
                let target = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    Tagged_Object::new_TaggedImpl_1_usize(
                        JSProxy::target(
                            internal_Cast_T_SourceLocation_520_cef79::<Self, JSProxy>(
                                receiver,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                        )
                        .base
                        .base,
                    ),
                    isolate,
                );
                if !IsJSReceiver(target.internal_op_deref_const_1a7e3()) {
                    return MaybeHandle::<NativeContext>::new();
                }
                receiver =
                    internal_Cast_T_SourceLocation_520_cef79::<Object, Self>(target, SourceLocation::CurrentIfDebug());
            } else {
                return MaybeHandle::<NativeContext>::new_T_39::<NativeContext>(
                    internal_handle_T_Isolate_ptr_72_3c72b::<NativeContext>(
                        Context::native_context(
                            JSGeneratorObject::context(
                                internal_Cast_T_SourceLocation_520_cef79::<Self, JSGeneratorObject>(
                                    receiver,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
                            )
                            .op_arrow(),
                        ),
                        isolate,
                    ),
                );
            }
        }
        if !IsJSFunction_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
            return MaybeHandle::<NativeContext>::new();
        }
        MaybeHandle::<NativeContext>::new_T_39::<NativeContext>(
            internal_handle_T_Isolate_ptr_72_3c72b::<NativeContext>(
                JSFunction::native_context(
                    internal_Cast_T_SourceLocation_520_cef79::<Self, JSFunction>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn GetPropertyAttributes(it: *mut LookupIterator) -> Maybe<u32> {
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::TRANSITION | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::JSPROXY => return JSProxy::GetPropertyAttributes(it),
                    LookupIterator::WASM_OBJECT => return v8_Just_T_148_b0ff5::<PropertyAttributes>(ABSENT),
                    LookupIterator::INTERCEPTOR => {
                        let result = JSObject::GetPropertyAttributesWithInterceptor(it);
                        if result.v8_IsNothing_const_179c1() {
                            return result;
                        }
                        if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const result) != ABSENT {
                            return result;
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if LookupIterator::HasAccess(it) {
                            break 'next;
                        }
                        return JSObject::GetPropertyAttributesWithFailedAccessCheck(it);
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return v8_Just_T_148_b0ff5::<PropertyAttributes>(ABSENT);
                    }
                    LookupIterator::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                            let holder = LookupIterator::GetHolder::<JSDeferredModuleNamespace>(it);
                            JSDeferredModuleNamespace::EvaluateModuleSync(LookupIterator::isolate(it), holder);
                            let isolate = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate) {
                                return Maybe::<u32>::v8_new_NullMaybeType_63471(kNullMaybe);
                            }
                        }
                        break 'next;
                    }
                    LookupIterator::ACCESSOR => {
                        if IsJSModuleNamespace(LookupIterator::GetHolder::<Object>(it).internal_op_deref_const_1a7e3())
                        {
                            return JSModuleNamespace::GetPropertyAttributes(it);
                        } else {
                            return v8_Just_T_148_b0ff5::<PropertyAttributes>(LookupIterator::property_attributes(it));
                        }
                    }
                    LookupIterator::DATA => {
                        return v8_Just_T_148_b0ff5::<PropertyAttributes>(LookupIterator::property_attributes(it));
                    }
                    LookupIterator::NOT_FOUND => return v8_Just_T_148_b0ff5::<PropertyAttributes>(ABSENT),
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }
}

pub unsafe fn SetHashAndUpdateProperties(
    properties: internal_Tagged_351e1<Union_e133, Tagged_HeapObject>,
    hash: i32,
) -> internal_Tagged_351e1<Union_Smi_b316, Tagged_Object> {
    let roots = GetReadOnlyRoots();
    if properties.base.base.op_eq::<1>(roots.empty_fixed_array().base.base.base)
        || properties.base.base.op_eq::<1>(roots.empty_property_array().base.base.base)
        || properties.base.base.op_eq::<1>(roots.empty_property_dictionary().base.base.base)
        || properties.base.base.op_eq::<1>(roots.empty_swiss_property_dictionary().base.base.base)
    {
        return internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(
            Smi::FromInt(hash),
        );
    }
    if IsPropertyArray_Tagged_HeapObject(properties.base) {
        PropertyArray::SetHash(
            internal_Cast_T_SourceLocation_520_31341::<Union_e133, PropertyArray>(
                properties,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            hash,
        );
        return internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_b1c67::<Union_e133>(
            properties,
        );
    }
    if IsGlobalDictionary(properties.base) {
        BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::SetHash::<
            { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_kObjectHashIndex_ebc33 },
        >(
            internal_Cast_T_SourceLocation_520_31341::<Union_e133, GlobalDictionary>(
                properties,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
            hash,
        );
        return internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_b1c67::<Union_e133>(
            properties,
        );
    }
    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::SetHash::<
        { BaseNameDictionary::<NameDictionary, NameDictionaryShape>::internal_kObjectHashIndex_7dd9c },
    >(
        internal_Cast_T_SourceLocation_520_31341::<Union_e133, NameDictionary>(
            properties,
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow() as *mut BaseNameDictionary<NameDictionary, NameDictionaryShape>,
        hash,
    );
    internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_b1c67::<Union_e133>(properties)
}

pub unsafe fn GetIdentityHashHelper(object: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>) -> i32 {
    let properties = JSReceiver::raw_properties_or_hash(object.op_arrow());
    if IsSmi_Tagged_Object(properties.base) {
        return Smi::ToInt(properties.base);
    }
    let mut properties_object =
        internal_Cast_T_SourceLocation_520_a53cd::<Union_Smi_b316>(properties, SourceLocation::CurrentIfDebug());
    let properties_object_map = HeapObject::map_word_RelaxedLoadTag(properties_object.op_arrow(), kRelaxedLoad);
    if properties_object_map.IsForwardingAddress() {
        properties_object = properties_object_map.ToForwardingAddress(properties_object);
    }
    if IsPropertyArray_Tagged_HeapObject(properties_object) {
        return PropertyArray::Hash(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<PropertyArray>(
                properties_object,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
    }
    if IsPropertyDictionary_Tagged_HeapObject(properties_object) {
        return BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Hash::<
            { BaseNameDictionary::<NameDictionary, NameDictionaryShape>::internal_kObjectHashIndex_7dd9c },
        >(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<NameDictionary>(
                properties_object,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const BaseNameDictionary<NameDictionary, NameDictionaryShape>,
        );
    }
    if IsGlobalDictionary(properties_object) {
        return BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::Hash::<
            { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_kObjectHashIndex_ebc33 },
        >(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<GlobalDictionary>(
                properties_object,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
        );
    }
    PropertyArray::kNoHashSentinel
}

impl JSReceiver {
    pub unsafe fn SetIdentityHash(this: *mut Self, hash: i32) {
        let existing_properties = internal_Cast_T_SourceLocation_520_1f0eb::<Union_Smi_b316, Union_e133>(
            Self::raw_properties_or_hash(this),
            SourceLocation::CurrentIfDebug(),
        );
        let new_properties = SetHashAndUpdateProperties(existing_properties, hash);
        Self::set_raw_properties_or_hash_RelaxedStoreTag(this, new_properties, kRelaxedStore, UPDATE_WRITE_BARRIER);
    }

    /// Sets the properties backing store and makes sure any existing hash is moved
    /// to the new properties store. To clear out the properties store, pass in the
    /// empty_fixed_array(), the hash will be maintained in this case as well.
    pub unsafe fn SetProperties(this: *mut Self, properties: internal_Tagged_351e1<Union_e133, Tagged_HeapObject>) {
        let hash = GetIdentityHashHelper(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this));
        let mut new_properties =
            internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_b1c67::<Union_e133>(properties);
        // TODO(cbruni): Make GetIdentityHashHelper return a bool so that we
        // don't have to manually compare against kNoHashSentinel.
        if hash != PropertyArray::kNoHashSentinel {
            new_properties = SetHashAndUpdateProperties(properties, hash);
        }
        Self::set_raw_properties_or_hash_RelaxedStoreTag(this, new_properties, kRelaxedStore, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn GetIdentityHash(this: *mut Self) -> Tagged_Object {
        let hash = GetIdentityHashHelper(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this));
        if hash == PropertyArray::kNoHashSentinel {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        }
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(hash).base)
    }

    /// Retrieves a permanent object identity hash code. May create and store a
    /// hash code if needed and none exists.
    pub unsafe fn CreateIdentityHash(
        isolate: *mut Isolate,
        key: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
    ) -> Tagged_Smi {
        let hash = Isolate::GenerateIdentityHash(isolate, BitField_i32_10_20::base_kMax_ad7df);
        Self::SetIdentityHash(key.op_arrow(), hash);
        Smi::FromInt(hash)
    }

    pub unsafe fn GetOrCreateIdentityHash(this: *mut Self, isolate: *mut Isolate) -> Tagged_Smi {
        let hash = GetIdentityHashHelper(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this));
        if hash != PropertyArray::kNoHashSentinel {
            return Smi::FromInt(hash);
        }
        Self::CreateIdentityHash(isolate, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this))
    }

    /// Deletes an existing named property in a normalized object.
    pub unsafe fn DeleteNormalizedProperty(object: DirectHandle<Self>, entry: InternalIndex) {
        let isolate = Isolate::Current();
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        if IsJSGlobalObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            // If we have a global object, invalidate the cell and remove it from the
            // global object's dictionary.
            let mut dictionary = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSGlobalObject::global_dictionary(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSGlobalObject>(
                        object.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    kAcquireLoad,
                ),
                isolate,
            );
            let cell = DirectHandle::<PropertyCell>::internal_new_T_Isolate_ptr_439a9(
                GlobalDictionary::CellAt(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry),
                isolate,
            );
            let original_details =
                PropertyCell::property_details(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let original_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                PropertyCell::value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let new_dictionary = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::DeleteEntry_DirectHandle_DirectHandle_GlobalDictionary(isolate, dictionary, entry);
            JSGlobalObject::set_global_dictionary(
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSGlobalObject>(
                    object.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                new_dictionary.internal_op_deref_const_6bcd5(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            PropertyCell::ClearAndInvalidate(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
            PropertyCell::InvalidateCachedPropertyIfNeeded(isolate, new_dictionary, original_details, original_value);
        } else {
            let mut dictionary = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
                Self::property_dictionary(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            dictionary =
                Dictionary::<NameDictionary, NameDictionaryShape>::DeleteEntry_DirectHandle(isolate, dictionary, entry);
            Self::SetProperties(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<NameDictionary>(
                    dictionary.internal_op_deref_const_6bcd5(),
                ),
            );
        }
        if Map::is_prototype_map(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            // Invalidate prototype validity cell as this may invalidate transitioning
            // store IC handlers.
            JSObject::InvalidatePrototypeChains(HeapObject::map(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            ));
        }
    }

    pub unsafe fn DeleteProperty(it: *mut LookupIterator, language_mode: LanguageMode) -> Maybe<bool> {
        LookupIterator::UpdateProtector(it, MaybeDirectHandle::<Object>::new(), MaybeDirectHandle::<Object>::new());
        let isolate = LookupIterator::isolate(it);
        if LookupIterator::state(it) == LookupIterator::JSPROXY {
            return JSProxy::DeletePropertyOrElement(
                LookupIterator::GetHolder::<JSProxy>(it),
                LookupIterator::GetName(it),
                language_mode,
            );
        }
        if IsJSProxy(LookupIterator::GetReceiver(it).internal_op_deref_const_8c205().base) {
            if LookupIterator::state(it) != LookupIterator::NOT_FOUND {
                LookupIterator::Delete(it);
            }
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::JSPROXY
                    | LookupIterator::TRANSITION
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::WASM_OBJECT => {
                        if kThrowOnError == kDontThrow {
                            return v8_Just_T_148_b0ff5::<bool>(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError(
                                        Isolate::factory(isolate),
                                        message_template::kWasmObjectsAreOpaque,
                                    )
                                    .internal_op_deref_const_a21ff()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return v8_Nothing_135_9b137();
                        }
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if LookupIterator::HasAccess(it) {
                            break 'next;
                        }
                        if Isolate::ReportFailedAccessCheck(isolate, LookupIterator::GetHolder::<JSObject>(it))
                            .IsEmpty()
                        {
                            return v8_Nothing_135_9b137();
                        }
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::INTERCEPTOR => {
                        // TODO(https://crbug.com/348660658): replace language mode
                        // parameter with Maybe<ShouldThrow> and use GetShouldThrow() here.
                        let should_throw: ShouldThrow =
                            if is_sloppy(language_mode) { kDontThrow } else { kThrowOnError };
                        let mut result: InterceptorResult = 0;
                        if !Maybe::<i32>::v8_To_T_const_78c1d(
                            &JSObject::DeletePropertyWithInterceptor(it, should_throw),
                            &raw mut result,
                        ) {
                            // An exception was thrown in the interceptor. Propagate.
                            return v8_Nothing_135_9b137();
                        }
                        match result {
                            interceptor_result::kFalse => {
                                // Throw TypeError if necessary in case the callback failed
                                // to delete the property.
                                if should_throw == kDontThrow {
                                    return v8_Just_T_148_b0ff5::<bool>(false);
                                } else {
                                    Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_T_1094_de769::<Name, JSAny>(Isolate::factory(isolate), message_template::kStrictCannotDeleteProperty, LookupIterator::GetName(it), LookupIterator::GetReceiver(it)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                                    return v8_Nothing_135_9b137();
                                }
                            }
                            interceptor_result::kTrue => return v8_Just_T_148_b0ff5::<bool>(true),
                            interceptor_result::kNotIntercepted => {
                                // Proceed lookup.
                                break 'next;
                            }
                            _ => {}
                        }
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => return v8_Just_T_148_b0ff5::<bool>(true),
                    LookupIterator::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                            let holder = LookupIterator::GetHolder::<JSDeferredModuleNamespace>(it);
                            JSDeferredModuleNamespace::EvaluateModuleSync(LookupIterator::isolate(it), holder);
                            let isolate_2 = LookupIterator::isolate(it);
                            if Isolate::has_exception(isolate_2) {
                                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                            }
                        }
                        break 'next;
                    }
                    LookupIterator::DATA | LookupIterator::ACCESSOR => {
                        let holder = LookupIterator::GetHolder::<JSObject>(it);
                        if !LookupIterator::IsConfigurable(it)
                            || (IsJSTypedArray_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base)
                                && LookupIterator::IsElement_Tagged_JSReceiver(
                                    it,
                                    internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<
                                        JSObject,
                                    >(holder.internal_op_deref_const_6bcd5()),
                                ))
                        {
                            // TODO(https://crbug.com/348660658): replace language mode
                            // parameter with Maybe<ShouldThrow> and use GetShouldThrow() here.
                            let should_throw: ShouldThrow =
                                if is_sloppy(language_mode) { kDontThrow } else { kThrowOnError };
                            // Fail if the property is not configurable or if the property is a
                            // TypedArray element.
                            if should_throw == kDontThrow {
                                return v8_Just_T_148_b0ff5::<bool>(false);
                            } else {
                                Isolate::Throw(
                                    isolate,
                                    Tagged_Object::new_TaggedImpl_1_usize(
                                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_de769::<Name, JSAny>(
                                            Isolate::factory(isolate),
                                            message_template::kStrictCannotDeleteProperty,
                                            LookupIterator::GetName(it),
                                            LookupIterator::GetReceiver(it),
                                        )
                                        .internal_op_deref_const_a21ff()
                                        .base
                                        .base,
                                    ),
                                    std::ptr::null_mut::<MessageLocation>(),
                                    false,
                                );
                                return v8_Nothing_135_9b137();
                            }
                        }
                        LookupIterator::Delete(it);
                        return v8_Just_T_148_b0ff5::<bool>(true);
                    }
                    LookupIterator::NOT_FOUND => return v8_Just_T_148_b0ff5::<bool>(true),
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    pub unsafe fn DeleteElement(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        index: u32,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            index as usize,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN,
        );
        Self::DeleteProperty(it, language_mode)
    }

    pub unsafe fn DeleteProperty_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            name,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN,
        );
        Self::DeleteProperty(it, language_mode)
    }

    pub unsafe fn DeletePropertyOrElement_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        Self::DeletePropertyOrElement(
            isolate,
            object,
            {
                rt::local!(v_1, PropertyKey);
                PropertyKey::ctor_DirectHandle(v_1, isolate, name);
                *v_1
            },
            language_mode,
        )
    }

    pub unsafe fn DeletePropertyOrElement(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: PropertyKey,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            key,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN,
        );
        Self::DeleteProperty(it, language_mode)
    }

    /// ES6 19.1.2.4
    /// static
    pub unsafe fn DefineProperty(
        isolate: *mut Isolate,
        object: DirectHandle<Object>,
        mut key: DirectHandle<Object>,
        attributes: Handle<Object>,
    ) -> Tagged_Object {
        // 1. If Type(O) is not Object, throw a TypeError exception.
        if !IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
            let fun_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Object.defineProperty".as_ptr(),
                    __size_: 21,
                    _of: std::marker::PhantomData,
                },
            ));
            let isolate_2 = isolate;
            return Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kCalledOnNonObject,
                        fun_name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // 2. Let key be ToPropertyKey(P).
        // 3. ReturnIfAbrupt(key).
        let isolate_3 = isolate;
        if !Object::ToPropertyKey_Object_DirectHandle(isolate, key).internal_To_T_const_289_0bbc7(&raw mut key) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        // 4. Let desc be ToPropertyDescriptor(Attributes).
        // 5. ReturnIfAbrupt(desc).
        let mut desc = PropertyDescriptor::new();
        if !PropertyDescriptor::ToPropertyDescriptor(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(attributes, SourceLocation::CurrentIfDebug()),
            &raw mut desc,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        // 6. Let success be DefinePropertyOrThrow(O,key, desc).
        let success = Self::DefineOwnProperty(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, Self>(object, SourceLocation::CurrentIfDebug()),
            key,
            &raw mut desc,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        );
        // 7. ReturnIfAbrupt(success).
        if success.v8_IsEmpty_const_ccf13() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const success), V8_Fatal, c"success.FromJust()");
        // 8. Return O.
        object.internal_op_deref_const_1a7e3()
    }

    /// ES6 19.1.2.3.1
    /// static
    pub unsafe fn DefineProperties(
        isolate: *mut Isolate,
        object: DirectHandle<Object>,
        properties: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // 1. If Type(O) is not Object, throw a TypeError exception.
        if !IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
            let fun_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Object.defineProperties".as_ptr(),
                    __size_: 23,
                    _of: std::marker::PhantomData,
                },
            ));
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kCalledOnNonObject,
                        fun_name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        // 2. Let props be ToObject(Properties).
        // 3. ReturnIfAbrupt(props).
        let mut props = DirectHandle::<Self>::new();
        if !Object::ToObject_Object_DirectHandle(isolate, properties, std::ptr::null::<i8>())
            .internal_To_T_const_289_0bbc7(&raw mut props)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let keys be props.[[OwnPropertyKeys]]().
        // 5. ReturnIfAbrupt(keys).
        let mut keys = DirectHandle::<FixedArray>::new();
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            props,
            key_collection_mode::kOwnOnly,
            ALL_PROPERTIES,
            get_keys_conversion::kKeepNumbers,
            false,
            false,
        )
        .internal_To_T_const_85_50569(&raw mut keys)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let descriptors be an empty List.s
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        rt::local!(descriptors, vector_PropertyDescriptor);
        vector_PropertyDescriptor::__Cr_ctor_usize_3cf02(descriptors, capacity as usize);
        let _descriptors = rt::guard(descriptors);
        let mut descriptors_index: usize = 0;
        // 7. Repeat for each element nextKey of keys in List order,
        for i in 0..capacity {
            let next_key = DirectHandle::<JSAny>::internal_new_T_Isolate_ptr_654e3(
                internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // 7a. Let propDesc be props.[[GetOwnProperty]](nextKey).
            // 7b. ReturnIfAbrupt(propDesc).
            rt::local!(key, PropertyKey);
            PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<JSAny>(key, isolate, next_key);
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<Self>(props),
                *key,
                LookupIterator::OWN,
            );
            let maybe = Self::GetPropertyAttributes(it);
            if maybe.v8_IsNothing_const_179c1() {
                return MaybeDirectHandle::<Object>::new();
            }
            let attrs = Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe);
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
            if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
                Object::GetProperty(it, false),
                SourceLocation::CurrentIfDebug(),
            )
            .internal_To_T_const_80_722a3(&raw mut desc_obj)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            // 7c iii. Let desc be ToPropertyDescriptor(descObj).
            let success = PropertyDescriptor::ToPropertyDescriptor(
                isolate,
                desc_obj,
                vector_PropertyDescriptor::op_index(descriptors, descriptors_index),
            );
            // 7c iv. ReturnIfAbrupt(desc).
            if !success {
                return MaybeDirectHandle::<Object>::new();
            }
            // 7c v. Append the pair (a two element List) consisting of nextKey and
            //       desc to the end of descriptors.
            PropertyDescriptor::set_name(vector_PropertyDescriptor::op_index(descriptors, descriptors_index), next_key);
            descriptors_index = descriptors_index.wrapping_add(1);
        }
        // 8. For each pair from descriptors in list order,
        for i in 0..descriptors_index {
            let desc = vector_PropertyDescriptor::op_index(descriptors, i);
            // 8a. Let P be the first element of pair.
            // 8b. Let desc be the second element of pair.
            // 8c. Let status be DefinePropertyOrThrow(O, P, desc).
            let status = Self::DefineOwnProperty(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, Self>(object, SourceLocation::CurrentIfDebug()),
                DirectHandle::<Object>::new_T_669::<JSAny>(PropertyDescriptor::name(desc)),
                desc,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            );
            // 8d. ReturnIfAbrupt(status).
            if status.v8_IsNothing_const_179c1() {
                return MaybeDirectHandle::<Object>::new();
            }
            rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const status), V8_Fatal, c"status.FromJust()");
        }
        // 9. Return o.
        MaybeDirectHandle::<Object>::new_T_259::<Object>(object)
    }

    /// "virtual" dispatcher to the correct [[DefineOwnProperty]] implementation.
    pub unsafe fn DefineOwnProperty(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        if IsJSArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return JSArray::DefineOwnProperty(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSArray>(object, SourceLocation::CurrentIfDebug()),
                key,
                desc,
                should_throw,
            );
        }
        if IsJSProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return JSProxy::DefineOwnProperty(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSProxy>(object, SourceLocation::CurrentIfDebug()),
                key,
                desc,
                should_throw,
            );
        }
        if IsJSTypedArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return JSTypedArray::DefineOwnProperty(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSTypedArray>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ),
                key,
                desc,
                should_throw,
            );
        }
        if IsJSModuleNamespace_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return JSModuleNamespace::DefineOwnProperty(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSModuleNamespace>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ),
                key,
                desc,
                should_throw,
            );
        }
        if IsWasmObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            if kThrowOnError == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kWasmObjectsAreOpaque)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        // OrdinaryDefineOwnProperty, by virtue of calling
        // DefineOwnPropertyIgnoreAttributes, can handle arguments
        // (https://tc39.es/ecma262/#sec-arguments-exotic-objects-defineownproperty-p-desc).
        Self::OrdinaryDefineOwnProperty_DirectHandle_Object(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Self, JSObject>(object, SourceLocation::CurrentIfDebug()),
            key,
            desc,
            should_throw,
        )
    }

    /// ES6 9.1.6.1
    pub unsafe fn OrdinaryDefineOwnProperty_DirectHandle_Object(
        isolate: *mut Isolate,
        object: DirectHandle<JSObject>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        rt::local!(lookup_key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, isolate, key);
        Self::OrdinaryDefineOwnProperty(isolate, object, lookup_key, desc, should_throw)
    }
}

pub unsafe fn GetPropertyWithInterceptorInternal(
    it: *mut LookupIterator,
    interceptor: DirectHandle<InterceptorInfo>,
    done: *mut bool,
) -> MaybeHandle<JSAny> {
    *done = false;
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_getter(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return MaybeHandle::<JSAny>::new_T_39::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    let holder = LookupIterator::GetHolder::<JSObject>(it);
    rt::local!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(args, isolate, LookupIterator::GetHolderForApi(it));
    let _args = rt::guard(args);
    let result: DirectHandle<JSAny> = if LookupIterator::IsElement_Tagged_JSReceiver(
        it,
        internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
            holder.internal_op_deref_const_6bcd5(),
        ),
    ) {
        PropertyCallbackArguments::CallIndexedGetter(args, isolate, interceptor, LookupIterator::array_index(it))
    } else {
        PropertyCallbackArguments::CallNamedGetter(args, isolate, interceptor, LookupIterator::name(it))
    };
    // An exception was thrown in the interceptor. Propagate.
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return MaybeHandle::<JSAny>::new_NullMaybeHandleType(*kNullMaybeHandle_.p());
    }
    if result.is_null() {
        return MaybeHandle::<JSAny>::new_T_39::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    *done = true;
    // Rebox handle before return
    MaybeHandle::<JSAny>::new_T_39::<JSAny>(internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
        result.internal_op_deref_const_8c205(),
        isolate,
    ))
}

pub unsafe fn GetPropertyAttributesWithInterceptorInternal(
    it: *mut LookupIterator,
    interceptor: DirectHandle<InterceptorInfo>,
) -> Maybe<u32> {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing
    // callbacks or interceptor calls.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = LookupIterator::GetHolder::<JSObject>(it);
    rt::local!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(args, isolate, LookupIterator::GetHolderForApi(it));
    let _args = rt::guard(args);
    if InterceptorInfo::has_query(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let result: DirectHandle<Object> = if LookupIterator::IsElement_Tagged_JSReceiver(
            it,
            internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
                holder.internal_op_deref_const_6bcd5(),
            ),
        ) {
            PropertyCallbackArguments::CallIndexedQuery(args, isolate, interceptor, LookupIterator::array_index(it))
        } else {
            PropertyCallbackArguments::CallNamedQuery(args, isolate, interceptor, LookupIterator::name(it))
        };
        // An exception was thrown in the interceptor. Propagate.
        let isolate_2 = isolate;
        if Isolate::has_exception(isolate_2) {
            return v8_Nothing_135_f3b17();
        }
        if !result.is_null() {
            let mut value: i32 = 0;
            rt::check!(
                Object::ToInt32(result.internal_op_deref_const_1a7e3(), &raw mut value),
                V8_Fatal,
                c"Object::ToInt32(*result, &value)"
            );
            // In case of absent property side effects are not allowed.
            // TODO(ishell): PropertyAttributes::ABSENT is not exposed in the Api,
            // so it can't be officially returned. We should fix the tests instead.
            return v8_Just_T_148_b0ff5::<PropertyAttributes>(value as PropertyAttributes);
        }
    } else if InterceptorInfo::has_getter(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        // TODO(verwaest): Use GetPropertyWithInterceptor?
        let result: DirectHandle<Object> = if LookupIterator::IsElement_Tagged_JSReceiver(
            it,
            internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
                holder.internal_op_deref_const_6bcd5(),
            ),
        ) {
            DirectHandle::<Object>::new_T_669::<JSAny>(PropertyCallbackArguments::CallIndexedGetter(
                args,
                isolate,
                interceptor,
                LookupIterator::array_index(it),
            ))
        } else {
            DirectHandle::<Object>::new_T_669::<JSAny>(PropertyCallbackArguments::CallNamedGetter(
                args,
                isolate,
                interceptor,
                LookupIterator::name(it),
            ))
        };
        // An exception was thrown in the interceptor. Propagate.
        let isolate_3 = isolate;
        if Isolate::has_exception(isolate_3) {
            return v8_Nothing_135_f3b17();
        }
        if !result.is_null() {
            return v8_Just_T_148_b0ff5::<PropertyAttributes>(DONT_ENUM);
        }
    }
    v8_Just_T_148_b0ff5::<PropertyAttributes>(ABSENT)
}

pub unsafe fn SetPropertyWithInterceptorInternal(
    it: *mut LookupIterator,
    interceptor: DirectHandle<InterceptorInfo>,
    should_throw: Maybe<u32>,
    value: DirectHandle<Object>,
) -> Maybe<i32> {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_setter(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return v8_Just_T_148_b0ff5::<InterceptorResult>(interceptor_result::kNotIntercepted);
    }
    let holder = LookupIterator::GetHolder::<JSObject>(it);
    rt::local!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor_Maybe_ShouldThrow(args, isolate, LookupIterator::GetHolderForApi(it), should_throw);
    let _args = rt::guard(args);
    let intercepted: Intercepted = if LookupIterator::IsElement_Tagged_JSReceiver(
        it,
        internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
            holder.internal_op_deref_const_6bcd5(),
        ),
    ) {
        PropertyCallbackArguments::CallIndexedSetter(args, isolate, interceptor, LookupIterator::array_index(it), value)
    } else {
        PropertyCallbackArguments::CallNamedSetter(args, isolate, interceptor, LookupIterator::name(it), value)
    };
    PropertyCallbackArguments::GetBooleanReturnValue(args, isolate, intercepted, c"Setter".as_ptr(), false)
}

pub unsafe fn DefinePropertyWithInterceptorInternal(
    it: *mut LookupIterator,
    interceptor: DirectHandle<InterceptorInfo>,
    should_throw: Maybe<u32>,
    desc: *mut PropertyDescriptor,
) -> Maybe<i32> {
    let isolate = LookupIterator::isolate(it);
    // Make sure that the top context does not change when doing callbacks or
    // interceptor calls.
    if !InterceptorInfo::has_definer(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return v8_Just_T_148_b0ff5::<InterceptorResult>(interceptor_result::kNotIntercepted);
    }
    let holder = LookupIterator::GetHolder::<JSObject>(it);
    let p_1 = rt::operator_new(size_of::<crate::include::v8_object::PropertyDescriptor>())
        as *mut crate::include::v8_object::PropertyDescriptor;
    crate::include::v8_object::PropertyDescriptor::ctor(p_1);
    let mut descriptor = __Cr_unique_ptr_PropertyDescriptor_e0e2f::new_165(p_1);
    let _descriptor = rt::guard(&raw mut descriptor);
    if PropertyDescriptor::IsAccessorDescriptor(desc) {
        let mut getter = DirectHandle::<Object>::internal_new_T_674_84c5b::<Union_Smi_HeapNumber_7edb>(
            PropertyDescriptor::get(desc),
        );
        if !getter.is_null() && IsFunctionTemplateInfo(getter.internal_op_deref_const_1a7e3()) {
            if !ApiNatives::InstantiateFunction(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, FunctionTemplateInfo>(
                    getter,
                    SourceLocation::CurrentIfDebug(),
                ),
                MaybeDirectHandle::<Name>::new(),
            )
            .internal_To_T_const_85_94851::<Object>(&raw mut getter)
            {
                return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
            }
        }
        let mut setter = DirectHandle::<Object>::internal_new_T_674_84c5b::<Union_Smi_HeapNumber_7edb>(
            PropertyDescriptor::set(desc),
        );
        if !setter.is_null() && IsFunctionTemplateInfo(setter.internal_op_deref_const_1a7e3()) {
            if !ApiNatives::InstantiateFunction(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, FunctionTemplateInfo>(
                    setter,
                    SourceLocation::CurrentIfDebug(),
                ),
                MaybeDirectHandle::<Name>::new(),
            )
            .internal_To_T_const_85_94851::<Object>(&raw mut setter)
            {
                return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
            }
        }
        let p_2 = rt::operator_new(size_of::<crate::include::v8_object::PropertyDescriptor>())
            as *mut crate::include::v8_object::PropertyDescriptor;
        crate::include::v8_object::PropertyDescriptor::ctor_Local_Value_Local_Value(
            p_2,
            Utils::ToLocal_DirectHandle_Object(getter),
            Utils::ToLocal_DirectHandle_Object(setter),
        );
        __Cr_unique_ptr_PropertyDescriptor_e0e2f::__Cr_reset_PropertyDescriptor_ptr_a30d9(&raw mut descriptor, p_2);
    } else if PropertyDescriptor::IsDataDescriptor(desc) {
        if PropertyDescriptor::has_writable(desc) {
            let p_3 = rt::operator_new(size_of::<crate::include::v8_object::PropertyDescriptor>())
                as *mut crate::include::v8_object::PropertyDescriptor;
            crate::include::v8_object::PropertyDescriptor::ctor_Local_Value_bool(
                p_3,
                Utils::ToLocal_T::<JSAny>(PropertyDescriptor::value(desc)),
                PropertyDescriptor::writable(desc),
            );
            __Cr_unique_ptr_PropertyDescriptor_e0e2f::__Cr_reset_PropertyDescriptor_ptr_a30d9(&raw mut descriptor, p_3);
        } else {
            let p_4 = rt::operator_new(size_of::<crate::include::v8_object::PropertyDescriptor>())
                as *mut crate::include::v8_object::PropertyDescriptor;
            crate::include::v8_object::PropertyDescriptor::ctor_Local_Value(
                p_4,
                Utils::ToLocal_T::<JSAny>(PropertyDescriptor::value(desc)),
            );
            __Cr_unique_ptr_PropertyDescriptor_e0e2f::__Cr_reset_PropertyDescriptor_ptr_a30d9(&raw mut descriptor, p_4);
        }
    }
    if PropertyDescriptor::has_enumerable(desc) {
        crate::include::v8_object::PropertyDescriptor::set_enumerable(
            descriptor.op_arrow(),
            PropertyDescriptor::enumerable(desc),
        );
    }
    if PropertyDescriptor::has_configurable(desc) {
        crate::include::v8_object::PropertyDescriptor::set_configurable(
            descriptor.op_arrow(),
            PropertyDescriptor::configurable(desc),
        );
    }
    rt::local!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor_Maybe_ShouldThrow(args, isolate, LookupIterator::GetHolderForApi(it), should_throw);
    let _args = rt::guard(args);
    let intercepted: Intercepted = if LookupIterator::IsElement_Tagged_JSReceiver(
        it,
        internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
            holder.internal_op_deref_const_6bcd5(),
        ),
    ) {
        PropertyCallbackArguments::CallIndexedDefiner(
            args,
            isolate,
            interceptor,
            LookupIterator::array_index(it),
            descriptor.op_deref(),
        )
    } else {
        PropertyCallbackArguments::CallNamedDefiner(
            args,
            isolate,
            interceptor,
            LookupIterator::name(it),
            descriptor.op_deref(),
        )
    };
    PropertyCallbackArguments::GetBooleanReturnValue(args, isolate, intercepted, c"Definer".as_ptr(), false)
}

pub unsafe fn PerformAccessCheck(it: *mut LookupIterator) -> Maybe<bool> {
    let isolate = LookupIterator::isolate(it);
    while LookupIterator::state(it) == LookupIterator::ACCESS_CHECK {
        if !LookupIterator::HasAccess(it) {
            if Isolate::ReportFailedAccessCheck(isolate, LookupIterator::GetHolder::<JSObject>(it)).IsEmpty() {
                return v8_Nothing_135_9b137();
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        LookupIterator::Next(it);
    }
    v8_Just_T_148_b0ff5::<bool>(true)
}

impl JSReceiver {
    /// ES6 9.1.6.1
    /// static
    pub unsafe fn OrdinaryDefineOwnProperty(
        isolate: *mut Isolate,
        object: DirectHandle<JSObject>,
        key: *const PropertyKey,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
            *key,
            LookupIterator::OWN,
        );
        // Deal with access checks first.
        if PerformAccessCheck(it).v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        // 1. Let current be O.[[GetOwnProperty]](P).
        // 2. ReturnIfAbrupt(current).
        let mut current = PropertyDescriptor::new();
        if Self::GetOwnPropertyDescriptor(it, &raw mut current).v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        // TODO(jkummerow/verwaest): It would be nice if we didn't have to reset
        // the iterator every time. Currently, the reasons why we need it are because
        // GetOwnPropertyDescriptor can have side effects, namely:
        // - Interceptors
        // - Accessors (which might change the holder's map)
        LookupIterator::Restart(it);
        // Skip over the access check after restarting -- we've already checked it.
        while LookupIterator::state(it) == LookupIterator::ACCESS_CHECK {
            LookupIterator::Next(it);
        }
        // Handle interceptor.
        if LookupIterator::state(it) == LookupIterator::INTERCEPTOR {
            if LookupIterator::HolderIsReceiverOrHiddenPrototype(it) {
                let mut result: InterceptorResult = 0;
                if !Maybe::<i32>::v8_To_T_const_78c1d(
                    &DefinePropertyWithInterceptorInternal(it, LookupIterator::GetInterceptor(it), should_throw, desc),
                    &raw mut result,
                ) {
                    // An exception was thrown in the interceptor. Propagate.
                    return v8_Nothing_135_9b137();
                }
                match result {
                    interceptor_result::kFalse => {
                        // Throw TypeError if necessary in case the callback failed
                        // to define the property.
                        return Object::CannotCreateProperty(
                            isolate,
                            LookupIterator::GetReceiver(it),
                            DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(it)),
                            should_throw,
                        );
                    }
                    interceptor_result::kTrue => return v8_Just_T_148_b0ff5::<bool>(true),
                    interceptor_result::kNotIntercepted => {
                        // Proceed lookup.
                    }
                    _ => {}
                }
                // We need to restart the lookup in case the interceptor ran with side
                // effects.
                LookupIterator::Restart(it);
            }
        }
        // 3. Let extensible be the value of the [[Extensible]] internal slot of O.
        let extensible = JSObject::IsExtensible(isolate, object);
        Self::ValidateAndApplyPropertyDescriptor(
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
    pub unsafe fn IsCompatiblePropertyDescriptor(
        isolate: *mut Isolate,
        extensible: bool,
        desc: *mut PropertyDescriptor,
        current: *mut PropertyDescriptor,
        property_name: DirectHandle<Name>,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        // 1. Return ValidateAndApplyPropertyDescriptor(undefined, undefined,
        //    Extensible, Desc, Current).
        Self::ValidateAndApplyPropertyDescriptor(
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
    pub unsafe fn ValidateAndApplyPropertyDescriptor(
        isolate: *mut Isolate,
        it: *mut LookupIterator,
        extensible: bool,
        desc: *mut PropertyDescriptor,
        current: *mut PropertyDescriptor,
        should_throw: Maybe<u32>,
        property_name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        // We either need a LookupIterator, or a property name.
        let desc_is_data_descriptor = PropertyDescriptor::IsDataDescriptor(desc);
        let desc_is_accessor_descriptor = PropertyDescriptor::IsAccessorDescriptor(desc);
        let desc_is_generic_descriptor = PropertyDescriptor::IsGenericDescriptor(desc);
        // 1. (Assert)
        // 2. If current is undefined, then
        if PropertyDescriptor::is_empty(current) {
            // 2a. If extensible is false, return false.
            if !extensible {
                if GetShouldThrow(isolate, should_throw) == kDontThrow {
                    return v8_Just_T_148_b0ff5::<bool>(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                Isolate::factory(isolate),
                                message_template::kDefineDisallowed,
                                if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return v8_Nothing_135_9b137();
                }
            }
            // 2c. If IsGenericDescriptor(Desc) or IsDataDescriptor(Desc) is true, then:
            // (This is equivalent to !IsAccessorDescriptor(desc).)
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
                    let value =
                        DirectHandle::<Object>::internal_new_T_674_f08ef(if PropertyDescriptor::has_value(desc) {
                            Handle::<Object>::new_T_172::<JSAny>(PropertyDescriptor::value(desc))
                        } else {
                            internal_Cast_T_SourceLocation_520_d4b93::<Undefined, Object>(
                                FactoryBase::<Factory>::internal_undefined_value_cd139(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                                SourceLocation::CurrentIfDebug(),
                            )
                        });
                    let result = JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                        it,
                        value,
                        PropertyDescriptor::ToAttributes(desc),
                        JSObject::DONT_FORCE_FIELD,
                        enforce_define_semantics::kSet,
                    );
                    if result.is_null() {
                        return v8_Nothing_135_9b137();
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
                    let getter =
                        DirectHandle::<Object>::internal_new_T_674_f08ef(if PropertyDescriptor::has_get(desc) {
                            Handle::<Object>::new_T_172::<Union_Smi_HeapNumber_7edb>(PropertyDescriptor::get(desc))
                        } else {
                            internal_Cast_T_SourceLocation_520_d4b93::<Null, Object>(
                                FactoryBase::<Factory>::internal_null_value_df4cf(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                                SourceLocation::CurrentIfDebug(),
                            )
                        });
                    let setter =
                        DirectHandle::<Object>::internal_new_T_674_f08ef(if PropertyDescriptor::has_set(desc) {
                            Handle::<Object>::new_T_172::<Union_Smi_HeapNumber_7edb>(PropertyDescriptor::set(desc))
                        } else {
                            internal_Cast_T_SourceLocation_520_d4b93::<Null, Object>(
                                FactoryBase::<Factory>::internal_null_value_df4cf(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                                SourceLocation::CurrentIfDebug(),
                            )
                        });
                    let result = JSObject::DefineOwnAccessorIgnoreAttributes(
                        it,
                        getter,
                        setter,
                        PropertyDescriptor::ToAttributes(desc),
                    );
                    if result.is_null() {
                        return v8_Nothing_135_9b137();
                    }
                }
            }
            // 2e. Return true.
            return v8_Just_T_148_b0ff5::<bool>(true);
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
                    && Object::SameValue(
                        PropertyDescriptor::get(current).internal_op_deref_const_fd519().base,
                        PropertyDescriptor::get(desc).internal_op_deref_const_fd519().base,
                    )))
            && (!PropertyDescriptor::has_set(desc)
                || (PropertyDescriptor::has_set(current)
                    && Object::SameValue(
                        PropertyDescriptor::set(current).internal_op_deref_const_fd519().base,
                        PropertyDescriptor::set(desc).internal_op_deref_const_fd519().base,
                    )))
        {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        // 4. If current.[[Configurable]] is false, then
        if !PropertyDescriptor::configurable(current) {
            // 4a. If Desc.[[Configurable]] is present and its value is true, return
            // false.
            if PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc) {
                if GetShouldThrow(isolate, should_throw) == kDontThrow {
                    return v8_Just_T_148_b0ff5::<bool>(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                Isolate::factory(isolate),
                                message_template::kRedefineDisallowed,
                                if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return v8_Nothing_135_9b137();
                }
            }
            // 4b. If Desc.[[Enumerable]] is present and
            // ! SameValue(Desc.[[Enumerable]], current.[[Enumerable]]) is false, return
            // false.
            if PropertyDescriptor::has_enumerable(desc)
                && PropertyDescriptor::enumerable(desc) != PropertyDescriptor::enumerable(current)
            {
                if GetShouldThrow(isolate, should_throw) == kDontThrow {
                    return v8_Just_T_148_b0ff5::<bool>(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                Isolate::factory(isolate),
                                message_template::kRedefineDisallowed,
                                if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return v8_Nothing_135_9b137();
                }
            }
        }
        let current_is_data_descriptor = PropertyDescriptor::IsDataDescriptor(current);
        // 5. If ! IsGenericDescriptor(Desc) is true, no further validation is
        // required.
        if desc_is_generic_descriptor {
            // Nothing to see here.

            // 6. Else if ! SameValue(!IsDataDescriptor(current),
            // !IsDataDescriptor(Desc)) is false, the
        } else if current_is_data_descriptor != desc_is_data_descriptor {
            // 6a. If current.[[Configurable]] is false, return false.
            if !PropertyDescriptor::configurable(current) {
                if GetShouldThrow(isolate, should_throw) == kDontThrow {
                    return v8_Just_T_148_b0ff5::<bool>(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                Isolate::factory(isolate),
                                message_template::kRedefineDisallowed,
                                if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return v8_Nothing_135_9b137();
                }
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
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
                }
                // 7a ii. If Desc.[[Value]] is present and SameValue(Desc.[[Value]],
                // current.[[Value]]) is false, return false.
                if PropertyDescriptor::has_value(desc) {
                    // We'll succeed applying the property, but the value is already the
                    // same and the property is read-only, so skip actually writing the
                    // property. Otherwise we may try to e.g., write to frozen elements.
                    if Object::SameValue(
                        PropertyDescriptor::value(desc).internal_op_deref_const_fd519().base,
                        PropertyDescriptor::value(current).internal_op_deref_const_fd519().base,
                    ) {
                        return v8_Just_T_148_b0ff5::<bool>(true);
                    }
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
                }
            }
        } else {
            // 8. Else,
            // 8a. Assert: ! IsAccessorDescriptor(current) and
            // ! IsAccessorDescriptor(Desc) are both true.
            // 8b. If current.[[Configurable]] is false, then:
            if !PropertyDescriptor::configurable(current) {
                // 8a i. If Desc.[[Set]] is present and SameValue(Desc.[[Set]],
                // current.[[Set]]) is false, return false.
                if PropertyDescriptor::has_set(desc)
                    && !Object::SameValue(
                        PropertyDescriptor::set(desc).internal_op_deref_const_fd519().base,
                        PropertyDescriptor::set(current).internal_op_deref_const_fd519().base,
                    )
                {
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
                }
                // 8a ii. If Desc.[[Get]] is present and SameValue(Desc.[[Get]],
                // current.[[Get]]) is false, return false.
                if PropertyDescriptor::has_get(desc)
                    && !Object::SameValue(
                        PropertyDescriptor::get(desc).internal_op_deref_const_fd519().base,
                        PropertyDescriptor::get(current).internal_op_deref_const_fd519().base,
                    )
                {
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    if !it.is_null() { LookupIterator::GetName(it) } else { property_name },
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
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
                let value = DirectHandle::<Object>::internal_new_T_674_f08ef(if PropertyDescriptor::has_value(desc) {
                    Handle::<Object>::new_T_172::<JSAny>(PropertyDescriptor::value(desc))
                } else if PropertyDescriptor::has_value(current) {
                    Handle::<Object>::new_T_172::<JSAny>(PropertyDescriptor::value(current))
                } else {
                    internal_Cast_T_SourceLocation_520_d4b93::<Undefined, Object>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                });
                return JSObject::DefineOwnPropertyIgnoreAttributes(
                    it,
                    value,
                    attrs,
                    should_throw,
                    JSObject::DONT_FORCE_FIELD,
                    enforce_define_semantics::kSet,
                    store_origin::kNamed,
                    if PropertyDescriptor::has_value(current) {
                        MaybeDirectHandle::<Object>::new_T_263::<JSAny>(PropertyDescriptor::value(current))
                    } else {
                        MaybeDirectHandle::<Object>::new()
                    },
                );
            } else {
                let getter = DirectHandle::<Object>::internal_new_T_674_f08ef(if PropertyDescriptor::has_get(desc) {
                    Handle::<Object>::new_T_172::<Union_Smi_HeapNumber_7edb>(PropertyDescriptor::get(desc))
                } else if PropertyDescriptor::has_get(current) {
                    Handle::<Object>::new_T_172::<Union_Smi_HeapNumber_7edb>(PropertyDescriptor::get(current))
                } else {
                    internal_Cast_T_SourceLocation_520_d4b93::<Null, Object>(
                        FactoryBase::<Factory>::internal_null_value_df4cf(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                });
                let setter = DirectHandle::<Object>::internal_new_T_674_f08ef(if PropertyDescriptor::has_set(desc) {
                    Handle::<Object>::new_T_172::<Union_Smi_HeapNumber_7edb>(PropertyDescriptor::set(desc))
                } else if PropertyDescriptor::has_set(current) {
                    Handle::<Object>::new_T_172::<Union_Smi_HeapNumber_7edb>(PropertyDescriptor::set(current))
                } else {
                    internal_Cast_T_SourceLocation_520_d4b93::<Null, Object>(
                        FactoryBase::<Factory>::internal_null_value_df4cf(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                });
                let result = JSObject::DefineOwnAccessorIgnoreAttributes(it, getter, setter, attrs);
                if result.is_null() {
                    return v8_Nothing_135_9b137();
                }
            }
        }
        // 10. Return true.
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// ES6 7.3.4 (when passed kDontThrow)
    pub unsafe fn CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        Self::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
            isolate,
            object,
            {
                rt::local!(v_1, PropertyKey);
                PropertyKey::ctor_DirectHandle(v_1, isolate, key);
                *v_1
            },
            value,
            should_throw,
        )
    }

    pub unsafe fn CreateDataProperty(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        mut key: PropertyKey,
        value: DirectHandle<Object>,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        if !IsJSReceiver(object.internal_op_deref_const_8c205().base) {
            return Object::CannotCreateProperty(
                isolate,
                object,
                DirectHandle::<Object>::new_T_669::<Name>(PropertyKey::GetName(&raw mut key, isolate)),
                should_throw,
            );
        }
        Self::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSAny, Self>(object, SourceLocation::CurrentIfDebug()),
            key,
            value,
            should_throw,
        )
    }

    pub unsafe fn CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mut key: PropertyKey,
        value: DirectHandle<Object>,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        if IsJSObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            // Shortcut.
            return JSObject::CreateDataProperty(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSObject>(object, SourceLocation::CurrentIfDebug()),
                key,
                value,
                should_throw,
            );
        }
        let mut new_desc = PropertyDescriptor::new();
        PropertyDescriptor::set_value(
            &raw mut new_desc,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(value, SourceLocation::CurrentIfDebug()),
        );
        PropertyDescriptor::set_writable(&raw mut new_desc, true);
        PropertyDescriptor::set_enumerable(&raw mut new_desc, true);
        PropertyDescriptor::set_configurable(&raw mut new_desc, true);
        Self::DefineOwnProperty(
            isolate,
            object,
            DirectHandle::<Object>::new_T_669::<Name>(PropertyKey::GetName(&raw mut key, isolate)),
            &raw mut new_desc,
            should_throw,
        )
    }

    /// Add private fields to the receiver, ignoring extensibility and the
    /// traps. The caller should check that the private field does not already
    /// exist on the receiver before calling this method.
    pub unsafe fn AddPrivateField(
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::WASM_OBJECT => {
                        if kThrowOnError == kDontThrow {
                            return v8_Just_T_148_b0ff5::<bool>(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError(
                                        Isolate::factory(isolate),
                                        message_template::kWasmObjectsAreOpaque,
                                    )
                                    .internal_op_deref_const_a21ff()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return v8_Nothing_135_9b137();
                        }
                    }
                    LookupIterator::JSPROXY
                    | LookupIterator::MODULE_NAMESPACE
                    | LookupIterator::DATA
                    | LookupIterator::INTERCEPTOR
                    | LookupIterator::ACCESSOR
                    | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
                    | LookupIterator::STRING_LOOKUP_START_OBJECT => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if !LookupIterator::HasAccess(it) {
                            if Isolate::ReportFailedAccessCheck(
                                LookupIterator::isolate(it),
                                LookupIterator::GetHolder::<JSObject>(it),
                            )
                            .IsEmpty()
                            {
                                return v8_Nothing_135_9b137();
                            }
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        break 'next;
                    }
                    LookupIterator::TRANSITION | LookupIterator::NOT_FOUND => {
                        return Object::TransitionAndWriteDataProperty(
                            it,
                            value,
                            NONE,
                            should_throw,
                            store_origin::kMaybeKeyed,
                        );
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    pub unsafe fn GetOwnPropertyDescriptor_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
    ) -> Maybe<bool> {
        rt::local!(lookup_key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, isolate, key);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *lookup_key,
            LookupIterator::OWN,
        );
        Self::GetOwnPropertyDescriptor(it, desc)
    }
}

pub unsafe fn GetPropertyDescriptorWithInterceptor(
    it: *mut LookupIterator,
    desc: *mut PropertyDescriptor,
) -> Maybe<bool> {
    let mut interceptor = DirectHandle::<InterceptorInfo>::new();
    while LookupIterator::state(it) == LookupIterator::ACCESS_CHECK {
        if LookupIterator::HasAccess(it) {
            LookupIterator::Next(it);
        } else {
            interceptor = LookupIterator::GetInterceptorForFailedAccessCheck(it);
            if interceptor.is_null() {
                LookupIterator::Restart(it);
                return v8_Just_T_148_b0ff5::<bool>(false);
            }
            rt::check!(!interceptor.is_null(), V8_Fatal, c"!interceptor.is_null()");
            break;
        }
    }
    if LookupIterator::state(it) == LookupIterator::INTERCEPTOR {
        interceptor = LookupIterator::GetInterceptor(it);
    }
    if interceptor.is_null() {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    let isolate = LookupIterator::isolate(it);
    if !InterceptorInfo::has_descriptor(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    let holder = LookupIterator::GetHolder::<JSObject>(it);
    rt::local!(args, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(args, isolate, LookupIterator::GetHolderForApi(it));
    let _args = rt::guard(args);
    let result: Handle<JSAny> = if LookupIterator::IsElement_Tagged_JSReceiver(
        it,
        internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
            holder.internal_op_deref_const_6bcd5(),
        ),
    ) {
        PropertyCallbackArguments::CallIndexedDescriptor(args, isolate, interceptor, LookupIterator::array_index(it))
    } else {
        PropertyCallbackArguments::CallNamedDescriptor(args, isolate, interceptor, LookupIterator::name(it))
    };
    // An exception was thrown in the interceptor. Propagate.
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return v8_Nothing_135_9b137();
    }
    if !result.base.is_null() {
        // Request was successfully intercepted, try to set the property
        // descriptor.
        let is_descriptor = PropertyDescriptor::ToPropertyDescriptor(isolate, result, desc);
        return if is_descriptor { v8_Just_T_148_b0ff5::<bool>(true) } else { v8_Nothing_135_9b137() };
    }
    LookupIterator::Next(it);
    v8_Just_T_148_b0ff5::<bool>(false)
}

impl JSReceiver {
    /// ES6 9.1.5.1
    /// Returns true on success, false if the property didn't exist, nothing if
    /// an exception was thrown.
    /// static
    pub unsafe fn GetOwnPropertyDescriptor(it: *mut LookupIterator, desc: *mut PropertyDescriptor) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        // "Virtual" dispatch.
        if LookupIterator::IsFound(it)
            && IsJSProxy_Tagged_HeapObject(LookupIterator::GetHolder::<Self>(it).internal_op_deref_const_6bcd5().base)
        {
            return JSProxy::GetOwnPropertyDescriptor(
                isolate,
                LookupIterator::GetHolder::<JSProxy>(it),
                LookupIterator::GetName(it),
                desc,
            );
        }
        let intercepted = GetPropertyDescriptorWithInterceptor(it, desc);
        if intercepted.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const intercepted) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        // Request was not intercepted, continue as normal.
        // 1. (Assert)
        // 2. If O does not have an own property with key P, return undefined.
        let maybe = Self::GetPropertyAttributes(it);
        if maybe.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        let attrs = Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe);
        if attrs == ABSENT {
            return v8_Just_T_148_b0ff5::<bool>(false);
        }
        // 3. Let D be a newly created Property Descriptor with no fields.
        // 4. Let X be O's own property whose key is P.
        let mut accessors = DirectHandle::<Object>::new();
        if LookupIterator::state(it) == LookupIterator::ACCESSOR {
            accessors = LookupIterator::GetAccessors(it);
        }
        // 5. If X is a data property, then
        if accessors.is_null() || !IsAccessorPair(accessors.internal_op_deref_const_1a7e3()) {
            // 5a. Set D.[[Value]] to the value of X's [[Value]] attribute.
            let maybe_value: MaybeHandle<JSAny> = if accessors.is_null() {
                internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
                    Object::GetProperty(it, false),
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                Object::GetPropertyWithAccessor_DirectHandle_AccessorInfo(
                    it,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorInfo>(
                        accessors,
                        SourceLocation::CurrentIfDebug(),
                    ),
                )
            };
            let mut value = DirectHandle::<JSAny>::new();
            if !maybe_value.internal_ToHandle_T_const_35_257d1(&raw mut value) {
                return v8_Nothing_135_9b137();
            }
            PropertyDescriptor::set_value(desc, value);
            // 5b. Set D.[[Writable]] to the value of X's [[Writable]] attribute
            PropertyDescriptor::set_writable(desc, (attrs & READ_ONLY) == 0);
        } else {
            // 6. Else X is an accessor property, so
            let accessor_pair = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
                accessors,
                SourceLocation::CurrentIfDebug(),
            );
            let holder_realm = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
                *optional_Tagged_NativeContext::__Cr_value_35947(&mut Self::GetCreationContext(
                    LookupIterator::GetHolder::<Self>(it).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                isolate,
            );
            // 6a. Set D.[[Get]] to the value of X's [[Get]] attribute.
            PropertyDescriptor::set_get(
                desc,
                DirectHandle::<Union_Smi_HeapNumber_7edb>::internal_new_T_674_84c5b::<JSAny>(
                    AccessorPair::GetComponent(isolate, holder_realm, accessor_pair, ACCESSOR_GETTER),
                ),
            );
            // 6b. Set D.[[Set]] to the value of X's [[Set]] attribute.
            PropertyDescriptor::set_set(
                desc,
                DirectHandle::<Union_Smi_HeapNumber_7edb>::internal_new_T_674_84c5b::<JSAny>(
                    AccessorPair::GetComponent(isolate, holder_realm, accessor_pair, ACCESSOR_SETTER),
                ),
            );
        }
        // 7. Set D.[[Enumerable]] to the value of X's [[Enumerable]] attribute.
        PropertyDescriptor::set_enumerable(desc, (attrs & DONT_ENUM) == 0);
        // 8. Set D.[[Configurable]] to the value of X's [[Configurable]] attribute.
        PropertyDescriptor::set_configurable(desc, (attrs & DONT_DELETE) == 0);
        // 9. Return D.
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// ES6 7.3.14 (when passed kDontThrow)
    /// 'level' must be SEALED or FROZEN.
    pub unsafe fn SetIntegrityLevel(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        level_: PropertyAttributes,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if IsJSObject_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
            let object =
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSObject>(receiver, SourceLocation::CurrentIfDebug());
            if !JSObject::HasSloppyArgumentsElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                && !IsJSModuleNamespace_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
            {
                // Fast path.
                // Prevent memory leaks by not adding unnecessary transitions.
                let test = JSObject::TestIntegrityLevel(isolate, object, level_);
                if test.v8_IsEmpty_const_ccf13() {
                    return v8_Nothing_135_9b137();
                }
                if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const test) {
                    return test;
                }
                if level_ == SEALED {
                    return JSObject::PreventExtensionsWithTransition::<4>(isolate, object, should_throw);
                } else {
                    return JSObject::PreventExtensionsWithTransition::<5>(isolate, object, should_throw);
                }
            }
        }
        if Self::PreventExtensions(isolate, receiver, should_throw).v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        let mut keys = DirectHandle::<FixedArray>::new();
        if !Self::OwnPropertyKeys(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut keys) {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        let mut no_conf = PropertyDescriptor::new();
        PropertyDescriptor::set_configurable(&raw mut no_conf, false);
        let mut no_conf_no_write = PropertyDescriptor::new();
        PropertyDescriptor::set_configurable(&raw mut no_conf_no_write, false);
        PropertyDescriptor::set_writable(&raw mut no_conf_no_write, false);
        let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        if level_ == SEALED {
            for i in 0..keys_len {
                let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    isolate,
                );
                if Self::DefineOwnProperty(
                    isolate,
                    receiver,
                    key,
                    &raw mut no_conf,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                )
                .v8_IsEmpty_const_ccf13()
                {
                    return v8_Nothing_135_9b137();
                }
            }
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        for i in 0..keys_len {
            let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                isolate,
            );
            let mut current_desc = PropertyDescriptor::new();
            let owned = Self::GetOwnPropertyDescriptor_Isolate_ptr(isolate, receiver, key, &raw mut current_desc);
            if owned.v8_IsEmpty_const_ccf13() {
                return v8_Nothing_135_9b137();
            }
            if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const owned) {
                let mut desc = *if PropertyDescriptor::IsAccessorDescriptor(&raw mut current_desc) {
                    &raw mut no_conf
                } else {
                    &raw mut no_conf_no_write
                };
                if Self::DefineOwnProperty(
                    isolate,
                    receiver,
                    key,
                    &raw mut desc,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                )
                .v8_IsEmpty_const_ccf13()
                {
                    return v8_Nothing_135_9b137();
                }
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }
}

pub unsafe fn GenericTestIntegrityLevel(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    level_: PropertyAttributes,
) -> Maybe<bool> {
    let extensible = JSReceiver::IsExtensible(isolate, receiver);
    if extensible.v8_IsEmpty_const_ccf13() {
        return v8_Nothing_135_9b137();
    }
    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const extensible) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    let mut keys = DirectHandle::<FixedArray>::new();
    if !JSReceiver::OwnPropertyKeys(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut keys) {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    for i in 0..keys_len {
        let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        let mut current_desc = PropertyDescriptor::new();
        let owned = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(isolate, receiver, key, &raw mut current_desc);
        if owned.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const owned) {
            if PropertyDescriptor::configurable(&raw const current_desc) {
                return v8_Just_T_148_b0ff5::<bool>(false);
            }
            if level_ == FROZEN
                && PropertyDescriptor::IsDataDescriptor(&raw mut current_desc)
                && PropertyDescriptor::writable(&raw const current_desc)
            {
                return v8_Just_T_148_b0ff5::<bool>(false);
            }
        }
    }
    v8_Just_T_148_b0ff5::<bool>(true)
}

impl JSReceiver {
    /// ES6 7.3.15
    /// 'level' must be SEALED or FROZEN.
    pub unsafe fn TestIntegrityLevel(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        level_: PropertyAttributes,
    ) -> Maybe<bool> {
        if !IsCustomElementsReceiverMap(HeapObject::map(
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
        )) {
            return JSObject::TestIntegrityLevel(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSObject>(receiver, SourceLocation::CurrentIfDebug()),
                level_,
            );
        }
        GenericTestIntegrityLevel(isolate, receiver, level_)
    }

    /// ES6 [[PreventExtensions]] (when passed kDontThrow)
    pub unsafe fn PreventExtensions(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if IsJSProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return JSProxy::PreventExtensions(
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSProxy>(object, SourceLocation::CurrentIfDebug()),
                should_throw,
            );
        }
        if IsWasmObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            if kThrowOnError == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kWasmObjectsAreOpaque)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        JSObject::PreventExtensions(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Self, JSObject>(object, SourceLocation::CurrentIfDebug()),
            should_throw,
        )
    }

    pub unsafe fn IsExtensible(isolate: *mut Isolate, object: DirectHandle<Self>) -> Maybe<bool> {
        if IsJSProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return JSProxy::IsExtensible(internal_Cast_T_SourceLocation_520_cef79::<Self, JSProxy>(
                object,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        if IsWasmObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return v8_Just_T_148_b0ff5::<bool>(false);
        }
        v8_Just_T_148_b0ff5::<bool>(JSObject::IsExtensible(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Self, JSObject>(object, SourceLocation::CurrentIfDebug()),
        ))
    }

    /// ES6 section 7.1.1 ToPrimitive
    pub unsafe fn ToPrimitive_DirectHandle(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeDirectHandle<Object> {
        let mut exotic_to_prim = DirectHandle::<Object>::new();
        if !Object::GetMethod(
            isolate,
            receiver,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_primitive_symbol_d6d95(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_289_0bbc7(&raw mut exotic_to_prim)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !IsUndefined(exotic_to_prim.internal_op_deref_const_1a7e3()) {
            let hint_string = DirectHandle::<Object>::new_T_669::<String_>(Factory::ToPrimitiveHintString(
                Isolate::factory(isolate),
                hint,
            ));
            let mut result = DirectHandle::<Object>::new();
            if !Execution::Call(
                isolate,
                exotic_to_prim,
                DirectHandle::<Object>::new_T_669::<Self>(receiver),
                base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw const hint_string, 1),
            )
            .internal_To_T_const_85_50569(&raw mut result)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if IsPrimitive(result.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(result);
            }
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kCannotConvertToPrimitive)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        Self::OrdinaryToPrimitive_DirectHandle(
            isolate,
            receiver,
            if hint == to_primitive_hint::kString {
                ordinary_to_primitive_hint::kString
            } else {
                ordinary_to_primitive_hint::kNumber
            },
        )
    }

    pub unsafe fn ToPrimitive_Handle(
        isolate: *mut Isolate,
        receiver: Handle<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeHandle<Object> {
        let mut exotic_to_prim = DirectHandle::<Object>::new();
        if !Object::GetMethod(
            isolate,
            DirectHandle::<Self>::internal_new_T_674_f08ef(receiver),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_primitive_symbol_d6d95(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_289_0bbc7(&raw mut exotic_to_prim)
        {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !IsUndefined(exotic_to_prim.internal_op_deref_const_1a7e3()) {
            let hint_string = DirectHandle::<Object>::new_T_669::<String_>(Factory::ToPrimitiveHintString(
                Isolate::factory(isolate),
                hint,
            ));
            let mut result = Handle::<Object>::new();
            if !Execution::Call(
                isolate,
                exotic_to_prim,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Self>(receiver),
                base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw const hint_string, 1),
            )
            .internal_To_T_const_80_722a3(&raw mut result)
            {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if IsPrimitive(result.internal_op_deref_const_2e33d()) {
                return MaybeHandle::<Object>::new_T_39::<Object>(result);
            }
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kCannotConvertToPrimitive)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        Self::OrdinaryToPrimitive_Handle(
            isolate,
            DirectHandle::<Self>::internal_new_T_674_f08ef(receiver),
            if hint == to_primitive_hint::kString {
                ordinary_to_primitive_hint::kString
            } else {
                ordinary_to_primitive_hint::kNumber
            },
        )
    }

    /// ES6 section 7.1.1.1 OrdinaryToPrimitive
    pub unsafe fn OrdinaryToPrimitive_DirectHandle(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        hint: OrdinaryToPrimitiveHint,
    ) -> MaybeDirectHandle<Object> {
        let mut method_names = rt::room!([DirectHandle<String_>; 2]);
        rt::construct_array(
            &raw mut method_names as *mut DirectHandle<String_>,
            rt::len(&raw const method_names),
            |e_1| *e_1 = DirectHandle::<String_>::new(),
        );
        match hint {
            ordinary_to_primitive_hint::kNumber => {
                method_names[0] = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_valueOf_string_2e04c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                method_names[1] = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_toString_string_ccdce(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            ordinary_to_primitive_hint::kString => {
                method_names[0] = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_toString_string_ccdce(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                method_names[1] = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_valueOf_string_2e04c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        for name in rt::values_in(&raw const method_names) {
            let mut method = DirectHandle::<Object>::new();
            if !Self::GetProperty_DirectHandle_Name(isolate, receiver, DirectHandle::<Name>::new_T_669::<String_>(name))
                .internal_To_T_const_85_50569(&raw mut method)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if IsCallable(method.internal_op_deref_const_1a7e3()) {
                let mut result = DirectHandle::<Object>::new();
                if !Execution::Call(
                    isolate,
                    method,
                    DirectHandle::<Object>::new_T_669::<Self>(receiver),
                    base_Vector_d161b::<DirectHandle<Object>>::new(),
                )
                .internal_To_T_const_85_50569(&raw mut result)
                {
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                if IsPrimitive(result.internal_op_deref_const_1a7e3()) {
                    return MaybeDirectHandle::<Object>::new_T_259::<Object>(result);
                }
            }
        }
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kCannotConvertToPrimitive)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn OrdinaryToPrimitive_Handle(
        isolate: *mut Isolate,
        receiver: DirectHandle<Self>,
        hint: OrdinaryToPrimitiveHint,
    ) -> MaybeHandle<Object> {
        let mut method_names = rt::room!([DirectHandle<String_>; 2]);
        rt::construct_array(
            &raw mut method_names as *mut DirectHandle<String_>,
            rt::len(&raw const method_names),
            |e_1| *e_1 = DirectHandle::<String_>::new(),
        );
        match hint {
            ordinary_to_primitive_hint::kNumber => {
                method_names[0] = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_valueOf_string_2e04c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                method_names[1] = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_toString_string_ccdce(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            ordinary_to_primitive_hint::kString => {
                method_names[0] = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_toString_string_ccdce(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                method_names[1] = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_valueOf_string_2e04c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        for name in rt::values_in(&raw const method_names) {
            let mut method = DirectHandle::<Object>::new();
            if !Self::GetProperty_DirectHandle_Name(isolate, receiver, DirectHandle::<Name>::new_T_669::<String_>(name))
                .internal_To_T_const_85_50569(&raw mut method)
            {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if IsCallable(method.internal_op_deref_const_1a7e3()) {
                let mut result = Handle::<Object>::new();
                if !Execution::Call(
                    isolate,
                    method,
                    DirectHandle::<Object>::new_T_669::<Self>(receiver),
                    base_Vector_d161b::<DirectHandle<Object>>::new(),
                )
                .internal_To_T_const_80_722a3(&raw mut result)
                {
                    return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                if IsPrimitive(result.internal_op_deref_const_2e33d()) {
                    return MaybeHandle::<Object>::new_T_39::<Object>(result);
                }
            }
        }
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kCannotConvertToPrimitive)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe)
    }
}

pub unsafe fn FastGetOwnValuesOrEntries(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    get_entries: bool,
    result: *mut Handle<FixedArray>,
) -> Maybe<bool> {
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSReceiver>(
                receiver.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const HeapObject,
        ),
        isolate,
    );
    if !IsJSObjectMap(map.internal_op_deref_const_6bcd5()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    if !Map::OnlyHasSimpleProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    let object = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            receiver.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
        Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let number_of_own_descriptors =
        Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
    let this_1 = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let number_of_own_elements: usize = ((**(this_1 as *const *const ElementsAccessor_vtable)).GetCapacity)(
        this_1,
        rt::same_bytes(object.internal_op_deref_const_6bcd5()),
        rt::same_bytes(JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
    );
    if number_of_own_elements.wrapping_add(number_of_own_descriptors as usize) > FixedArray::kMaxLength as usize {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArrayLength)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return v8_Nothing_135_9b137();
    }
    // The static cast is safe after the range check right above.
    let values_or_entries = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        number_of_own_descriptors.wrapping_add(number_of_own_elements as u32),
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    let mut count: u32 = 0;
    if JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        .base
        .base
        .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
    {
        let this_2 = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if ((**(this_2 as *const *const ElementsAccessor_vtable)).CollectValuesOrEntries)(
            this_2,
            isolate,
            rt::same_bytes(object),
            rt::same_bytes(DirectHandle::<FixedArray>::internal_new_T_674_f08ef(values_or_entries)),
            number_of_own_elements as u32,
            get_entries,
            &raw mut count,
            ENUMERABLE_STRINGS,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return v8_Nothing_135_9b137();
        }
    }
    // We may have already lost stability, if CollectValuesOrEntries had
    // side-effects.
    let mut stable = map.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).base.base,
    );
    if stable {
        DirectHandle::<DescriptorArray>::SetValue(
            &raw mut descriptors,
            Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
    }
    let mut range_1 = InternalIndex_Range::new(number_of_own_descriptors as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let index = InternalIndex::op_deref(&raw mut begin_1);
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            let next_key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                DescriptorArray::GetKey(descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
                isolate,
            );
            if !IsString_Tagged_HeapObject(next_key.internal_op_deref_const_6bcd5().base) {
                break 'next;
            }
            let mut prop_value = DirectHandle::<Object>::new();
            // Directly decode from the descriptor array if |from| did not change shape.
            if stable {
                let details = DescriptorArray::GetDetails(
                    descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    index,
                );
                if !details.IsEnumerable() {
                    break 'next;
                }
                if details.kind() == property_kind::kData {
                    if details.location() == property_location::kDescriptor {
                        prop_value = direct_handle_Object(
                            DescriptorArray::GetStrongValue(
                                descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                index,
                            ),
                            isolate,
                        );
                    } else {
                        let representation = details.representation();
                        let field_index = FieldIndex::ForDetails(map.internal_op_deref_const_6bcd5(), details);
                        prop_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(
                            JSObject::FastPropertyAt(isolate, object, representation, field_index),
                        );
                    }
                } else {
                    rt::local!(it, LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                        it,
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                        next_key,
                        LookupIterator::OWN_SKIP_INTERCEPTOR,
                    );
                    if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut prop_value) {
                        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                    }
                    stable = HeapObject::map(
                        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                    )
                    .base
                    .base
                    .op_eq::<1>(map.internal_op_deref_const_6bcd5().base.base);
                    DirectHandle::<DescriptorArray>::SetValue(
                        &raw mut descriptors,
                        Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    );
                }
            } else {
                // If the map did change, do a slower lookup. We are still guaranteed that
                // the object has a simple shape, and that the key is a name.
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                    it,
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                    next_key,
                    LookupIterator::OWN_SKIP_INTERCEPTOR,
                );
                if !LookupIterator::IsFound(it) {
                    break 'next;
                }
                if !LookupIterator::IsEnumerable(it) {
                    break 'next;
                }
                if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut prop_value) {
                    return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                }
            }
            if get_entries {
                prop_value = MakeEntryPair_DirectHandle_Object(
                    isolate,
                    DirectHandle::<Object>::new_T_669::<Name>(next_key),
                    prop_value,
                );
            }
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                values_or_entries.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                count,
                prop_value.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
            count = count.wrapping_add(1);
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    *result = FixedArray::RightTrimOrEmpty_Handle(isolate, values_or_entries, count);
    v8_Just_T_148_b0ff5::<bool>(true)
}

pub unsafe fn GetOwnValuesOrEntries(
    isolate: *mut Isolate,
    object: DirectHandle<JSReceiver>,
    filter: PropertyFilter,
    try_fast_path: bool,
    get_entries: bool,
) -> MaybeDirectHandle<FixedArray> {
    let mut values_or_entries = Handle::<FixedArray>::new();
    if try_fast_path && filter == ENUMERABLE_STRINGS {
        let fast_values_or_entries =
            FastGetOwnValuesOrEntries(isolate, object, get_entries, &raw mut values_or_entries);
        if fast_values_or_entries.v8_IsNothing_const_179c1() {
            return MaybeDirectHandle::<FixedArray>::new();
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const fast_values_or_entries) {
            return MaybeDirectHandle::<FixedArray>::new_T_263::<FixedArray>(values_or_entries);
        }
    }
    let key_filter = filter & !ONLY_ENUMERABLE;
    let mut keys = DirectHandle::<FixedArray>::new();
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        object,
        key_collection_mode::kOwnOnly,
        key_filter,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .internal_To_T_const_85_50569(&raw mut keys)
    {
        return MaybeDirectHandle::<FixedArray>::new_NullMaybeType(kNullMaybe);
    }
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    values_or_entries = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        keys_len,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    let mut length: u32 = 0;
    for i in 0..keys_len {
        let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if (filter & ONLY_ENUMERABLE) as i32 != 0 {
            let mut descriptor = PropertyDescriptor::new();
            let did_get_descriptor = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
                isolate,
                object,
                DirectHandle::<Object>::new_T_669::<Name>(key),
                &raw mut descriptor,
            );
            if did_get_descriptor.v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<FixedArray>::new();
            }
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const did_get_descriptor)
                || !PropertyDescriptor::enumerable(&raw const descriptor)
            {
                continue;
            }
        }
        let mut value = DirectHandle::<Object>::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
            key,
        )
        .internal_To_T_const_85_50569(&raw mut value)
        {
            return MaybeDirectHandle::<FixedArray>::new_NullMaybeType(kNullMaybe);
        }
        if get_entries {
            let entry_storage = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    2,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                entry_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                entry_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                1,
                value.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
            value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArrayWithElements_u32(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(entry_storage),
                PACKED_ELEMENTS,
                2,
                allocation_type::kYoung,
            ));
        }
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            values_or_entries.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            length,
            value.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        length = length.wrapping_add(1);
    }
    MaybeDirectHandle::<FixedArray>::new_T_263::<FixedArray>(FixedArray::RightTrimOrEmpty_Handle(
        isolate,
        values_or_entries,
        length,
    ))
}

impl JSReceiver {
    pub unsafe fn GetOwnValues(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        filter: PropertyFilter,
        try_fast_path: bool,
    ) -> MaybeDirectHandle<FixedArray> {
        GetOwnValuesOrEntries(isolate, object, filter, try_fast_path, false)
    }

    pub unsafe fn GetOwnEntries(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        filter: PropertyFilter,
        try_fast_path: bool,
    ) -> MaybeDirectHandle<FixedArray> {
        GetOwnValuesOrEntries(isolate, object, filter, try_fast_path, true)
    }

    pub unsafe fn SetPrototype(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        value: DirectHandle<Object>,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if IsWasmObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            if should_throw == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kWasmObjectsAreOpaque)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        if IsJSProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            if !IsJSReceiver(value.internal_op_deref_const_1a7e3()) && !IsNull(value.internal_op_deref_const_1a7e3()) {
                if should_throw == kDontThrow {
                    return v8_Just_T_148_b0ff5::<bool>(false);
                } else {
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                                Isolate::factory(isolate),
                                message_template::kProtoObjectOrNull,
                                value,
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return v8_Nothing_135_9b137();
                }
            }
            return JSProxy::SetPrototype(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Self, JSProxy>(object, SourceLocation::CurrentIfDebug()),
                internal_Cast_T_SourceLocation_520_cef79::<Object, internal_Union_e13b5<Self, Null>>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                ),
                from_javascript,
                should_throw,
            );
        }
        JSObject::SetPrototype(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Self, JSObject>(object, SourceLocation::CurrentIfDebug()),
            value,
            from_javascript,
            should_throw,
        )
    }

    pub unsafe fn HasProxyInPrototype(this: *mut Self, isolate: *mut Isolate) -> bool {
        {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor(
                iter,
                isolate,
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                kStartAtReceiver,
                PrototypeIterator::END_AT_NULL,
            );
            while !PrototypeIterator::IsAtEnd(iter) {
                if IsJSProxy_Tagged_HeapObject(PrototypeIterator::GetCurrent_JSPrototype(iter).base) {
                    return true;
                }
                PrototypeIterator::AdvanceIgnoringProxies(iter);
            }
        }
        false
    }

    /// TC39 "Dynamic Code Brand Checks"
    pub unsafe fn IsCodeLike(this: *const Self, isolate: *mut Isolate) -> bool {
        let maybe_constructor = Map::GetConstructor(HeapObject::map(this as *const HeapObject).op_arrow());
        if !IsJSFunction(maybe_constructor) {
            return false;
        }
        if !SharedFunctionInfo::IsApiFunction(
            JSFunction::shared(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                    maybe_constructor,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .op_arrow(),
        ) {
            return false;
        }
        let instance_template = Tagged_Object::new_TaggedImpl_1_usize(
            FunctionTemplateInfo::GetInstanceTemplate(
                SharedFunctionInfo::api_func_data(
                    JSFunction::shared(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                            maybe_constructor,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                )
                .op_arrow(),
            )
            .base
            .base,
        );
        if IsUndefined(instance_template) {
            return false;
        }
        ObjectTemplateInfo::code_like(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<ObjectTemplateInfo>(
                instance_template,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }
}

impl JSObject {
    pub unsafe fn New(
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
        if !JSFunction::GetDerivedMap(isolate, constructor, new_target)
            .internal_To_T_const_85_50569(&raw mut initial_map)
        {
            return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let result = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            initial_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(site),
            new_js_object_type,
        );
        MaybeHandle::<Self>::new_T_39::<Self>(result)
    }

    pub unsafe fn NewWithMap(
        isolate: *mut Isolate,
        initial_map: DirectHandle<Map>,
        site: DirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> MaybeDirectHandle<Self> {
        let result = DirectHandle::<Self>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            initial_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(site),
            new_js_object_type,
        ));
        MaybeDirectHandle::<Self>::new_T_259::<Self>(result)
    }

    /// 9.1.12 ObjectCreate ( proto [ , internalSlotsList ] )
    /// Notice: This is NOT 19.1.2.2 Object.create ( O, Properties )
    pub unsafe fn ObjectCreate(isolate: *mut Isolate, prototype: DirectHandle_JSPrototype) -> MaybeDirectHandle<Self> {
        // Generate the map with the specified {prototype} based on the Object
        // function's initial map from the current native context.
        let map = Map::GetObjectCreateMap(isolate, prototype);
        // Actually allocate the object.
        MaybeDirectHandle::<Self>::new_T_263::<Self>(Factory::NewFastOrSlowJSObjectFromMap(
            Isolate::factory(isolate),
            map,
        ))
    }
}

impl JSArray {
    #[inline(never)]
    pub unsafe fn HasReadOnlyLengthSlowPath(array: DirectHandle<Self>) -> bool {
        // Look at the object.
        let isolate = Isolate::Current();
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(array),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<JSAny>::new_T_669::<Self>(array),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(LookupIterator::ACCESSOR, LookupIterator::state(it));
        rt::check!(_cmp, V8_Fatal, c"LookupIterator::ACCESSOR == it.state()");
        LookupIterator::IsReadOnly(it)
    }
}

impl JSObject {
    #[inline(never)]
    pub unsafe fn MakeElementsWritable(isolate: *mut Isolate, object: DirectHandle<Self>) {
        let raw_elems = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
            Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let elems = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(raw_elems, isolate);
        let writable_elems = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Factory::CopyFixedArrayWithMap(
            Isolate::factory(isolate),
            elems,
            DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_fixed_array_map_3c2a8(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            allocation_type::kYoung,
        ));
        Self::set_elements(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<FixedArray>(
                writable_elems.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
}

/// For FATAL in JSObject::GetHeaderSize
pub unsafe fn NonAPIInstanceTypeToString(instance_type: InstanceType) -> *const i8 {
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
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSObject {
    /// Get the header size for a JSObject.  Used to compute the index of
    /// embedder fields as well as the number of embedder fields.
    /// LINT.IfChange(get_header_size)
    pub unsafe fn GetHeaderSize_InstanceType(type_: InstanceType) -> i32 {
        match type_ {
            instance_types::JS_SPECIAL_API_OBJECT_TYPE | instance_types::JS_API_OBJECT_TYPE => {
                JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::kHeaderSize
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
            | instance_types::JS_ERROR_TYPE => Self::kHeaderSize,
            instance_types::JS_GENERATOR_OBJECT_TYPE => size_of::<JSGeneratorObject>() as i32,
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => size_of::<JSAsyncFunctionObject>() as i32,
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => size_of::<JSAsyncGeneratorObject>() as i32,
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => size_of::<JSAsyncFromSyncIterator>() as i32,
            instance_types::JS_GLOBAL_PROXY_TYPE => JSGlobalProxy::kHeaderSize,
            instance_types::JS_GLOBAL_OBJECT_TYPE => JSGlobalObject::kHeaderSize,
            instance_types::JS_BOUND_FUNCTION_TYPE => JSBoundFunction::kHeaderSize,
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => JSFunctionWithoutPrototype::kHeaderSize,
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
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => JSFunctionWithPrototype::kHeaderSize,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => size_of::<JSPrimitiveWrapper>() as i32,
            instance_types::JS_DATE_TYPE => size_of::<JSDate>() as i32,
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => size_of::<JSDisposableStackBase>() as i32,
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => size_of::<JSAsyncDisposableStack>() as i32,
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => size_of::<JSSyncDisposableStack>() as i32,
            instance_types::JS_ARRAY_TYPE => JSArray::kHeaderSize,
            instance_types::JS_ARRAY_BUFFER_TYPE => JSArrayBuffer::kHeaderSize,
            instance_types::JS_ARRAY_ITERATOR_TYPE => size_of::<JSArrayIterator>() as i32,
            instance_types::JS_TYPED_ARRAY_TYPE => JSTypedArray::kHeaderSize,
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => JSTypedArray::kHeaderSize,
            instance_types::JS_DATA_VIEW_TYPE => JSDataViewOrRabGsabDataView::kHeaderSize,
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => JSDataViewOrRabGsabDataView::kHeaderSize,
            instance_types::JS_SET_TYPE => size_of::<JSSet>() as i32,
            instance_types::JS_MAP_TYPE => size_of::<JSMap>() as i32,
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => {
                JSCollectionIterator::kHeaderSize
            }
            instance_types::JS_MAP_KEY_ITERATOR_TYPE
            | instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_MAP_VALUE_ITERATOR_TYPE => JSCollectionIterator::kHeaderSize,
            instance_types::JS_WEAK_REF_TYPE => size_of::<JSWeakRef>() as i32,
            instance_types::JS_FINALIZATION_REGISTRY_TYPE => JSFinalizationRegistry::kHeaderSize,
            instance_types::JS_WEAK_MAP_TYPE => size_of::<JSWeakMap>() as i32,
            instance_types::JS_WEAK_SET_TYPE => size_of::<JSWeakSet>() as i32,
            instance_types::JS_PROMISE_TYPE => size_of::<JSPromise>() as i32,
            instance_types::JS_REG_EXP_TYPE => JSRegExp::kHeaderSize,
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
            instance_types::JS_MODULE_NAMESPACE_TYPE => JSModuleNamespace::kHeaderSize,
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => JSModuleNamespace::kHeaderSize,
            instance_types::JS_TEMPORAL_DURATION_TYPE => size_of::<JSTemporalDuration>() as i32,
            instance_types::JS_TEMPORAL_INSTANT_TYPE => size_of::<JSTemporalInstant>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => size_of::<JSTemporalPlainDate>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => size_of::<JSTemporalPlainDateTime>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => size_of::<JSTemporalPlainMonthDay>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => size_of::<JSTemporalPlainTime>() as i32,
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => size_of::<JSTemporalPlainYearMonth>() as i32,
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => size_of::<JSTemporalZonedDateTime>() as i32,
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => size_of::<JSValidIteratorWrapper>() as i32,
            instance_types::JS_WRAPPED_FUNCTION_TYPE => JSWrappedFunction::kHeaderSize,
            instance_types::JS_RAW_JSON_TYPE => Self::kHeaderSize,
            instance_types::JS_V8_BREAK_ITERATOR_TYPE => JSV8BreakIterator::kHeaderSize,
            instance_types::JS_COLLATOR_TYPE => JSCollator::kHeaderSize,
            instance_types::JS_DATE_TIME_FORMAT_TYPE => JSDateTimeFormat::kHeaderSize,
            instance_types::JS_DISPLAY_NAMES_TYPE => JSDisplayNames::kHeaderSize,
            instance_types::JS_DURATION_FORMAT_TYPE => JSDurationFormat::kHeaderSize,
            instance_types::JS_LIST_FORMAT_TYPE => JSListFormat::kHeaderSize,
            instance_types::JS_LOCALE_TYPE => JSLocale::kHeaderSize,
            instance_types::JS_NUMBER_FORMAT_TYPE => JSNumberFormat::kHeaderSize,
            instance_types::JS_PLURAL_RULES_TYPE => JSPluralRules::kHeaderSize,
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => JSRelativeTimeFormat::kHeaderSize,
            instance_types::JS_SEGMENT_ITERATOR_TYPE => JSSegmentIterator::kHeaderSize,
            instance_types::JS_SEGMENTER_TYPE => JSSegmenter::kHeaderSize,
            instance_types::JS_SEGMENTS_TYPE => JSSegments::kHeaderSize,
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => WasmCustomMapWrapper::kHeaderSize,
            instance_types::WASM_GLOBAL_OBJECT_TYPE => WasmGlobalObject::kHeaderSize,
            instance_types::WASM_INSTANCE_OBJECT_TYPE => WasmInstanceObject::kHeaderSize,
            instance_types::WASM_MEMORY_OBJECT_TYPE => WasmMemoryObject::kHeaderSize,
            instance_types::WASM_MODULE_OBJECT_TYPE => WasmModuleObject::kHeaderSize,
            instance_types::WASM_TABLE_OBJECT_TYPE => WasmTableObject::kHeaderSize,
            instance_types::WASM_VALUE_OBJECT_TYPE => Self::kHeaderSize,
            instance_types::WASM_TAG_OBJECT_TYPE => WasmTagObject::kHeaderSize,
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE => Self::kHeaderSize,
            instance_types::WASM_STACK_OBJECT_TYPE => WasmStackObject::kHeaderSize,
            instance_types::WASM_SUSPENDING_OBJECT_TYPE => WasmSuspendingObject::kHeaderSize,
            _ => {
                // Special type check for API Objects because they are in a large variable
                // instance type range.
                if IsJSApiObject_InstanceType(type_) {
                    return JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::kHeaderSize;
                }
                V8_Fatal(c"unexpected instance type: %s\n".as_ptr(), rt::va!(NonAPIInstanceTypeToString(type_)))
            }
        }
    }

    // LINT.ThenChange()

    /// Used from Object::GetProperty().
    pub unsafe fn GetPropertyWithFailedAccessCheck(it: *mut LookupIterator) -> MaybeHandle<JSAny> {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::GetHolder::<Self>(it);
        let interceptor = LookupIterator::GetInterceptorForFailedAccessCheck(it);
        if !interceptor.is_null() {
            let mut result = Handle::<JSAny>::new();
            let mut done = false;
            if !GetPropertyWithInterceptorInternal(it, interceptor, &raw mut done)
                .internal_To_T_const_80_722a3(&raw mut result)
            {
                return MaybeHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
            }
            if done {
                return MaybeHandle::<JSAny>::new_T_39::<JSAny>(result);
            }
        }
        // Cross-Origin [[Get]] of Well-Known Symbols does not throw, and returns
        // undefined.
        let name = LookupIterator::GetName(it);
        if IsSymbol_Tagged_HeapObject(name.internal_op_deref_const_6bcd5().base)
            && Symbol::is_well_known_symbol(
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, Symbol>(
                    name.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        {
            return MaybeHandle::<JSAny>::new_T_39::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    LookupIterator::factory(it) as *mut FactoryBase<Factory>
                ),
            );
        }
        if Isolate::ReportFailedAccessCheck(isolate, checked).IsEmpty() {
            return MaybeHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetPropertyAttributesWithFailedAccessCheck(it: *mut LookupIterator) -> Maybe<u32> {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::GetHolder::<Self>(it);
        let interceptor = LookupIterator::GetInterceptorForFailedAccessCheck(it);
        if !interceptor.is_null() {
            let result = GetPropertyAttributesWithInterceptorInternal(it, interceptor);
            if Isolate::has_exception(isolate) {
                return v8_Nothing_135_f3b17();
            }
            if result.FromMaybe(&ABSENT) != ABSENT {
                return result;
            }
        }
        if Isolate::ReportFailedAccessCheck(isolate, checked).IsEmpty() {
            return v8_Nothing_135_f3b17();
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetPropertyWithFailedAccessCheck(
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        let checked = LookupIterator::GetHolder::<Self>(it);
        let interceptor = LookupIterator::GetInterceptorForFailedAccessCheck(it);
        if !interceptor.is_null() {
            let mut result: InterceptorResult = 0;
            if !Maybe::<i32>::v8_To_T_const_78c1d(
                &SetPropertyWithInterceptorInternal(it, interceptor, should_throw, value),
                &raw mut result,
            ) {
                // An exception was thrown in the interceptor. Propagate.
                return v8_Nothing_135_9b137();
            }
            match result {
                interceptor_result::kFalse => {
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_de769::<Name, JSAny>(
                                    Isolate::factory(isolate),
                                    message_template::kStrictCannotSetProperty,
                                    LookupIterator::GetName(it),
                                    LookupIterator::GetReceiver(it),
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
                }
                interceptor_result::kTrue => return v8_Just_T_148_b0ff5::<bool>(true),
                interceptor_result::kNotIntercepted => {
                    // Fall through to report failed access check.
                }
                _ => {}
            }
        }
        if Isolate::ReportFailedAccessCheck(isolate, checked).IsEmpty() {
            return v8_Nothing_135_9b137();
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Sets the property value in a normalized object given (key, value, details).
    /// Handles the special representation of JS global objects.
    pub unsafe fn SetNormalizedProperty(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        mut details: PropertyDetails,
    ) -> Maybe<bool> {
        let isolate = Isolate::Current();
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        let hash = Name::hash(name.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if IsJSGlobalObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            let global_obj = internal_Cast_T_SourceLocation_520_cef79::<Self, JSGlobalObject>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            let mut dictionary = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSGlobalObject::global_dictionary(
                    global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                ),
                isolate,
            );
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_FindEntry_ReadOnlyRoots_DirectHandle_Name_i32_f81c2(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>, roots, name, hash as i32);
            if entry.is_not_found() {
                let cell_type: PropertyCellType = if IsUndefined(value.internal_op_deref_const_1a7e3()) {
                    property_cell_type::kUndefined
                } else {
                    property_cell_type::kConstant
                };
                details = details.set_cell_type(cell_type);
                let cell =
                    Factory::NewPropertyCell(Isolate::factory(isolate), name, details, value, allocation_type::kOld);
                if !BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::Add_DirectHandle_DirectHandle_GlobalDictionary(isolate, dictionary, name, DirectHandle::<Object>::internal_new_T_674_84c5b::<PropertyCell>(cell), details, std::ptr::null_mut::<InternalIndex>()).internal_To_T_const_289_0bbc7(&raw mut dictionary) {
                    return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                }
                JSGlobalObject::set_global_dictionary(
                    global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    dictionary.internal_op_deref_const_6bcd5(),
                    kReleaseStore,
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                PropertyCell::PrepareForAndSetValue(isolate, dictionary, entry, value, details);
            }
        } else {
            let mut dictionary = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSReceiver::property_dictionary(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                isolate,
            );
            let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                name,
            );
            if entry.is_not_found() {
                if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_DirectHandle(
                    isolate,
                    dictionary,
                    name,
                    value,
                    details,
                    std::ptr::null_mut::<InternalIndex>(),
                )
                .internal_To_T_const_289_0bbc7(&raw mut dictionary)
                {
                    return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                }
                JSReceiver::SetProperties(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
                    internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<NameDictionary>(
                        dictionary.internal_op_deref_const_6bcd5(),
                    ),
                );
            } else {
                let original_details =
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                        DirectHandle<Name>,
                        { NameDictionary::kEntryDetailsIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        entry,
                    );
                let enumeration_index = original_details.dictionary_index();
                details = details.set_index(enumeration_index);
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_14abb::<{ NameDictionary::kEntryValueIndex }, DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, Tagged_Object::new_TaggedImpl_1_usize(name.internal_op_deref_const_6bcd5().base.base), value.internal_op_deref_const_1a7e3(), details);
            }
            // TODO(pthier): Add flags to swiss dictionaries.
            if Name::IsInteresting(name.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) {
                NameDictionary::set_may_have_interesting_properties(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    true,
                );
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn SetNormalizedElement(
        object: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) {
        let isolate = Isolate::Current();
        let mut dictionary = DirectHandle::<NumberDictionary>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
                Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        dictionary = NumberDictionary::Set_DirectHandle(isolate, dictionary, index, value, object, details);
        Self::set_elements(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<NumberDictionary>(
                dictionary.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Dispatched behavior.
    pub unsafe fn JSObjectShortPrint(this: *mut Self, accumulator: *mut StringStream) {
        match Map::instance_type(HeapObject::map(&raw const (*this).base.base).op_arrow()) {
            instance_types::JS_ARRAY_TYPE => {
                let length: f64 = if IsUndefined(
                    JSArray::length(Cast_569::<Self, JSArray>(this, SourceLocation::CurrentIfDebug()).op_arrow()).base,
                ) {
                    0.0
                } else {
                    Object::NumberValue_Tagged_Number(JSArray::length(
                        Cast_569::<Self, JSArray>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                    ))
                };
                StringStream::Add_u32(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSArray[%u]>".as_ptr(),
                        __size_: 13,
                        _of: std::marker::PhantomData,
                    },
                    rt::f64_to_u32(length),
                );
            }
            instance_types::JS_BOUND_FUNCTION_TYPE => {
                let bound_function = Cast_569::<Self, JSBoundFunction>(this, SourceLocation::CurrentIfDebug());
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSBoundFunction".as_ptr(),
                        __size_: 16,
                        _of: std::marker::PhantomData,
                    },
                );
                StringStream::Add_void_ptr(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c" (BoundTargetFunction %p)>".as_ptr(),
                        __size_: 26,
                        _of: std::marker::PhantomData,
                    },
                    JSBoundFunction::bound_target_function(bound_function.op_arrow()).base.base.ptr()
                        as *mut rt::c_void,
                );
            }
            instance_types::JS_WEAK_MAP_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSWeakMap>".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_WEAK_SET_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSWeakSet>".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_REG_EXP_TYPE => {
                let isolate = Isolate::Current();
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSRegExp".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                );
                let regexp = Cast_569::<Self, JSRegExp>(this, SourceLocation::CurrentIfDebug());
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c" ".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                String_::StringShortPrint(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, String_>(
                        JSRegExp::source(regexp.op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    accumulator,
                );
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c">".as_ptr(),
                        __size_: 1,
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
                let function = Cast_569::<Self, JSFunction>(this, SourceLocation::CurrentIfDebug());
                let mut fun_name =
                    SharedFunctionInfo::DebugNameCStr(JSFunction::shared(function.op_arrow()).op_arrow());
                let _fun_name = rt::guard(&raw mut fun_name);
                if *fun_name.__Cr_op_index_usize_const_49957(0) != 0 {
                    StringStream::Add(
                        accumulator,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"<JSFunction ".as_ptr(),
                            __size_: 12,
                            _of: std::marker::PhantomData,
                        },
                    );
                    StringStream::Add(
                        accumulator,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(fun_name.get()),
                    );
                } else {
                    StringStream::Add(
                        accumulator,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"<JSFunction".as_ptr(),
                            __size_: 11,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if (*v8_flags.p()).trace_file_names.to_bool() {
                    let mut script = internal_Tagged_c3d49::<Script, Tagged_HeapObject>::new();
                    if TryCast_Script_HeapObject_Tagged(
                        SharedFunctionInfo::script(JSFunction::shared(function.op_arrow()).op_arrow()),
                        &raw mut script,
                    ) {
                        let source_name = Script::name(script.op_arrow());
                        let mut str_ = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
                        if TryCast_String__Object_Tagged(source_name, &raw mut str_) {
                            if String_::length(str_.op_arrow()) > 0 {
                                StringStream::Add(
                                    accumulator,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c" <".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                );
                                StringStream::Put_Tagged_String_(accumulator, str_);
                                StringStream::Add(
                                    accumulator,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c">".as_ptr(),
                                        __size_: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                );
                            }
                        }
                    }
                }
                StringStream::Add_void_ptr(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c" (sfi = %p)".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    JSFunction::shared(function.op_arrow()).base.base.ptr() as *mut rt::c_void,
                );
                StringStream::Put(accumulator, b'>' as i8);
            }
            instance_types::JS_GENERATOR_OBJECT_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSGenerator>".as_ptr(),
                        __size_: 13,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSAsyncFunctionObject>".as_ptr(),
                        __size_: 23,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JS AsyncGenerator>".as_ptr(),
                        __size_: 19,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_MESSAGE_OBJECT_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSMessageObject>".as_ptr(),
                        __size_: 17,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::JS_EXTERNAL_OBJECT_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<JSExternalObject>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<CppHeapExternalObject>".as_ptr(),
                        __size_: 23,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            instance_types::CPP_GCMANAGED_BASE_TYPE => {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<CppGCManagedBase>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            _ => {
                let map_of_this = HeapObject::map(&raw const (*this).base.base);
                let constructor = Map::GetConstructor(map_of_this.op_arrow());
                let mut printed = false;
                let is_global_proxy = Is_JSGlobalProxy(&raw const (*this).base.base);
                if IsJSFunction(constructor) {
                    let sfi = JSFunction::shared(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                            constructor,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    );
                    let constructor_name = SharedFunctionInfo::Name(sfi.op_arrow());
                    if String_::length(constructor_name.op_arrow()) > 0 {
                        StringStream::Add(
                            accumulator,
                            if is_global_proxy {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"<GlobalObject ".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"<".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        );
                        StringStream::Put_Tagged_String_(accumulator, constructor_name);
                        StringStream::Add_const_i8_ptr_Tagged_Map(
                            accumulator,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c" %smap = %p".as_ptr(),
                                __size_: 11,
                                _of: std::marker::PhantomData,
                            },
                            if Map::is_deprecated(map_of_this.op_arrow()) {
                                c"deprecated-".as_ptr()
                            } else {
                                rt::EMPTY.as_ptr()
                            },
                            map_of_this,
                        );
                        printed = true;
                    }
                } else if IsFunctionTemplateInfo(constructor) {
                    StringStream::Add(
                        accumulator,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"<RemoteObject>".as_ptr(),
                            __size_: 14,
                            _of: std::marker::PhantomData,
                        },
                    );
                    printed = true;
                }
                if !printed {
                    StringStream::Add(
                        accumulator,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"<JS".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                    );
                    if is_global_proxy {
                        StringStream::Add(
                            accumulator,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"GlobalProxy".as_ptr(),
                                __size_: 11,
                                _of: std::marker::PhantomData,
                            },
                        );
                    } else if Is_JSGlobalObject(&raw const (*this).base.base) {
                        StringStream::Add(
                            accumulator,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"GlobalObject".as_ptr(),
                                __size_: 12,
                                _of: std::marker::PhantomData,
                            },
                        );
                    } else {
                        StringStream::Add(
                            accumulator,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"Object".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        );
                    }
                }
                if Is_JSPrimitiveWrapper(&raw const (*this).base.base) {
                    StringStream::Add(
                        accumulator,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c" value = ".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    );
                    ShortPrint_StringStream_ptr(
                        JSPrimitiveWrapper::value(
                            Cast_569::<Self, JSPrimitiveWrapper>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                        .base,
                        accumulator,
                    );
                }
                StringStream::Put(accumulator, b'>' as i8);
            }
        }
    }

    pub unsafe fn PrintElementsTransition(
        file: *mut _IO_FILE,
        object: DirectHandle<Self>,
        from_kind: ElementsKind,
        from_elements: DirectHandle<FixedArrayBase>,
        to_kind: ElementsKind,
        to_elements: DirectHandle<FixedArrayBase>,
    ) {
        if from_kind != to_kind {
            rt::local!(os, OFStream);
            OFStream::ctor(os, file);
            let _os = rt::guard(os);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"elements transition [".as_ptr()),
                            ElementsKindToString(from_kind),
                        ),
                        c" -> ".as_ptr(),
                    ),
                    ElementsKindToString(to_kind),
                ),
                c"] in ".as_ptr(),
            );
            JavaScriptFrame::PrintTop(Isolate::Current(), file, false, true);
            PrintF__IO_FILE_ptr(file, c" for ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(object.internal_op_deref_const_6bcd5().base.base, file);
            PrintF__IO_FILE_ptr(file, c" from ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(from_elements.internal_op_deref_const_6bcd5().base.base, file);
            PrintF__IO_FILE_ptr(file, c" to ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(to_elements.internal_op_deref_const_6bcd5().base.base, file);
            PrintF__IO_FILE_ptr(file, c"\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn PrintInstanceMigration(
        this: *mut Self,
        file: *mut _IO_FILE,
        original_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        new_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        if Map::is_dictionary_map(new_map.op_arrow()) {
            PrintF__IO_FILE_ptr(file, c"[migrating to slow]\n".as_ptr(), rt::va!());
            return;
        }
        PrintF__IO_FILE_ptr(file, c"[migrating]".as_ptr(), rt::va!());
        let o = Map::instance_descriptors(original_map.op_arrow());
        let n = Map::instance_descriptors(new_map.op_arrow());
        let mut range_1 = Map::IterateOwnDescriptors(original_map.op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let o_r = DescriptorArray::GetDetails(o.op_arrow(), i).representation();
            let n_r = DescriptorArray::GetDetails(n.op_arrow(), i).representation();
            let name = DescriptorArray::GetKey(o.op_arrow(), i);
            if IsString_Tagged_HeapObject(name.base) {
                String_::PrintOn__IO_FILE_ptr(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    file,
                );
            } else {
                PrintF__IO_FILE_ptr(file, c"{symbol %p}".as_ptr(), rt::va!(name.base.base.ptr() as *mut rt::c_void));
            }
            if !o_r.Equals(n_r) {
                PrintF__IO_FILE_ptr(file, c":%s->%s ".as_ptr(), rt::va!(o_r.Mnemonic(), n_r.Mnemonic()));
            } else if DescriptorArray::GetDetails(o.op_arrow(), i).location() == property_location::kDescriptor
                && DescriptorArray::GetDetails(n.op_arrow(), i).location() == property_location::kField
            {
                PrintF__IO_FILE_ptr(file, c" ".as_ptr(), rt::va!());
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        if Map::elements_kind(original_map.op_arrow()) != Map::elements_kind(new_map.op_arrow()) {
            PrintF__IO_FILE_ptr(
                file,
                c"elements_kind[%i->%i]".as_ptr(),
                rt::va!(
                    Map::elements_kind(original_map.op_arrow()) as i32,
                    Map::elements_kind(new_map.op_arrow()) as i32
                ),
            );
        }
        PrintF__IO_FILE_ptr(file, c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn IsUnmodifiedApiObject(o: FullObjectSlot) -> bool {
        let object = o.op_deref();
        if HeapObject::IsSmi_Object(object) {
            return false;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        let map = HeapObject::map(heap_object.op_arrow());
        if !IsJSObject(map) {
            return false;
        }
        if !Self::IsDroppableApiObject(map) {
            return false;
        }
        let maybe_constructor = Map::GetConstructor(map.op_arrow());
        if !IsJSFunction(maybe_constructor) {
            return false;
        }
        let js_object =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(object, SourceLocation::CurrentIfDebug());
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::elements(js_object.op_arrow()).op_arrow(),
        )) != 0
        {
            return false;
        }
        // Check that the object is not a key in a WeakMap (over-approximation).
        if !IsUndefined(JSReceiver::GetIdentityHash(js_object.op_arrow() as *mut JSReceiver)) {
            return false;
        }
        let constructor = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            maybe_constructor,
            SourceLocation::CurrentIfDebug(),
        );
        JSFunction::initial_map(constructor.op_arrow()).base.base.op_eq::<1>(map.base.base)
    }

    pub unsafe fn UpdatePrototypeUserRegistration(
        old_map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        isolate: *mut Isolate,
    ) {
        let was_registered = Self::UnregisterPrototypeUser(old_map, isolate);
        if HeapObject::map(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            .base
            .base
            .op_ne::<1>(
                HeapObject::map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .base
                    .base,
            )
        {
            // Only JSGlobalProxy maps can change their meta_map (upon navigation,
            // detachment, or remote context reinitialization). Clear the cached
            // ObjectCreateMap so it is not reused across native contexts.
            let mut proto_info = internal_Tagged_c3d49::<PrototypeInfo, Tagged_HeapObject>::new();
            if Map::TryGetPrototypeInfo(
                old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw mut proto_info,
            ) {
                PrototypeInfo::ClearObjectCreateMap(proto_info.op_arrow());
            }
        }
        Map::set_prototype_info(
            new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Map::prototype_info(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_info(
            old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<Union_Smi_4234, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        if (*v8_flags.p()).trace_prototype_users.to_bool() {
            PrintF(
                c"Moving prototype_info %p from map %p to map %p.\n".as_ptr(),
                rt::va!(
                    Map::prototype_info(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base.ptr()
                        as *mut rt::c_void,
                    HeapObject::ptr(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        as *mut rt::c_void,
                    HeapObject::ptr(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        as *mut rt::c_void
                ),
            );
        }
        if was_registered {
            if Map::has_prototype_info(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                // The new map isn't registered with its prototype yet; reflect this fact
                // in the PrototypeInfo it just inherited from the old map.
                PrototypeInfo::set_registry_slot(
                    internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_4234, PrototypeInfo>(
                        Map::prototype_info(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    PrototypeInfo::UNREGISTERED,
                );
            }
            Self::LazyRegisterPrototypeUser(new_map, isolate);
        }
    }

    /// Updates prototype chain tracking information when an object changes its
    /// map from |old_map| to |new_map|.
    pub unsafe fn NotifyMapChange(old_map: DirectHandle<Map>, new_map: DirectHandle<Map>, isolate: *mut Isolate) {
        if !Map::is_prototype_map(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return;
        }
        Self::InvalidatePrototypeChains(old_map.internal_op_deref_const_6bcd5());
        // If the map was registered with its prototype before, ensure that it
        // registers with its new prototype now. This preserves the invariant that
        // when a map on a prototype chain is registered with its prototype, then
        // all prototypes further up the chain are also registered with their
        // respective prototypes.
        Self::UpdatePrototypeUserRegistration(old_map, new_map, isolate);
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
pub unsafe fn MigrateFastToFast(isolate: *mut Isolate, object: DirectHandle<JSObject>, new_map: DirectHandle<Map>) {
    let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    // In case of a regular transition.
    if Map::GetBackPointer(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        .base
        .op_eq::<1>(old_map.internal_op_deref_const_6bcd5().base.base)
    {
        // If the map does not add named properties, simply set the map.
        if Map::NumberOfOwnDescriptors(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == Map::NumberOfOwnDescriptors(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                isolate,
                new_map.internal_op_deref_const_6bcd5(),
                kReleaseStore,
            );
            return;
        }
        // If the map adds a new kDescriptor property, simply set the map.
        let details = Map::GetLastDescriptorDetails(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if details.location() == property_location::kDescriptor {
            HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                isolate,
                new_map.internal_op_deref_const_6bcd5(),
                kReleaseStore,
            );
            return;
        }
        // Check if we still have space in the {object}, in which case we
        // can also simply set the map (modulo a special case for mutable
        // double boxes).
        let index = FieldIndex::ForDetails(new_map.internal_op_deref_const_6bcd5(), details);
        if index.is_inobject()
            || (index.outobject_array_index() as u32)
                < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
                    JSReceiver::property_array(
                        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                    )
                    .op_arrow(),
                ))
        {
            // Allocate HeapNumbers for double fields.
            if index.is_double() {
                let mut value = FactoryBase::<Factory>::NewUninitializedHeapNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                );
                JSObject::FastPropertyAtPut(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
                    UPDATE_WRITE_BARRIER,
                );
            }
            HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                isolate,
                new_map.internal_op_deref_const_6bcd5(),
                kReleaseStore,
            );
            return;
        }
        // This migration is a transition from a map that has run out of property
        // space. Extend the backing store.
        let grow_by =
            Map::UnusedPropertyFields(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).wrapping_add(1);
        let old_storage = DirectHandle::<PropertyArray>::internal_new_T_Isolate_ptr_439a9(
            JSReceiver::property_array(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            isolate,
        );
        let new_storage = Factory::CopyPropertyArrayAndGrow(Isolate::factory(isolate), old_storage, grow_by as u32);
        // Properly initialize newly added property.
        let mut value: DirectHandle<Object> = if details.representation().IsDouble() {
            DirectHandle::<Object>::internal_new_T_674_84c5b::<UninitializedHeapNumber>(
                FactoryBase::<Factory>::NewUninitializedHeapNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        } else {
            DirectHandle::<Object>::internal_new_T_674_84c5b::<UninitializedHole>(
                FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        };
        PropertyArray::set(
            new_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            index.outobject_array_index(),
            value.internal_op_deref_const_1a7e3(),
        );
        // From here on we cannot fail and we shouldn't GC anymore.
        // Set the new property value and do the map transition.
        JSReceiver::SetProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<PropertyArray>(
                new_storage.internal_op_deref_const_6bcd5(),
            ),
        );
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            new_map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
        return;
    }
    let mut old_number_of_fields: i32 = 0;
    let number_of_fields = Map::NumberOfFields(
        new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        concurrency_mode::kSynchronous,
    );
    let inobject = Map::GetInObjectProperties(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let unused = Map::UnusedPropertyFields(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // Nothing to do if no functions were converted to fields and no smis were
    // converted to doubles.
    if !Map::InstancesNeedRewriting_i32(
        old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        new_map.internal_op_deref_const_6bcd5(),
        number_of_fields,
        inobject,
        unused,
        &raw mut old_number_of_fields,
        concurrency_mode::kSynchronous,
    ) {
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            new_map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
        return;
    }
    let total_size = number_of_fields.wrapping_add(unused);
    let external = total_size.wrapping_sub(inobject);
    let array = Factory::NewPropertyArray(Isolate::factory(isolate), external as u32, allocation_type::kYoung);
    // We use this array to temporarily store the inobject properties.
    let inobject_props = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            inobject as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let old_descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
        Map::instance_descriptors(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let new_descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
        Map::instance_descriptors(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let old_nof = Map::NumberOfOwnDescriptors(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let new_nof = Map::NumberOfOwnDescriptors(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // This method only supports generalizing instances to at least the same
    // number of properties.
    let mut range_1 = InternalIndex_Range::new(old_nof as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let details =
                DescriptorArray::GetDetails(new_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
            if details.location() != property_location::kField {
                break 'next;
            }
            let old_details =
                DescriptorArray::GetDetails(old_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
            let old_representation = old_details.representation();
            let representation = details.representation();
            let mut value: Handle<Union_Smi_HeapNumber_0f9f>;
            if old_details.location() == property_location::kDescriptor {
                if old_details.kind() == property_kind::kAccessor {
                    // In case of kAccessor -> kData property reconfiguration, the property
                    // must already be prepared for data of certain type.
                    if details.representation().IsDouble() {
                        value = Handle::<Union_Smi_HeapNumber_0f9f>::new_T_172::<UninitializedHeapNumber>(
                            FactoryBase::<Factory>::NewUninitializedHeapNumber_0(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    } else {
                        value = Handle::<Union_Smi_HeapNumber_0f9f>::new_T_172::<UninitializedHole>(
                            FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                } else {
                    value = Handle::<Union_Smi_HeapNumber_0f9f>::new_T_172::<JSAny>(
                        internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
                            internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                                DescriptorArray::GetStrongValue(
                                    old_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        ),
                    );
                }
            } else {
                let index = FieldIndex::ForDetails(old_map.internal_op_deref_const_6bcd5(), old_details);
                value =
                    Handle::<Union_Smi_HeapNumber_0f9f>::new_T_172::<JSAny>(internal_handle_T_Isolate_ptr_72_a2e4f::<
                        JSAny,
                    >(
                        JSObject::RawFastPropertyAt(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            index,
                        ),
                        isolate,
                    ));
                if !old_representation.IsDouble() && representation.IsDouble() {
                    value = Object::NewStorageFor(isolate, value, representation);
                } else if old_representation.IsDouble() && !representation.IsDouble() {
                    if IsUninitializedHeapNumber(value.internal_op_deref_const_fd519().base) {
                        value = Handle::<Union_Smi_HeapNumber_0f9f>::new_T_172::<UninitializedHole>(
                            FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    } else {
                        value = Handle::<Union_Smi_HeapNumber_0f9f>::new_T_172::<JSAny>(Object::WrapForRead_0_Isolate(
                            isolate,
                            internal_Cast_T_SourceLocation_520_d4b93::<Union_Smi_HeapNumber_0f9f, JSAny>(
                                value,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            old_representation,
                        ));
                    }
                }
            }
            let target_offset = DescriptorArray::GetOffsetInWords(
                new_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
            );
            if details.is_in_object() {
                let target_index = target_offset.wrapping_sub(Map::GetInObjectPropertiesStartInWords(
                    new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) as i32);
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    inobject_props.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    target_index as u32,
                    value.internal_op_deref_const_fd519().base,
                    kDefaultMode,
                );
            } else {
                let target_index = PropertyArray::OffsetInWordsToIndex(target_offset);
                PropertyArray::set(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    target_index,
                    value.internal_op_deref_const_fd519().base,
                );
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    let mut range_2 = InternalIndex_Range::new_usize(old_nof as usize, new_nof as usize);
    let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
    let end_2 = InternalIndex_Range::end(&raw mut range_2);
    while begin_2.op_ne(end_2) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_2);
            let details =
                DescriptorArray::GetDetails(new_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
            if details.location() != property_location::kField {
                break 'next;
            }
            let mut value: DirectHandle<Object> = if details.representation().IsDouble() {
                DirectHandle::<Object>::internal_new_T_674_84c5b::<UninitializedHeapNumber>(
                    FactoryBase::<Factory>::NewUninitializedHeapNumber_0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            } else {
                DirectHandle::<Object>::internal_new_T_674_84c5b::<UninitializedHole>(
                    FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            };
            let target_offset = DescriptorArray::GetOffsetInWords(
                new_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
            );
            if details.is_in_object() {
                let target_index = target_offset.wrapping_sub(Map::GetInObjectPropertiesStartInWords(
                    new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) as i32);
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    inobject_props.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    target_index as u32,
                    value.internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
            } else {
                let target_index = PropertyArray::OffsetInWordsToIndex(target_offset);
                PropertyArray::set(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    target_index,
                    value.internal_op_deref_const_1a7e3(),
                );
            }
        }
        InternalIndex::op_inc(&raw mut begin_2);
    }
    // From here on we cannot fail and we shouldn't GC anymore.
    let heap = Isolate::heap(isolate);
    // Copy (real) inobject properties. If necessary, stop at number_of_fields to
    // avoid overwriting |one_pointer_filler_map|.
    let limit = inobject.min(number_of_fields);
    for i in 0..limit {
        let index = FieldIndex::ForPropertyIndex(new_map.internal_op_deref_const_6bcd5(), i, Representation::Tagged());
        let mut value = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            inobject_props.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_FixedArray_Object,
            i as u32,
        );
        JSObject::FastPropertyAtPut(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            index,
            value,
            UPDATE_WRITE_BARRIER,
        );
    }
    JSReceiver::SetProperties(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
        internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<PropertyArray>(
            array.internal_op_deref_const_6bcd5(),
        ),
    );
    // Create filler object past the new instance size.
    let old_instance_size = Map::instance_size(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let new_instance_size = Map::instance_size(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let instance_size_delta = old_instance_size.wrapping_sub(new_instance_size);
    if instance_size_delta > 0 {
        Heap::NotifyObjectSizeChange(
            heap,
            object.internal_op_deref_const_6bcd5().base,
            old_instance_size,
            new_instance_size,
            StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true),
        );
    }
    // We are storing the new map using release store after creating a filler for
    // the left-over space to avoid races with the sweeper thread.
    HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
        isolate,
        new_map.internal_op_deref_const_6bcd5(),
        kReleaseStore,
    );
}

pub unsafe fn MigrateFastToSlow(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    new_map: DirectHandle<Map>,
    expected_additional_properties: i32,
) {
    // The global object is always normalized.
    // JSGlobalProxy must never be normalized
    let _scope = rt::scoped(HandleScope::new(isolate));
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    // Allocate new content.
    let real_size = Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut property_count = real_size;
    if expected_additional_properties > 0 {
        property_count = property_count.wrapping_add(expected_additional_properties);
    } else {
        // Make space for two more properties.
        let initial_capacity = NameDictionary::kInitialCapacity;
        property_count = property_count.wrapping_add(initial_capacity);
    }
    let mut dictionary = Factory::NewNameDictionary(Isolate::factory(isolate), property_count);
    let descs = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
        Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let mut range_1 = InternalIndex_Range::new(real_size as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let details = DescriptorArray::GetDetails(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
        let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
            DescriptorArray::GetKey(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
            isolate,
        );
        let mut value: DirectHandle<Object>;
        if details.location() == property_location::kField {
            let index = FieldIndex::ForDetails(map.internal_op_deref_const_6bcd5(), details);
            if details.kind() == property_kind::kData {
                value = DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<
                    JSAny,
                >(
                    JSObject::RawFastPropertyAt(object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
                    isolate,
                ));
                if details.representation().IsDouble() {
                    if IsUninitializedHeapNumber(value.internal_op_deref_const_1a7e3()) {
                        // This might happen when we are migrating a half-initialized
                        // object literal in order to replace this property with an
                        // accessor pair.
                        value = DirectHandle::<Object>::internal_new_T_674_84c5b::<UninitializedHole>(
                            FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    } else {
                        let old_value = HeapNumber::value(
                            internal_Cast_T_SourceLocation_520_cef79::<Object, HeapNumber>(
                                value,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                        );
                        value = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                            FactoryBase::<Factory>::NewHeapNumber::<0>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                old_value,
                            ),
                        );
                    }
                }
            } else {
                value = DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<
                    JSAny,
                >(
                    JSObject::RawFastPropertyAt(object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
                    isolate,
                ));
            }
        } else {
            value = direct_handle_Object(
                DescriptorArray::GetStrongValue(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
                isolate,
            );
        }
        let constness = property_constness::kMutable;
        let d = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            details.kind(),
            details.attributes(),
            constness,
            0,
        );
        dictionary = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_DirectHandle(
            isolate,
            dictionary,
            key,
            value,
            d,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .ToHandleChecked();
        InternalIndex::op_inc(&raw mut begin_1);
    }
    // Copy the next enumeration index from instance descriptor.
    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::set_next_enumeration_index(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            as *mut BaseNameDictionary<NameDictionary, NameDictionaryShape>,
        real_size.wrapping_add(1),
    );
    // TODO(pthier): Add flags to swiss dictionaries.
    NameDictionary::set_may_have_interesting_properties(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Map::may_have_interesting_properties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    // From here on we cannot fail and we shouldn't GC anymore.
    let heap = Isolate::heap(isolate);
    // Resize the object in the heap if necessary.
    let old_instance_size = Map::instance_size(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let new_instance_size = Map::instance_size(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let instance_size_delta = old_instance_size.wrapping_sub(new_instance_size);
    if instance_size_delta > 0 {
        Heap::NotifyObjectSizeChange(
            heap,
            object.internal_op_deref_const_6bcd5().base,
            old_instance_size,
            new_instance_size,
            StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true),
        );
    }
    // We are storing the new map using release store after creating a filler for
    // the left-over space to avoid races with the sweeper thread.
    HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
        isolate,
        new_map.internal_op_deref_const_6bcd5(),
        kReleaseStore,
    );
    JSReceiver::SetProperties(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
        internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<NameDictionary>(
            dictionary.internal_op_deref_const_6bcd5(),
        ),
    );
    // Ensure that in-object space of slow-mode object does not contain random
    // garbage.
    let inobject_properties = Map::GetInObjectProperties(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if inobject_properties != 0 {
        for i in 0..inobject_properties {
            let index =
                FieldIndex::ForPropertyIndex(new_map.internal_op_deref_const_6bcd5(), i, Representation::Tagged());
            JSObject::FastPropertyAtPut(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
}

impl JSObject {
    pub unsafe fn MigrateToMap(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        new_map: DirectHandle<Map>,
        expected_additional_properties: i32,
    ) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        if HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq::<1>(new_map.internal_op_deref_const_6bcd5().base.base)
        {
            return;
        }
        let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        Self::NotifyMapChange(old_map, new_map, isolate);
        if Map::is_dictionary_map(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // For slow-to-fast migrations JSObject::MigrateSlowToFast()
            // must be used instead.
            rt::check!(
                Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"new_map->is_dictionary_map()"
            );
            // Slow-to-slow migration is trivial.
            HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                isolate,
                new_map.internal_op_deref_const_6bcd5(),
                kReleaseStore,
            );
        } else if !Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            MigrateFastToFast(isolate, object, new_map);
            if Map::is_prototype_map(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                // Transfer ownership to the new map. Keep the descriptor pointer of the
                // old map intact because the concurrent marker might be iterating the
                // object with the old map.
                Map::set_owns_descriptors(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
                // Ensure that no transition was inserted for prototype migrations.
            }
        } else {
            MigrateFastToSlow(isolate, object, new_map, expected_additional_properties);
        }
        // Careful: Don't allocate here!
        // For some callers of this method, |object| might be in an inconsistent
        // state now: the new map might have a new elements_kind, but the object's
        // elements pointer hasn't been updated yet. Callers will fix this, but in
        // the meantime, (indirectly) calling JSObjectVerify() must be avoided.
        // When adding code here, add a DisallowGarbageCollection too.
    }

    /// Forces a prototype without any of the checks that the regular SetPrototype
    /// would do.
    pub unsafe fn ForceSetPrototype(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        proto: DirectHandle_JSPrototype,
    ) {
        // object.__proto__ = proto;
        let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            isolate,
            old_map,
            c"ForceSetPrototype".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::SetPrototype(isolate, new_map, proto, true);
        Self::MigrateToMap(isolate, object, new_map, 0);
    }
}

impl JSGlobalProxy {
    /// Migrates |global_proxy| to a new contextless map configured with the given
    /// |prototype| and |constructor|.
    pub unsafe fn MigrateToContextlessMap(
        isolate: *mut Isolate,
        global_proxy: DirectHandle<Self>,
        prototype: DirectHandle_JSPrototype,
        constructor: DirectHandle_Union_FunctionTemplateInfo_Null,
        reason: *const i8,
    ) {
        // NOTE: Turbofan's JSNativeContextSpecialization and Maglev depend on
        // DetachGlobal or navigation causing a map change.
        let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(global_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        let new_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(isolate, old_map, reason, SPECIAL_TRANSITION));
        // Detach the new map from the native context (by using the contextless
        // meta_map) before migrating so UpdatePrototypeUserRegistration detects the
        // context change and clears the cached ObjectCreateMap in PrototypeInfo.
        HeapObject::set_map(
            new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).meta_map(),
            ),
        );
        Map::SetConstructor(
            new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(constructor.internal_op_deref_const_5a375().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetPrototype(isolate, new_map, prototype, true);
        JSObject::MigrateToMap(isolate, DirectHandle::<JSObject>::new_T_669::<Self>(global_proxy), new_map, 0);
    }
}

impl JSObject {
    pub unsafe fn SetPropertyWithInterceptor(
        it: *mut LookupIterator,
        should_throw: Maybe<u32>,
        value: DirectHandle<Object>,
    ) -> Maybe<i32> {
        SetPropertyWithInterceptorInternal(it, LookupIterator::GetInterceptor(it), should_throw, value)
    }

    /// Returns a new map with all transitions dropped from the object's current
    /// map and the ElementsKind set.
    pub unsafe fn GetElementsTransitionMap(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        to_kind: ElementsKind,
    ) -> DirectHandle<Map> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        Map::TransitionElementsTo(isolate, map, to_kind)
    }

    /// Extend the receiver with a single fast property appeared first in the
    /// passed map. This also extends the property backing store if necessary.
    pub unsafe fn AllocateStorageForMap(isolate: *mut Isolate, object: DirectHandle<Self>, mut map: DirectHandle<Map>) {
        let obj_kind = Map::elements_kind(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        );
        let map_kind = Map::elements_kind(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if map_kind != obj_kind {
            let mut to_kind = GetMoreGeneralElementsKind(map_kind, obj_kind);
            if IsDictionaryElementsKind(obj_kind) {
                to_kind = obj_kind;
            }
            if IsDictionaryElementsKind(to_kind) {
                Self::NormalizeElements(isolate, object);
            } else {
                Self::TransitionElementsKind(isolate, object, to_kind);
            }
            {
                rt::local!(t_1, MapUpdater);
                MapUpdater::ctor(t_1, isolate, map);
                map = MapUpdater::ReconfigureElementsKind(t_1, to_kind);
            }
        }
        let number_of_fields = Map::NumberOfFields(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            concurrency_mode::kSynchronous,
        );
        let inobject = Map::GetInObjectProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let unused = Map::UnusedPropertyFields(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let total_size = number_of_fields.wrapping_add(unused);
        let external = total_size.wrapping_sub(inobject);
        // Allocate mutable double boxes if necessary. It is always necessary if we
        // have external properties, but is also necessary if we only have inobject
        // properties but don't unbox double fields.

        let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
            Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let storage = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                inobject as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let array = Factory::NewPropertyArray(Isolate::factory(isolate), external as u32, allocation_type::kYoung);
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details =
                    DescriptorArray::GetDetails(descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
                let representation = details.representation();
                if !representation.IsDouble() {
                    break 'next;
                }
                let index = FieldIndex::ForDetails(map.internal_op_deref_const_6bcd5(), details);
                let box_ = FactoryBase::<Factory>::NewUninitializedHeapNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                );
                if index.is_inobject() {
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        index.property_index() as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(box_.internal_op_deref_const_a21ff().base.base),
                        kDefaultMode,
                    );
                } else {
                    PropertyArray::set(
                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        index.outobject_array_index(),
                        Tagged_Object::new_TaggedImpl_1_usize(box_.internal_op_deref_const_a21ff().base.base),
                    );
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        JSReceiver::SetProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<PropertyArray>(
                array.internal_op_deref_const_6bcd5(),
            ),
        );
        for i in 0..inobject {
            let index = FieldIndex::ForPropertyIndex(map.internal_op_deref_const_6bcd5(), i, Representation::Tagged());
            let value = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i as u32,
            );
            Self::FastPropertyAtPut(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                value,
                UPDATE_WRITE_BARRIER,
            );
        }
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
    }

    /// Migrates the given object to a map whose field representations are the
    /// lowest upper bound of all known representations for that field.
    pub unsafe fn MigrateInstance(isolate: *mut Isolate, object: DirectHandle<Self>) {
        let original_map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        let map = Map::Update(isolate, DirectHandle::<Map>::internal_new_T_674_f08ef(original_map));
        Map::set_is_migration_target(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Self::MigrateToMap(isolate, object, map, 0);
        if (*v8_flags.p()).trace_migration.to_bool() {
            Self::PrintInstanceMigration(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *stdout.p(),
                original_map.internal_op_deref_const_a21ff(),
                map.internal_op_deref_const_6bcd5(),
            );
        }
    }

    /// Migrates the given object only if the target map is already available,
    /// or returns false if such a map is not yet available.
    pub unsafe fn TryMigrateInstance(isolate: *mut Isolate, object: DirectHandle<Self>) -> bool {
        rt::local!(no_deoptimization, DisallowDeoptimization);
        DisallowDeoptimization::ctor_Isolate_ptr(no_deoptimization, isolate);
        let _no_deoptimization = rt::guard(no_deoptimization);
        let original_map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        let mut new_map = DirectHandle::<Map>::new();
        if !Map::TryUpdate(isolate, original_map).internal_ToHandle_T_const_35_257d1(&raw mut new_map) {
            return false;
        }
        Self::MigrateToMap(isolate, object, new_map, 0);
        if (*v8_flags.p()).trace_migration.to_bool()
            && original_map.internal_op_deref_const_a21ff().base.base.op_ne::<1>(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .base
                    .base,
            )
        {
            Self::PrintInstanceMigration(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *stdout.p(),
                original_map.internal_op_deref_const_a21ff(),
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            );
        }
        true
    }
}

pub unsafe fn TryFastAddDataProperty(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object>,
    attributes: PropertyAttributes,
) -> bool {
    if IsSpecialReceiverMap(HeapObject::map(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
    )) {
        return false;
    }
    let map = TransitionsAccessor::SearchTransition(
        &mut TransitionsAccessor::new(
            isolate,
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            false,
        ),
        name.internal_op_deref_const_6bcd5(),
        property_kind::kData,
        attributes,
    );
    if map.base.is_null() {
        return false;
    }
    let mut new_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(map, isolate);
    if Map::is_deprecated(map.op_arrow()) {
        new_map = Map::Update(isolate, new_map);
        if Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
    }
    let descriptor = Map::LastAdded(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    new_map = Map::PrepareForDataProperty(isolate, new_map, descriptor, property_constness::kConst, value);
    if Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return false;
    }
    JSObject::MigrateToMap(isolate, object, new_map, 0);
    // TODO(leszeks): Avoid re-loading the property details, which we already
    // loaded in PrepareForDataProperty.
    let details = DescriptorArray::GetDetails(
        Map::instance_descriptors(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        descriptor,
    );
    JSObject::WriteToField(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        descriptor,
        details,
        value.internal_op_deref_const_1a7e3(),
    );
    true
}

impl JSObject {
    pub unsafe fn AddProperty_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mut name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) {
        name = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), name);
        if TryFastAddDataProperty(isolate, object, name, value, attributes) {
            return;
        }
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            name,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        let _cmp = base_CmpNEImpl_T_T_425_6be21(LookupIterator::ACCESS_CHECK, LookupIterator::state(it));
        rt::check!(_cmp, V8_Fatal, c"LookupIterator::ACCESS_CHECK != it.state()");
        rt::check!(Object::AddDataProperty(it, value, attributes, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError), store_origin::kNamed, enforce_define_semantics::kSet).v8_IsJust_const_90e4f(), V8_Fatal, c"Object::AddDataProperty(&it, value, attributes, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
    }

    /// {name} must be a UTF-8 encoded, null-terminated string.
    pub unsafe fn AddProperty(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: *const i8,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) {
        Self::AddProperty_DirectHandle_Name(
            isolate,
            object,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
            )),
            value,
            attributes,
        );
    }

    /// Reconfigures a property to a data property with attributes, even if it is not
    /// reconfigurable.
    /// Requires a LookupIterator that does not look at the prototype chain beyond
    /// hidden prototypes.
    pub unsafe fn DefineOwnPropertyIgnoreAttributes(
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
        should_throw: Maybe<u32>,
        handling: JSObject_AccessorInfoHandling,
        semantics: EnforceDefineSemantics,
        store_origin: StoreOrigin,
        old_value: MaybeDirectHandle<Object>,
    ) -> Maybe<bool> {
        LookupIterator::UpdateProtector(it, MaybeDirectHandle::<Object>::new_T_259::<Object>(value), old_value);
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIterator::JSPROXY
                    | LookupIterator::TRANSITION
                    | LookupIterator::STRING_LOOKUP_START_OBJECT
                    | LookupIterator::MODULE_NAMESPACE => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    LookupIterator::WASM_OBJECT => {
                        // {AddDataProperty} will throw if no other case is hit.
                        break 'next;
                    }
                    LookupIterator::ACCESS_CHECK => {
                        if !LookupIterator::HasAccess(it) {
                            let isolate = LookupIterator::isolate(it);
                            if Isolate::ReportFailedAccessCheck(isolate, LookupIterator::GetHolder::<Self>(it))
                                .IsEmpty()
                            {
                                return v8_Nothing_135_9b137();
                            }
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        break 'next;
                    }
                    // If there's an interceptor, try to store the property with the
                    // interceptor.
                    // In case of success, the attributes will have been reset to the default
                    // attributes of the interceptor, rather than the incoming attributes.
                    //
                    // TODO(verwaest): JSProxy afterwards verify the attributes that the
                    // JSProxy claims it has, and verifies that they are compatible. If not,
                    // they throw. Here we should do the same.
                    LookupIterator::INTERCEPTOR => {
                        let mut result: InterceptorResult = 0;
                        if semantics == enforce_define_semantics::kDefine {
                            let mut descriptor = PropertyDescriptor::new();
                            PropertyDescriptor::set_configurable(&raw mut descriptor, (attributes & DONT_DELETE) == 0);
                            PropertyDescriptor::set_enumerable(&raw mut descriptor, (attributes & DONT_ENUM) == 0);
                            PropertyDescriptor::set_writable(&raw mut descriptor, (attributes & READ_ONLY) == 0);
                            PropertyDescriptor::set_value(
                                &raw mut descriptor,
                                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                                    value,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                            );
                            if !Maybe::<i32>::v8_To_T_const_78c1d(
                                &DefinePropertyWithInterceptorInternal(
                                    it,
                                    LookupIterator::GetInterceptor(it),
                                    should_throw,
                                    &raw mut descriptor,
                                ),
                                &raw mut result,
                            ) {
                                // An exception was thrown in the interceptor. Propagate.
                                return v8_Nothing_135_9b137();
                            }
                        } else if handling == Self::DONT_FORCE_FIELD {
                            if !Maybe::<i32>::v8_To_T_const_78c1d(
                                &Self::SetPropertyWithInterceptor(it, should_throw, value),
                                &raw mut result,
                            ) {
                                // An exception was thrown in the interceptor. Propagate.
                                return v8_Nothing_135_9b137();
                            }
                        } else {
                            result = interceptor_result::kNotIntercepted;
                        }
                        match result {
                            interceptor_result::kFalse => {
                                // Throw TypeError if necessary in case the callback failed
                                // to define the property.
                                return Object::CannotCreateProperty(
                                    LookupIterator::isolate(it),
                                    LookupIterator::GetReceiver(it),
                                    DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(it)),
                                    should_throw,
                                );
                            }
                            interceptor_result::kTrue => return v8_Just_T_148_b0ff5::<bool>(true),
                            interceptor_result::kNotIntercepted => {
                                // Proceed lookup.
                            }
                            _ => {}
                        }
                        if semantics == enforce_define_semantics::kDefine {
                            LookupIterator::Restart(it);
                            let can_define = Self::CheckIfCanDefineAsConfigurable(
                                LookupIterator::isolate(it),
                                it,
                                value,
                                should_throw,
                            );
                            if can_define.v8_IsNothing_const_179c1()
                                || !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const can_define)
                            {
                                return can_define;
                            }
                        }
                        // The interceptor declined to handle the operation, so proceed defining
                        // own property without the interceptor.
                        let isolate = LookupIterator::isolate(it);
                        let receiver = LookupIterator::GetReceiver(it);
                        rt::local!(own_lookup, LookupIterator);
                        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                            own_lookup,
                            isolate,
                            receiver,
                            LookupIterator::GetKey(it),
                            LookupIterator::OWN_SKIP_INTERCEPTOR,
                        );
                        return Self::DefineOwnPropertyIgnoreAttributes(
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
                    LookupIterator::ACCESSOR => {
                        let accessors = LookupIterator::GetAccessors(it);
                        // Special handling for AccessorInfo, which behaves like a data
                        // property.
                        if IsAccessorInfo(accessors.internal_op_deref_const_1a7e3())
                            && handling == Self::DONT_FORCE_FIELD
                        {
                            let current_attributes = LookupIterator::property_attributes(it);
                            // Ensure the context isn't changed after calling into accessors.
                            // Update the attributes before calling the setter. The setter may
                            // later change the shape of the property.
                            if current_attributes != attributes {
                                if LookupIterator::TransitionToAccessorPair(it, accessors, attributes)
                                    .v8_IsEmpty_const_ccf13()
                                {
                                    return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                                }
                            }
                            return Object::SetPropertyWithAccessor_DirectHandle_AccessorInfo(
                                it,
                                internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorInfo>(
                                    accessors,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                                value,
                                should_throw,
                            );
                        }
                        LookupIterator::ReconfigureDataProperty(it, value, attributes);
                        return v8_Just_T_148_b0ff5::<bool>(true);
                    }
                    LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return Object::RedefineIncompatibleProperty(
                            LookupIterator::isolate(it),
                            DirectHandle::<Object>::new_T_669::<Name>(LookupIterator::GetName(it)),
                            value,
                            should_throw,
                        );
                    }
                    LookupIterator::DATA => {
                        // Regular property update if the attributes match.
                        if LookupIterator::property_attributes(it) == attributes {
                            return Object::SetDataProperty(it, value);
                        }
                        // The non-matching attribute case for JSTypedArrays has already been
                        // handled by JSTypedArray::DefineOwnProperty.
                        // Reconfigure the data property if the attributes mismatch.
                        LookupIterator::ReconfigureDataProperty(it, value, attributes);
                        return v8_Just_T_148_b0ff5::<bool>(true);
                    }
                    LookupIterator::NOT_FOUND => {
                        return Object::AddDataProperty(it, value, attributes, should_throw, store_origin, semantics);
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LookupIterator::Next(it);
        }
    }

    pub unsafe fn SetOwnPropertyIgnoreAttributes(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            Isolate::Current(),
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            name,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN,
        );
        Self::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
            it,
            value,
            attributes,
            Self::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
    }

    pub unsafe fn SetOwnElementIgnoreAttributes(
        object: DirectHandle<Self>,
        index: usize,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(it, LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            index,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN,
        );
        Self::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
            it,
            value,
            attributes,
            Self::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
    }

    pub unsafe fn DefinePropertyOrElementIgnoreAttributes(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_DirectHandle(key, isolate, name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *key,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN,
        );
        Self::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
            it,
            value,
            attributes,
            Self::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
    }

    /// Used from JSReceiver.
    pub unsafe fn GetPropertyAttributesWithInterceptor(it: *mut LookupIterator) -> Maybe<u32> {
        GetPropertyAttributesWithInterceptorInternal(it, LookupIterator::GetInterceptor(it))
    }

    pub unsafe fn NormalizeProperties_bool(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
        expected_additional_properties: i32,
        use_cache: bool,
        reason: *const i8,
    ) {
        if !JSReceiver::HasFastProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ) {
            return;
        }
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Normalize_ElementsKind(
            isolate,
            map,
            Map::elements_kind(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            DirectHandle_JSPrototype::new(),
            mode,
            use_cache,
            reason,
        ));
        Self::MigrateToMap(isolate, object, new_map, expected_additional_properties);
    }

    pub unsafe fn MigrateSlowToFast(object: DirectHandle<Self>, mut unused_property_fields: i32, reason: *const i8) {
        let isolate = Isolate::Current();
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        if JSReceiver::HasFastProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ) {
            return;
        }
        let factory = Isolate::factory(isolate);
        let dictionary = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NameDictionary>(
            JSReceiver::property_dictionary(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            isolate,
        );
        let number_of_elements = HashTableBase::NumberOfElements(
            dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
        ) as i32;
        // Make sure we preserve dictionary representation if there are too many
        // descriptors.
        if number_of_elements > kMaxNumberOfDescriptors {
            return;
        }
        let iteration_order =
            BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, dictionary);
        let iteration_length = HashTableBase::NumberOfElements(
            dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
        ) as i32;
        let mut number_of_fields: i32 = 0;
        // Compute the length of the instance descriptor.
        for i in 0..iteration_length {
            let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                iteration_order.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i as u32,
            )) as usize);
            let kind = Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                DirectHandle<Name>,
                { NameDictionary::kEntryDetailsIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                index,
            )
            .kind();
            if kind == property_kind::kData {
                number_of_fields = number_of_fields.wrapping_add(1);
            }
        }
        let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        let inobject_props = Map::GetInObjectProperties(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Allocate new map.
        let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyDropDescriptors(isolate, old_map));
        // We should not only set this bit if we need to. We should not retain the
        // old bit because turning a map into dictionary always sets this bit.
        Map::set_may_have_interesting_properties(
            new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Map::has_named_interceptor(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                || Map::is_access_check_needed(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        Map::set_is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
        Self::NotifyMapChange(old_map, new_map, isolate);
        if number_of_elements == 0 {
            // Transform the object.
            Map::SetInObjectUnusedPropertyFields(
                new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                inobject_props,
            );
            HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                isolate,
                new_map.internal_op_deref_const_6bcd5(),
                kReleaseStore,
            );
            JSReceiver::SetProperties(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
                internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_75701::<FixedArray>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
                ),
            );
            // Check that it really works.
            if (*v8_flags.p()).log_maps.to_bool() {
                if (*v8_flags.p()).log.to_bool() {
                    V8FileLogger::MapEvent(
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
        let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_674_f08ef(DescriptorArray::Allocate_Isolate(
            isolate,
            number_of_elements,
            0,
            allocation_type::kYoung,
        ));
        let mut number_of_allocated_fields =
            number_of_fields.wrapping_add(unused_property_fields).wrapping_sub(inobject_props);
        if number_of_allocated_fields < 0 {
            // There is enough inobject space for all fields (including unused).
            number_of_allocated_fields = 0;
            unused_property_fields = inobject_props.wrapping_sub(number_of_fields);
        }
        // Allocate the property array for the fields.
        let fields = Factory::NewPropertyArray(factory, number_of_allocated_fields as u32, allocation_type::kYoung);
        let is_transitionable_elements_kind = IsTransitionableFastElementsKind(Map::elements_kind(
            old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        // Fill in the instance descriptor and the fields.
        let instance_size_in_words =
            Map::instance_size_in_words(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut field_storage = FieldStorageLocation::First(
            Map::GetInObjectPropertiesStartInWords(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            instance_size_in_words,
        );
        let mut descriptor_index: i32 = 0;
        for i in 0..iteration_length {
            let mut details = PropertyDetails::Empty(property_cell_type::kNoCell);
            let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                iteration_order.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i as u32,
            )) as usize);
            let k = NameDictionary::NameAt(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index);
            let value = Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                { NameDictionary::kEntryValueIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                index,
            );
            details = Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                DirectHandle<Name>,
                { NameDictionary::kEntryDetailsIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                index,
            );
            // Dictionary keys are internalized upon insertion.
            // TODO(jkummerow): Turn this into a DCHECK if it's not hit in the wild.
            rt::check!(IsUniqueName(k), V8_Fatal, c"IsUniqueName(k)");
            let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(k, isolate);
            // Properly mark the {new_map} if the {key} is an "interesting symbol".
            if Name::IsInteresting(key.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) {
                Map::set_may_have_interesting_properties(
                    new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    true,
                );
            }
            rt::local!(d, Descriptor);
            Descriptor::ctor(d);
            if details.kind() == property_kind::kData {
                // Ensure that we make constant field only when elements kind is not
                // transitionable.
                let constness: PropertyConstness = if is_transitionable_elements_kind {
                    property_constness::kMutable
                } else {
                    property_constness::kConst
                };
                // TODO(v8:11248): Consider always setting constness to kMutable
                // once all prototypes stay in dictionary mode and we are not interested
                // in tracking constness for fast mode properties anymore.
                // TODO(verwaest): value->OptimalRepresentation();
                *d = Descriptor::DataField_DirectHandle_Name_FieldStorageLocation_Property(
                    key,
                    field_storage,
                    details.attributes(),
                    constness,
                    Representation::Tagged(),
                    &MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<FieldType>(
                        FieldType::Any_Isolate_ptr(isolate),
                    )),
                );
            } else {
                *d = Descriptor::AccessorConstant(key, direct_handle_Object(value, isolate), details.attributes());
            }
            details = Descriptor::GetDetails(d);
            if details.location() == property_location::kField {
                if field_storage.is_in_object {
                    Self::InObjectPropertyPutAtOffset(
                        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        (field_storage.offset_in_words as i32).wrapping_mul(kTaggedSize),
                        value,
                        UPDATE_WRITE_BARRIER,
                    );
                } else {
                    let property_array_index =
                        PropertyArray::OffsetInWordsToIndex(field_storage.offset_in_words as i32);
                    PropertyArray::set(
                        fields.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        property_array_index,
                        value,
                    );
                }
                field_storage = field_storage.Next(instance_size_in_words, details.field_width_in_words());
            }
            DescriptorArray::Set(
                descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                InternalIndex::new(descriptor_index as usize),
                d,
            );
            descriptor_index = descriptor_index.wrapping_add(1);
        }
        DescriptorArray::Sort(descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Map::InitializeDescriptors(
            new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            descriptors.internal_op_deref_const_6bcd5(),
        );
        if number_of_allocated_fields == 0 {
            Map::SetInObjectUnusedPropertyFields(
                new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                unused_property_fields,
            );
        } else {
            Map::SetOutOfObjectUnusedPropertyFields(
                new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                unused_property_fields,
            );
        }
        if (*v8_flags.p()).log_maps.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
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
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            new_map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
        JSReceiver::SetProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<PropertyArray>(
                fields.internal_op_deref_const_6bcd5(),
            ),
        );
        // Check that it really works.
    }

    pub unsafe fn RequireSlowElements(
        this: *mut Self,
        dictionary: internal_Tagged_c3d49<NumberDictionary, Tagged_HeapObject>,
    ) {
        if NumberDictionary::requires_slow_elements(dictionary.op_arrow()) {
            return;
        }
        NumberDictionary::set_requires_slow_elements(dictionary.op_arrow());
        if Map::is_prototype_map(HeapObject::map(&raw const (*this).base.base).op_arrow()) {
            // If this object is a prototype (the callee will check), invalidate any
            // prototype chains involving it.
            Self::InvalidatePrototypeChains(HeapObject::map(&raw const (*this).base.base));
        }
    }

    pub unsafe fn NormalizeElements(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
    ) -> DirectHandle<NumberDictionary> {
        let is_sloppy_arguments =
            Self::HasSloppyArgumentsElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut elements = Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if is_sloppy_arguments {
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_op_assign_T_758_32ee9::<
                internal_Union_e13b5<FixedArray, NumberDictionary>,
            >(
                &raw mut elements,
                SloppyArgumentsElements::arguments(
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, SloppyArgumentsElements>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
        }
        if IsNumberDictionary_Tagged_HeapObject(elements.base) {
            return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NumberDictionary>(
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        let this_1 = Self::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let dictionary: DirectHandle<NumberDictionary> =
            ((**(this_1 as *const *const ElementsAccessor_vtable)).Normalize)(this_1, isolate, rt::same_bytes(object));
        // Switch to using the dictionary as the backing storage for elements.
        let target_kind: ElementsKind = if is_sloppy_arguments {
            SLOW_SLOPPY_ARGUMENTS_ELEMENTS
        } else if Self::HasFastStringWrapperElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            SLOW_STRING_WRAPPER_ELEMENTS
        } else {
            DICTIONARY_ELEMENTS
        };
        let new_map = Self::GetElementsTransitionMap(isolate, object, target_kind);
        // Set the new map first to satisfy the elements type assert in
        // set_elements().
        Self::MigrateToMap(isolate, object, new_map, 0);
        if is_sloppy_arguments {
            SloppyArgumentsElements::set_arguments(
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, SloppyArgumentsElements>(
                    Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                Tagged_803d::internal_new_T_674_418ab::<NumberDictionary>(dictionary.internal_op_deref_const_6bcd5()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_elements(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<NumberDictionary>(
                    dictionary.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        dictionary
    }

    pub unsafe fn DeletePropertyWithInterceptor(it: *mut LookupIterator, should_throw: ShouldThrow) -> Maybe<i32> {
        let isolate = LookupIterator::isolate(it);
        // Make sure that the top context does not change when doing callbacks or
        // interceptor calls.
        let interceptor = LookupIterator::GetInterceptor(it);
        if !InterceptorInfo::has_deleter(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return v8_Just_T_148_b0ff5::<InterceptorResult>(interceptor_result::kNotIntercepted);
        }
        let holder = LookupIterator::GetHolder::<Self>(it);
        rt::local!(args, PropertyCallbackArguments);
        PropertyCallbackArguments::ctor_Maybe_ShouldThrow(
            args,
            isolate,
            LookupIterator::GetHolderForApi(it),
            v8_Just_T_140_d378b::<ShouldThrow>(should_throw),
        );
        let _args = rt::guard(args);
        let intercepted: Intercepted = if LookupIterator::IsElement_Tagged_JSReceiver(
            it,
            internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<Self>(
                holder.internal_op_deref_const_6bcd5(),
            ),
        ) {
            PropertyCallbackArguments::CallIndexedDeleter(args, isolate, interceptor, LookupIterator::array_index(it))
        } else {
            PropertyCallbackArguments::CallNamedDeleter(args, isolate, interceptor, LookupIterator::name(it))
        };
        PropertyCallbackArguments::GetBooleanReturnValue(args, isolate, intercepted, c"Deleter".as_ptr(), false)
    }

    /// Adds or reconfigures a property to attributes NONE. It will fail when it
    /// cannot.
    pub unsafe fn CreateDataProperty(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: PropertyKey,
        value: DirectHandle<Object>,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        if !key.is_element() {
            if TryFastAddDataProperty(isolate, object, key.name(), value, NONE) {
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
        }
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            key,
            LookupIterator::OWN,
        );
        let can_define = Self::CheckIfCanDefineAsConfigurable(isolate, it, value, should_throw);
        if can_define.v8_IsNothing_const_179c1() || !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const can_define) {
            return can_define;
        }
        if Self::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
            it,
            value,
            NONE,
            Self::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
        .IsEmpty()
        {
            return v8_Nothing_135_9b137();
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }
}

pub unsafe fn TestDictionaryPropertiesIntegrityLevel<
    Dictionary: Copy,
    T: Copy,
    U: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
>(
    dict: internal_Tagged_c3d49<Dictionary, Tagged_HeapObject>,
    roots: ReadOnlyRoots,
    level_: PropertyAttributes,
) -> bool {
    let mut range_1 = HashTableBase::IterateEntries(dict.op_arrow() as *const HashTableBase);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable::<Dictionary, T>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b::<U, N, M>(
                dict.op_arrow() as *mut HashTable<Dictionary, T>,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if Object::FilterKey(key, ALL_PROPERTIES) {
                break 'next;
            }
            let details =
                crate::src::objects::dictionary::Dictionary::<Dictionary, T>::internal_DetailsAt_InternalIndex_247d1::<
                    U,
                    K,
                    N,
                    M,
                >(dict.op_arrow() as *mut crate::src::objects::dictionary::Dictionary<Dictionary, T>, i);
            if details.IsConfigurable() {
                return false;
            }
            if level_ == FROZEN
                && (details.kind() == property_kind::kData
                    || IsAccessorInfo(
                        crate::src::objects::dictionary::Dictionary::<Dictionary, T>::ValueAt::<L, N, M>(
                            dict.op_arrow() as *mut crate::src::objects::dictionary::Dictionary<Dictionary, T>,
                            i,
                        ),
                    ))
                && !details.IsReadOnly()
            {
                return false;
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn TestFastPropertiesIntegrityLevel(
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    level_: PropertyAttributes,
) -> bool {
    let descriptors = Map::instance_descriptors(map.op_arrow());
    let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            if Name::IsAnyPrivate(DescriptorArray::GetKey(descriptors.op_arrow(), i).op_arrow()) {
                break 'next;
            }
            let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
            if details.IsConfigurable() {
                return false;
            }
            if level_ == FROZEN
                && (details.kind() == property_kind::kData
                    || IsAccessorInfo(DescriptorArray::GetStrongValue(descriptors.op_arrow(), i)))
                && !details.IsReadOnly()
            {
                return false;
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn TestPropertiesIntegrityLevel(
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    level_: PropertyAttributes,
) -> bool {
    if JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver) {
        return TestFastPropertiesIntegrityLevel(HeapObject::map(object.op_arrow() as *const HeapObject), level_);
    }
    TestDictionaryPropertiesIntegrityLevel::<
        NameDictionary,
        NameDictionaryShape,
        DirectHandle<Name>,
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        { NameDictionary::kEntryDetailsIndex },
        { NameDictionary::kEntryValueIndex },
    >(JSReceiver::property_dictionary(object.op_arrow() as *const JSReceiver), GetReadOnlyRoots(), level_)
}

pub unsafe fn TestElementsIntegrityLevel(
    isolate: *mut Isolate,
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    level_: PropertyAttributes,
) -> bool {
    let kind = JSObject::GetElementsKind(object.op_arrow());
    if IsDictionaryElementsKind(kind) {
        return TestDictionaryPropertiesIntegrityLevel::<
            NumberDictionary,
            NumberDictionaryShape,
            u32,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
            { NumberDictionary::kEntryDetailsIndex },
            { NumberDictionary::kEntryValueIndex },
        >(
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
                JSObject::elements(object.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            GetReadOnlyRoots(),
            level_,
        );
    }
    if IsTypedArrayOrRabGsabTypedArrayElementsKind(kind) {
        if level_ == FROZEN
            && JSArrayBufferView::byte_length(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArrayBufferView>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) > 0
        {
            // TypedArrays with elements can't be frozen.
            return false;
        }
        return TestPropertiesIntegrityLevel(object, level_);
    }
    if IsFrozenElementsKind(kind) {
        return true;
    }
    if IsSealedElementsKind(kind) && level_ != FROZEN {
        return true;
    }
    if IsNonextensibleElementsKind(kind) && level_ == NONE {
        return true;
    }
    let accessor = ElementsAccessor::ForKind(kind);
    // Only DICTIONARY_ELEMENTS and SLOW_SLOPPY_ARGUMENTS_ELEMENTS have
    // PropertyAttributes so just test if empty
    ((**(accessor as *const *const ElementsAccessor_vtable)).NumberOfElements)(
        accessor,
        isolate,
        rt::same_bytes(object),
    ) == 0
}

pub unsafe fn FastTestIntegrityLevel(
    isolate: *mut Isolate,
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    level_: PropertyAttributes,
) -> bool {
    !Map::is_extensible(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow())
        && TestElementsIntegrityLevel(isolate, object, level_)
        && TestPropertiesIntegrityLevel(object, level_)
}

impl JSObject {
    pub unsafe fn TestIntegrityLevel(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        level_: PropertyAttributes,
    ) -> Maybe<bool> {
        if !IsCustomElementsReceiverMap(HeapObject::map(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
        )) && !Self::HasSloppyArgumentsElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            return v8_Just_T_148_b0ff5::<bool>(FastTestIntegrityLevel(
                isolate,
                object.internal_op_deref_const_6bcd5(),
                level_,
            ));
        }
        GenericTestIntegrityLevel(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Self, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
            level_,
        )
    }

    pub unsafe fn PreventExtensions(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if !Self::HasSloppyArgumentsElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return Self::PreventExtensionsWithTransition::<0>(isolate, object, should_throw);
        }
        if IsAccessCheckNeeded_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                object,
            )
        {
            if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
                return v8_Nothing_135_9b137();
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if !Map::is_extensible(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                iter,
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<Self>(object),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::IsAtEnd(iter) {
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
            return Self::PreventExtensions(
                isolate,
                PrototypeIterator::GetCurrent_PrototypeIterator_ref::<Self>(iter),
                should_throw,
            );
        }
        if Map::has_named_interceptor(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) || Map::has_indexed_interceptor(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            if should_throw == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kCannotPreventExt)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        // Normalize fast elements.
        let dictionary = Self::NormalizeElements(isolate, object);
        // Make sure that we never go back to fast case.
        if dictionary
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_slow_element_dictionary().base.base.base)
        {
            Self::RequireSlowElements(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dictionary.internal_op_deref_const_6bcd5(),
            );
        }
        // Do a map transition, other objects with this map may still
        // be extensible.
        // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
        let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            isolate,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                isolate,
            ),
            c"PreventExtensions".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_is_extensible(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
        Self::MigrateToMap(isolate, object, new_map, 0);
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn IsExtensible(isolate: *mut Isolate, object: DirectHandle<Self>) -> bool {
        if IsAccessCheckNeeded_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                object,
            )
        {
            return true;
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor(
                iter,
                isolate,
                internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<Self>(
                    object.internal_op_deref_const_6bcd5(),
                ),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::IsAtEnd(iter) {
                return false;
            }
            return Map::is_extensible(
                HeapObject::map(PrototypeIterator::GetCurrent::<Self>(iter).op_arrow() as *const HeapObject).op_arrow(),
            );
        }
        Map::is_extensible(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
    }

    pub unsafe fn ReadFromOptionsBag(
        options: DirectHandle<Object>,
        option_name: DirectHandle<String_>,
        isolate: *mut Isolate,
    ) -> MaybeDirectHandle<Object> {
        if IsJSReceiver(options.internal_op_deref_const_1a7e3()) {
            let js_options = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                options,
                SourceLocation::CurrentIfDebug(),
            );
            return MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                js_options,
                DirectHandle::<Name>::new_T_669::<String_>(option_name),
            ));
        }
        MaybeDirectHandle::<Object>::new_T_263::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }

    pub unsafe fn ApplyAttributesToDictionary_GlobalDictionary(
        isolate: *mut Isolate,
        roots: ReadOnlyRoots,
        dictionary: DirectHandle<GlobalDictionary>,
        attributes: PropertyAttributes,
    ) {
        let mut range_1 = HashTableBase::IterateEntries(
            dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut k = Tagged_Object::new();
                if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_636b0(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>, roots, i, &raw mut k) {
                    break 'next;
                }
                if Object::FilterKey(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details =
                    Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_DetailsAt_InternalIndex_8087a(
                        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                        i,
                    );
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes & READ_ONLY) as i32 != 0 && details.kind() == property_kind::kAccessor {
                    let v =
                        GlobalDictionary::ValueAt(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
                    if IsAccessorPair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.CopyAddAttributes(PropertyAttributesFromInt(attrs));
                Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_26c50(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>, i, details);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ApplyAttributesToDictionary<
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
    ) {
        let mut range_1 = HashTableBase::IterateEntries(
            dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut k = Tagged_Object::new();
                if !HashTable::<Dictionary, T>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b::<
                    U,
                    N,
                    M,
                >(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Dictionary, T>,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                if Object::FilterKey(k, ALL_PROPERTIES) {
                    break 'next;
                }
                let mut details = crate::src::objects::dictionary::Dictionary::<Dictionary, T>::internal_DetailsAt_InternalIndex_247d1::<U, K, N, M>(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut crate::src::objects::dictionary::Dictionary<Dictionary, T>, i);
                let mut attrs = attributes as i32;
                // READ_ONLY is an invalid attribute for JS setters/getters.
                if (attributes & READ_ONLY) as i32 != 0 && details.kind() == property_kind::kAccessor {
                    let v = crate::src::objects::dictionary::Dictionary::<Dictionary, T>::ValueAt::<L, N, M>(
                        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut crate::src::objects::dictionary::Dictionary<Dictionary, T>,
                        i,
                    );
                    if IsAccessorPair(v) {
                        attrs &= !(READ_ONLY as i32);
                    }
                }
                details = details.CopyAddAttributes(PropertyAttributesFromInt(attrs));
                crate::src::objects::dictionary::Dictionary::<Dictionary, T>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<U, K, N, M>(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut crate::src::objects::dictionary::Dictionary<Dictionary, T>, i, details);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    /// Helper for fast versions of preventExtensions, seal, and freeze.
    /// attrs is one of NONE, SEALED, or FROZEN (depending on the operation).
    pub unsafe fn PreventExtensionsWithTransition<const ATTRS: u32>(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        // Sealing/freezing sloppy arguments or namespace objects should be handled
        // elsewhere.
        if IsAccessCheckNeeded_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                object,
            )
        {
            if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
                return v8_Nothing_135_9b137();
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if ATTRS == NONE
            && !Map::is_extensible(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            )
        {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let old_elements_kind = Map::elements_kind(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        );
        if IsFrozenElementsKind(old_elements_kind) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        if ATTRS != FROZEN && IsSealedElementsKind(old_elements_kind) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                iter,
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<Self>(object),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::IsAtEnd(iter) {
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
            return Self::PreventExtensionsWithTransition::<ATTRS>(
                isolate,
                PrototypeIterator::GetCurrent_PrototypeIterator_ref::<Self>(iter),
                should_throw,
            );
        }
        if Map::has_named_interceptor(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) || Map::has_indexed_interceptor(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) || (Self::HasTypedArrayOrRabGsabTypedArrayElements(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) && JSArrayBufferView::IsVariableLength(
            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSTypedArray>(
                object.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const JSArrayBufferView,
        )) {
            let mut message = message_template::kNone;
            match ATTRS as PropertyAttributes {
                NONE => {
                    message = message_template::kCannotPreventExt;
                }
                SEALED => {
                    message = message_template::kCannotSeal;
                }
                FROZEN => {
                    message = message_template::kCannotFreeze;
                }
                _ => {}
            }
            if should_throw == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        let transition_marker: DirectHandle<Symbol> = if ATTRS == NONE {
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_nonextensible_symbol_86afb(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        } else if ATTRS == SEALED {
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_sealed_symbol_699b0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        } else {
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_frozen_symbol_15c70(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        };
        // Currently, there are only have sealed/frozen Object element kinds and
        // Map::MigrateToMap doesn't handle properties' attributes reconfiguring and
        // elements kind change in one go. If seal or freeze with Smi or Double
        // elements kind, we will transition to Object elements kind first to make
        // sure of valid element access.
        match Map::elements_kind(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            PACKED_SMI_ELEMENTS | PACKED_DOUBLE_ELEMENTS => {
                Self::TransitionElementsKind(isolate, object, PACKED_ELEMENTS);
            }
            HOLEY_SMI_ELEMENTS | HOLEY_DOUBLE_ELEMENTS => {
                Self::TransitionElementsKind(isolate, object, HOLEY_ELEMENTS);
            }
            _ => {}
        }
        // Make sure we only use this element dictionary in case we can't transition
        // to sealed, frozen elements kind.
        let mut new_element_dictionary = DirectHandle::<NumberDictionary>::new();
        let mut old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        old_map = Map::Update(isolate, old_map);
        let mut transition_map = DirectHandle::<Map>::new();
        let maybe_transition_map =
            MaybeDirectHandle::<Map>::internal_new_T_271_1b3f5(TransitionsAccessor::SearchSpecial_Isolate_ptr(
                isolate,
                old_map,
                transition_marker.internal_op_deref_const_6bcd5(),
            ));
        if maybe_transition_map.internal_ToHandle_T_const_282_87837(&raw mut transition_map) {
            if !Map::has_any_nonextensible_elements(
                transition_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ) {
                new_element_dictionary = CreateElementDictionary(isolate, object);
            }
            Self::MigrateToMap(isolate, object, transition_map, 0);
        } else if TransitionsAccessor::CanHaveMoreTransitions(isolate, old_map) {
            // Create a new descriptor array with the appropriate property attributes
            let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyForPreventExtensions(
                isolate,
                old_map,
                ATTRS,
                transition_marker,
                c"CopyForPreventExtensions".as_ptr(),
                false,
            ));
            if !Map::has_any_nonextensible_elements(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                new_element_dictionary = CreateElementDictionary(isolate, object);
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
        } else {
            // Slow path: need to normalize properties for safety
            Self::NormalizeProperties(isolate, object, CLEAR_INOBJECT_PROPERTIES, 0, c"SlowPreventExtensions".as_ptr());
            // Create a new map, since other objects with this map may be extensible.
            // TODO(adamk): Extend the NormalizedMapCache to handle non-extensible maps.
            let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
                isolate,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                    isolate,
                ),
                c"SlowCopyForPreventExtensions".as_ptr(),
                SPECIAL_TRANSITION,
            ));
            Map::set_is_extensible(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
            new_element_dictionary = CreateElementDictionary(isolate, object);
            if !new_element_dictionary.is_null() {
                let new_kind: ElementsKind = if IsStringWrapperElementsKind(Map::elements_kind(
                    old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )) {
                    SLOW_STRING_WRAPPER_ELEMENTS
                } else {
                    DICTIONARY_ELEMENTS
                };
                Map::set_elements_kind(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), new_kind);
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
            if ATTRS != NONE {
                let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
                if IsJSGlobalObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
                    let dictionary = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(
                        JSGlobalObject::global_dictionary(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSGlobalObject>(
                                object.internal_op_deref_const_6bcd5(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            kAcquireLoad,
                        ),
                        isolate,
                    );
                    Self::ApplyAttributesToDictionary_GlobalDictionary(isolate, roots, dictionary, ATTRS);
                } else {
                    let dictionary = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
                        JSReceiver::property_dictionary(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                        ),
                        isolate,
                    );
                    Self::ApplyAttributesToDictionary::<
                        NameDictionary,
                        NameDictionaryShape,
                        DirectHandle<Name>,
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                        { NameDictionary::kEntryDetailsIndex },
                        { NameDictionary::kEntryValueIndex },
                    >(isolate, roots, dictionary, ATTRS);
                }
            }
        }
        if Map::has_any_nonextensible_elements(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        // PreventExtensions works without modifications to typed array elements if
        // the typed array is fixed length; see
        // https://tc39.es/ecma262/#sec-typedarray-preventextensions. Seal and freeze
        // work only if there are no actual elements, because TypedArray elements
        // cannot be reconfigured; see
        // https://tc39.es/ecma262/#sec-typedarray-defineownproperty.
        if Self::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            if ATTRS != NONE
                && JSTypedArray::GetLength(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSTypedArray>(
                        object.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) > 0
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(
                            Isolate::factory(isolate),
                            if ATTRS == SEALED {
                                message_template::kCannotSealArrayBufferView
                            } else {
                                message_template::kCannotFreezeArrayBufferView
                            },
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        if !new_element_dictionary.is_null() {
            Self::set_elements(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<NumberDictionary>(
                    new_element_dictionary.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_slow_element_dictionary().base.base.base)
        {
            let dictionary = DirectHandle::<NumberDictionary>::internal_new_T_Isolate_ptr_439a9(
                Self::element_dictionary(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            // Make sure we never go back to the fast case
            Self::RequireSlowElements(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dictionary.internal_op_deref_const_6bcd5(),
            );
            if ATTRS != NONE {
                Self::ApplyAttributesToDictionary::<
                    NumberDictionary,
                    NumberDictionaryShape,
                    u32,
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                    { NumberDictionary::kEntryDetailsIndex },
                    { NumberDictionary::kEntryValueIndex },
                >(isolate, ReadOnlyRoots::new_Isolate_ptr(isolate), dictionary, ATTRS);
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// These methods do not perform access checks!
    pub unsafe fn UpdateAllocationSite<const UPDATE_OR_CHECK: i32>(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        to_kind: ElementsKind,
    ) -> bool {
        if !IsJSArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return false;
        }
        let mut raw_site = internal_Tagged_c3d49::<AllocationSite, Tagged_HeapObject>::new();
        if !AllocationSiteCache::Lookup(
            Isolate::allocation_site_cache(isolate),
            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSArray>(
                object.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
            &raw mut raw_site,
        ) {
            return false;
        }
        let site = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AllocationSite>(raw_site, isolate);
        AllocationSite::DigestTransitionFeedback::<UPDATE_OR_CHECK>(isolate, site, to_kind)
    }
}

pub unsafe fn CreateElementDictionary(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
) -> DirectHandle<NumberDictionary> {
    let mut new_element_dictionary = DirectHandle::<NumberDictionary>::new();
    if !JSObject::HasTypedArrayOrRabGsabTypedArrayElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && !JSObject::HasDictionaryElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && !JSObject::HasSlowStringWrapperElements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        let length: u32 = if IsJSArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            Smi::ToUInt(
                JSArray::length(
                    internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSArray>(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                )
                .base,
            )
        } else {
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ))
        };
        new_element_dictionary = if length == 0 {
            DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_empty_slow_element_dictionary_1b9e8(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        } else {
            let this_1 = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            ((**(this_1 as *const *const ElementsAccessor_vtable)).Normalize)(this_1, isolate, rt::same_bytes(object))
        };
    }
    new_element_dictionary
}

impl JSObject {
    /// Access fast-case object properties at index.
    pub unsafe fn FastPropertyAt(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        representation: Representation,
        index: FieldIndex,
    ) -> Handle<JSAny> {
        let raw_value = Handle::<JSAny>::internal_new_T_Isolate_ptr_9baf5(
            Self::RawFastPropertyAt(object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
            isolate,
        );
        Object::WrapForRead_0_Isolate(isolate, raw_value, representation)
    }

    /// Access property in dictionary mode object at the given dictionary index.
    pub unsafe fn DictionaryPropertyAt_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        dict_index: InternalIndex,
    ) -> Handle<Object> {
        let dict = JSReceiver::property_dictionary(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        );
        handle_Object(
            Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                { NameDictionary::kEntryValueIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(dict.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, dict_index),
            isolate,
        )
    }

    /// Same as above, but it will return {} if we would be reading out of the
    /// bounds of the object or if the dictionary is pending allocation. Use this
    /// version for concurrent access.
    pub unsafe fn DictionaryPropertyAt(
        object: DirectHandle<Self>,
        dict_index: InternalIndex,
        heap: *mut Heap,
    ) -> __Cr_optional_15d95<Tagged_Object> {
        let backing_store = JSReceiver::raw_properties_or_hash_RelaxedLoadTag(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver,
            kRelaxedLoad,
        );
        if !HeapObject::IsHeapObject_0a81(backing_store) {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        if Heap::IsPendingAllocation_Tagged_HeapObject(
            heap,
            internal_Cast_T_SourceLocation_520_a53cd::<Union_Smi_b316>(backing_store, SourceLocation::CurrentIfDebug()),
        ) {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        if !IsPropertyDictionary(backing_store.base) {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        let mut maybe_obj = Dictionary::<NameDictionary, NameDictionaryShape>::TryValueAt::<
            { NameDictionary::kEntryValueIndex },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_b316, NameDictionary>(
                backing_store,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
            dict_index,
        );
        if !maybe_obj.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(
            *__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut maybe_obj),
        )
    }

    /// TODO(cbruni/jkummerow): Consider moving this into elements.cc.
    pub unsafe fn HasEnumerableElements(this: *mut Self) -> bool {
        // TODO(cbruni): cleanup
        let object = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        match Self::GetElementsKind(object.op_arrow()) {
            PACKED_SMI_ELEMENTS
            | PACKED_ELEMENTS
            | PACKED_FROZEN_ELEMENTS
            | PACKED_SEALED_ELEMENTS
            | PACKED_NONEXTENSIBLE_ELEMENTS
            | PACKED_DOUBLE_ELEMENTS => {
                let length: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
                    Smi::ToUInt(
                        JSArray::length(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSArray>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        )
                        .base,
                    )
                } else {
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        Self::elements(object.op_arrow()).op_arrow(),
                    ))
                };
                return length > 0;
            }
            HOLEY_SMI_ELEMENTS
            | HOLEY_FROZEN_ELEMENTS
            | HOLEY_SEALED_ELEMENTS
            | HOLEY_NONEXTENSIBLE_ELEMENTS
            | HOLEY_ELEMENTS => {
                let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    Self::elements(object.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                let length: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
                    Smi::ToUInt(
                        JSArray::length(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSArray>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        )
                        .base,
                    )
                } else {
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        elements.op_arrow() as *const FixedArrayBase,
                    ))
                };
                let isolate = Isolate::Current();
                for i in 0..length {
                    if !FixedArray::is_the_hole(elements.op_arrow(), isolate, i) {
                        return true;
                    }
                }
                return false;
            }
            HOLEY_DOUBLE_ELEMENTS => {
                let length: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
                    Smi::ToUInt(
                        JSArray::length(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSArray>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        )
                        .base,
                    )
                } else {
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        Self::elements(object.op_arrow()).op_arrow(),
                    ))
                };
                // Zero-length arrays would use the empty FixedArray...
                if length == 0 {
                    return false;
                }
                // ...so only cast to FixedDoubleArray otherwise.
                let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    Self::elements(object.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                for i in 0..length {
                    if !FixedDoubleArray::is_the_hole(elements.op_arrow(), i) {
                        return true;
                    }
                }
                return false;
            }
            UINT8_ELEMENTS
            | INT8_ELEMENTS
            | UINT16_ELEMENTS
            | INT16_ELEMENTS
            | UINT32_ELEMENTS
            | INT32_ELEMENTS
            | BIGUINT64_ELEMENTS
            | BIGINT64_ELEMENTS
            | UINT8_CLAMPED_ELEMENTS
            | FLOAT32_ELEMENTS
            | FLOAT64_ELEMENTS
            | FLOAT16_ELEMENTS => {
                let byte_length = JSArrayBufferView::byte_length(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSTypedArray>(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const JSArrayBufferView,
                );
                return byte_length > 0;
            }
            RAB_GSAB_UINT8_ELEMENTS
            | RAB_GSAB_INT8_ELEMENTS
            | RAB_GSAB_UINT16_ELEMENTS
            | RAB_GSAB_INT16_ELEMENTS
            | RAB_GSAB_UINT32_ELEMENTS
            | RAB_GSAB_INT32_ELEMENTS
            | RAB_GSAB_BIGUINT64_ELEMENTS
            | RAB_GSAB_BIGINT64_ELEMENTS
            | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | RAB_GSAB_FLOAT32_ELEMENTS
            | RAB_GSAB_FLOAT64_ELEMENTS
            | RAB_GSAB_FLOAT16_ELEMENTS => {
                let length = JSTypedArray::GetLength(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSTypedArray>(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                );
                return length > 0;
            }
            DICTIONARY_ELEMENTS => {
                let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
                    Self::elements(object.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                return Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_NumberOfEnumerableProperties_38561::<u32, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }, { NumberDictionary::kEntryDetailsIndex }>(elements.op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>) > 0;
            }
            FAST_SLOPPY_ARGUMENTS_ELEMENTS | SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
                // We're approximating non-empty arguments objects here.
                return true;
            }
            FAST_STRING_WRAPPER_ELEMENTS | SLOW_STRING_WRAPPER_ELEMENTS => {
                if String_::length(
                    internal_Cast_T_SourceLocation_520_7b03b::<JSAny, String_>(
                        JSPrimitiveWrapper::value(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSPrimitiveWrapper>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) > 0
                {
                    return true;
                }
                return *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    Self::elements(object.op_arrow()).op_arrow(),
                )) > 0;
            }
            WASM_ARRAY_ELEMENTS => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            NO_ELEMENTS => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_DirectHandle(key, isolate, name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *key,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        Self::DefineOwnAccessorIgnoreAttributes(it, getter, setter, attributes)
    }

    pub unsafe fn DefineOwnAccessorIgnoreAttributes(
        it: *mut LookupIterator,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = LookupIterator::isolate(it);
        LookupIterator::UpdateProtector(it, MaybeDirectHandle::<Object>::new(), MaybeDirectHandle::<Object>::new());
        if PerformAccessCheck(it).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let object = internal_Cast_T_SourceLocation_520_cef79::<JSAny, Self>(
            LookupIterator::GetReceiver(it),
            SourceLocation::CurrentIfDebug(),
        );
        // Ignore accessors on typed arrays.
        if LookupIterator::IsElement(it)
            && Self::HasTypedArrayOrRabGsabTypedArrayElements(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
        {
            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    LookupIterator::factory(it) as *mut FactoryBase<Factory>
                ),
            );
        }
        if LookupIterator::TransitionToAccessorProperty(it, getter, setter, attributes).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_263::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }

    /// Defines an AccessorInfo property on the given object.
    pub unsafe fn SetAccessor(
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
        info: DirectHandle<AccessorInfo>,
        attributes: PropertyAttributes,
    ) -> MaybeDirectHandle<Object> {
        let isolate = Isolate::Current();
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_DirectHandle(key, isolate, name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *key,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        // Ignore accessors on typed arrays.
        if LookupIterator::IsElement(it)
            && Self::HasTypedArrayOrRabGsabTypedArrayElements(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
        {
            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    LookupIterator::factory(it) as *mut FactoryBase<Factory>
                ),
            );
        }
        let can_define = Self::CheckIfCanDefineAsConfigurable(
            isolate,
            it,
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(info),
            v8_Nothing_135_f3b17(),
        );
        if can_define.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const can_define) {
            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    LookupIterator::factory(it) as *mut FactoryBase<Factory>
                ),
            );
        }
        if LookupIterator::TransitionToAccessorPair(
            it,
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(info),
            attributes,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::<Object>::new_T_259::<Self>(object)
    }

    /// Check if a data property can be created on the object. It will fail with
    /// an error when it cannot.
    pub unsafe fn CheckIfCanDefineAsConfigurable(
        isolate: *mut Isolate,
        it: *mut LookupIterator,
        value: DirectHandle<Object>,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        // Deal with access checks first.
        if PerformAccessCheck(it).v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        if LookupIterator::IsFound(it) {
            let attributes = JSReceiver::GetPropertyAttributes(it);
            if attributes.v8_IsEmpty_const_ccf13() {
                return v8_Nothing_135_9b137();
            }
            if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const attributes) != ABSENT {
                if (Maybe::<u32>::v8_FromJust_const_fc48b(&raw const attributes) & DONT_DELETE) != 0 {
                    if GetShouldThrow(isolate, should_throw) == kDontThrow {
                        return v8_Just_T_148_b0ff5::<bool>(false);
                    } else {
                        Isolate::Throw(
                            isolate,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                                    Isolate::factory(isolate),
                                    message_template::kRedefineDisallowed,
                                    LookupIterator::GetName(it),
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return v8_Nothing_135_9b137();
                    }
                }
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
            // Property does not exist, check object extensibility.
        }
        if !Self::IsExtensible(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSAny, Self>(
                LookupIterator::GetReceiver(it),
                SourceLocation::CurrentIfDebug(),
            ),
        ) {
            if GetShouldThrow(isolate, should_throw) == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Name>(
                            Isolate::factory(isolate),
                            message_template::kDefineDisallowed,
                            LookupIterator::GetName(it),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn SlowReverseLookup(this: *mut Self, value: Tagged_Object) -> Tagged_Object {
        if JSReceiver::HasFastProperties(this as *const JSReceiver) {
            let descs = Map::instance_descriptors(HeapObject::map(&raw const (*this).base.base).op_arrow());
            let value_is_number = IsNumber(value);
            let mut range_1 = Map::IterateOwnDescriptors(HeapObject::map(&raw const (*this).base.base).op_arrow());
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details = DescriptorArray::GetDetails(descs.op_arrow(), i);
                if details.location() == property_location::kField {
                    let field_index = FieldIndex::ForDetails(HeapObject::map(&raw const (*this).base.base), details);
                    let property = Self::RawFastPropertyAt(this, field_index).base;
                    if field_index.is_double() {
                        if value_is_number
                            && HeapNumber::value(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                                    property,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow(),
                            ) == Object::NumberValue_Tagged_Number(
                                internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
                                    internal_Union_e13b5<Smi, HeapNumber>,
                                >(value, SourceLocation::CurrentIfDebug()),
                            )
                        {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                DescriptorArray::GetKey(descs.op_arrow(), i).base.base,
                            );
                        }
                    } else if property.base.op_eq::<1>(value.base) {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            DescriptorArray::GetKey(descs.op_arrow(), i).base.base,
                        );
                    }
                } else if details.kind() == property_kind::kData {
                    if DescriptorArray::GetStrongValue(descs.op_arrow(), i).base.op_eq::<1>(value.base) {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            DescriptorArray::GetKey(descs.op_arrow(), i).base.base,
                        );
                    }
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
            Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base)
        } else if Is_JSGlobalObject(&raw const (*this).base.base) {
            Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_SlowReverseLookup_Tagged_Object_b2ce9(
                JSGlobalObject::global_dictionary(
                    Cast_569::<Self, JSGlobalObject>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                    kAcquireLoad,
                )
                .op_arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                value,
            )
        } else {
            Dictionary::<NameDictionary, NameDictionaryShape>::internal_SlowReverseLookup_Tagged_Object_366e5::<
                DirectHandle<Name>,
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                { NameDictionary::kEntryValueIndex },
            >(
                JSReceiver::property_dictionary(this as *const JSReceiver).op_arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                value,
            )
        }
    }

    /// To be passed to PrototypeUsers::Compact.
    pub unsafe fn PrototypeRegistryCompactionCallback(value: Tagged_HeapObject, old_index: i32, new_index: i32) {
        let map =
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(value, SourceLocation::CurrentIfDebug());
        let proto_info = internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_4234, PrototypeInfo>(
            Map::prototype_info(map.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        PrototypeInfo::set_registry_slot(proto_info.op_arrow(), new_index);
    }

    pub unsafe fn MakePrototypesFast(
        receiver: DirectHandle<Object>,
        where_to_start: WhereToStart,
        isolate: *mut Isolate,
    ) {
        if !IsJSReceiver(receiver.internal_op_deref_const_1a7e3()) {
            return;
        }
        {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                iter,
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                    receiver,
                    SourceLocation::CurrentIfDebug(),
                ),
                where_to_start,
                PrototypeIterator::END_AT_NULL,
            );
            while !PrototypeIterator::IsAtEnd(iter) {
                'next: {
                    let current = DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(
                        PrototypeIterator::GetCurrent_PrototypeIterator_ref::<internal_Union_e13b5<JSReceiver, Null>>(
                            iter,
                        ),
                    );
                    if IsWasmObject(current.internal_op_deref_const_1a7e3()) {
                        break 'next;
                    }
                    if !IsJSObjectThatCanBeTrackedAsPrototype(current.internal_op_deref_const_1a7e3()) {
                        return;
                    }
                    let current_obj = internal_Cast_T_SourceLocation_520_cef79::<Object, Self>(
                        current,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let current_map = HeapObject::map(
                        current_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                    );
                    if Map::is_prototype_map(current_map.op_arrow()) {
                        // If the map is already marked as should be fast, we're done. Its
                        // prototypes will have been marked already as well.
                        if Map::should_be_fast_prototype_map(current_map.op_arrow()) {
                            return;
                        }
                        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(current_map, isolate);
                        Map::SetShouldBeFastPrototypeMap(map, true, isolate);
                        Self::OptimizeAsPrototype(current_obj, true);
                    }
                }
                PrototypeIterator::Advance(iter);
            }
        }
    }
}

pub unsafe fn PrototypeBenefitsFromNormalization(object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) -> bool {
    if !JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver) {
        return false;
    }
    if IsJSGlobalProxy_Tagged_HeapObject(object.base) {
        return false;
    }
    // TODO(v8:11248) make bootstrapper create dict mode prototypes, too?
    if Bootstrapper::IsActive(Isolate::bootstrapper(Isolate::Current())) {
        return false;
    }
    !Map::is_prototype_map(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow())
        || !Map::should_be_fast_prototype_map(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow())
}

impl JSObject {
    pub unsafe fn OptimizeAsPrototype(object: DirectHandle<Self>, enable_setup_mode: bool) {
        if IsJSGlobalObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return;
        }
        let isolate = Isolate::Current();
        let mut closure_info = DirectHandle::<PrototypeSharedClosureInfo>::new();
        if (*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            let mut tagged_closure_info = internal_Tagged_c3d49::<PrototypeSharedClosureInfo, Tagged_HeapObject>::new();
            if Map::TryGetPrototypeSharedClosureInfo(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
                &raw mut tagged_closure_info,
            ) {
                closure_info = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<PrototypeSharedClosureInfo>(
                    tagged_closure_info,
                    isolate,
                );
            }
        }
        if Map::is_prototype_map(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            if enable_setup_mode && PrototypeBenefitsFromNormalization(object.internal_op_deref_const_6bcd5()) {
                // This is the only way PrototypeBenefitsFromNormalization can be true:
                // First normalize to ensure all JSFunctions are DATA_CONSTANT.
                let kUseCache = true;
                Self::NormalizeProperties_bool(
                    isolate,
                    object,
                    KEEP_INOBJECT_PROPERTIES,
                    0,
                    kUseCache,
                    c"NormalizeAsPrototype".as_ptr(),
                );
            }
            if Map::should_be_fast_prototype_map(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ) && !JSReceiver::HasFastProperties(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ) {
                Self::MigrateSlowToFast(object, 0, c"OptimizeAsPrototype".as_ptr());
            }
        } else {
            let new_map: DirectHandle<Map> = if enable_setup_mode
                && PrototypeBenefitsFromNormalization(object.internal_op_deref_const_6bcd5())
            {
                // First normalize to ensure all JSFunctions are DATA_CONSTANT. Don't use
                // the cache, since we're going to use the normalized version directly,
                // without making a copy.
                let kUseCache = false;
                Self::NormalizeProperties_bool(
                    isolate,
                    object,
                    KEEP_INOBJECT_PROPERTIES,
                    0,
                    kUseCache,
                    c"NormalizeAndCopyAsPrototype".as_ptr(),
                );
                // A new map was created.
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                    isolate,
                )
            } else {
                DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
                    isolate,
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                        HeapObject::map(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ),
                        isolate,
                    ),
                    c"CopyAsPrototype".as_ptr(),
                    SPECIAL_TRANSITION,
                ))
            };
            Map::set_is_prototype_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
            // Replace the pointer to the exact constructor with the Object function
            // from the same context if undetectable from JS. This is to avoid keeping
            // memory alive unnecessarily.
            let maybe_constructor =
                Map::GetConstructorRaw(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if IsJSFunction(maybe_constructor) {
                let constructor = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                    maybe_constructor,
                    SourceLocation::CurrentIfDebug(),
                );
                if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(constructor.op_arrow()).op_arrow()) {
                    let context = JSFunction::native_context(constructor.op_arrow());
                    let object_function = Context::object_function(context.op_arrow() as *const Context);
                    Map::SetConstructor(
                        new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(object_function.base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
            Self::MigrateToMap(isolate, object, new_map, 0);
        }
        if (*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            if !closure_info.is_null() {
                let mut proto_info = internal_Tagged_c3d49::<PrototypeInfo, Tagged_HeapObject>::new();
                if TryCast_PrototypeInfo_7a39(
                    Map::prototype_info(
                        HeapObject::map(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        )
                        .op_arrow(),
                    ),
                    &raw mut proto_info,
                ) {
                    PrototypeInfo::set_prototype_shared_closure_info(
                        proto_info.op_arrow(),
                        Tagged_faf3::internal_new_T_674_418ab::<PrototypeSharedClosureInfo>(
                            closure_info.internal_op_deref_const_6bcd5(),
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
    }

    pub unsafe fn ReoptimizeIfPrototype(object: DirectHandle<Self>) {
        let map = HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        if !Map::is_prototype_map(map.op_arrow()) {
            return;
        }
        if !Map::should_be_fast_prototype_map(map.op_arrow()) {
            return;
        }
        Self::OptimizeAsPrototype(object, true);
    }

    pub unsafe fn LazyRegisterPrototypeUser(user: DirectHandle<Map>, isolate: *mut Isolate) {
        // Contract: In line with InvalidatePrototypeChains()'s requirements,
        // leaf maps don't need to register as users, only prototypes do.

        let mut current_user = user;
        let mut current_user_info = Map::GetOrCreatePrototypeInfo(user, isolate);
        let mut iter = PrototypeIterator::new_DirectHandle_Map(isolate, user, PrototypeIterator::END_AT_NULL);
        'outer: while !PrototypeIterator::IsAtEnd(&raw const iter) {
            'next: {
                // Walk up the prototype chain as far as links haven't been registered yet.
                if PrototypeInfo::registry_slot(current_user_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    != PrototypeInfo::UNREGISTERED
                {
                    break 'outer;
                }
                let maybe_proto = DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(
                    PrototypeIterator::GetCurrent_PrototypeIterator_ref::<internal_Union_e13b5<JSReceiver, Null>>(
                        &raw const iter,
                    ),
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
                if !IsAnyObjectThatCanBeTrackedAsPrototype(maybe_proto.internal_op_deref_const_1a7e3()) {
                    break 'next;
                }
                let proto = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                    maybe_proto,
                    SourceLocation::CurrentIfDebug(),
                );
                let proto_info = Map::GetOrCreatePrototypeInfo_DirectHandle_JSReceiver(proto, isolate);
                let maybe_registry = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                    PrototypeInfo::prototype_users(proto_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .base,
                    isolate,
                );
                let registry: Handle<WeakArrayList> =
                    if HeapObject::IsSmi_Object(maybe_registry.internal_op_deref_const_2e33d()) {
                        Handle::<WeakArrayList>::new_T_172::<ReadOnly<WeakArrayList>>(
                            internal_handle_T_Isolate_ptr_72_9e799::<WeakArrayList>(
                                ReadOnlyRoots::new(Isolate::heap(isolate)).empty_weak_array_list(),
                                isolate,
                            ),
                        )
                    } else {
                        internal_Cast_T_SourceLocation_520_d4b93::<Object, WeakArrayList>(
                            maybe_registry,
                            SourceLocation::CurrentIfDebug(),
                        )
                    };
                let mut slot: i32 = 0;
                let new_array = PrototypeUsers::Add(isolate, registry, current_user, &raw mut slot);
                PrototypeInfo::set_registry_slot(
                    current_user_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    slot,
                );
                if !maybe_registry.base.is_identical_to(new_array.base) {
                    PrototypeInfo::set_prototype_users(
                        proto_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        Tagged_Union_Smi_WeakArrayList::internal_new_T_674_97d97::<WeakArrayList>(
                            new_array.internal_op_deref_const_a21ff(),
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                }
                if (*v8_flags.p()).trace_prototype_users.to_bool() {
                    PrintF(
                        c"Registering %p as a user of prototype %p (map=%p).\n".as_ptr(),
                        rt::va!(
                            HeapObject::ptr(
                                current_user.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ) as *mut rt::c_void,
                            HeapObject::ptr(
                                proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ) as *mut rt::c_void,
                            HeapObject::map(
                                proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            )
                            .base
                            .base
                            .ptr() as *mut rt::c_void
                        ),
                    );
                }
                current_user = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                    isolate,
                );
                current_user_info = proto_info;
            }
            PrototypeIterator::Advance(&raw mut iter);
        }
    }

    /// Can be called regardless of whether |user| was actually registered with
    /// |prototype|. Returns true when there was a registration.
    /// static
    pub unsafe fn UnregisterPrototypeUser(user: DirectHandle<Map>, isolate: *mut Isolate) -> bool {
        // If it doesn't have a PrototypeInfo, it was never registered.
        if !Map::has_prototype_info(user.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        // If it had no prototype before, see if it had users that might expect
        // registration.
        if !IsAnyObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(
            Map::prototype(user.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let users = PrototypeInfo::prototype_users(
                internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_4234, PrototypeInfo>(
                    Map::prototype_info(user.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base;
            return IsWeakArrayList(users);
        }
        let prototype = DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSReceiver>(
                Map::prototype(user.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let user_info = Map::GetOrCreatePrototypeInfo(user, isolate);
        let slot = PrototypeInfo::registry_slot(user_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if slot == PrototypeInfo::UNREGISTERED {
            return false;
        }
        let maybe_proto_info = Map::prototype_info(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
        .base;
        // User knows its registry slot, prototype info and user registry must exist.
        let proto_info = DirectHandle::<PrototypeInfo>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<PrototypeInfo>(
                maybe_proto_info,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let prototype_users = DirectHandle::<WeakArrayList>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, WeakArrayList>, WeakArrayList>(
                PrototypeInfo::prototype_users(proto_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        PrototypeUsers::MarkSlotEmpty(prototype_users.internal_op_deref_const_6bcd5(), slot);
        if (*v8_flags.p()).trace_prototype_users.to_bool() {
            PrintF(
                c"Unregistering %p as a user of prototype %p.\n".as_ptr(),
                rt::va!(
                    HeapObject::ptr(user.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        as *mut rt::c_void,
                    HeapObject::ptr(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        as *mut rt::c_void
                ),
            );
        }
        true
    }
}

/// This function must be kept in sync with
/// AccessorAssembler::InvalidateValidityCellIfPrototype() which does pre-checks
/// before jumping here.
pub unsafe fn InvalidateOnePrototypeValidityCellInternal(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
    if (*v8_flags.p()).trace_prototype_users.to_bool() {
        PrintF(c"Invalidating prototype map %p 's cell\n".as_ptr(), rt::va!(map.base.base.ptr() as *mut rt::c_void));
    }
    let maybe_cell = Map::prototype_validity_cell(map.op_arrow(), kRelaxedLoad).base;
    if maybe_cell.base.op_ne::<1>(Map::kNoValidityCellSentinel.base) {
        // Just set the value; the cell will be replaced lazily.
        let cell =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(maybe_cell, SourceLocation::CurrentIfDebug());
        if Cell::maybe_value(cell.op_arrow()).base.op_ne::<0>(Map::kPrototypeChainInvalid.base) {
            Cell::set_maybe_value(
                cell.op_arrow(),
                Tagged_MaybeObject::new_Tagged_ClearedWeakValue(Map::kPrototypeChainInvalid),
                SKIP_WRITE_BARRIER,
            );
        }
    }
    let mut prototype_info = internal_Tagged_c3d49::<PrototypeInfo, Tagged_HeapObject>::new();
    if Map::TryGetPrototypeInfo(map.op_arrow(), &raw mut prototype_info) {
        PrototypeInfo::set_prototype_chain_enum_cache(
            prototype_info.op_arrow(),
            internal_Tagged_351e1::<Union_Smi_FixedArray_Undefined, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(
                Smi::zero(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // Previously created non-existent data handlers might no longer be valid,
        // ensure they are re-created if necessary.
        for i in 0..PrototypeInfo::kCachedHandlerCount as i32 {
            PrototypeInfo::set_cached_handler(
                prototype_info.op_arrow(),
                i,
                Tagged_Union_Smi_LoadHandler::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
                SKIP_WRITE_BARRIER,
            );
        }
    }
    // We may inline accesses to constants stored in dictionary mode prototypes in
    // optimized code. When doing so, we install dependencies of group
    // |kPrototypeCheckGroup| on each prototype between the receiver's immediate
    // prototype and the holder of the constant property. This dependency is used
    // both to detect changes to the constant value itself, and other changes to
    // the prototype chain that invalidate the access to the given property from
    // the given receiver (like adding the property to another prototype between
    // the receiver and the (previous) holder). This works by de-opting this group
    // whenever the validity cell would be invalidated. However, the actual value
    // of the validity cell is not used. Therefore, we always trigger the de-opt
    // here, even if the cell was already invalid.
}

pub unsafe fn InvalidatePrototypeChainsInternal(mut map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
    // We handle linear prototype chains by looping, and multiple children
    // by recursion, in order to reduce the likelihood of running into stack
    // overflows. So, conceptually, the outer loop iterates the depth of the
    // prototype tree, and the inner loop iterates the breadth of a node.
    let mut next_map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
    while !map.base.is_null() {
        InvalidateOnePrototypeValidityCellInternal(map);
        let mut proto_info = internal_Tagged_c3d49::<PrototypeInfo, Tagged_HeapObject>::new();
        if !Map::TryGetPrototypeInfo(map.op_arrow(), &raw mut proto_info) {
            return;
        }
        if !IsWeakArrayList(PrototypeInfo::prototype_users(proto_info.op_arrow()).base) {
            return;
        }
        let prototype_users =
            internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, WeakArrayList>, WeakArrayList>(
                PrototypeInfo::prototype_users(proto_info.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
        let prototype_users_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            prototype_users.op_arrow(),
        ));
        // For now, only maps register themselves as users.
        for i in PrototypeUsers::kFirstIndex as u32..prototype_users_len {
            let mut heap_object = Tagged_HeapObject::new();
            if WeakArrayList::Get(prototype_users.op_arrow(), i)
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
                && IsMap_Tagged_HeapObject(heap_object)
            {
                // Walk the prototype chain (backwards, towards leaf objects) if
                // necessary.
                if next_map.base.is_null() {
                    next_map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                        heap_object,
                        SourceLocation::CurrentIfDebug(),
                    );
                } else {
                    InvalidatePrototypeChainsInternal(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                        heap_object,
                        SourceLocation::CurrentIfDebug(),
                    ));
                }
            }
        }
        map = next_map;
        next_map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
    }
}

impl JSObject {
    pub unsafe fn InvalidatePrototypeChains(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        InvalidatePrototypeChainsInternal(map);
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
    pub unsafe fn InvalidatePrototypeValidityCell(global: internal_Tagged_c3d49<JSGlobalObject, Tagged_HeapObject>) {
        InvalidateOnePrototypeValidityCellInternal(HeapObject::map(global.op_arrow() as *const HeapObject));
    }

    /// Set the object's prototype (only JSReceiver and null are allowed values).
    pub unsafe fn SetPrototype(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        value_obj: DirectHandle<Object>,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if from_javascript {
            if IsAccessCheckNeeded_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
                && !Isolate::MayAccess(
                    isolate,
                    DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                    object,
                )
            {
                if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
                    return v8_Nothing_135_9b137();
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        // Silently ignore the change if value is not a JSReceiver or null.
        // SpiderMonkey behaves this way.
        let mut value = DirectHandle_JSPrototype::new();
        if !TryCast_JSPrototype_Object_DirectHandle(value_obj, &raw mut value) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let mut all_extensible = Map::is_extensible(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        );
        let mut real_receiver = object;
        if from_javascript {
            // Find the first object in the chain whose prototype object is not
            // hidden.
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                iter,
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<Self>(real_receiver),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NON_HIDDEN,
            );
            while !PrototypeIterator::IsAtEnd(iter) {
                // Casting to JSObject is fine because hidden prototypes are never
                // JSProxies.
                real_receiver = PrototypeIterator::GetCurrent_PrototypeIterator_ref::<Self>(iter);
                PrototypeIterator::Advance(iter);
                all_extensible = all_extensible
                    && Map::is_extensible(
                        HeapObject::map(
                            real_receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        )
                        .op_arrow(),
                    );
            }
        }
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(real_receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        // Nothing to do if prototype is already set.
        if Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_eq::<1>(value.internal_op_deref_const_5a375().base.base)
        {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let immutable_proto = Map::is_immutable_proto(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if immutable_proto {
            let msg: DirectHandle<Object> = if IsJSObjectPrototype(object.internal_op_deref_const_6bcd5().base) {
                // is [[Object.prototype]]
                DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_Object_prototype_string_cbbeb(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            } else {
                DirectHandle::<Object>::new_T_669::<Self>(object)
            };
            if should_throw == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                            Isolate::factory(isolate),
                            message_template::kImmutablePrototypeSet,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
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
            if should_throw == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<Self>(
                            Isolate::factory(isolate),
                            message_template::kNonExtensibleProto,
                            object,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        // Before we can set the prototype we need to be sure prototype cycles are
        // prevented.  It is sufficient to validate that the receiver is not in the
        // new prototype chain.
        let mut receiver = internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::new();
        if TryCast_JSReceiver_JSPrototype_Tagged(value.internal_op_deref_const_5a375(), &raw mut receiver) {
            {
                rt::local!(iter, PrototypeIterator);
                PrototypeIterator::ctor(iter, isolate, receiver, kStartAtReceiver, PrototypeIterator::END_AT_NULL);
                while !PrototypeIterator::IsAtEnd(iter) {
                    if PrototypeIterator::GetCurrent::<JSReceiver>(iter)
                        .base
                        .base
                        .op_eq::<1>(object.internal_op_deref_const_6bcd5().base.base)
                    {
                        // Cycle detected.
                        if should_throw == kDontThrow {
                            return v8_Just_T_148_b0ff5::<bool>(false);
                        } else {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kCyclicProto)
                                        .internal_op_deref_const_a21ff()
                                        .base
                                        .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return v8_Nothing_135_9b137();
                        }
                    }
                    PrototypeIterator::Advance(iter);
                }
            }
        }
        // Set the new prototype of the object.

        Isolate::UpdateProtectorsOnSetPrototype(
            isolate,
            real_receiver,
            DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(value),
        );
        let new_map: DirectHandle<Map> = {
            rt::local!(t_1, MapUpdater);
            MapUpdater::ctor(t_1, isolate, map);
            DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ApplyPrototypeTransition(t_1, value))
        };
        Self::MigrateToMap(isolate, real_receiver, new_map, 0);
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// Makes the object prototype immutable
    /// Never called from JavaScript
    pub unsafe fn SetImmutableProto(isolate: *mut Isolate, object: DirectHandle<Self>) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        // Nothing to do if prototype is already set.
        if Map::is_immutable_proto(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return;
        }
        let new_map = Map::TransitionToImmutableProto(isolate, map);
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            new_map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
    }

    pub unsafe fn EnsureCanContainElements(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        args: *mut Arguments<1>,
        arg_count: u32,
        mode: EnsureElementsMode,
    ) {
        Self::EnsureCanContainElements_FullObjectSlot(
            isolate,
            object,
            FullObjectSlot::new_usize_ptr((*args).address_of_arg_at(0)),
            arg_count,
            mode,
        );
    }

    pub unsafe fn ValidateElements(isolate: *mut Isolate, object: internal_Tagged_c3d49<Self, Tagged_HeapObject>) {}

    /// Would we convert a fast elements array to dictionary mode given
    /// an access at key?
    pub unsafe fn WouldConvertToSlowElements(this: *mut Self, index: u32) -> bool {
        if !Self::HasFastElements(this) {
            return false;
        }
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::elements(this).op_arrow(),
        ));
        let mut new_capacity: u32 = 0;
        ShouldConvertToSlowElements_Tagged_JSObject(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            capacity,
            index,
            &raw mut new_capacity,
        )
    }
}

pub unsafe fn ShouldConvertToFastElements(
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    dictionary: internal_Tagged_c3d49<NumberDictionary, Tagged_HeapObject>,
    index: u32,
    new_capacity: *mut u32,
) -> bool {
    // If properties with non-standard attributes or accessors were added, we
    // cannot go back to fast elements.
    if NumberDictionary::requires_slow_elements(dictionary.op_arrow()) {
        return false;
    }
    // Adding a property with this index will require slow elements.
    if index >= Smi::kMaxValue as u32 {
        return false;
    }
    if IsJSArray_Tagged_HeapObject(object.base) {
        let length = JSArray::length(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(object, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
        .base;
        if !IsSmi_Tagged_Object(length) {
            return false;
        }
        *new_capacity = Smi::ToInt(length) as u32;
    } else if IsJSArgumentsObject_Tagged_HeapObject(object.base) {
        return false;
    } else {
        *new_capacity = NumberDictionary::max_number_key(dictionary.op_arrow()).wrapping_add(1);
    }
    *new_capacity = index.wrapping_add(1).max(*new_capacity);
    let dictionary_size = HashTableBase::Capacity(dictionary.op_arrow() as *const HashTableBase)
        .wrapping_mul(HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 as u32);
    // Turn fast if the dictionary only saves 50% space.
    2u32.wrapping_mul(dictionary_size) >= *new_capacity
}

pub unsafe fn BestFittingFastElementsKind(object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) -> ElementsKind {
    if !Map::CanHaveFastTransitionableElementsKind(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()) {
        return HOLEY_ELEMENTS;
    }
    if JSObject::HasSloppyArgumentsElements(object.op_arrow()) {
        return FAST_SLOPPY_ARGUMENTS_ELEMENTS;
    }
    if JSObject::HasStringWrapperElements(object.op_arrow()) {
        return FAST_STRING_WRAPPER_ELEMENTS;
    }
    let dictionary = JSObject::element_dictionary(object.op_arrow());
    let mut kind = HOLEY_SMI_ELEMENTS;
    let mut range_1 = HashTableBase::IterateEntries(dictionary.op_arrow() as *const HashTableBase);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable::<NumberDictionary, NumberDictionaryShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b::<u32, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.op_arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>, GetReadOnlyRoots(), i, &raw mut key) {
                break 'next;
            }
            if IsNumber(key) {
                let value = Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAt::<
                    { NumberDictionary::kEntryValueIndex },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                >(
                    dictionary.op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, i
                );
                if !IsNumber(value) {
                    return HOLEY_ELEMENTS;
                }
                if !IsSmi_Tagged_Object(value) {
                    if !(*v8_flags.p()).unbox_double_arrays.to_bool() {
                        return HOLEY_ELEMENTS;
                    }
                    kind = HOLEY_DOUBLE_ELEMENTS;
                }
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    kind
}

impl JSObject {
    pub unsafe fn AddDataElement(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        index: u32,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> Maybe<bool> {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        let mut old_length: u32 = 0;
        let mut new_capacity: u32 = 0;
        if IsJSArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            rt::check!(
                Object::ToArrayLength(
                    JSArray::length(
                        internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSArray>(
                            object.internal_op_deref_const_6bcd5(),
                            SourceLocation::CurrentIfDebug()
                        )
                        .op_arrow()
                    )
                    .base,
                    &raw mut old_length
                ),
                V8_Fatal,
                c"Object::ToArrayLength(Cast<JSArray>(*object)->length(), &old_length)"
            );
        }
        let mut kind = Self::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut elements = Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut dictionary_kind = DICTIONARY_ELEMENTS;
        if IsSloppyArgumentsElementsKind(kind) {
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_op_assign_T_758_32ee9::<
                internal_Union_e13b5<FixedArray, NumberDictionary>,
            >(
                &raw mut elements,
                SloppyArgumentsElements::arguments(
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, SloppyArgumentsElements>(
                        elements,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
            dictionary_kind = SLOW_SLOPPY_ARGUMENTS_ELEMENTS;
        } else if IsStringWrapperElementsKind(kind) {
            dictionary_kind = SLOW_STRING_WRAPPER_ELEMENTS;
        }
        if attributes != NONE {
            kind = dictionary_kind;
        } else if IsNumberDictionary_Tagged_HeapObject(elements.base) {
            kind = if ShouldConvertToFastElements(
                object.internal_op_deref_const_6bcd5(),
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                index,
                &raw mut new_capacity,
            ) {
                BestFittingFastElementsKind(object.internal_op_deref_const_6bcd5())
            } else {
                dictionary_kind
            };
        } else if ShouldConvertToSlowElements_Tagged_JSObject(
            object.internal_op_deref_const_6bcd5(),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(elements.op_arrow())),
            index,
            &raw mut new_capacity,
        ) {
            kind = dictionary_kind;
        }
        let mut to = Object::OptimalElementsKind(value.internal_op_deref_const_1a7e3());
        if IsHoleyElementsKind(kind)
            || !IsJSArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
            || index > old_length
        {
            to = GetHoleyElementsKind(to);
            kind = GetHoleyElementsKind(kind);
        }
        to = GetMoreGeneralElementsKind(kind, to);
        let accessor = ElementsAccessor::ForKind(to);
        if ((**(accessor as *const *const ElementsAccessor_vtable)).Add)(
            accessor,
            isolate,
            rt::same_bytes(object),
            index,
            rt::same_bytes(value),
            attributes,
            new_capacity,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return v8_Nothing_135_9b137();
        }
        if IsJSArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) && index >= old_length {
            let new_length =
                DirectHandle_Number::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewNumberFromUint::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    index.wrapping_add(1),
                ));
            JSArray::set_length_Tagged_Number(
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSArray>(
                    object.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                new_length.internal_op_deref_const_8c205(),
                UPDATE_WRITE_BARRIER,
            );
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn TransitionElementsKind(isolate: *mut Isolate, object: DirectHandle<Self>, mut to_kind: ElementsKind) {
        let from_kind = Self::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if IsHoleyElementsKind(from_kind) {
            to_kind = GetHoleyElementsKind(to_kind);
        }
        if from_kind == to_kind {
            return;
        }
        // This method should never be called for any other case.
        Self::UpdateAllocationSite::<0>(isolate, object, to_kind);
        if Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
            || IsDoubleElementsKind(from_kind) == IsDoubleElementsKind(to_kind)
        {
            // No change is needed to the elements() buffer, the transition
            // only requires a map change.
            let new_map = Self::GetElementsTransitionMap(isolate, object, to_kind);
            Self::MigrateToMap(isolate, object, new_map, 0);
            if FlagValues::trace_elements_transitions.to_bool() {
                let elms = DirectHandle::<FixedArrayBase>::internal_new_T_Isolate_ptr_439a9(
                    Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                );
                Self::PrintElementsTransition(*stdout.p(), object, from_kind, elms, to_kind, elms);
            }
        } else {
            let c = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                Self::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ));
            let this_1 = ElementsAccessor::ForKind(to_kind);
            if ((**(this_1 as *const *const ElementsAccessor_vtable)).GrowCapacityAndConvert)(
                this_1,
                isolate,
                rt::same_bytes(object),
                c,
            )
            .v8_IsNothing_const_179c1()
            {
                // TODO(victorgomes): Temporarily forcing a fatal error here in case of
                // overflow, until all users of TransitionElementsKind can handle
                // exceptions.
                rt::fatal!(V8_Fatal, c"Fatal JavaScript invalid size error when transitioning elements kind");
            }
        }
    }
}

pub unsafe fn HoleyElementsUsage_FixedArray(
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    store: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> u32 {
    let isolate = Isolate::Current();
    let limit: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
        Smi::ToUInt(
            JSArray::length(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(object, SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )
            .base,
        )
    } else {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            store.op_arrow() as *const FixedArrayBase
        ))
    };
    let mut used: u32 = 0;
    for i in 0..limit {
        if !FixedArray::is_the_hole(store.op_arrow(), isolate, i) {
            used = used.wrapping_add(1);
        }
    }
    used
}

pub unsafe fn HoleyElementsUsage_FixedDoubleArray(
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    store: internal_Tagged_c3d49<FixedDoubleArray, Tagged_HeapObject>,
) -> u32 {
    let isolate = Isolate::Current();
    let limit: u32 = if IsJSArray_Tagged_HeapObject(object.base) {
        Smi::ToUInt(
            JSArray::length(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(object, SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )
            .base,
        )
    } else {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            store.op_arrow() as *const FixedArrayBase
        ))
    };
    let mut used: u32 = 0;
    for i in 0..limit {
        if !FixedDoubleArray::is_the_hole_Isolate_ptr(store.op_arrow(), isolate, i) {
            used = used.wrapping_add(1);
        }
    }
    used
}

impl JSObject {
    /// Gets the number of currently used elements.
    pub unsafe fn GetFastElementsUsage(this: *mut Self) -> u32 {
        let mut store = Self::elements(this);
        let on_1 = Self::GetElementsKind(this);
        match on_1 {
            PACKED_SMI_ELEMENTS
            | PACKED_DOUBLE_ELEMENTS
            | PACKED_ELEMENTS
            | PACKED_FROZEN_ELEMENTS
            | PACKED_SEALED_ELEMENTS
            | PACKED_NONEXTENSIBLE_ELEMENTS => {
                return if Is_JSArray(&raw const (*this).base.base) {
                    Smi::ToUInt(
                        JSArray::length(Cast_569::<Self, JSArray>(this, SourceLocation::CurrentIfDebug()).op_arrow())
                            .base,
                    )
                } else {
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        store.op_arrow(),
                    ))
                };
            }
            FAST_SLOPPY_ARGUMENTS_ELEMENTS
            | HOLEY_SMI_ELEMENTS
            | HOLEY_ELEMENTS
            | HOLEY_FROZEN_ELEMENTS
            | HOLEY_SEALED_ELEMENTS
            | HOLEY_NONEXTENSIBLE_ELEMENTS
            | FAST_STRING_WRAPPER_ELEMENTS => {
                if on_1 == FAST_SLOPPY_ARGUMENTS_ELEMENTS {
                    internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_op_assign_T_758_32ee9::<
                        internal_Union_e13b5<FixedArray, NumberDictionary>,
                    >(
                        &raw mut store,
                        SloppyArgumentsElements::arguments(
                            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, SloppyArgumentsElements>(
                                store,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                    );
                }
                return HoleyElementsUsage_FixedArray(
                    internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        store,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            HOLEY_DOUBLE_ELEMENTS => {
                if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    Self::elements(this).op_arrow(),
                )) == 0
                {
                    return 0;
                }
                return HoleyElementsUsage_FixedDoubleArray(
                    internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                        store,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            SLOW_SLOPPY_ARGUMENTS_ELEMENTS
            | SLOW_STRING_WRAPPER_ELEMENTS
            | DICTIONARY_ELEMENTS
            | WASM_ARRAY_ELEMENTS
            | NO_ELEMENTS
            | UINT8_ELEMENTS
            | INT8_ELEMENTS
            | UINT16_ELEMENTS
            | INT16_ELEMENTS
            | UINT32_ELEMENTS
            | INT32_ELEMENTS
            | BIGUINT64_ELEMENTS
            | BIGINT64_ELEMENTS
            | UINT8_CLAMPED_ELEMENTS
            | FLOAT32_ELEMENTS
            | FLOAT64_ELEMENTS
            | FLOAT16_ELEMENTS
            | RAB_GSAB_UINT8_ELEMENTS
            | RAB_GSAB_INT8_ELEMENTS
            | RAB_GSAB_UINT16_ELEMENTS
            | RAB_GSAB_INT16_ELEMENTS
            | RAB_GSAB_UINT32_ELEMENTS
            | RAB_GSAB_INT32_ELEMENTS
            | RAB_GSAB_BIGUINT64_ELEMENTS
            | RAB_GSAB_BIGINT64_ELEMENTS
            | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | RAB_GSAB_FLOAT32_ELEMENTS
            | RAB_GSAB_FLOAT64_ELEMENTS
            | RAB_GSAB_FLOAT16_ELEMENTS => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        0
    }

    /// The result must be checked first for exceptions. If there's no exception,
    /// the output parameter |done| indicates whether the interceptor has a result
    /// or not.
    pub unsafe fn GetPropertyWithInterceptor(it: *mut LookupIterator, done: *mut bool) -> MaybeHandle<JSAny> {
        GetPropertyWithInterceptorInternal(it, LookupIterator::GetInterceptor(it), done)
    }

    /// Support functions for v8 api (needed for correct interceptor behavior).
    pub unsafe fn HasRealNamedProperty(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_DirectHandle(key, isolate, name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *key,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        JSReceiver::HasProperty(it)
    }

    pub unsafe fn HasRealElementProperty(isolate: *mut Isolate, object: DirectHandle<Self>, index: u32) -> Maybe<bool> {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor_DirectHandle_JSAny(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            index as usize,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        JSReceiver::HasProperty(it)
    }

    pub unsafe fn HasRealNamedCallbackProperty(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_DirectHandle(key, isolate, name);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *key,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        let maybe_result = JSReceiver::GetPropertyAttributes(it);
        if maybe_result.v8_IsJust_const_90e4f() {
            v8_Just_T_148_b0ff5::<bool>(LookupIterator::state(it) == LookupIterator::ACCESSOR)
        } else {
            v8_Nothing_135_9b137()
        }
    }
}

impl JSGlobalObject {
    pub unsafe fn InvalidatePropertyCell(global: DirectHandle<Self>, name: DirectHandle<Name>) {
        let isolate = Isolate::Current();
        // Regardless of whether the property is there or not invalidate
        // Load/StoreGlobalICs that load/store through global object's prototype.
        JSObject::InvalidatePrototypeValidityCell(global.internal_op_deref_const_6bcd5());
        let dictionary = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<GlobalDictionary>(
            Self::global_dictionary(global.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad),
            isolate,
        );
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::FindEntry_Isolate_DirectHandle_Name(
            dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            isolate,
            name,
        );
        if entry.is_not_found() {
            return;
        }
        let cell = DirectHandle::<PropertyCell>::internal_new_T_Isolate_ptr_439a9(
            GlobalDictionary::CellAt(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            PropertyCell::value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let mut details = PropertyCell::property_details(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        details = details.set_cell_type(property_cell_type::kMutable);
        PropertyCell::InvalidateAndReplaceEntry(isolate, dictionary, entry, details, value);
    }

    /// https://tc39.es/ecma262/#sec-hasrestrictedglobalproperty
    pub unsafe fn HasRestrictedGlobalProperty(
        isolate: *mut Isolate,
        global: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        let mut config = LookupIterator::OWN_SKIP_INTERCEPTOR;
        if JSObject::HasNamedInterceptor(global.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject)
            && InterceptorInfo::has_dont_delete_property(
                JSObject::GetNamedInterceptor(
                    global.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                )
                .op_arrow(),
            )
        {
            config = LookupIterator::OWN;
        }
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(global),
            name,
            DirectHandle::<JSAny>::new_T_669::<Self>(global),
            config,
        );
        let maybe = JSReceiver::GetPropertyAttributes(it);
        if maybe.v8_IsNothing_const_179c1() {
            return v8_Nothing_135_9b137();
        }
        // Global var and function bindings (except those that are introduced by
        // non-strict direct eval) are non-configurable and are therefore restricted
        // global properties.
        v8_Just_T_148_b0ff5::<bool>((Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe) & DONT_DELETE) != 0)
    }
}

impl JSDate {
    pub unsafe fn New(
        isolate: *mut Isolate,
        constructor: DirectHandle<JSFunction>,
        new_target: DirectHandle<JSReceiver>,
        mut tv: f64,
    ) -> MaybeDirectHandle<Self> {
        let mut result = DirectHandle::<Self>::new();
        if !internal_Cast_T_SourceLocation_520_bf315::<JSObject, Self>(
            JSObject::New(
                constructor,
                new_target,
                DirectHandle::<AllocationSite>::new(),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_To_T_const_85_50569(&raw mut result)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        if DateCache::TryTimeClip(&raw mut tv) {
            Self::SetValue(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, tv);
        } else {
            Self::SetNanValue(result.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        }
        MaybeDirectHandle::<Self>::new_T_259::<Self>(result)
    }

    /// Returns the time value (UTC) identifying the current time in milliseconds.
    pub unsafe fn CurrentTimeValue(isolate: *mut Isolate) -> isize {
        if (*v8_flags.p()).log_timer_events.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::CurrentTimeEvent(Isolate::v8_file_logger(isolate));
            }
        }
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return 4;
        }
        // According to ECMA-262, section 15.9.1, page 117, the precision of
        // the number in a Date object representing a particular instant in
        // time is milliseconds. Therefore, we floor the result of getting
        // the OS time.
        let this_1 = V8::GetCurrentPlatform();
        Platform::CurrentClockTimeMilliseconds(this_1)
    }

    /// Returns the date field with the specified index.
    /// See FieldIndex for the list of date fields.
    /// Arguments and result are raw Address values because this is called
    /// via ExternalReference.
    /// {raw_date} is a tagged Object pointer.
    /// {smi_index} is a tagged Smi.
    /// The return value is a tagged Object pointer.
    pub unsafe fn GetField(isolate: *mut Isolate, raw_object: usize, smi_index: usize) -> usize {
        // Called through CallCFunction.
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
        let _no_js = rt::guard(no_js);
        let object = Tagged_Object::new_usize(raw_object);
        let index = Tagged_Smi::new_usize(smi_index);
        Self::DoGetField(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(object, SourceLocation::CurrentIfDebug())
                .op_arrow(),
            isolate,
            index.value() as JSDate_FieldIndex,
        )
        .base
        .ptr()
    }

    pub unsafe fn DoGetField(this: *mut Self, isolate: *mut Isolate, index: JSDate_FieldIndex) -> Tagged_Object {
        let date_cache = Isolate::date_cache(isolate);
        if (index as i32) < Self::kFirstUncachedField as i32 {
            let stamp = Self::cache_stamp(this).base;
            if stamp.base.op_ne::<1>(Isolate::date_cache_stamp(isolate).base) && HeapObject::IsSmi_Object(stamp) {
                // Since the stamp is not NaN, the value is also not NaN.
                let local_time_ms = DateCache::ToLocal(date_cache, rt::f64_to_isize(Self::value(this)));
                Self::SetCachedFields(this, isolate, local_time_ms, date_cache);
            }
            match index {
                Self::kYear => return Self::year(this).base,
                Self::kMonth => return Self::month(this).base,
                Self::kDay => return Self::day(this).base,
                Self::kWeekday => return Self::weekday(this).base,
                Self::kHour => return Self::hour(this).base,
                Self::kMinute => return Self::min(this).base,
                Self::kSecond => return Self::sec(this).base,
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        if index as i32 >= Self::kFirstUTCField as i32 {
            return Self::GetUTCField(this, index, Self::value(this), date_cache);
        }
        let time = Self::value(this);
        if isnan_f64(time) {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().nan_value().base.base.base);
        }
        let local_time_ms = DateCache::ToLocal(date_cache, rt::f64_to_isize(time));
        let days = DateCache::DaysFromTime(local_time_ms);
        if index == Self::kDays {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(days).base);
        }
        let time_in_day_ms = DateCache::TimeInDay(local_time_ms, days);
        if index == Self::kMillisecond {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms % 1000).base);
        }
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms).base)
    }

    pub unsafe fn GetUTCField(
        this: *mut Self,
        index: JSDate_FieldIndex,
        value: f64,
        date_cache: *mut DateCache,
    ) -> Tagged_Object {
        if isnan_f64(value) {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().nan_value().base.base.base);
        }
        let time_ms: isize = rt::f64_to_isize(value);
        if index == Self::kTimezoneOffset {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Smi::FromInt(DateCache::TimezoneOffsetMs(date_cache, time_ms)).base,
            );
        }
        let days = DateCache::DaysFromTime(time_ms);
        if index == Self::kWeekdayUTC {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(DateCache::Weekday(date_cache, days)).base);
        }
        if index as i32 <= Self::kDayUTC as i32 {
            let mut year: i32 = 0;
            let mut month: i32 = 0;
            let mut day: i32 = 0;
            DateCache::YearMonthDayFromDays(date_cache, days, &raw mut year, &raw mut month, &raw mut day);
            if index == Self::kYearUTC {
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(year).base);
            }
            if index == Self::kMonthUTC {
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(month).base);
            }
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(day).base);
        }
        let time_in_day_ms = DateCache::TimeInDay(time_ms, days);
        match index {
            Self::kHourUTC => {
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms / (60 * 60 * 1000)).base)
            }
            Self::kMinuteUTC => {
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms / (60 * 1000) % 60).base)
            }
            Self::kSecondUTC => Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms / 1000 % 60).base),
            Self::kMillisecondUTC => Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms % 1000).base),
            Self::kDaysUTC => Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(days).base),
            Self::kTimeInDayUTC => Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(time_in_day_ms).base),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn SetValue(this: *mut Self, isolate: *mut Isolate, value: f64) {
        Self::set_value(this, value);
        let date_cache = Isolate::date_cache(isolate);
        // Since the stamp is not NaN, the value is also not NaN.
        let local_time_ms = DateCache::ToLocal(date_cache, rt::f64_to_isize(value));
        Self::SetCachedFields(this, isolate, local_time_ms, date_cache);
    }

    pub unsafe fn SetNanValue(this: *mut Self) {
        Self::set_value(this, f64::NAN);
        let nan = internal_Tagged_c3d49::<HeapNumber, Tagged_HeapObject>::internal_new_T_768_ad19d::<HeapNumber>(
            GetReadOnlyRoots().nan_value(),
        );
        Self::set_cache_stamp(this, Tagged_Number::internal_new_T_674_97d97::<HeapNumber>(nan), SKIP_WRITE_BARRIER);
        Self::set_year(this, Tagged_Number::internal_new_T_674_97d97::<HeapNumber>(nan), SKIP_WRITE_BARRIER);
        Self::set_month(this, Tagged_Number::internal_new_T_674_97d97::<HeapNumber>(nan), SKIP_WRITE_BARRIER);
        Self::set_day(this, Tagged_Number::internal_new_T_674_97d97::<HeapNumber>(nan), SKIP_WRITE_BARRIER);
        Self::set_hour(this, Tagged_Number::internal_new_T_674_97d97::<HeapNumber>(nan), SKIP_WRITE_BARRIER);
        Self::set_min(this, Tagged_Number::internal_new_T_674_97d97::<HeapNumber>(nan), SKIP_WRITE_BARRIER);
        Self::set_sec(this, Tagged_Number::internal_new_T_674_97d97::<HeapNumber>(nan), SKIP_WRITE_BARRIER);
        Self::set_weekday(this, Tagged_Number::internal_new_T_674_97d97::<HeapNumber>(nan), SKIP_WRITE_BARRIER);
    }

    pub unsafe fn UpdateFieldsAfterDeserialization(this: *mut Self, isolate: *mut Isolate) {
        let time = Self::value(this);
        if isnan_f64(time) {
            // In this case all the cached fields are set to NaNs, thus no updates
            // necessary.
            return;
        }
        let date_cache = Isolate::date_cache(isolate);
        let local_time_ms = DateCache::ToLocal(date_cache, rt::f64_to_isize(time));
        Self::SetCachedFields(this, isolate, local_time_ms, date_cache);
    }

    /// Computes and caches the cacheable fields of the date.
    #[inline]
    pub unsafe fn SetCachedFields(
        this: *mut Self,
        isolate: *mut Isolate,
        local_time_ms: isize,
        date_cache: *mut DateCache,
    ) {
        let days = DateCache::DaysFromTime(local_time_ms);
        let time_in_day_ms = DateCache::TimeInDay(local_time_ms, days);
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        DateCache::YearMonthDayFromDays(date_cache, days, &raw mut year, &raw mut month, &raw mut day);
        let weekday = DateCache::Weekday(date_cache, days);
        let hour = time_in_day_ms / (60 * 60 * 1000);
        let min = time_in_day_ms / (60 * 1000) % 60;
        let sec = time_in_day_ms / 1000 % 60;
        Self::set_cache_stamp(
            this,
            Tagged_Number::internal_new_Tagged_Smi_674_36c61(Isolate::GetDateCacheStampAndRecordUsage(isolate)),
            SKIP_WRITE_BARRIER,
        );
        Self::set_year(this, Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(year)), SKIP_WRITE_BARRIER);
        Self::set_month(
            this,
            Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(month)),
            SKIP_WRITE_BARRIER,
        );
        Self::set_day(this, Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(day)), SKIP_WRITE_BARRIER);
        Self::set_weekday(
            this,
            Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(weekday)),
            SKIP_WRITE_BARRIER,
        );
        Self::set_hour(this, Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(hour)), SKIP_WRITE_BARRIER);
        Self::set_min(this, Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(min)), SKIP_WRITE_BARRIER);
        Self::set_sec(this, Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(sec)), SKIP_WRITE_BARRIER);
    }
}

impl JSMessageObject {
    pub unsafe fn InitializeSourcePositions(isolate: *mut Isolate, message: DirectHandle<Self>) {
        Script::InitLineEnds(
            isolate,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Script>(
                Self::script(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
        );
        if Self::shared_info(message.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .op_eq::<1>(Smi::FromInt(-1).base)
        {
            Self::set_shared_info(
                message.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let shared_info = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                Self::shared_info(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut is_compiled_scope = IsCompiledScope::new();
        SharedFunctionInfo::EnsureBytecodeArrayAvailable(
            isolate,
            shared_info,
            &raw mut is_compiled_scope,
            StrongAlias::<CreateSourcePositionsTag, bool>::base_new_T_68e01(true),
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(
            isolate,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_info),
        );
        let position = AbstractCode::SourcePosition(
            SharedFunctionInfo::abstract_code(shared_info.internal_op_arrow_const_e867b().op_arrow(), isolate)
                .op_arrow(),
            isolate,
            Self::bytecode_offset(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()).value(),
        );
        Self::set_start_position(message.op_arrow().internal_op_arrow_const_e867b().op_arrow(), position);
        Self::set_end_position(message.op_arrow().internal_op_arrow_const_e867b().op_arrow(), position.wrapping_add(1));
        Self::set_shared_info(
            message.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn GetLineNumber(this: *const Self) -> i32 {
        if Self::start_position(this) == -1 {
            return Message::kNoLineNumberInfo;
        }
        DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(Self::script(this), Isolate::Current());
        let mut info = Script_PositionInfo::new();
        if !Script::GetPositionInfo(
            Self::script(this).op_arrow(),
            Self::start_position(this),
            &raw mut info,
            script_offset_flag::kWithOffset,
        ) {
            return Message::kNoLineNumberInfo;
        }
        info.line.wrapping_add(1)
    }

    pub unsafe fn GetColumnNumber(this: *const Self) -> i32 {
        if Self::start_position(this) == -1 {
            return -1;
        }
        DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(Self::script(this), Isolate::Current());
        let mut info = Script_PositionInfo::new();
        if !Script::GetPositionInfo(
            Self::script(this).op_arrow(),
            Self::start_position(this),
            &raw mut info,
            script_offset_flag::kWithOffset,
        ) {
            return -1;
        }
        // Note: No '+1' in contrast to GetLineNumber.
        info.column
    }

    pub unsafe fn GetSource(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        let script_object = Self::script(this);
        if Script::HasValidSource(script_object.op_arrow()) {
            let source = Tagged_Object::new_TaggedImpl_1_usize(Script::source(script_object.op_arrow()).base.base);
            if IsString(source) {
                return internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                );
            }
        }
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).empty_string(),
        )
    }

    /// Returns the source code line containing the given source
    /// position, or the empty string if the position is invalid.
    /// EnsureSourcePositionsAvailable must have been called before calling this.
    pub unsafe fn GetSourceLine(this: *const Self) -> DirectHandle<String_> {
        let isolate = Isolate::Current();
        if Script::type_(Self::script(this).op_arrow()) == script_type::kWasm {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut info = Script_PositionInfo::new();
        if !Script::GetPositionInfo(
            Self::script(this).op_arrow(),
            Self::start_position(this),
            &raw mut info,
            script_offset_flag::kWithOffset,
        ) {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let src = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                Script::source(Self::script(this).op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            src,
            info.line_start as u32,
            info.line_end as u32,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiver {
    pub base: HeapObject,
    pub properties_or_hash_: TaggedMember_9463,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObject {
    pub base: JSReceiver,
    pub elements_: TaggedMember_FixedArrayBase,
}

impl JSObject {
    pub const kMapOffset: i32 = offset_of!(HeapObject, map_) as i32;
}

/// The API currently still wants DefineOwnPropertyIgnoreAttributes to convert
/// AccessorInfo objects to data fields. We allow FORCE_FIELD as an exception
/// to the default behavior that calls the setter.
pub type JSObject_AccessorInfoHandling = u32;
impl JSObject {
    pub const FORCE_FIELD: JSObject_AccessorInfoHandling = 0;
    pub const DONT_FORCE_FIELD: JSObject_AccessorInfoHandling = 1;

    pub unsafe fn PrototypeRegistryCompactionCallback_plain(p0: usize, p1: i32, p2: i32) {
        Self::PrototypeRegistryCompactionCallback(rt::same_bytes(p0), p1, p2)
    }

    pub const kMinAddedElementsCapacity: u32 = 16;

    /// Computes the new capacity when expanding the elements of a JSObject.
    #[inline]
    pub unsafe fn NewElementsCapacity(old_capacity: u32) -> u32 {
        // (old_capacity + 50%) + kMinAddedElementsCapacity
        let new_capacity = old_capacity.wrapping_add(old_capacity >> 1).wrapping_add(Self::kMinAddedElementsCapacity);
        // If we go past kMaxFixedArrayCapacity, but kMaxFixedArrayCapacity is still
        // more than the old_capacity plus the minimum growth amount, limit the
        // capacity to kMinAddedElementsCapacity.
        if new_capacity > kMaxFixedArrayCapacity
            && old_capacity.wrapping_add(Self::kMinAddedElementsCapacity) <= kMaxFixedArrayCapacity
        {
            return kMaxFixedArrayCapacity;
        }
        new_capacity
    }

    #[inline]
    pub unsafe fn NormalizeProperties(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        mode: PropertyNormalizationMode,
        expected_additional_properties: i32,
        reason: *const i8,
    ) {
        let kUseCache = true;
        Self::NormalizeProperties_bool(isolate, object, mode, expected_additional_properties, kUseCache, reason);
    }

    /// Maximal number of elements (numbered 0 .. kMaxElementCount - 1).
    /// Also maximal value of JSArray's length property.
    pub const kMaxElementCount: u32 = kMaxUInt32;

    pub const kMaxElementIndex: u32 = Self::kMaxElementCount - 1;

    // Constants for heuristics controlling conversion of fast elements
    // to slow elements.

    /// Maximal gap that can be introduced by adding an element beyond
    /// the current elements length.
    pub const kMaxGap: u32 = 1024;

    /// Maximal length of fast elements array that won't be checked for
    /// being dense enough on expansion.
    pub const kMaxUncheckedFastElementsLength: i32 = 5000;

    /// Same as above but for old arrays. This limit is more strict. We
    /// don't want to be wasteful with long lived objects.
    pub const kMaxUncheckedOldFastElementsLength: i32 = 500;

    /// This constant applies only to the initial map of "global.Object" and
    /// not to arbitrary other JSObject maps.
    pub const kInitialGlobalObjectUnusedPropertiesCount: i32 = 4;

    pub const kMaxInstanceSize: i32 = 255 * kTaggedSize;

    pub const kMapCacheSize: i32 = 128;

    /// When extending the backing storage for property values, we increase
    /// its size by more than the 1 entry necessary, so sequentially adding fields
    /// to the same object requires fewer allocations and copies.
    pub const kFieldsAdded: i32 = 3;

    pub const kMaxFirstInobjectPropertyOffset: i32 = (1 << kFirstInobjectPropertyOffsetBitCount) - 1;

    pub const kEndOfStrongFieldsOffset: i32 = (offset_of!(Self, elements_) + kTaggedSize as usize) as i32;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kMaxInObjectProperties: i32 = (Self::kMaxInstanceSize - Self::kHeaderSize) >> kTaggedSizeLog2;

    pub const kMaxJSApiObjectInObjectProperties: i32 =
        (Self::kMaxInstanceSize - Self::kHeaderSize - kCppHeapPointerSlotSize) >> kTaggedSizeLog2;

    pub const kMaxJSApiObjectEmbedderFields: i32 =
        (Self::kMaxFirstInobjectPropertyOffset - Self::kHeaderSize - kCppHeapPointerSlotSize) / kEmbedderDataSlotSize;
}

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
    pub cpp_heap_wrappable_: CppHeapPointerMember,
}

impl JSAPIObjectWithEmbedderSlots {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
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
    pub cpp_heap_wrappable_: CppHeapPointerMember,
}

impl JSSpecialObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

/// The set of tags that a JSExternalObject's value may carry. Any user-
/// facing v8::External pointer maps to a tag in [kFirstExternalTypeTag,
/// kLastExternalTypeTag]. Defined here so the ExternalPointerMember field
/// below can reference it at template-argument position.
pub const kExternalObjectValueTagRange: TagRange =
    TagRange { first: kFirstExternalTypeTag, last: kLastExternalTypeTag };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSExternalObject {
    pub base: JSObject,
    pub value_: internal_ExternalPointerMember_b9afb,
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

pub type JSAccessorPropertyDescriptor_Enum = u32;
impl JSAccessorPropertyDescriptor {
    pub const JS_ACCESSOR_PROPERTY_DESCRIPTOR_FIELDS_StartOffset: JSAccessorPropertyDescriptor_Enum =
        (JSObject::kHeaderSize - 1) as u32;
    pub const kGetOffset: JSAccessorPropertyDescriptor_Enum = 12;
    pub const kGetOffsetEnd: JSAccessorPropertyDescriptor_Enum =
        (JSAccessorPropertyDescriptor::kGetOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSetOffset: JSAccessorPropertyDescriptor_Enum = 16;
    pub const kSetOffsetEnd: JSAccessorPropertyDescriptor_Enum =
        (JSAccessorPropertyDescriptor::kSetOffset as i32 + kTaggedSize - 1) as u32;
    pub const kEnumerableOffset: JSAccessorPropertyDescriptor_Enum = 20;
    pub const kEnumerableOffsetEnd: JSAccessorPropertyDescriptor_Enum =
        (JSAccessorPropertyDescriptor::kEnumerableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kConfigurableOffset: JSAccessorPropertyDescriptor_Enum = 24;
    pub const kConfigurableOffsetEnd: JSAccessorPropertyDescriptor_Enum =
        (JSAccessorPropertyDescriptor::kConfigurableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSAccessorPropertyDescriptor_Enum = 28;
    pub const kSizeEnd: JSAccessorPropertyDescriptor_Enum = (JSAccessorPropertyDescriptor::kSize as i32 + 0 - 1) as u32;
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

pub type JSDataPropertyDescriptor_Enum = u32;
impl JSDataPropertyDescriptor {
    pub const JS_DATA_PROPERTY_DESCRIPTOR_FIELDS_StartOffset: JSDataPropertyDescriptor_Enum =
        (JSObject::kHeaderSize - 1) as u32;
    pub const kValueOffset: JSDataPropertyDescriptor_Enum = 12;
    pub const kValueOffsetEnd: JSDataPropertyDescriptor_Enum =
        (JSDataPropertyDescriptor::kValueOffset as i32 + kTaggedSize - 1) as u32;
    pub const kWritableOffset: JSDataPropertyDescriptor_Enum = 16;
    pub const kWritableOffsetEnd: JSDataPropertyDescriptor_Enum =
        (JSDataPropertyDescriptor::kWritableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kEnumerableOffset: JSDataPropertyDescriptor_Enum = 20;
    pub const kEnumerableOffsetEnd: JSDataPropertyDescriptor_Enum =
        (JSDataPropertyDescriptor::kEnumerableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kConfigurableOffset: JSDataPropertyDescriptor_Enum = 24;
    pub const kConfigurableOffsetEnd: JSDataPropertyDescriptor_Enum =
        (JSDataPropertyDescriptor::kConfigurableOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSDataPropertyDescriptor_Enum = 28;
    pub const kSizeEnd: JSDataPropertyDescriptor_Enum = (JSDataPropertyDescriptor::kSize as i32 + 0 - 1) as u32;
}

/// JSIteratorResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "done" and "value",
/// as specified by ES6 section 25.1.1.3 The IteratorResult Interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIteratorResult {
    pub base: JSObject,
}

pub type JSIteratorResult_Enum = u32;
impl JSIteratorResult {
    pub const JS_ITERATOR_RESULT_FIELDS_StartOffset: JSIteratorResult_Enum = (JSObject::kHeaderSize - 1) as u32;
    pub const kValueOffset: JSIteratorResult_Enum = 12;
    pub const kValueOffsetEnd: JSIteratorResult_Enum = (JSIteratorResult::kValueOffset as i32 + kTaggedSize - 1) as u32;
    pub const kDoneOffset: JSIteratorResult_Enum = 16;
    pub const kDoneOffsetEnd: JSIteratorResult_Enum = (JSIteratorResult::kDoneOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSIteratorResult_Enum = 20;
    pub const kSizeEnd: JSIteratorResult_Enum = (JSIteratorResult::kSize as i32 + 0 - 1) as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxy {
    pub base: JSSpecialObject,
}

impl JSGlobalProxy {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObject {
    pub base: JSSpecialObject,
    pub global_proxy_: TaggedMember_JSGlobalProxy,
    pub global_proxy_for_api_: TaggedMember_JSGlobalProxy,
}

impl JSGlobalObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapper {
    pub base: JSCustomElementsObject,
    pub value_: TaggedMember_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDate {
    pub base: JSObject,
    pub value_: UnalignedDoubleMember,
    pub year_: TaggedMember_Number,
    pub month_: TaggedMember_Number,
    pub day_: TaggedMember_Number,
    pub weekday_: TaggedMember_Number,
    pub hour_: TaggedMember_Number,
    pub min_: TaggedMember_Number,
    pub sec_: TaggedMember_Number,
    pub cache_stamp_: TaggedMember_Number,
}

/// The order is important. It must be kept in sync with date macros
/// in macros.py.
pub type JSDate_FieldIndex = u32;
impl JSDate {
    pub const kYear: JSDate_FieldIndex = 0;
    pub const kMonth: JSDate_FieldIndex = 1;
    pub const kDay: JSDate_FieldIndex = 2;
    pub const kWeekday: JSDate_FieldIndex = 3;
    pub const kHour: JSDate_FieldIndex = 4;
    pub const kMinute: JSDate_FieldIndex = 5;
    pub const kSecond: JSDate_FieldIndex = 6;
    pub const kFirstUncachedField: JSDate_FieldIndex = 7;
    pub const kMillisecond: JSDate_FieldIndex = JSDate::kFirstUncachedField;
    pub const kDays: JSDate_FieldIndex = 8;
    pub const kTimeInDay: JSDate_FieldIndex = 9;
    pub const kFirstUTCField: JSDate_FieldIndex = 10;
    pub const kYearUTC: JSDate_FieldIndex = JSDate::kFirstUTCField;
    pub const kMonthUTC: JSDate_FieldIndex = 11;
    pub const kDayUTC: JSDate_FieldIndex = 12;
    pub const kWeekdayUTC: JSDate_FieldIndex = 13;
    pub const kHourUTC: JSDate_FieldIndex = 14;
    pub const kMinuteUTC: JSDate_FieldIndex = 15;
    pub const kSecondUTC: JSDate_FieldIndex = 16;
    pub const kMillisecondUTC: JSDate_FieldIndex = 17;
    pub const kDaysUTC: JSDate_FieldIndex = 18;
    pub const kTimeInDayUTC: JSDate_FieldIndex = 19;
    /// In milliseconds, see JSDate::GetUTCField.
    pub const kTimezoneOffset: JSDate_FieldIndex = 20;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSMessageObject {
    pub base: JSObject,
    pub message_type_: TaggedMember_Smi,
    pub argument_: TaggedMember_Object,
    pub script_: TaggedMember_Script,
    pub stack_trace_: TaggedMember_Union_StackTraceInfo_TheHole,
    pub shared_info_: TaggedMember_Union_Smi_SharedFunctionInfo,
    /// Raw data fields below (treated as non-pointers by BodyDescriptor).
    pub bytecode_offset_: TaggedMember_Smi,
    pub start_position_: TaggedMember_Smi,
    pub end_position_: TaggedMember_Smi,
    pub error_level_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAsyncFromSyncIterator {
    pub base: JSObject,
    pub sync_iterator_: TaggedMember_JSReceiver,
    pub next_: TaggedMember_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStringIterator {
    pub base: JSObject,
    pub string_: TaggedMember_String_,
    pub index_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSValidIteratorWrapper {
    pub base: JSObject,
    pub underlying_: JSValidIteratorWrapper_IteratorRecord,
}

/// Match iterator::IteratorRecord as one struct-typed field. Keep it nested
/// because the CSA record already uses v8::internal::IteratorRecord.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSValidIteratorWrapper_IteratorRecord {
    pub object_: TaggedMember_JSReceiver,
    pub next_: TaggedMember_JSAny,
}

/// JSPromiseWithResolversResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "promise", "resolve", and
/// "reject", in that order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromiseWithResolversResult {
    pub base: JSObject,
}

pub type JSPromiseWithResolversResult_Enum = u32;
impl JSPromiseWithResolversResult {
    pub const JS_PROMISE_WITHRESOLVERS_RESULT_FIELDS_StartOffset: JSPromiseWithResolversResult_Enum =
        (JSObject::kHeaderSize - 1) as u32;
    pub const kPromiseOffset: JSPromiseWithResolversResult_Enum = 12;
    pub const kPromiseOffsetEnd: JSPromiseWithResolversResult_Enum =
        (JSPromiseWithResolversResult::kPromiseOffset as i32 + kTaggedSize - 1) as u32;
    pub const kResolveOffset: JSPromiseWithResolversResult_Enum = 16;
    pub const kResolveOffsetEnd: JSPromiseWithResolversResult_Enum =
        (JSPromiseWithResolversResult::kResolveOffset as i32 + kTaggedSize - 1) as u32;
    pub const kRejectOffset: JSPromiseWithResolversResult_Enum = 20;
    pub const kRejectOffsetEnd: JSPromiseWithResolversResult_Enum =
        (JSPromiseWithResolversResult::kRejectOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSPromiseWithResolversResult_Enum = 24;
    pub const kSizeEnd: JSPromiseWithResolversResult_Enum = (JSPromiseWithResolversResult::kSize as i32 + 0 - 1) as u32;
}

/// JSUint8ArraySetFromResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "read" and "written",
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSUint8ArraySetFromResult {
    pub base: JSObject,
}

pub type JSUint8ArraySetFromResult_Enum = u32;
impl JSUint8ArraySetFromResult {
    pub const JS_UINT8_ARRAY_SET_FROM_RESULT_FIELDS_StartOffset: JSUint8ArraySetFromResult_Enum =
        (JSObject::kHeaderSize - 1) as u32;
    pub const kReadOffset: JSUint8ArraySetFromResult_Enum = 12;
    pub const kReadOffsetEnd: JSUint8ArraySetFromResult_Enum =
        (JSUint8ArraySetFromResult::kReadOffset as i32 + kTaggedSize - 1) as u32;
    pub const kWrittenOffset: JSUint8ArraySetFromResult_Enum = 16;
    pub const kWrittenOffsetEnd: JSUint8ArraySetFromResult_Enum =
        (JSUint8ArraySetFromResult::kWrittenOffset as i32 + kTaggedSize - 1) as u32;
    pub const kSize: JSUint8ArraySetFromResult_Enum = 20;
    pub const kSizeEnd: JSUint8ArraySetFromResult_Enum = (JSUint8ArraySetFromResult::kSize as i32 + 0 - 1) as u32;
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
