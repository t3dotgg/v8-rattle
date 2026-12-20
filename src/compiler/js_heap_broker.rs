// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-heap-broker-inl.h, src/compiler/js-heap-broker.cc, src/compiler/js-heap-broker.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::base::bit_field::{BitField_bool_30_1, BitField_u32_0_12, BitField_u32_12_18};
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::Mutex;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{
    CallFeedbackContent, KeyedAccessLoadMode, KeyedAccessStoreMode, PtrComprCageBase, SpeculationMode, TypeOfFeedback,
    TypeOfFeedback_Result_, call_feedback_content, concurrency_mode, ic_check_type, inline_cache_state, kAcquireLoad,
    kRelaxedLoad, speculation_mode,
};
use crate::src::compiler::access_info::{AccessInfoFactory, PropertyAccessInfo};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{
    AccessMode, AllocationSiteRef, ArrayBoilerplateDescriptionRef, BytecodeArrayRef, CellRef, CodeRef, ContextCellRef,
    ContextRef, DataHandlerRef, DescriptorArrayRef, FeedbackCellRef, FixedArrayBaseRef, FixedArrayRef,
    FunctionTemplateInfoRef, HeapNumberRef, HeapObjectRef, InternalizedStringRef, JSArrayRef, JSFunctionData,
    JSFunctionRef, JSGlobalObjectRef, JSGlobalProxyRef, JSObjectRef, JSReceiverRef, MapRef, NameRef, NativeContextRef,
    ObjectBoilerplateDescriptionRef, ObjectData, ObjectRef, OptionalAllocationSiteRef,
    OptionalArrayBoilerplateDescriptionRef, OptionalBytecodeArrayRef, OptionalCellRef, OptionalCodeRef,
    OptionalContextCellRef, OptionalContextRef, OptionalDescriptorArrayRef, OptionalFeedbackCellRef,
    OptionalFixedArrayBaseRef, OptionalFixedArrayRef, OptionalFunctionTemplateInfoRef, OptionalHeapNumberRef,
    OptionalHeapObjectRef, OptionalHeapObjectRef_ArrowOperatorHelper, OptionalInternalizedStringRef,
    OptionalJSArrayRef, OptionalJSFunctionRef, OptionalJSGlobalObjectRef, OptionalJSGlobalProxyRef,
    OptionalJSObjectRef, OptionalJSReceiverRef, OptionalMapRef, OptionalNameRef, OptionalNameRef_ArrowOperatorHelper,
    OptionalNativeContextRef, OptionalObjectBoilerplateDescriptionRef, OptionalObjectRef,
    OptionalObjectRef_ArrowOperatorHelper, OptionalPropertyCellRef, OptionalRegExpBoilerplateDescriptionRef,
    OptionalScopeInfoRef, OptionalScriptContextTableRef, OptionalSharedFunctionInfoRef, OptionalStringRef,
    OptionalSymbolRef, OptionalTemplateObjectDescriptionRef, OptionalWeakHomomorphicFixedArrayRef, PropertyCellRef,
    RegExpBoilerplateDescriptionRef, ScopeInfoRef, ScriptContextTableRef, SharedFunctionInfoRef, StringRef, SymbolRef,
    TemplateObjectDescriptionRef, WeakHomomorphicFixedArrayRef, access_mode, op_eq_ObjectRef,
};
use crate::src::compiler::processed_feedback::{
    BinaryOperationFeedback, CallFeedback, CompareOperationFeedback, ElementAccessFeedback, ForInFeedback,
    GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, InstanceOfFeedback, InsufficientFeedback,
    JumpLoopFeedback, KeyedAccessMode, LiteralFeedback, MegaDOMPropertyAccessFeedback, NamedAccessFeedback,
    ProcessedFeedback, ProcessedFeedback_Kind, ProxyFeedback, RegExpLiteralFeedback, TemplateObjectFeedback,
    TypeOfOpFeedback,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::copies::base::flags::{GetOrCreateDataFlags, op_or_GetOrCreateDataFlags_ref_GetOrCreateDataFlag};
use crate::src::copies::base::logging::{
    CmpEQImpl_BrokerMode_BrokerMode, CmpNEImpl_0d19, base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_4c41, unique_ptr_CanonicalHandlesMap, unique_ptr_PersistentHandles,
};
use crate::src::copies::lib::__optional::optional::{optional_RootIndex, optional_Tagged_Map, optional_UnparkedScope};
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d5e32, endl_i8_char_traits_i8,
    op_shl_StdoutStream_AccessMode_0, op_shl_StdoutStream_Brief_0, op_shl_StdoutStream_MapRef_0,
    op_shl_StdoutStream_NameRef_0, op_shl_StdoutStream_const_i8_ptr_0, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_i8_0, op_shl_StdoutStream_string_0, op_shl_StdoutStream_void_ptr_0,
};
use crate::src::copies::lib::__utility::pair::{pair_454e, pair_cfb2, pair_const_MapRef_ZoneVector_MapRef};
use crate::src::copies::lib::__utility::swap::swap_MapRef;
use crate::src::copies::lib::map::{__map_iterator_57c2, map_MapRef_3bac, op_ne___map_iterator_57c2_ref};
use crate::src::copies::lib::span::span_DirectHandle_Map;
use crate::src::copies::lib::unordered_map::{
    op_eq___hash_map_const_iterator_59bc_ref, op_eq___hash_map_iterator_c1a6_ref, unordered_map_FeedbackSource_0edb,
    unordered_map_e2e3,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::static_roots::StaticReadOnlyRoot;
use crate::src::handles::handles::{
    DirectHandle_JSObject, DirectHandle_Map, DirectHandle_MegaDomHandler, DirectHandle_NativeContext,
    DirectHandle_Object, Handle_4efa, Handle_5bfd, Handle_7884, Handle_9ed8, Handle_AllocationSite,
    Handle_ArgumentsMarker, Handle_ArrayBoilerplateDescription, Handle_ArrayList, Handle_BasicBlockCountersMarker,
    Handle_ByteArray, Handle_BytecodeArray, Handle_Cell, Handle_ClosureFeedbackCellArray, Handle_Code, Handle_Context,
    Handle_ContextCell, Handle_DescriptorArray, Handle_EnumCache, Handle_ExceptionHole, Handle_False,
    Handle_FeedbackCell, Handle_FeedbackMetadata, Handle_FieldType, Handle_FixedArray, Handle_FixedArrayBase,
    Handle_FunctionTemplateInfo, Handle_HashSeedWrapper, Handle_HashTableHole, Handle_HeapNumber, Handle_HeapObject,
    Handle_InterceptorInfo, Handle_InternalizedString, Handle_JSAny, Handle_JSArray, Handle_JSCallable,
    Handle_JSFunction, Handle_JSGlobalObject, Handle_JSGlobalProxy, Handle_JSModuleNamespace, Handle_JSObject,
    Handle_JSPrototype, Handle_Map, Handle_Name, Handle_NameDictionary, Handle_NativeContext, Handle_Null,
    Handle_Number, Handle_NumberDictionary, Handle_Object, Handle_ObjectBoilerplateDescription, Handle_OptimizedOut,
    Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_OrderedNameDictionary, Handle_PromiseHole,
    Handle_PropertyArray, Handle_PropertyCell, Handle_PropertyCellHole, Handle_PrototypeInfo,
    Handle_RegExpBoilerplateDescription, Handle_RegisteredSymbolTable, Handle_ScopeInfo, Handle_ScriptContextTable,
    Handle_SelfReferenceMarker, Handle_SeqOneByteString, Handle_SeqTwoByteString, Handle_SharedFunctionInfo,
    Handle_Smi, Handle_StaleRegister, Handle_String_, Handle_SwissNameDictionary, Handle_Symbol, Handle_TdzHole,
    Handle_TemplateObjectDescription, Handle_TerminationException, Handle_TheHole, Handle_True,
    Handle_TrustedByteArray, Handle_TrustedObject, Handle_Undefined, Handle_UninitializedHole,
    Handle_Union_Smi_AllocationSite, Handle_Union_TheHole_JSObject, Handle_WasmInternalFunction, Handle_WasmNull,
    Handle_WasmTrustedInstanceData, Handle_WeakArrayList, Handle_WeakFixedArray, Handle_WeakHomomorphicFixedArray,
    Handle_c4ac, Handle_dedd, MapHandles,
};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::ParkedMutexGuardIf;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::objects::casting::{
    Cast_22b1, Cast_26ba, Cast_6132, Cast_AllocationSite_HeapObject_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_JSArray_HeapObject_Tagged, Cast_JSFunction_HeapObject_Tagged, Cast_MegaDomHandler_Object_Handle,
    Cast_PropertyCell_Object_Handle, TryCast_HeapObject_18bc, TryCast_HeapObject_1d60, TryCast_HeapObject_1f36,
    TryCast_HeapObject_206a, TryCast_HeapObject_3fe9, TryCast_HeapObject_437e, TryCast_HeapObject_73d7,
    TryCast_HeapObject_75b6, TryCast_HeapObject_7740, TryCast_HeapObject_7ace, TryCast_HeapObject_8221,
    TryCast_HeapObject_8556, TryCast_HeapObject_8e60, TryCast_HeapObject_AllocationSite_Tagged,
    TryCast_HeapObject_BytecodeArray_Tagged, TryCast_HeapObject_Cell_Tagged, TryCast_HeapObject_Code_Tagged,
    TryCast_HeapObject_Context_Tagged, TryCast_HeapObject_FeedbackCell_Tagged, TryCast_HeapObject_FieldType_Tagged,
    TryCast_HeapObject_FixedArrayBase_Tagged, TryCast_HeapObject_FixedArray_Tagged,
    TryCast_HeapObject_HeapNumber_Tagged, TryCast_HeapObject_HeapObject_Tagged, TryCast_HeapObject_JSAny_Tagged,
    TryCast_HeapObject_JSArray_Tagged, TryCast_HeapObject_JSCallable_Tagged, TryCast_HeapObject_JSFunction_Tagged,
    TryCast_HeapObject_JSGlobalObject_Tagged, TryCast_HeapObject_JSGlobalProxy_Tagged,
    TryCast_HeapObject_JSObject_Tagged, TryCast_HeapObject_JSPrototype_Tagged, TryCast_HeapObject_Map_Tagged,
    TryCast_HeapObject_Name_Tagged, TryCast_HeapObject_NativeContext_Tagged, TryCast_HeapObject_Number_Tagged,
    TryCast_HeapObject_Object_Tagged, TryCast_HeapObject_PropertyCell_Tagged, TryCast_HeapObject_PrototypeInfo_Tagged,
    TryCast_HeapObject_ScopeInfo_Tagged, TryCast_HeapObject_Smi_Tagged, TryCast_HeapObject_String__Tagged,
    TryCast_HeapObject_TrustedObject_Tagged, TryCast_HeapObject_a945, TryCast_HeapObject_ad8b, TryCast_HeapObject_afb9,
    TryCast_HeapObject_bf00, TryCast_HeapObject_bf1b, TryCast_HeapObject_d00d, TryCast_HeapObject_d0bc,
    TryCast_HeapObject_d5fd, TryCast_HeapObject_e780, TryCast_HeapObject_e99d, TryCast_HeapObject_eb4c,
    TryCast_HeapObject_ec4f, TryCast_Smi_MaybeObject_Tagged,
};
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::contexts::ScriptContextTable;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    GetInitialFastElementsKind, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, IsFastElementsKind,
    RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS,
    RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS,
    RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS,
    UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::feedback_vector::{
    FeedbackNexus, FeedbackSlotKind, FeedbackVector, IsDefineKeyedOwnICKind, IsDefineKeyedOwnPropertyInLiteralKind,
    IsKeyedHasICKind, IsKeyedLoadICKind, IsKeyedStoreICKind, IsStoreInArrayLiteralICKind, NexusConfig,
    feedback_slot_kind,
};
use crate::src::objects::heap_object::{IsJSFunction_Tagged_HeapObject, IsPropertyCell};
use crate::src::objects::instance_type::JS_PROXY_TYPE;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{
    Tagged_1f9b, Tagged_5e7b, Tagged_69f1, Tagged_8a87, Tagged_AllocationSite, Tagged_ArrayBoilerplateDescription,
    Tagged_BytecodeArray, Tagged_Cell, Tagged_ClosureFeedbackCellArray, Tagged_Code, Tagged_Context,
    Tagged_DescriptorArray, Tagged_FeedbackCell, Tagged_FieldType, Tagged_FixedArray, Tagged_FixedArrayBase,
    Tagged_FunctionTemplateInfo, Tagged_HeapNumber, Tagged_HeapObject, Tagged_InternalizedString, Tagged_JSAny,
    Tagged_JSArray, Tagged_JSCallable, Tagged_JSFunction, Tagged_JSGlobalObject, Tagged_JSGlobalProxy,
    Tagged_JSModuleNamespace, Tagged_JSObject, Tagged_JSPrototype, Tagged_Map, Tagged_Name, Tagged_NativeContext,
    Tagged_Number, Tagged_Object, Tagged_ObjectBoilerplateDescription, Tagged_PropertyCell, Tagged_PrototypeInfo,
    Tagged_RegExpBoilerplateDescription, Tagged_ScopeInfo, Tagged_ScriptContextTable, Tagged_SeqOneByteString,
    Tagged_SeqTwoByteString, Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_String_, Tagged_TemplateObjectDescription,
    Tagged_TrustedByteArray, Tagged_TrustedObject, Tagged_Union_Smi_AllocationSite, Tagged_Union_TheHole_JSObject,
    Tagged_WasmInternalFunction, Tagged_WasmTrustedInstanceData, Tagged_WeakHomomorphicFixedArray, Tagged_accb,
    Tagged_b0e7,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::objects::type_hints::{
    BinaryOperationHint, CompareOperationHint, ForInHint, binary_operation_hint, compare_operation_hint, for_in_hint,
};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::{
    ZoneMap_MapRef_ZoneVector_MapRef, ZoneUnorderedMap_0fd0, ZoneUnorderedMap_FeedbackSource_7de8, ZoneVector_MapRef,
    ZoneVector_OptionalObjectRef, ZoneVector_ZoneVector_MapRef,
};

impl JSHeapBroker {
    #[inline]
    pub unsafe fn FindRootIndex(this: *mut Self, object: HeapObjectRef) -> optional_RootIndex {
        let mut raw_obj: Tagged_HeapObject = HeapObjectRef::object(&raw const object).op_deref();
        let known_in_ro_space: bool = TaggedImpl_1_usize::IsInMainCageBase(&raw mut raw_obj.base)
            && raw_obj.base.ptr() as u32 <= StaticReadOnlyRoot::kLastAllocatedRoot;
        // No root constant is a JSReceiver, and no JSReceiver is in RO space.
        if !known_in_ro_space && ObjectRef::IsJSReceiver(&raw const object.base) {
            return optional_RootIndex::new();
        }
        let mut root_index: RootIndex = 0;
        if RootIndexMap::Lookup(&raw const (*this).root_index_map_, raw_obj, &raw mut root_index) {
            return optional_RootIndex::new_RootIndex_0(root_index);
        }
        optional_RootIndex::new()
    }
}

impl JSHeapBroker_RecursiveMutexGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        mutex: *mut Mutex,
        mutex_depth_address: *mut i32,
    ) {
        (*this).mutex_depth_address_ = mutex_depth_address;
        (*this).initial_mutex_depth_ = *(*this).mutex_depth_address_;
        ParkedMutexGuardIf::ctor_LocalIsolate_ptr(
            &raw mut (*this).mutex_guard_,
            local_isolate,
            mutex,
            (*this).initial_mutex_depth_ == 0,
        );
        *(*this).mutex_depth_address_ = (*(*this).mutex_depth_address_).wrapping_add(1);
    }
}

impl JSHeapBroker_MapUpdaterGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, broker: *mut JSHeapBroker) {
        JSHeapBroker_RecursiveMutexGuardIfNeeded::ctor(
            this as *mut JSHeapBroker_RecursiveMutexGuardIfNeeded,
            JSHeapBroker::local_isolate_or_isolate(broker),
            Isolate::map_updater_access(JSHeapBroker::isolate(broker)),
            &raw mut (*broker).map_updater_mutex_depth_,
        );
    }
}

impl JSHeapBroker_BoilerplateMigrationGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, broker: *mut JSHeapBroker) {
        JSHeapBroker_RecursiveMutexGuardIfNeeded::ctor(
            this as *mut JSHeapBroker_RecursiveMutexGuardIfNeeded,
            JSHeapBroker::local_isolate_or_isolate(broker),
            Isolate::boilerplate_migration_access(JSHeapBroker::isolate(broker)),
            &raw mut (*broker).boilerplate_migration_mutex_depth_,
        );
    }
}

impl JSHeapBroker {
    pub unsafe fn IncrementTracingIndentation(this: *mut Self) {
        (*this).trace_indentation_ = (*this).trace_indentation_.wrapping_add(1);
    }

    pub unsafe fn DecrementTracingIndentation(this: *mut Self) {
        (*this).trace_indentation_ = (*this).trace_indentation_.wrapping_sub(1);
    }

    pub unsafe fn ctor_bool(
        this: *mut Self,
        isolate: *mut Isolate,
        broker_zone: *mut Zone,
        tracing_enabled: bool,
        code_kind: CodeKind,
    ) {
        (*this).isolate_ = isolate;
        (*this).cage_base_ = PtrComprCageBase::new_Isolate_ptr(isolate);
        (*this).zone_ = broker_zone;
        (*this).target_native_context_ = OptionalNativeContextRef::new();
        (*this).refs_ = Zone::New_RefsMap_u32_ref_f233(
            Self::zone(this),
            JSHeapBroker_kMinimalRefsBucketCount_.p(),
            &mut rt::zeroed!(AddressMatcher),
            &mut Self::zone(this),
        );
        RootIndexMap::ctor(&raw mut (*this).root_index_map_, isolate);
        (*this).mode_ = Self::kDisabled;
        (*this).tracing_enabled_ = tracing_enabled;
        (*this).code_kind_ = code_kind;
        (*this).ph_ = unique_ptr_PersistentHandles::new_98e8();
        (*this).local_isolate_ = std::ptr::null_mut::<LocalIsolate>();
        (*this).trace_indentation_ = 0;
        (*this).js_function_cache_worklist_ = std::ptr::null_mut::<JSFunctionData>();
        (*this).is_draining_js_function_cache_worklist_ = false;
        ZoneUnorderedMap_FeedbackSource_7de8::ctor(&raw mut (*this).feedback_, Self::zone(this), 0);
        ZoneUnorderedMap_0fd0::ctor(&raw mut (*this).property_access_infos_, Self::zone(this), 0);
        (*this).undefined_value_ = OptionalHeapObjectRef::new();
        (*this).the_hole_value_ = OptionalHeapObjectRef::new();
        (*this).null_value_ = OptionalHeapObjectRef::new();
        (*this).true_value_ = OptionalHeapObjectRef::new();
        (*this).false_value_ = OptionalHeapObjectRef::new();
        (*this).empty_string_ = OptionalInternalizedStringRef::new();
        (*this).prototype_string_ = OptionalInternalizedStringRef::new();
        (*this).name_string_ = OptionalInternalizedStringRef::new();
        (*this).length_string_ = OptionalInternalizedStringRef::new();
        (*this).byte_array_map_ = OptionalMapRef::new();
        (*this).fixed_array_map_ = OptionalMapRef::new();
        (*this).fixed_cow_array_map_ = OptionalMapRef::new();
        (*this).fixed_double_array_map_ = OptionalMapRef::new();
        (*this).hash_table_map_ = OptionalMapRef::new();
        (*this).symbol_map_ = OptionalMapRef::new();
        (*this).seq_one_byte_string_map_ = OptionalMapRef::new();
        (*this).internalized_one_byte_string_map_ = OptionalMapRef::new();
        (*this).shared_function_info_map_ = OptionalMapRef::new();
        (*this).cell_map_ = OptionalMapRef::new();
        (*this).global_property_cell_map_ = OptionalMapRef::new();
        (*this).heap_number_map_ = OptionalMapRef::new();
        (*this).transition_array_map_ = OptionalMapRef::new();
        (*this).property_array_map_ = OptionalMapRef::new();
        (*this).weak_fixed_array_map_ = OptionalMapRef::new();
        (*this).empty_enum_cache_ = OptionalHeapObjectRef::new();
        (*this).empty_scope_info_ = OptionalScopeInfoRef::new();
        (*this).empty_property_array_ = OptionalHeapObjectRef::new();
        (*this).empty_fixed_array_ = OptionalFixedArrayRef::new();
        (*this).empty_descriptor_array_ = OptionalDescriptorArrayRef::new();
        (*this).empty_weak_array_list_ = OptionalHeapObjectRef::new();
        (*this).invalid_prototype_validity_cell_ = OptionalCellRef::new();
        (*this).many_closures_cell_ = OptionalFeedbackCellRef::new();
        (*this).arguments_marker_ = OptionalHeapObjectRef::new();
        (*this).exception_ = OptionalHeapObjectRef::new();
        (*this).hash_table_hole_value_ = OptionalHeapObjectRef::new();
        (*this).optimized_out_ = OptionalHeapObjectRef::new();
        (*this).promise_hole_value_ = OptionalHeapObjectRef::new();
        (*this).property_cell_hole_value_ = OptionalHeapObjectRef::new();
        (*this).stale_register_ = OptionalHeapObjectRef::new();
        (*this).termination_exception_ = OptionalHeapObjectRef::new();
        (*this).tdz_hole_value_ = OptionalHeapObjectRef::new();
        (*this).uninitialized_value_ = OptionalHeapObjectRef::new();
        (*this).meta_map_ = OptionalMapRef::new();
        (*this).weak_homomorphic_fixed_array_map_ = OptionalMapRef::new();
        (*this).free_space_map_ = OptionalMapRef::new();
        (*this).one_pointer_filler_map_ = OptionalMapRef::new();
        (*this).two_pointer_filler_map_ = OptionalMapRef::new();
        (*this).accessor_info_map_ = OptionalMapRef::new();
        (*this).array_list_map_ = OptionalMapRef::new();
        (*this).bigint_map_ = OptionalMapRef::new();
        (*this).closure_feedback_cell_array_map_ = OptionalMapRef::new();
        (*this).context_cell_map_ = OptionalMapRef::new();
        (*this).coverage_info_map_ = OptionalMapRef::new();
        (*this).dictionary_template_info_map_ = OptionalMapRef::new();
        (*this).double_string_cache_map_ = OptionalMapRef::new();
        (*this).feedback_metadata_map_ = OptionalMapRef::new();
        (*this).feedback_vector_map_ = OptionalMapRef::new();
        (*this).foreign_map_ = OptionalMapRef::new();
        (*this).hash_seed_wrapper_map_ = OptionalMapRef::new();
        (*this).function_template_info_map_ = OptionalMapRef::new();
        (*this).global_dictionary_map_ = OptionalMapRef::new();
        (*this).interceptor_info_map_ = OptionalMapRef::new();
        (*this).many_closures_cell_map_ = OptionalMapRef::new();
        (*this).mega_dom_handler_map_ = OptionalMapRef::new();
        (*this).module_info_map_ = OptionalMapRef::new();
        (*this).name_dictionary_map_ = OptionalMapRef::new();
        (*this).name_to_index_hash_table_map_ = OptionalMapRef::new();
        (*this).no_closures_cell_map_ = OptionalMapRef::new();
        (*this).number_dictionary_map_ = OptionalMapRef::new();
        (*this).object_boilerplate_description_map_ = OptionalMapRef::new();
        (*this).object_template_info_map_ = OptionalMapRef::new();
        (*this).one_closure_cell_map_ = OptionalMapRef::new();
        (*this).ordered_hash_map_map_ = OptionalMapRef::new();
        (*this).ordered_hash_set_map_ = OptionalMapRef::new();
        (*this).ordered_name_dictionary_map_ = OptionalMapRef::new();
        (*this).preparse_data_map_ = OptionalMapRef::new();
        (*this).regexp_match_info_map_ = OptionalMapRef::new();
        (*this).registered_symbol_table_map_ = OptionalMapRef::new();
        (*this).scope_info_map_ = OptionalMapRef::new();
        (*this).script_context_table_map_ = OptionalMapRef::new();
        (*this).sloppy_arguments_elements_map_ = OptionalMapRef::new();
        (*this).simple_name_dictionary_map_ = OptionalMapRef::new();
        (*this).simple_number_dictionary_map_ = OptionalMapRef::new();
        (*this).small_ordered_hash_map_map_ = OptionalMapRef::new();
        (*this).small_ordered_hash_set_map_ = OptionalMapRef::new();
        (*this).small_ordered_name_dictionary_map_ = OptionalMapRef::new();
        (*this).source_text_module_map_ = OptionalMapRef::new();
        (*this).swiss_name_dictionary_map_ = OptionalMapRef::new();
        (*this).synthetic_module_map_ = OptionalMapRef::new();
        (*this).wasm_func_ref_map_ = OptionalMapRef::new();
        (*this).wasm_null_map_ = OptionalMapRef::new();
        (*this).wasm_resume_data_map_ = OptionalMapRef::new();
        (*this).wasm_continuation_object_map_ = OptionalMapRef::new();
        (*this).wasm_stack_object_map_ = OptionalMapRef::new();
        (*this).wasm_type_info_map_ = OptionalMapRef::new();
        (*this).weak_array_list_map_ = OptionalMapRef::new();
        (*this).ephemeron_hash_table_map_ = OptionalMapRef::new();
        (*this).embedder_data_array_map_ = OptionalMapRef::new();
        (*this).weak_cell_map_ = OptionalMapRef::new();
        (*this).uninitialized_heap_number_map_ = OptionalMapRef::new();
        (*this).atom_regexp_data_map_ = OptionalMapRef::new();
        (*this).code_map_ = OptionalMapRef::new();
        (*this).debug_info_map_ = OptionalMapRef::new();
        (*this).instruction_stream_map_ = OptionalMapRef::new();
        (*this).interpreter_data_map_ = OptionalMapRef::new();
        (*this).ir_regexp_data_map_ = OptionalMapRef::new();
        (*this).protected_fixed_array_map_ = OptionalMapRef::new();
        (*this).protected_weak_fixed_array_map_ = OptionalMapRef::new();
        (*this).regexp_data_map_ = OptionalMapRef::new();
        (*this).shared_function_info_wrapper_map_ = OptionalMapRef::new();
        (*this).trusted_foreign_map_ = OptionalMapRef::new();
        (*this).trusted_weak_fixed_array_map_ = OptionalMapRef::new();
        (*this).wasm_capi_function_data_map_ = OptionalMapRef::new();
        (*this).wasm_dispatch_table_map_ = OptionalMapRef::new();
        (*this).wasm_dispatch_table_for_imports_map_ = OptionalMapRef::new();
        (*this).wasm_exported_function_data_map_ = OptionalMapRef::new();
        (*this).wasm_import_data_map_ = OptionalMapRef::new();
        (*this).wasm_internal_function_map_ = OptionalMapRef::new();
        (*this).wasm_suspender_object_map_ = OptionalMapRef::new();
        (*this).wasm_trusted_instance_data_map_ = OptionalMapRef::new();
        (*this).bytecode_array_map_ = OptionalMapRef::new();
        (*this).trusted_byte_array_map_ = OptionalMapRef::new();
        (*this).trusted_fixed_array_map_ = OptionalMapRef::new();
        (*this).uncompiled_data_without_preparse_data_map_ = OptionalMapRef::new();
        (*this).uncompiled_data_with_preparse_data_map_ = OptionalMapRef::new();
        (*this).uncompiled_data_without_preparse_data_with_job_map_ = OptionalMapRef::new();
        (*this).uncompiled_data_with_preparse_data_and_job_map_ = OptionalMapRef::new();
        (*this).seq_two_byte_string_map_ = OptionalMapRef::new();
        (*this).cons_two_byte_string_map_ = OptionalMapRef::new();
        (*this).cons_one_byte_string_map_ = OptionalMapRef::new();
        (*this).thin_two_byte_string_map_ = OptionalMapRef::new();
        (*this).thin_one_byte_string_map_ = OptionalMapRef::new();
        (*this).sliced_two_byte_string_map_ = OptionalMapRef::new();
        (*this).sliced_one_byte_string_map_ = OptionalMapRef::new();
        (*this).external_two_byte_string_map_ = OptionalMapRef::new();
        (*this).external_one_byte_string_map_ = OptionalMapRef::new();
        (*this).internalized_two_byte_string_map_ = OptionalMapRef::new();
        (*this).external_internalized_two_byte_string_map_ = OptionalMapRef::new();
        (*this).external_internalized_one_byte_string_map_ = OptionalMapRef::new();
        (*this).uncached_external_internalized_two_byte_string_map_ = OptionalMapRef::new();
        (*this).uncached_external_internalized_one_byte_string_map_ = OptionalMapRef::new();
        (*this).uncached_external_two_byte_string_map_ = OptionalMapRef::new();
        (*this).uncached_external_one_byte_string_map_ = OptionalMapRef::new();
        (*this).shared_seq_one_byte_string_map_ = OptionalMapRef::new();
        (*this).shared_seq_two_byte_string_map_ = OptionalMapRef::new();
        (*this).shared_external_one_byte_string_map_ = OptionalMapRef::new();
        (*this).shared_external_two_byte_string_map_ = OptionalMapRef::new();
        (*this).shared_uncached_external_one_byte_string_map_ = OptionalMapRef::new();
        (*this).shared_uncached_external_two_byte_string_map_ = OptionalMapRef::new();
        (*this).undefined_map_ = OptionalMapRef::new();
        (*this).null_map_ = OptionalMapRef::new();
        (*this).boolean_map_ = OptionalMapRef::new();
        (*this).hole_map_ = OptionalMapRef::new();
        (*this).descriptor_array_map_ = OptionalMapRef::new();
        (*this).on_heap_basic_block_profiler_data_map_ = OptionalMapRef::new();
        (*this).turbofan_bitset_type_map_ = OptionalMapRef::new();
        (*this).turbofan_union_type_map_ = OptionalMapRef::new();
        (*this).turbofan_range_type_map_ = OptionalMapRef::new();
        (*this).turbofan_heap_constant_type_map_ = OptionalMapRef::new();
        (*this).turbofan_other_number_constant_type_map_ = OptionalMapRef::new();
        (*this).turboshaft_word32range_type_map_ = OptionalMapRef::new();
        (*this).turboshaft_word32set_type_map_ = OptionalMapRef::new();
        (*this).turboshaft_word64range_type_map_ = OptionalMapRef::new();
        (*this).turboshaft_word64set_type_map_ = OptionalMapRef::new();
        (*this).turboshaft_float64range_type_map_ = OptionalMapRef::new();
        (*this).turboshaft_float64set_type_map_ = OptionalMapRef::new();
        (*this).sort_state_map_ = OptionalMapRef::new();
        (*this).wasm_fast_api_call_data_map_ = OptionalMapRef::new();
        (*this).wasm_string_view_iter_map_ = OptionalMapRef::new();
        (*this).empty_byte_array_ = OptionalHeapObjectRef::new();
        (*this).empty_object_boilerplate_description_ = OptionalObjectBoilerplateDescriptionRef::new();
        (*this).empty_array_boilerplate_description_ = OptionalArrayBoilerplateDescriptionRef::new();
        (*this).empty_closure_feedback_cell_array_ = OptionalHeapObjectRef::new();
        (*this).empty_slow_element_dictionary_ = OptionalHeapObjectRef::new();
        (*this).empty_ordered_hash_map_ = OptionalHeapObjectRef::new();
        (*this).empty_ordered_hash_set_ = OptionalHeapObjectRef::new();
        (*this).empty_feedback_metadata_ = OptionalHeapObjectRef::new();
        (*this).empty_property_dictionary_ = OptionalHeapObjectRef::new();
        (*this).empty_ordered_property_dictionary_ = OptionalHeapObjectRef::new();
        (*this).empty_swiss_property_dictionary_ = OptionalHeapObjectRef::new();
        (*this).noop_named_interceptor_info_ = OptionalHeapObjectRef::new();
        (*this).noop_indexed_interceptor_info_ = OptionalHeapObjectRef::new();
        (*this).empty_array_list_ = OptionalHeapObjectRef::new();
        (*this).empty_weak_fixed_array_ = OptionalHeapObjectRef::new();
        (*this).nan_value_ = OptionalHeapNumberRef::new();
        (*this).undefined_nan_value_ = OptionalHeapNumberRef::new();
        (*this).hole_nan_value_ = OptionalHeapNumberRef::new();
        (*this).infinity_value_ = OptionalHeapNumberRef::new();
        (*this).minus_zero_value_ = OptionalHeapNumberRef::new();
        (*this).minus_infinity_value_ = OptionalHeapNumberRef::new();
        (*this).max_safe_integer_ = OptionalHeapNumberRef::new();
        (*this).max_uint_32_ = OptionalHeapNumberRef::new();
        (*this).smi_min_value_ = OptionalHeapNumberRef::new();
        (*this).smi_max_value_plus_one_ = OptionalHeapNumberRef::new();
        (*this).self_reference_marker_ = OptionalHeapObjectRef::new();
        (*this).basic_block_counters_marker_ = OptionalHeapObjectRef::new();
        (*this).global_this_binding_scope_info_ = OptionalScopeInfoRef::new();
        (*this).empty_function_scope_info_ = OptionalScopeInfoRef::new();
        (*this).native_scope_info_ = OptionalScopeInfoRef::new();
        (*this).shadow_realm_scope_info_ = OptionalScopeInfoRef::new();
        (*this).empty_symbol_table_ = OptionalHeapObjectRef::new();
        (*this).undefined_context_cell_ = OptionalContextCellRef::new();
        (*this).hash_seed_ = OptionalHeapObjectRef::new();
        (*this).preallocated_number_string_table_ = OptionalFixedArrayRef::new();
        (*this).wasm_null_ = OptionalHeapObjectRef::new();
        (*this).enumerable_string_ = OptionalInternalizedStringRef::new();
        (*this).configurable_string_ = OptionalInternalizedStringRef::new();
        (*this).value_string_ = OptionalInternalizedStringRef::new();
        (*this).writable_string_ = OptionalInternalizedStringRef::new();
        (*this).adoptText_string_ = OptionalInternalizedStringRef::new();
        (*this).approximatelySign_string_ = OptionalInternalizedStringRef::new();
        (*this).baseName_string_ = OptionalInternalizedStringRef::new();
        (*this).accounting_string_ = OptionalInternalizedStringRef::new();
        (*this).breakType_string_ = OptionalInternalizedStringRef::new();
        (*this).calendars_string_ = OptionalInternalizedStringRef::new();
        (*this).cardinal_string_ = OptionalInternalizedStringRef::new();
        (*this).caseFirst_string_ = OptionalInternalizedStringRef::new();
        (*this).ceil_string_ = OptionalInternalizedStringRef::new();
        (*this).compare_string_ = OptionalInternalizedStringRef::new();
        (*this).collation_string_ = OptionalInternalizedStringRef::new();
        (*this).collations_string_ = OptionalInternalizedStringRef::new();
        (*this).compact_string_ = OptionalInternalizedStringRef::new();
        (*this).compactDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).currency_string_ = OptionalInternalizedStringRef::new();
        (*this).currencyDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).currencySign_string_ = OptionalInternalizedStringRef::new();
        (*this).dateStyle_string_ = OptionalInternalizedStringRef::new();
        (*this).dateTimeField_string_ = OptionalInternalizedStringRef::new();
        (*this).dayPeriod_string_ = OptionalInternalizedStringRef::new();
        (*this).daysDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).decimal_string_ = OptionalInternalizedStringRef::new();
        (*this).dialect_string_ = OptionalInternalizedStringRef::new();
        (*this).digital_string_ = OptionalInternalizedStringRef::new();
        (*this).endRange_string_ = OptionalInternalizedStringRef::new();
        (*this).engineering_string_ = OptionalInternalizedStringRef::new();
        (*this).exceptZero_string_ = OptionalInternalizedStringRef::new();
        (*this).expand_string_ = OptionalInternalizedStringRef::new();
        (*this).exponentInteger_string_ = OptionalInternalizedStringRef::new();
        (*this).exponentMinusSign_string_ = OptionalInternalizedStringRef::new();
        (*this).exponentSeparator_string_ = OptionalInternalizedStringRef::new();
        (*this).fallback_string_ = OptionalInternalizedStringRef::new();
        (*this).first_string_ = OptionalInternalizedStringRef::new();
        (*this).firstDay_string_ = OptionalInternalizedStringRef::new();
        (*this).firstDayOfWeek_string_ = OptionalInternalizedStringRef::new();
        (*this).floor_string_ = OptionalInternalizedStringRef::new();
        (*this).format_string_ = OptionalInternalizedStringRef::new();
        (*this).formatMatcher_string_ = OptionalInternalizedStringRef::new();
        (*this).fraction_string_ = OptionalInternalizedStringRef::new();
        (*this).fractionalDigits_string_ = OptionalInternalizedStringRef::new();
        (*this).fractionalSecond_string_ = OptionalInternalizedStringRef::new();
        (*this).full_string_ = OptionalInternalizedStringRef::new();
        (*this).granularity_string_ = OptionalInternalizedStringRef::new();
        (*this).grapheme_string_ = OptionalInternalizedStringRef::new();
        (*this).group_string_ = OptionalInternalizedStringRef::new();
        (*this).h11_string_ = OptionalInternalizedStringRef::new();
        (*this).h12_string_ = OptionalInternalizedStringRef::new();
        (*this).h23_string_ = OptionalInternalizedStringRef::new();
        (*this).h24_string_ = OptionalInternalizedStringRef::new();
        (*this).halfCeil_string_ = OptionalInternalizedStringRef::new();
        (*this).halfEven_string_ = OptionalInternalizedStringRef::new();
        (*this).halfExpand_string_ = OptionalInternalizedStringRef::new();
        (*this).halfFloor_string_ = OptionalInternalizedStringRef::new();
        (*this).halfTrunc_string_ = OptionalInternalizedStringRef::new();
        (*this).hour12_string_ = OptionalInternalizedStringRef::new();
        (*this).hourCycle_string_ = OptionalInternalizedStringRef::new();
        (*this).hourCycles_string_ = OptionalInternalizedStringRef::new();
        (*this).hoursDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).ideo_string_ = OptionalInternalizedStringRef::new();
        (*this).ignorePunctuation_string_ = OptionalInternalizedStringRef::new();
        (*this).Invalid_Date_string_ = OptionalInternalizedStringRef::new();
        (*this).integer_string_ = OptionalInternalizedStringRef::new();
        (*this).isWordLike_string_ = OptionalInternalizedStringRef::new();
        (*this).kana_string_ = OptionalInternalizedStringRef::new();
        (*this).language_string_ = OptionalInternalizedStringRef::new();
        (*this).languageDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).lessPrecision_string_ = OptionalInternalizedStringRef::new();
        (*this).letter_string_ = OptionalInternalizedStringRef::new();
        (*this).list_string_ = OptionalInternalizedStringRef::new();
        (*this).literal_string_ = OptionalInternalizedStringRef::new();
        (*this).locale_string_ = OptionalInternalizedStringRef::new();
        (*this).localeMatcher_string_ = OptionalInternalizedStringRef::new();
        (*this).loose_string_ = OptionalInternalizedStringRef::new();
        (*this).lower_string_ = OptionalInternalizedStringRef::new();
        (*this).ltr_string_ = OptionalInternalizedStringRef::new();
        (*this).maximumFractionDigits_string_ = OptionalInternalizedStringRef::new();
        (*this).maximumSignificantDigits_string_ = OptionalInternalizedStringRef::new();
        (*this).microsecondsDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).millisecondsDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).min2_string_ = OptionalInternalizedStringRef::new();
        (*this).minimalDays_string_ = OptionalInternalizedStringRef::new();
        (*this).minimumFractionDigits_string_ = OptionalInternalizedStringRef::new();
        (*this).minimumIntegerDigits_string_ = OptionalInternalizedStringRef::new();
        (*this).minimumSignificantDigits_string_ = OptionalInternalizedStringRef::new();
        (*this).minus_0_ = OptionalInternalizedStringRef::new();
        (*this).minusSign_string_ = OptionalInternalizedStringRef::new();
        (*this).minutesDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).monthsDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).morePrecision_string_ = OptionalInternalizedStringRef::new();
        (*this).nan_string_ = OptionalInternalizedStringRef::new();
        (*this).nanosecondsDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).narrowSymbol_string_ = OptionalInternalizedStringRef::new();
        (*this).negative_string_ = OptionalInternalizedStringRef::new();
        (*this).never_string_ = OptionalInternalizedStringRef::new();
        (*this).none_string_ = OptionalInternalizedStringRef::new();
        (*this).notation_string_ = OptionalInternalizedStringRef::new();
        (*this).normal_string_ = OptionalInternalizedStringRef::new();
        (*this).numberingSystem_string_ = OptionalInternalizedStringRef::new();
        (*this).numberingSystems_string_ = OptionalInternalizedStringRef::new();
        (*this).numeric_string_ = OptionalInternalizedStringRef::new();
        (*this).ordinal_string_ = OptionalInternalizedStringRef::new();
        (*this).percentSign_string_ = OptionalInternalizedStringRef::new();
        (*this).plusSign_string_ = OptionalInternalizedStringRef::new();
        (*this).quarter_string_ = OptionalInternalizedStringRef::new();
        (*this).region_string_ = OptionalInternalizedStringRef::new();
        (*this).relatedYear_string_ = OptionalInternalizedStringRef::new();
        (*this).roundingPriority_string_ = OptionalInternalizedStringRef::new();
        (*this).rtl_string_ = OptionalInternalizedStringRef::new();
        (*this).scientific_string_ = OptionalInternalizedStringRef::new();
        (*this).secondsDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).segment_string_ = OptionalInternalizedStringRef::new();
        (*this).SegmentIterator_string_ = OptionalInternalizedStringRef::new();
        (*this).Segments_string_ = OptionalInternalizedStringRef::new();
        (*this).sensitivity_string_ = OptionalInternalizedStringRef::new();
        (*this).sep_string_ = OptionalInternalizedStringRef::new();
        (*this).shared_string_ = OptionalInternalizedStringRef::new();
        (*this).signDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).standard_string_ = OptionalInternalizedStringRef::new();
        (*this).startRange_string_ = OptionalInternalizedStringRef::new();
        (*this).strict_string_ = OptionalInternalizedStringRef::new();
        (*this).stripIfInteger_string_ = OptionalInternalizedStringRef::new();
        (*this).style_string_ = OptionalInternalizedStringRef::new();
        (*this).term_string_ = OptionalInternalizedStringRef::new();
        (*this).textInfo_string_ = OptionalInternalizedStringRef::new();
        (*this).timeStyle_string_ = OptionalInternalizedStringRef::new();
        (*this).timeZones_string_ = OptionalInternalizedStringRef::new();
        (*this).trailingZeroDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).trunc_string_ = OptionalInternalizedStringRef::new();
        (*this).two_digit_string_ = OptionalInternalizedStringRef::new();
        (*this).type_string_ = OptionalInternalizedStringRef::new();
        (*this).unknown_string_ = OptionalInternalizedStringRef::new();
        (*this).upper_string_ = OptionalInternalizedStringRef::new();
        (*this).usage_string_ = OptionalInternalizedStringRef::new();
        (*this).useGrouping_string_ = OptionalInternalizedStringRef::new();
        (*this).unitDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).variants_string_ = OptionalInternalizedStringRef::new();
        (*this).weekday_string_ = OptionalInternalizedStringRef::new();
        (*this).weekend_string_ = OptionalInternalizedStringRef::new();
        (*this).weeksDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).weekInfo_string_ = OptionalInternalizedStringRef::new();
        (*this).yearName_string_ = OptionalInternalizedStringRef::new();
        (*this).yearsDisplay_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_nul_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_soh_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_stx_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_etx_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_eot_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_enq_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_ack_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_bel_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_bs_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_ht_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_lf_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_vt_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_ff_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_cr_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_so_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_si_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_dle_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_dc1_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_dc2_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_dc3_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_dc4_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_nak_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_syn_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_etb_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_can_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_em_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_sub_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_esc_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_fs_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_gs_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_rs_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_us_string_ = OptionalInternalizedStringRef::new();
        (*this).space_string_ = OptionalInternalizedStringRef::new();
        (*this).exclamation_mark_string_ = OptionalInternalizedStringRef::new();
        (*this).double_quotes_string_ = OptionalInternalizedStringRef::new();
        (*this).hash_string_ = OptionalInternalizedStringRef::new();
        (*this).dollar_string_ = OptionalInternalizedStringRef::new();
        (*this).percent_sign_string_ = OptionalInternalizedStringRef::new();
        (*this).ampersand_string_ = OptionalInternalizedStringRef::new();
        (*this).single_quote_string_ = OptionalInternalizedStringRef::new();
        (*this).open_parenthesis_string_ = OptionalInternalizedStringRef::new();
        (*this).close_parenthesis_string_ = OptionalInternalizedStringRef::new();
        (*this).asterisk_string_ = OptionalInternalizedStringRef::new();
        (*this).plus_string_ = OptionalInternalizedStringRef::new();
        (*this).comma_string_ = OptionalInternalizedStringRef::new();
        (*this).minus_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_string_ = OptionalInternalizedStringRef::new();
        (*this).slash_string_ = OptionalInternalizedStringRef::new();
        (*this).zero_string_ = OptionalInternalizedStringRef::new();
        (*this).one_string_ = OptionalInternalizedStringRef::new();
        (*this).two_string_ = OptionalInternalizedStringRef::new();
        (*this).three_string_ = OptionalInternalizedStringRef::new();
        (*this).four_string_ = OptionalInternalizedStringRef::new();
        (*this).five_string_ = OptionalInternalizedStringRef::new();
        (*this).six_string_ = OptionalInternalizedStringRef::new();
        (*this).seven_string_ = OptionalInternalizedStringRef::new();
        (*this).eight_string_ = OptionalInternalizedStringRef::new();
        (*this).nine_string_ = OptionalInternalizedStringRef::new();
        (*this).colon_string_ = OptionalInternalizedStringRef::new();
        (*this).semicolon_string_ = OptionalInternalizedStringRef::new();
        (*this).less_than_string_ = OptionalInternalizedStringRef::new();
        (*this).equals_string_ = OptionalInternalizedStringRef::new();
        (*this).greater_than_string_ = OptionalInternalizedStringRef::new();
        (*this).question_mark_string_ = OptionalInternalizedStringRef::new();
        (*this).at_sign_string_ = OptionalInternalizedStringRef::new();
        (*this).A_string_ = OptionalInternalizedStringRef::new();
        (*this).B_string_ = OptionalInternalizedStringRef::new();
        (*this).C_string_ = OptionalInternalizedStringRef::new();
        (*this).D_string_ = OptionalInternalizedStringRef::new();
        (*this).E_string_ = OptionalInternalizedStringRef::new();
        (*this).F_string_ = OptionalInternalizedStringRef::new();
        (*this).G_string_ = OptionalInternalizedStringRef::new();
        (*this).H_string_ = OptionalInternalizedStringRef::new();
        (*this).I_string_ = OptionalInternalizedStringRef::new();
        (*this).J_string_ = OptionalInternalizedStringRef::new();
        (*this).K_string_ = OptionalInternalizedStringRef::new();
        (*this).L_string_ = OptionalInternalizedStringRef::new();
        (*this).M_string_ = OptionalInternalizedStringRef::new();
        (*this).N_string_ = OptionalInternalizedStringRef::new();
        (*this).O_string_ = OptionalInternalizedStringRef::new();
        (*this).P_string_ = OptionalInternalizedStringRef::new();
        (*this).Q_string_ = OptionalInternalizedStringRef::new();
        (*this).R_string_ = OptionalInternalizedStringRef::new();
        (*this).S_string_ = OptionalInternalizedStringRef::new();
        (*this).T_string_ = OptionalInternalizedStringRef::new();
        (*this).U_string_ = OptionalInternalizedStringRef::new();
        (*this).V_string_ = OptionalInternalizedStringRef::new();
        (*this).W_string_ = OptionalInternalizedStringRef::new();
        (*this).X_string_ = OptionalInternalizedStringRef::new();
        (*this).Y_string_ = OptionalInternalizedStringRef::new();
        (*this).Z_string_ = OptionalInternalizedStringRef::new();
        (*this).open_bracket_string_ = OptionalInternalizedStringRef::new();
        (*this).backslash_string_ = OptionalInternalizedStringRef::new();
        (*this).close_bracket_string_ = OptionalInternalizedStringRef::new();
        (*this).caret_string_ = OptionalInternalizedStringRef::new();
        (*this).underscore_string_ = OptionalInternalizedStringRef::new();
        (*this).backtick_string_ = OptionalInternalizedStringRef::new();
        (*this).a_string_ = OptionalInternalizedStringRef::new();
        (*this).b_string_ = OptionalInternalizedStringRef::new();
        (*this).c_string_ = OptionalInternalizedStringRef::new();
        (*this).d_string_ = OptionalInternalizedStringRef::new();
        (*this).e_string_ = OptionalInternalizedStringRef::new();
        (*this).f_string_ = OptionalInternalizedStringRef::new();
        (*this).g_string_ = OptionalInternalizedStringRef::new();
        (*this).h_string_ = OptionalInternalizedStringRef::new();
        (*this).i_string_ = OptionalInternalizedStringRef::new();
        (*this).j_string_ = OptionalInternalizedStringRef::new();
        (*this).k_string_ = OptionalInternalizedStringRef::new();
        (*this).l_string_ = OptionalInternalizedStringRef::new();
        (*this).m_string_ = OptionalInternalizedStringRef::new();
        (*this).n_string_ = OptionalInternalizedStringRef::new();
        (*this).o_string_ = OptionalInternalizedStringRef::new();
        (*this).p_string_ = OptionalInternalizedStringRef::new();
        (*this).q_string_ = OptionalInternalizedStringRef::new();
        (*this).r_string_ = OptionalInternalizedStringRef::new();
        (*this).s_string_ = OptionalInternalizedStringRef::new();
        (*this).t_string_ = OptionalInternalizedStringRef::new();
        (*this).u_string_ = OptionalInternalizedStringRef::new();
        (*this).v_string_ = OptionalInternalizedStringRef::new();
        (*this).w_string_ = OptionalInternalizedStringRef::new();
        (*this).x_string_ = OptionalInternalizedStringRef::new();
        (*this).y_string_ = OptionalInternalizedStringRef::new();
        (*this).z_string_ = OptionalInternalizedStringRef::new();
        (*this).open_brace_string_ = OptionalInternalizedStringRef::new();
        (*this).pipe_string_ = OptionalInternalizedStringRef::new();
        (*this).close_brace_string_ = OptionalInternalizedStringRef::new();
        (*this).tilde_string_ = OptionalInternalizedStringRef::new();
        (*this).ascii_del_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_80_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_81_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_82_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_83_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_84_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_85_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_86_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_87_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_88_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_89_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_8a_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_8b_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_8c_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_8d_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_8e_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_8f_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_90_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_91_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_92_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_93_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_94_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_95_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_96_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_97_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_98_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_99_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_9a_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_9b_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_9c_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_9d_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_9e_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_9f_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a0_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a1_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a2_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a3_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a4_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a5_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a6_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a7_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a8_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_a9_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_aa_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ab_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ac_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ad_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ae_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_af_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b0_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b1_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b2_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b3_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b4_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b5_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b6_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b7_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b8_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_b9_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ba_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_bb_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_bc_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_bd_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_be_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_bf_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c0_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c1_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c2_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c3_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c4_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c5_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c6_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c7_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c8_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_c9_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ca_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_cb_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_cc_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_cd_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ce_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_cf_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d0_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d1_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d2_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d3_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d4_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d5_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d6_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d7_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d8_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_d9_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_da_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_db_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_dc_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_dd_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_de_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_df_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e0_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e1_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e2_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e3_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e4_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e5_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e6_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e7_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e8_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_e9_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ea_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_eb_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ec_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ed_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ee_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ef_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f0_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f1_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f2_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f3_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f4_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f5_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f6_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f7_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f8_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_f9_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_fa_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_fb_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_fc_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_fd_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_fe_string_ = OptionalInternalizedStringRef::new();
        (*this).latin1_ff_string_ = OptionalInternalizedStringRef::new();
        (*this).add_string_ = OptionalInternalizedStringRef::new();
        (*this).AggregateError_string_ = OptionalInternalizedStringRef::new();
        (*this).alphabet_string_ = OptionalInternalizedStringRef::new();
        (*this).always_string_ = OptionalInternalizedStringRef::new();
        (*this).anonymous_string_ = OptionalInternalizedStringRef::new();
        (*this).apply_string_ = OptionalInternalizedStringRef::new();
        (*this).Arguments_string_ = OptionalInternalizedStringRef::new();
        (*this).arguments_string_ = OptionalInternalizedStringRef::new();
        (*this).arguments_to_string_ = OptionalInternalizedStringRef::new();
        (*this).Array_string_ = OptionalInternalizedStringRef::new();
        (*this).array_to_string_ = OptionalInternalizedStringRef::new();
        (*this).ArrayBuffer_string_ = OptionalInternalizedStringRef::new();
        (*this).ArrayIterator_string_ = OptionalInternalizedStringRef::new();
        (*this).as_string_ = OptionalInternalizedStringRef::new();
        (*this).assert_string_ = OptionalInternalizedStringRef::new();
        (*this).async_string_ = OptionalInternalizedStringRef::new();
        (*this).auto_string_ = OptionalInternalizedStringRef::new();
        (*this).BigInt64Array_string_ = OptionalInternalizedStringRef::new();
        (*this).BigInt_string_ = OptionalInternalizedStringRef::new();
        (*this).bigint_string_ = OptionalInternalizedStringRef::new();
        (*this).BigUint64Array_string_ = OptionalInternalizedStringRef::new();
        (*this).bind_string_ = OptionalInternalizedStringRef::new();
        (*this).blank_string_ = OptionalInternalizedStringRef::new();
        (*this).Boolean_string_ = OptionalInternalizedStringRef::new();
        (*this).boolean_string_ = OptionalInternalizedStringRef::new();
        (*this).boolean_to_string_ = OptionalInternalizedStringRef::new();
        (*this).bound__string_ = OptionalInternalizedStringRef::new();
        (*this).buffer_string_ = OptionalInternalizedStringRef::new();
        (*this).byte_length_string_ = OptionalInternalizedStringRef::new();
        (*this).byte_offset_string_ = OptionalInternalizedStringRef::new();
        (*this).calendar_string_ = OptionalInternalizedStringRef::new();
        (*this).calendarId_string_ = OptionalInternalizedStringRef::new();
        (*this).calendarName_string_ = OptionalInternalizedStringRef::new();
        (*this).callee_string_ = OptionalInternalizedStringRef::new();
        (*this).caller_string_ = OptionalInternalizedStringRef::new();
        (*this).cause_string_ = OptionalInternalizedStringRef::new();
        (*this).character_string_ = OptionalInternalizedStringRef::new();
        (*this).code_string_ = OptionalInternalizedStringRef::new();
        (*this).column_string_ = OptionalInternalizedStringRef::new();
        (*this).CompileError_string_ = OptionalInternalizedStringRef::new();
        (*this).computed_string_ = OptionalInternalizedStringRef::new();
        (*this).conjunction_string_ = OptionalInternalizedStringRef::new();
        (*this).console_string_ = OptionalInternalizedStringRef::new();
        (*this).constrain_string_ = OptionalInternalizedStringRef::new();
        (*this).construct_string_ = OptionalInternalizedStringRef::new();
        (*this).current_string_ = OptionalInternalizedStringRef::new();
        (*this).Date_string_ = OptionalInternalizedStringRef::new();
        (*this).date_to_string_ = OptionalInternalizedStringRef::new();
        (*this).dateAdd_string_ = OptionalInternalizedStringRef::new();
        (*this).dateFromFields_string_ = OptionalInternalizedStringRef::new();
        (*this).dateUntil_string_ = OptionalInternalizedStringRef::new();
        (*this).day_string_ = OptionalInternalizedStringRef::new();
        (*this).dayOfWeek_string_ = OptionalInternalizedStringRef::new();
        (*this).dayOfYear_string_ = OptionalInternalizedStringRef::new();
        (*this).days_string_ = OptionalInternalizedStringRef::new();
        (*this).daysInMonth_string_ = OptionalInternalizedStringRef::new();
        (*this).daysInWeek_string_ = OptionalInternalizedStringRef::new();
        (*this).daysInYear_string_ = OptionalInternalizedStringRef::new();
        (*this).default_string_ = OptionalInternalizedStringRef::new();
        (*this).defer_string_ = OptionalInternalizedStringRef::new();
        (*this).Deferred_Module_string_ = OptionalInternalizedStringRef::new();
        (*this).defineProperty_string_ = OptionalInternalizedStringRef::new();
        (*this).deleteProperty_string_ = OptionalInternalizedStringRef::new();
        (*this).detached_string_ = OptionalInternalizedStringRef::new();
        (*this).direction_string_ = OptionalInternalizedStringRef::new();
        (*this).disambiguation_string_ = OptionalInternalizedStringRef::new();
        (*this).disjunction_string_ = OptionalInternalizedStringRef::new();
        (*this).disposed_string_ = OptionalInternalizedStringRef::new();
        (*this).done_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_brand_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_catch_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_default_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_for_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_generator_object_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_home_object_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_new_target_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_repl_result_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_result_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_static_home_object_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_switch_tag_string_ = OptionalInternalizedStringRef::new();
        (*this).dot_this_function_string_ = OptionalInternalizedStringRef::new();
        (*this).dotAll_string_ = OptionalInternalizedStringRef::new();
        (*this).element_string_ = OptionalInternalizedStringRef::new();
        (*this).epochMilliseconds_string_ = OptionalInternalizedStringRef::new();
        (*this).epochNanoseconds_string_ = OptionalInternalizedStringRef::new();
        (*this).era_string_ = OptionalInternalizedStringRef::new();
        (*this).eraYear_string_ = OptionalInternalizedStringRef::new();
        (*this).Error_string_ = OptionalInternalizedStringRef::new();
        (*this).error_string_ = OptionalInternalizedStringRef::new();
        (*this).error_to_string_ = OptionalInternalizedStringRef::new();
        (*this).errors_string_ = OptionalInternalizedStringRef::new();
        (*this).eval_string_ = OptionalInternalizedStringRef::new();
        (*this).EvalError_string_ = OptionalInternalizedStringRef::new();
        (*this).exception_string_ = OptionalInternalizedStringRef::new();
        (*this).exec_string_ = OptionalInternalizedStringRef::new();
        (*this).false_string_ = OptionalInternalizedStringRef::new();
        (*this).fields_string_ = OptionalInternalizedStringRef::new();
        (*this).FinalizationRegistry_string_ = OptionalInternalizedStringRef::new();
        (*this).flags_string_ = OptionalInternalizedStringRef::new();
        (*this).Float16Array_string_ = OptionalInternalizedStringRef::new();
        (*this).Float32Array_string_ = OptionalInternalizedStringRef::new();
        (*this).Float64Array_string_ = OptionalInternalizedStringRef::new();
        (*this).fractionalSecondDigits_string_ = OptionalInternalizedStringRef::new();
        (*this).from_string_ = OptionalInternalizedStringRef::new();
        (*this).function_native_code_string_ = OptionalInternalizedStringRef::new();
        (*this).Function_prototype_apply_string_ = OptionalInternalizedStringRef::new();
        (*this).Function_prototype_call_string_ = OptionalInternalizedStringRef::new();
        (*this).Function_string_ = OptionalInternalizedStringRef::new();
        (*this).function_string_ = OptionalInternalizedStringRef::new();
        (*this).function_to_string_ = OptionalInternalizedStringRef::new();
        (*this).Generator_string_ = OptionalInternalizedStringRef::new();
        (*this).get_space_string_ = OptionalInternalizedStringRef::new();
        (*this).get_string_ = OptionalInternalizedStringRef::new();
        (*this).getOffsetNanosecondsFor_string_ = OptionalInternalizedStringRef::new();
        (*this).getOwnPropertyDescriptor_string_ = OptionalInternalizedStringRef::new();
        (*this).getPossibleInstantsFor_string_ = OptionalInternalizedStringRef::new();
        (*this).getPrototypeOf_string_ = OptionalInternalizedStringRef::new();
        (*this).getTimeZoneTransition_string_ = OptionalInternalizedStringRef::new();
        (*this).global_string_ = OptionalInternalizedStringRef::new();
        (*this).globalThis_string_ = OptionalInternalizedStringRef::new();
        (*this).groups_string_ = OptionalInternalizedStringRef::new();
        (*this).growable_string_ = OptionalInternalizedStringRef::new();
        (*this).has_string_ = OptionalInternalizedStringRef::new();
        (*this).hasIndices_string_ = OptionalInternalizedStringRef::new();
        (*this).hour_string_ = OptionalInternalizedStringRef::new();
        (*this).hours_string_ = OptionalInternalizedStringRef::new();
        (*this).hoursInDay_string_ = OptionalInternalizedStringRef::new();
        (*this).id_string_ = OptionalInternalizedStringRef::new();
        (*this).ignoreCase_string_ = OptionalInternalizedStringRef::new();
        (*this).illegal_access_string_ = OptionalInternalizedStringRef::new();
        (*this).illegal_argument_string_ = OptionalInternalizedStringRef::new();
        (*this).immutable_string_ = OptionalInternalizedStringRef::new();
        (*this).index_string_ = OptionalInternalizedStringRef::new();
        (*this).indices_string_ = OptionalInternalizedStringRef::new();
        (*this).Infinity_string_ = OptionalInternalizedStringRef::new();
        (*this).infinity_string_ = OptionalInternalizedStringRef::new();
        (*this).inLeapYear_string_ = OptionalInternalizedStringRef::new();
        (*this).input_string_ = OptionalInternalizedStringRef::new();
        (*this).instance_members_initializer_string_ = OptionalInternalizedStringRef::new();
        (*this).Int16Array_string_ = OptionalInternalizedStringRef::new();
        (*this).Int32Array_string_ = OptionalInternalizedStringRef::new();
        (*this).Int8Array_string_ = OptionalInternalizedStringRef::new();
        (*this).isExtensible_string_ = OptionalInternalizedStringRef::new();
        (*this).iso8601_string_ = OptionalInternalizedStringRef::new();
        (*this).isoDay_string_ = OptionalInternalizedStringRef::new();
        (*this).isoHour_string_ = OptionalInternalizedStringRef::new();
        (*this).isoMicrosecond_string_ = OptionalInternalizedStringRef::new();
        (*this).isoMillisecond_string_ = OptionalInternalizedStringRef::new();
        (*this).isoMinute_string_ = OptionalInternalizedStringRef::new();
        (*this).isoMonth_string_ = OptionalInternalizedStringRef::new();
        (*this).isoNanosecond_string_ = OptionalInternalizedStringRef::new();
        (*this).isoSecond_string_ = OptionalInternalizedStringRef::new();
        (*this).isoYear_string_ = OptionalInternalizedStringRef::new();
        (*this).Iterator_string_ = OptionalInternalizedStringRef::new();
        (*this).jsMemoryEstimate_string_ = OptionalInternalizedStringRef::new();
        (*this).jsMemoryRange_string_ = OptionalInternalizedStringRef::new();
        (*this).keys_string_ = OptionalInternalizedStringRef::new();
        (*this).largestUnit_string_ = OptionalInternalizedStringRef::new();
        (*this).last_chunk_handling_string_ = OptionalInternalizedStringRef::new();
        (*this).lastIndex_string_ = OptionalInternalizedStringRef::new();
        (*this).let_string_ = OptionalInternalizedStringRef::new();
        (*this).line_string_ = OptionalInternalizedStringRef::new();
        (*this).linear_string_ = OptionalInternalizedStringRef::new();
        (*this).LinkError_string_ = OptionalInternalizedStringRef::new();
        (*this).long_string_ = OptionalInternalizedStringRef::new();
        (*this).Map_string_ = OptionalInternalizedStringRef::new();
        (*this).MapIterator_string_ = OptionalInternalizedStringRef::new();
        (*this).max_byte_length_string_ = OptionalInternalizedStringRef::new();
        (*this).medium_string_ = OptionalInternalizedStringRef::new();
        (*this).mergeFields_string_ = OptionalInternalizedStringRef::new();
        (*this).message_string_ = OptionalInternalizedStringRef::new();
        (*this).meta_string_ = OptionalInternalizedStringRef::new();
        (*this).microsecond_string_ = OptionalInternalizedStringRef::new();
        (*this).microseconds_string_ = OptionalInternalizedStringRef::new();
        (*this).millisecond_string_ = OptionalInternalizedStringRef::new();
        (*this).milliseconds_string_ = OptionalInternalizedStringRef::new();
        (*this).minus_Infinity_string_ = OptionalInternalizedStringRef::new();
        (*this).minute_string_ = OptionalInternalizedStringRef::new();
        (*this).minutes_string_ = OptionalInternalizedStringRef::new();
        (*this).Module_string_ = OptionalInternalizedStringRef::new();
        (*this).month_string_ = OptionalInternalizedStringRef::new();
        (*this).monthCode_string_ = OptionalInternalizedStringRef::new();
        (*this).monthDayFromFields_string_ = OptionalInternalizedStringRef::new();
        (*this).months_string_ = OptionalInternalizedStringRef::new();
        (*this).monthsInYear_string_ = OptionalInternalizedStringRef::new();
        (*this).multiline_string_ = OptionalInternalizedStringRef::new();
        (*this).NaN_string_ = OptionalInternalizedStringRef::new();
        (*this).nanosecond_string_ = OptionalInternalizedStringRef::new();
        (*this).nanoseconds_string_ = OptionalInternalizedStringRef::new();
        (*this).narrow_string_ = OptionalInternalizedStringRef::new();
        (*this).native_string_ = OptionalInternalizedStringRef::new();
        (*this).NFC_string_ = OptionalInternalizedStringRef::new();
        (*this).NFD_string_ = OptionalInternalizedStringRef::new();
        (*this).NFKC_string_ = OptionalInternalizedStringRef::new();
        (*this).NFKD_string_ = OptionalInternalizedStringRef::new();
        (*this).not_equal_string_ = OptionalInternalizedStringRef::new();
        (*this).null_string_ = OptionalInternalizedStringRef::new();
        (*this).null_to_string_ = OptionalInternalizedStringRef::new();
        (*this).Number_string_ = OptionalInternalizedStringRef::new();
        (*this).number_string_ = OptionalInternalizedStringRef::new();
        (*this).number_to_string_ = OptionalInternalizedStringRef::new();
        (*this).Object_prototype_string_ = OptionalInternalizedStringRef::new();
        (*this).Object_string_ = OptionalInternalizedStringRef::new();
        (*this).object_string_ = OptionalInternalizedStringRef::new();
        (*this).object_to_string_ = OptionalInternalizedStringRef::new();
        (*this).offset_string_ = OptionalInternalizedStringRef::new();
        (*this).offsetNanoseconds_string_ = OptionalInternalizedStringRef::new();
        (*this).ok_string_ = OptionalInternalizedStringRef::new();
        (*this).other_string_ = OptionalInternalizedStringRef::new();
        (*this).overflow_string_ = OptionalInternalizedStringRef::new();
        (*this).ownKeys_string_ = OptionalInternalizedStringRef::new();
        (*this).percent_string_ = OptionalInternalizedStringRef::new();
        (*this).plainDate_string_ = OptionalInternalizedStringRef::new();
        (*this).plainTime_string_ = OptionalInternalizedStringRef::new();
        (*this).position_string_ = OptionalInternalizedStringRef::new();
        (*this).preventExtensions_string_ = OptionalInternalizedStringRef::new();
        (*this).private_constructor_string_ = OptionalInternalizedStringRef::new();
        (*this).Promise_string_ = OptionalInternalizedStringRef::new();
        (*this).promise_string_ = OptionalInternalizedStringRef::new();
        (*this).proto_string_ = OptionalInternalizedStringRef::new();
        (*this).proxy_string_ = OptionalInternalizedStringRef::new();
        (*this).Proxy_string_ = OptionalInternalizedStringRef::new();
        (*this).query_colon_string_ = OptionalInternalizedStringRef::new();
        (*this).RangeError_string_ = OptionalInternalizedStringRef::new();
        (*this).raw_json_string_ = OptionalInternalizedStringRef::new();
        (*this).raw_string_ = OptionalInternalizedStringRef::new();
        (*this).read_string_ = OptionalInternalizedStringRef::new();
        (*this).ReferenceError_string_ = OptionalInternalizedStringRef::new();
        (*this).ReflectGet_string_ = OptionalInternalizedStringRef::new();
        (*this).ReflectHas_string_ = OptionalInternalizedStringRef::new();
        (*this).RegExp_string_ = OptionalInternalizedStringRef::new();
        (*this).regexp_to_string_ = OptionalInternalizedStringRef::new();
        (*this).reject_string_ = OptionalInternalizedStringRef::new();
        (*this).relativeTo_string_ = OptionalInternalizedStringRef::new();
        (*this).resizable_string_ = OptionalInternalizedStringRef::new();
        (*this).ResizableArrayBuffer_string_ = OptionalInternalizedStringRef::new();
        (*this).return_string_ = OptionalInternalizedStringRef::new();
        (*this).revoke_string_ = OptionalInternalizedStringRef::new();
        (*this).roundingIncrement_string_ = OptionalInternalizedStringRef::new();
        (*this).roundingMode_string_ = OptionalInternalizedStringRef::new();
        (*this).RuntimeError_string_ = OptionalInternalizedStringRef::new();
        (*this).Script_string_ = OptionalInternalizedStringRef::new();
        (*this).script_string_ = OptionalInternalizedStringRef::new();
        (*this).second_string_ = OptionalInternalizedStringRef::new();
        (*this).seconds_string_ = OptionalInternalizedStringRef::new();
        (*this).sentence_string_ = OptionalInternalizedStringRef::new();
        (*this).set_space_string_ = OptionalInternalizedStringRef::new();
        (*this).Set_string_ = OptionalInternalizedStringRef::new();
        (*this).set_string_ = OptionalInternalizedStringRef::new();
        (*this).SetIterator_string_ = OptionalInternalizedStringRef::new();
        (*this).setPrototypeOf_string_ = OptionalInternalizedStringRef::new();
        (*this).ShadowRealm_string_ = OptionalInternalizedStringRef::new();
        (*this).SharedArrayBuffer_string_ = OptionalInternalizedStringRef::new();
        (*this).short_string_ = OptionalInternalizedStringRef::new();
        (*this).sign_string_ = OptionalInternalizedStringRef::new();
        (*this).size_string_ = OptionalInternalizedStringRef::new();
        (*this).smallestUnit_string_ = OptionalInternalizedStringRef::new();
        (*this).source_string_ = OptionalInternalizedStringRef::new();
        (*this).sourceText_string_ = OptionalInternalizedStringRef::new();
        (*this).stack_string_ = OptionalInternalizedStringRef::new();
        (*this).stackTraceLimit_string_ = OptionalInternalizedStringRef::new();
        (*this).static_initializer_string_ = OptionalInternalizedStringRef::new();
        (*this).sticky_string_ = OptionalInternalizedStringRef::new();
        (*this).String_string_ = OptionalInternalizedStringRef::new();
        (*this).string_string_ = OptionalInternalizedStringRef::new();
        (*this).string_to_string_ = OptionalInternalizedStringRef::new();
        (*this).suppressed_string_ = OptionalInternalizedStringRef::new();
        (*this).SuppressedError_string_ = OptionalInternalizedStringRef::new();
        (*this).SuspendError_string_ = OptionalInternalizedStringRef::new();
        (*this).Symbol_iterator_string_ = OptionalInternalizedStringRef::new();
        (*this).Symbol_match_all_string_ = OptionalInternalizedStringRef::new();
        (*this).Symbol_replace_string_ = OptionalInternalizedStringRef::new();
        (*this).symbol_species_string_ = OptionalInternalizedStringRef::new();
        (*this).Symbol_species_string_ = OptionalInternalizedStringRef::new();
        (*this).Symbol_split_string_ = OptionalInternalizedStringRef::new();
        (*this).Symbol_string_ = OptionalInternalizedStringRef::new();
        (*this).symbol_string_ = OptionalInternalizedStringRef::new();
        (*this).SyntaxError_string_ = OptionalInternalizedStringRef::new();
        (*this).target_string_ = OptionalInternalizedStringRef::new();
        (*this).this_string_ = OptionalInternalizedStringRef::new();
        (*this).throw_string_ = OptionalInternalizedStringRef::new();
        (*this).timed_out_string_ = OptionalInternalizedStringRef::new();
        (*this).timeZone_string_ = OptionalInternalizedStringRef::new();
        (*this).timeZoneId_string_ = OptionalInternalizedStringRef::new();
        (*this).timeZoneName_string_ = OptionalInternalizedStringRef::new();
        (*this).toJSON_string_ = OptionalInternalizedStringRef::new();
        (*this).toString_string_ = OptionalInternalizedStringRef::new();
        (*this).total_string_ = OptionalInternalizedStringRef::new();
        (*this).true_string_ = OptionalInternalizedStringRef::new();
        (*this).TypedArrayLength_string_ = OptionalInternalizedStringRef::new();
        (*this).TypeError_string_ = OptionalInternalizedStringRef::new();
        (*this).Uint16Array_string_ = OptionalInternalizedStringRef::new();
        (*this).Uint32Array_string_ = OptionalInternalizedStringRef::new();
        (*this).Uint8Array_string_ = OptionalInternalizedStringRef::new();
        (*this).Uint8ClampedArray_string_ = OptionalInternalizedStringRef::new();
        (*this).undefined_string_ = OptionalInternalizedStringRef::new();
        (*this).undefined_to_string_ = OptionalInternalizedStringRef::new();
        (*this).unicode_string_ = OptionalInternalizedStringRef::new();
        (*this).unicodeSets_string_ = OptionalInternalizedStringRef::new();
        (*this).unit_string_ = OptionalInternalizedStringRef::new();
        (*this).URIError_string_ = OptionalInternalizedStringRef::new();
        (*this).UTC_string_ = OptionalInternalizedStringRef::new();
        (*this).WeakMap_string_ = OptionalInternalizedStringRef::new();
        (*this).WeakRef_string_ = OptionalInternalizedStringRef::new();
        (*this).WeakSet_string_ = OptionalInternalizedStringRef::new();
        (*this).WebAssemblyException_string_ = OptionalInternalizedStringRef::new();
        (*this).WebAssemblyModule_string_ = OptionalInternalizedStringRef::new();
        (*this).week_string_ = OptionalInternalizedStringRef::new();
        (*this).weekOfYear_string_ = OptionalInternalizedStringRef::new();
        (*this).weeks_string_ = OptionalInternalizedStringRef::new();
        (*this).with_string_ = OptionalInternalizedStringRef::new();
        (*this).word_string_ = OptionalInternalizedStringRef::new();
        (*this).written_string_ = OptionalInternalizedStringRef::new();
        (*this).year_string_ = OptionalInternalizedStringRef::new();
        (*this).yearMonthFromFields_string_ = OptionalInternalizedStringRef::new();
        (*this).yearOfWeek_string_ = OptionalInternalizedStringRef::new();
        (*this).years_string_ = OptionalInternalizedStringRef::new();
        (*this).not_mapped_symbol_ = OptionalSymbolRef::new();
        (*this).uninitialized_symbol_ = OptionalSymbolRef::new();
        (*this).megamorphic_symbol_ = OptionalSymbolRef::new();
        (*this).elements_transition_symbol_ = OptionalSymbolRef::new();
        (*this).mega_dom_symbol_ = OptionalSymbolRef::new();
        (*this).array_buffer_wasm_memory_symbol_ = OptionalSymbolRef::new();
        (*this).call_site_info_symbol_ = OptionalSymbolRef::new();
        (*this).class_fields_symbol_ = OptionalSymbolRef::new();
        (*this).class_positions_symbol_ = OptionalSymbolRef::new();
        (*this).detached_symbol_ = OptionalSymbolRef::new();
        (*this).error_end_pos_symbol_ = OptionalSymbolRef::new();
        (*this).error_message_symbol_ = OptionalSymbolRef::new();
        (*this).error_script_symbol_ = OptionalSymbolRef::new();
        (*this).error_stack_symbol_ = OptionalSymbolRef::new();
        (*this).error_start_pos_symbol_ = OptionalSymbolRef::new();
        (*this).frozen_symbol_ = OptionalSymbolRef::new();
        (*this).interpreter_trampoline_symbol_ = OptionalSymbolRef::new();
        (*this).native_context_index_symbol_ = OptionalSymbolRef::new();
        (*this).nonextensible_symbol_ = OptionalSymbolRef::new();
        (*this).promise_debug_message_symbol_ = OptionalSymbolRef::new();
        (*this).promise_forwarding_handler_symbol_ = OptionalSymbolRef::new();
        (*this).promise_handled_by_symbol_ = OptionalSymbolRef::new();
        (*this).promise_awaited_by_symbol_ = OptionalSymbolRef::new();
        (*this).regexp_result_regexp_input_symbol_ = OptionalSymbolRef::new();
        (*this).regexp_result_regexp_last_index_symbol_ = OptionalSymbolRef::new();
        (*this).sealed_symbol_ = OptionalSymbolRef::new();
        (*this).template_literal_function_literal_id_symbol_ = OptionalSymbolRef::new();
        (*this).template_literal_slot_id_symbol_ = OptionalSymbolRef::new();
        (*this).wasm_cross_instance_call_symbol_ = OptionalSymbolRef::new();
        (*this).wasm_exception_tag_symbol_ = OptionalSymbolRef::new();
        (*this).wasm_exception_values_symbol_ = OptionalSymbolRef::new();
        (*this).wasm_uncatchable_symbol_ = OptionalSymbolRef::new();
        (*this).wasm_debug_proxy_cache_symbol_ = OptionalSymbolRef::new();
        (*this).wasm_debug_proxy_names_symbol_ = OptionalSymbolRef::new();
        (*this).async_iterator_symbol_ = OptionalSymbolRef::new();
        (*this).intl_fallback_symbol_ = OptionalSymbolRef::new();
        (*this).match_symbol_ = OptionalSymbolRef::new();
        (*this).search_symbol_ = OptionalSymbolRef::new();
        (*this).unscopables_symbol_ = OptionalSymbolRef::new();
        (*this).dispose_symbol_ = OptionalSymbolRef::new();
        (*this).async_dispose_symbol_ = OptionalSymbolRef::new();
        (*this).has_instance_symbol_ = OptionalSymbolRef::new();
        (*this).to_string_tag_symbol_ = OptionalSymbolRef::new();
        (*this).promise_fulfill_reaction_job_task_map_ = OptionalMapRef::new();
        (*this).promise_reject_reaction_job_task_map_ = OptionalMapRef::new();
        (*this).async_resume_task_map_ = OptionalMapRef::new();
        (*this).callable_task_map_ = OptionalMapRef::new();
        (*this).callback_task_map_ = OptionalMapRef::new();
        (*this).promise_resolve_thenable_job_task_map_ = OptionalMapRef::new();
        (*this).access_check_info_map_ = OptionalMapRef::new();
        (*this).accessor_pair_map_ = OptionalMapRef::new();
        (*this).aliased_arguments_entry_map_ = OptionalMapRef::new();
        (*this).array_boilerplate_description_map_ = OptionalMapRef::new();
        (*this).async_generator_request_map_ = OptionalMapRef::new();
        (*this).break_point_map_ = OptionalMapRef::new();
        (*this).break_point_info_map_ = OptionalMapRef::new();
        (*this).bytecode_wrapper_map_ = OptionalMapRef::new();
        (*this).call_site_info_map_ = OptionalMapRef::new();
        (*this).class_boilerplate_map_ = OptionalMapRef::new();
        (*this).class_positions_map_ = OptionalMapRef::new();
        (*this).code_wrapper_map_ = OptionalMapRef::new();
        (*this).debug_script_scope_info_map_ = OptionalMapRef::new();
        (*this).enum_cache_map_ = OptionalMapRef::new();
        (*this).error_stack_data_map_ = OptionalMapRef::new();
        (*this).for_in_enumerator_holder_map_ = OptionalMapRef::new();
        (*this).function_template_rare_data_map_ = OptionalMapRef::new();
        (*this).module_request_map_ = OptionalMapRef::new();
        (*this).promise_capability_map_ = OptionalMapRef::new();
        (*this).promise_reaction_map_ = OptionalMapRef::new();
        (*this).property_descriptor_object_map_ = OptionalMapRef::new();
        (*this).prototype_info_map_ = OptionalMapRef::new();
        (*this).prototype_shared_closure_info_map_ = OptionalMapRef::new();
        (*this).regexp_boilerplate_description_map_ = OptionalMapRef::new();
        (*this).regexp_data_wrapper_map_ = OptionalMapRef::new();
        (*this).script_map_ = OptionalMapRef::new();
        (*this).script_or_module_map_ = OptionalMapRef::new();
        (*this).module_info_entry_map_ = OptionalMapRef::new();
        (*this).stack_frame_info_map_ = OptionalMapRef::new();
        (*this).stack_trace_info_map_ = OptionalMapRef::new();
        (*this).template_object_description_map_ = OptionalMapRef::new();
        (*this).tuple2_map_ = OptionalMapRef::new();
        (*this).wasm_exception_tag_map_ = OptionalMapRef::new();
        (*this).allocation_site_map_ = OptionalMapRef::new();
        (*this).constructor_string_ = OptionalInternalizedStringRef::new();
        (*this).next_string_ = OptionalInternalizedStringRef::new();
        (*this).resolve_string_ = OptionalInternalizedStringRef::new();
        (*this).then_string_ = OptionalInternalizedStringRef::new();
        (*this).valueOf_string_ = OptionalInternalizedStringRef::new();
        (*this).iterator_symbol_ = OptionalSymbolRef::new();
        (*this).match_all_symbol_ = OptionalSymbolRef::new();
        (*this).replace_symbol_ = OptionalSymbolRef::new();
        (*this).species_symbol_ = OptionalSymbolRef::new();
        (*this).split_symbol_ = OptionalSymbolRef::new();
        (*this).to_primitive_symbol_ = OptionalSymbolRef::new();
        (*this).is_concat_spreadable_symbol_ = OptionalSymbolRef::new();
        (*this).load_handler1_map_ = OptionalMapRef::new();
        (*this).load_handler2_map_ = OptionalMapRef::new();
        (*this).load_handler3_map_ = OptionalMapRef::new();
        (*this).load_handler4_map_ = OptionalMapRef::new();
        (*this).load_handler5_map_ = OptionalMapRef::new();
        (*this).store_handler0_map_ = OptionalMapRef::new();
        (*this).store_handler1_map_ = OptionalMapRef::new();
        (*this).store_handler2_map_ = OptionalMapRef::new();
        (*this).store_handler3_map_ = OptionalMapRef::new();
        (*this).external_map_ = OptionalMapRef::new();
        (*this).message_object_map_ = OptionalMapRef::new();
        (*this).cpp_heap_external_map_ = OptionalMapRef::new();
        (*this).cpp_gc_managed_base_map_ = OptionalMapRef::new();
        (*this).dependencies_ = std::ptr::null_mut::<CompilationDependencies>();
        (*this).map_updater_mutex_depth_ = 0;
        (*this).boilerplate_migration_mutex_depth_ = 0;
        if Self::tracing_enabled(this) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_i8_0(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d5e32(
                        op_shl_StdoutStream_string_0(t_1.live(), {
                            Self::Trace(t_2.p(), this);
                            t_2.live()
                        }),
                        c"Constructing heap broker".as_ptr() as *const [i8; 25],
                    ),
                    b'\n' as i8,
                )
            };
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_0fd0::dtor(&raw mut (*this).property_access_infos_);
        ZoneUnorderedMap_FeedbackSource_7de8::dtor(&raw mut (*this).feedback_);
        unique_ptr_PersistentHandles::dtor(&raw mut (*this).ph_);
    }

    pub unsafe fn Trace(ret: *mut string, this: *const Self) {
        rt::large!(oss, ostringstream);
        ostringstream::ctor(oss);
        let _oss = rt::guard(oss);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"[".as_ptr()),
                this as *const rt::c_void,
            ),
            c"] ".as_ptr(),
        );
        let mut i: u32 = 0;
        while i < (*this).trace_indentation_.wrapping_mul(2) {
            ostream::put(oss as *mut ostream, b' ' as i8);
            i = i.wrapping_add(1);
        }
        ostringstream::str__const(ret, oss);
    }

    pub unsafe fn AttachLocalIsolate(
        this: *mut Self,
        info: *mut OptimizedCompilationInfo,
        local_isolate: *mut LocalIsolate,
    ) {
        (*this).local_isolate_ = local_isolate;
        LocalHeap::AttachPersistentHandles(
            LocalIsolate::heap((*this).local_isolate_),
            OptimizedCompilationInfo::DetachPersistentHandles(info),
        );
    }

    pub unsafe fn DetachLocalIsolate(this: *mut Self, info: *mut OptimizedCompilationInfo) {
        let mut ph = LocalHeap::DetachPersistentHandles(LocalIsolate::heap((*this).local_isolate_));
        let _ph = rt::guard(&raw mut ph);
        (*this).local_isolate_ = std::ptr::null_mut::<LocalIsolate>();
        OptimizedCompilationInfo::set_persistent_handles(info, unique_ptr_PersistentHandles::new(&raw mut ph));
    }

    pub unsafe fn StopSerializing(this: *mut Self) {
        let _cmp = CmpEQImpl_BrokerMode_BrokerMode((*this).mode_, Self::kSerializing);
        rt::check!(_cmp, V8_Fatal, c"mode_ == kSerializing");
        if Self::tracing_enabled(this) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_i8_0(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
                        op_shl_StdoutStream_string_0(t_1.live(), {
                            Self::Trace(t_2.p(), this);
                            t_2.live()
                        }),
                        c"Stopping serialization".as_ptr() as *const [i8; 23],
                    ),
                    b'\n' as i8,
                )
            };
        }
        (*this).mode_ = Self::kSerialized;
    }

    pub unsafe fn Retire(this: *mut Self) {
        let _cmp = CmpEQImpl_BrokerMode_BrokerMode((*this).mode_, Self::kSerialized);
        rt::check!(_cmp, V8_Fatal, c"mode_ == kSerialized");
        if Self::tracing_enabled(this) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_i8_0(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                        op_shl_StdoutStream_string_0(t_1.live(), {
                            Self::Trace(t_2.p(), this);
                            t_2.live()
                        }),
                        c"Retiring".as_ptr() as *const [i8; 9],
                    ),
                    b'\n' as i8,
                )
            };
        }
        (*this).mode_ = Self::kRetired;
    }

    pub unsafe fn SetTargetNativeContextRef(this: *mut Self, native_context: DirectHandle_NativeContext) {
        (*this).target_native_context_ =
            OptionalNativeContextRef::new_NativeContextRef(MakeRef_NativeContext(this, native_context.op_deref()));
    }

    pub unsafe fn GetTypedArrayStringTag(this: *mut Self, kind: ElementsKind) -> StringRef {
        match kind {
            UINT8_ELEMENTS => Self::Uint8Array_string(this).base,
            INT8_ELEMENTS => Self::Int8Array_string(this).base,
            UINT16_ELEMENTS => Self::Uint16Array_string(this).base,
            INT16_ELEMENTS => Self::Int16Array_string(this).base,
            UINT32_ELEMENTS => Self::Uint32Array_string(this).base,
            INT32_ELEMENTS => Self::Int32Array_string(this).base,
            BIGUINT64_ELEMENTS => Self::BigUint64Array_string(this).base,
            BIGINT64_ELEMENTS => Self::BigInt64Array_string(this).base,
            UINT8_CLAMPED_ELEMENTS => Self::Uint8ClampedArray_string(this).base,
            FLOAT32_ELEMENTS => Self::Float32Array_string(this).base,
            FLOAT64_ELEMENTS => Self::Float64Array_string(this).base,
            FLOAT16_ELEMENTS => Self::Float16Array_string(this).base,
            RAB_GSAB_UINT8_ELEMENTS => Self::Uint8Array_string(this).base,
            RAB_GSAB_INT8_ELEMENTS => Self::Int8Array_string(this).base,
            RAB_GSAB_UINT16_ELEMENTS => Self::Uint16Array_string(this).base,
            RAB_GSAB_INT16_ELEMENTS => Self::Int16Array_string(this).base,
            RAB_GSAB_UINT32_ELEMENTS => Self::Uint32Array_string(this).base,
            RAB_GSAB_INT32_ELEMENTS => Self::Int32Array_string(this).base,
            RAB_GSAB_BIGUINT64_ELEMENTS => Self::BigUint64Array_string(this).base,
            RAB_GSAB_BIGINT64_ELEMENTS => Self::BigInt64Array_string(this).base,
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS => Self::Uint8ClampedArray_string(this).base,
            RAB_GSAB_FLOAT32_ELEMENTS => Self::Float32Array_string(this).base,
            RAB_GSAB_FLOAT64_ELEMENTS => Self::Float64Array_string(this).base,
            RAB_GSAB_FLOAT16_ELEMENTS => Self::Float16Array_string(this).base,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn GetOrCreateData(
        this: *mut Self,
        object: Handle_Object,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        let return_value = Self::TryGetOrCreateData(
            this,
            object,
            op_or_GetOrCreateDataFlags_ref_GetOrCreateDataFlag(flags, kCrashOnError),
        );
        return_value
    }

    pub unsafe fn AllocatePersistentHandle(this: *mut Self, object: Tagged_Object) -> *mut usize {
        Handle_Object::new_Tagged_Object_Isolate_ptr(object, Self::isolate(this)).base.location()
    }

    pub unsafe fn StackHasOverflowed(this: *const Self) -> bool {
        if !(*this).local_isolate_.is_null() {
            StackLimitCheck::HasOverflowed_LocalIsolate_ptr((*this).local_isolate_)
        } else {
            StackLimitCheck::new((*this).isolate_).HasOverflowed()
        }
    }

    pub unsafe fn ObjectMayBeUninitialized_DirectHandle_Object(this: *const Self, object: DirectHandle_Object) -> bool {
        Self::ObjectMayBeUninitialized(this, object.op_deref())
    }

    pub unsafe fn ObjectMayBeUninitialized(this: *const Self, object: Tagged_Object) -> bool {
        if !IsHeapObject(object) {
            return false;
        }
        Self::ObjectMayBeUninitialized_Tagged_HeapObject(
            this,
            Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()),
        )
    }

    pub unsafe fn ObjectMayBeUninitialized_Tagged_HeapObject(this: *const Self, object: Tagged_HeapObject) -> bool {
        !Self::IsMainThread(this)
            && Heap::IsPendingAllocation_Tagged_HeapObject(Isolate::heap(Self::isolate(this)), object)
    }

    pub unsafe fn InitA_string(this: *mut Self) {
        (*this).A_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::A_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitAccessCheckInfoMap(this: *mut Self) {
        (*this).access_check_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::access_check_info_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitAccessorInfoMap(this: *mut Self) {
        (*this).accessor_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::accessor_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitAccessorPairMap(this: *mut Self) {
        (*this).accessor_pair_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::accessor_pair_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitAggregateError_string(this: *mut Self) {
        (*this).AggregateError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::AggregateError_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitAliasedArgumentsEntryMap(this: *mut Self) {
        (*this).aliased_arguments_entry_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::aliased_arguments_entry_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitAllocationSiteMap(this: *mut Self) {
        (*this).allocation_site_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::allocation_site_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitArgumentsMarker(this: *mut Self) {
        (*this).arguments_marker_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_ArgumentsMarker(
            this,
            FactoryBase_Factory::arguments_marker(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitArguments_string(this: *mut Self) {
        (*this).Arguments_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Arguments_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitArrayBoilerplateDescriptionMap(this: *mut Self) {
        (*this).array_boilerplate_description_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::array_boilerplate_description_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitArrayBuffer_string(this: *mut Self) {
        (*this).ArrayBuffer_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ArrayBuffer_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitArrayIterator_string(this: *mut Self) {
        (*this).ArrayIterator_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ArrayIterator_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitArrayListMap(this: *mut Self) {
        (*this).array_list_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::array_list_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitArray_string(this: *mut Self) {
        (*this).Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Array_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitAsyncGeneratorRequestMap(this: *mut Self) {
        (*this).async_generator_request_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::async_generator_request_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitAsyncResumeTaskMap(this: *mut Self) {
        (*this).async_resume_task_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::async_resume_task_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitAtomRegExpDataMap(this: *mut Self) {
        (*this).atom_regexp_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::atom_regexp_data_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitB_string(this: *mut Self) {
        (*this).B_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::B_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitBasicBlockCountersMarker(this: *mut Self) {
        (*this).basic_block_counters_marker_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_BasicBlockCountersMarker(
                this,
                FactoryBase_Factory::basic_block_counters_marker(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitBigInt64Array_string(this: *mut Self) {
        (*this).BigInt64Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::BigInt64Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitBigIntMap(this: *mut Self) {
        (*this).bigint_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::bigint_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitBigInt_string(this: *mut Self) {
        (*this).BigInt_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::BigInt_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitBigUint64Array_string(this: *mut Self) {
        (*this).BigUint64Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::BigUint64Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitBooleanMap(this: *mut Self) {
        (*this).boolean_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::boolean_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitBoolean_string(this: *mut Self) {
        (*this).Boolean_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Boolean_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitBreakPointInfoMap(this: *mut Self) {
        (*this).break_point_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::break_point_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitBreakPointMap(this: *mut Self) {
        (*this).break_point_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::break_point_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitByteArrayMap(this: *mut Self) {
        (*this).byte_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::byte_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitBytecodeArrayMap(this: *mut Self) {
        (*this).bytecode_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::bytecode_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitBytecodeWrapperMap(this: *mut Self) {
        (*this).bytecode_wrapper_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::bytecode_wrapper_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitC_string(this: *mut Self) {
        (*this).C_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::C_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitCallSiteInfoMap(this: *mut Self) {
        (*this).call_site_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::call_site_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitCallableTaskMap(this: *mut Self) {
        (*this).callable_task_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::callable_task_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitCallbackTaskMap(this: *mut Self) {
        (*this).callback_task_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::callback_task_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitCellMap(this: *mut Self) {
        (*this).cell_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::cell_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitClassBoilerplateMap(this: *mut Self) {
        (*this).class_boilerplate_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::class_boilerplate_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitClassPositionsMap(this: *mut Self) {
        (*this).class_positions_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::class_positions_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitClosureFeedbackCellArrayMap(this: *mut Self) {
        (*this).closure_feedback_cell_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::closure_feedback_cell_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitCodeMap(this: *mut Self) {
        (*this).code_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::code_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitCodeWrapperMap(this: *mut Self) {
        (*this).code_wrapper_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::code_wrapper_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitCompileError_string(this: *mut Self) {
        (*this).CompileError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::CompileError_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitConsOneByteStringMap(this: *mut Self) {
        (*this).cons_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::cons_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitConsTwoByteStringMap(this: *mut Self) {
        (*this).cons_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::cons_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitContextCellMap(this: *mut Self) {
        (*this).context_cell_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::context_cell_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitCoverageInfoMap(this: *mut Self) {
        (*this).coverage_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::coverage_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitCppGCManagedBaseMap(this: *mut Self) {
        (*this).cpp_gc_managed_base_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::cpp_gc_managed_base_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitCppHeapExternalMap(this: *mut Self) {
        (*this).cpp_heap_external_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::cpp_heap_external_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitD_string(this: *mut Self) {
        (*this).D_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::D_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitDate_string(this: *mut Self) {
        (*this).Date_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Date_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitDebugInfoMap(this: *mut Self) {
        (*this).debug_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::debug_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitDebugScriptScopeInfoMap(this: *mut Self) {
        (*this).debug_script_scope_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::debug_script_scope_info_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitDeferred_Module_string(this: *mut Self) {
        (*this).Deferred_Module_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Deferred_Module_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitDescriptorArrayMap(this: *mut Self) {
        (*this).descriptor_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::descriptor_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitDictionaryTemplateInfoMap(this: *mut Self) {
        (*this).dictionary_template_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::dictionary_template_info_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitDoubleStringCacheMap(this: *mut Self) {
        (*this).double_string_cache_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::double_string_cache_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitE_string(this: *mut Self) {
        (*this).E_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::E_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitEmbedderDataArrayMap(this: *mut Self) {
        (*this).embedder_data_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::embedder_data_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitEmptyArrayBoilerplateDescription(this: *mut Self) {
        (*this).empty_array_boilerplate_description_ =
            OptionalArrayBoilerplateDescriptionRef::new_ArrayBoilerplateDescriptionRef(
                MakeRefAssumeMemoryFence_ArrayBoilerplateDescription(
                    this,
                    FactoryBase_Factory::empty_array_boilerplate_description(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                    ),
                ),
            );
    }

    pub unsafe fn InitEmptyArrayList(this: *mut Self) {
        (*this).empty_array_list_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_ArrayList(
            this,
            FactoryBase_Factory::empty_array_list(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitEmptyByteArray(this: *mut Self) {
        (*this).empty_byte_array_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_ByteArray(
            this,
            FactoryBase_Factory::empty_byte_array(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitEmptyClosureFeedbackCellArray(this: *mut Self) {
        (*this).empty_closure_feedback_cell_array_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_ClosureFeedbackCellArray(
                this,
                FactoryBase_Factory::empty_closure_feedback_cell_array(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyDescriptorArray(this: *mut Self) {
        (*this).empty_descriptor_array_ =
            OptionalDescriptorArrayRef::new_DescriptorArrayRef(MakeRefAssumeMemoryFence_DescriptorArray(
                this,
                FactoryBase_Factory::empty_descriptor_array(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyEnumCache(this: *mut Self) {
        (*this).empty_enum_cache_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_EnumCache(
            this,
            FactoryBase_Factory::empty_enum_cache(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitEmptyFeedbackMetadata(this: *mut Self) {
        (*this).empty_feedback_metadata_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_FeedbackMetadata(
                this,
                FactoryBase_Factory::empty_feedback_metadata(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyFixedArray(this: *mut Self) {
        (*this).empty_fixed_array_ = OptionalFixedArrayRef::new_FixedArrayRef(MakeRefAssumeMemoryFence_FixedArray(
            this,
            FactoryBase_Factory::empty_fixed_array(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitEmptyFunctionScopeInfo(this: *mut Self) {
        (*this).empty_function_scope_info_ =
            OptionalScopeInfoRef::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
                this,
                FactoryBase_Factory::empty_function_scope_info(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyObjectBoilerplateDescription(this: *mut Self) {
        (*this).empty_object_boilerplate_description_ =
            OptionalObjectBoilerplateDescriptionRef::new_ObjectBoilerplateDescriptionRef(
                MakeRefAssumeMemoryFence_ObjectBoilerplateDescription(
                    this,
                    FactoryBase_Factory::empty_object_boilerplate_description(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                    ),
                ),
            );
    }

    pub unsafe fn InitEmptyOrderedHashMap(this: *mut Self) {
        (*this).empty_ordered_hash_map_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_OrderedHashMap(
                this,
                FactoryBase_Factory::empty_ordered_hash_map(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyOrderedHashSet(this: *mut Self) {
        (*this).empty_ordered_hash_set_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_OrderedHashSet(
                this,
                FactoryBase_Factory::empty_ordered_hash_set(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyOrderedPropertyDictionary(this: *mut Self) {
        (*this).empty_ordered_property_dictionary_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_OrderedNameDictionary(
                this,
                FactoryBase_Factory::empty_ordered_property_dictionary(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyPropertyArray(this: *mut Self) {
        (*this).empty_property_array_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_PropertyArray(
                this,
                FactoryBase_Factory::empty_property_array(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyPropertyDictionary(this: *mut Self) {
        (*this).empty_property_dictionary_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_NameDictionary(
                this,
                FactoryBase_Factory::empty_property_dictionary(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyScopeInfo(this: *mut Self) {
        (*this).empty_scope_info_ = OptionalScopeInfoRef::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
            this,
            FactoryBase_Factory::empty_scope_info(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitEmptySlowElementDictionary(this: *mut Self) {
        (*this).empty_slow_element_dictionary_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_NumberDictionary(
                this,
                FactoryBase_Factory::empty_slow_element_dictionary(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptySwissPropertyDictionary(this: *mut Self) {
        (*this).empty_swiss_property_dictionary_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_SwissNameDictionary(
                this,
                FactoryBase_Factory::empty_swiss_property_dictionary(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptySymbolTable(this: *mut Self) {
        (*this).empty_symbol_table_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_RegisteredSymbolTable(
                this,
                FactoryBase_Factory::empty_symbol_table(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyWeakArrayList(this: *mut Self) {
        (*this).empty_weak_array_list_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_WeakArrayList(
                this,
                FactoryBase_Factory::empty_weak_array_list(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEmptyWeakFixedArray(this: *mut Self) {
        (*this).empty_weak_fixed_array_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_WeakFixedArray(
                this,
                FactoryBase_Factory::empty_weak_fixed_array(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitEnumCacheMap(this: *mut Self) {
        (*this).enum_cache_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::enum_cache_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitEphemeronHashTableMap(this: *mut Self) {
        (*this).ephemeron_hash_table_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::ephemeron_hash_table_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitErrorStackDataMap(this: *mut Self) {
        (*this).error_stack_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::error_stack_data_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitError_string(this: *mut Self) {
        (*this).Error_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Error_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitEvalError_string(this: *mut Self) {
        (*this).EvalError_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::EvalError_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitException(this: *mut Self) {
        (*this).exception_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_ExceptionHole(
            this,
            FactoryBase_Factory::exception(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitExternalInternalizedOneByteStringMap(this: *mut Self) {
        (*this).external_internalized_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::external_internalized_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitExternalInternalizedTwoByteStringMap(this: *mut Self) {
        (*this).external_internalized_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::external_internalized_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitExternalMap(this: *mut Self) {
        (*this).external_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::external_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitExternalOneByteStringMap(this: *mut Self) {
        (*this).external_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::external_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitExternalTwoByteStringMap(this: *mut Self) {
        (*this).external_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::external_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitF_string(this: *mut Self) {
        (*this).F_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::F_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitFalseValue(this: *mut Self) {
        (*this).false_value_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_False(
            this,
            FactoryBase_Factory::false_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitFeedbackMetadataArrayMap(this: *mut Self) {
        (*this).feedback_metadata_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::feedback_metadata_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitFeedbackVectorMap(this: *mut Self) {
        (*this).feedback_vector_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::feedback_vector_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitFinalizationRegistry_string(this: *mut Self) {
        (*this).FinalizationRegistry_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::FinalizationRegistry_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitFixedArrayMap(this: *mut Self) {
        (*this).fixed_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::fixed_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitFixedCOWArrayMap(this: *mut Self) {
        (*this).fixed_cow_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::fixed_cow_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitFixedDoubleArrayMap(this: *mut Self) {
        (*this).fixed_double_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::fixed_double_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitFloat16Array_string(this: *mut Self) {
        (*this).Float16Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Float16Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitFloat32Array_string(this: *mut Self) {
        (*this).Float32Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Float32Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitFloat64Array_string(this: *mut Self) {
        (*this).Float64Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Float64Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitForInEnumeratorHolderMap(this: *mut Self) {
        (*this).for_in_enumerator_holder_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::for_in_enumerator_holder_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitForeignMap(this: *mut Self) {
        (*this).foreign_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::foreign_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitFreeSpaceMap(this: *mut Self) {
        (*this).free_space_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::free_space_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitFunctionTemplateInfoMap(this: *mut Self) {
        (*this).function_template_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::function_template_info_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitFunctionTemplateRareDataMap(this: *mut Self) {
        (*this).function_template_rare_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::function_template_rare_data_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitFunction_prototype_apply_string(this: *mut Self) {
        (*this).Function_prototype_apply_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Function_prototype_apply_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitFunction_prototype_call_string(this: *mut Self) {
        (*this).Function_prototype_call_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Function_prototype_call_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitFunction_string(this: *mut Self) {
        (*this).Function_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Function_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitG_string(this: *mut Self) {
        (*this).G_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::G_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitGenerator_string(this: *mut Self) {
        (*this).Generator_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Generator_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitGlobalDictionaryMap(this: *mut Self) {
        (*this).global_dictionary_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::global_dictionary_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitGlobalPropertyCellMap(this: *mut Self) {
        (*this).global_property_cell_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::global_property_cell_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitGlobalThisBindingScopeInfo(this: *mut Self) {
        (*this).global_this_binding_scope_info_ =
            OptionalScopeInfoRef::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
                this,
                FactoryBase_Factory::global_this_binding_scope_info(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitH_string(this: *mut Self) {
        (*this).H_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::H_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitHashSeed(this: *mut Self) {
        (*this).hash_seed_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_HashSeedWrapper(
            this,
            FactoryBase_Factory::hash_seed(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitHashSeedWrapperMap(this: *mut Self) {
        (*this).hash_seed_wrapper_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::hash_seed_wrapper_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitHashTableHoleValue(this: *mut Self) {
        (*this).hash_table_hole_value_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_HashTableHole(
                this,
                FactoryBase_Factory::hash_table_hole_value(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitHashTableMap(this: *mut Self) {
        (*this).hash_table_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::hash_table_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitHeapNumberMap(this: *mut Self) {
        (*this).heap_number_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::heap_number_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitHoleMap(this: *mut Self) {
        (*this).hole_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::hole_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitHoleNanValue(this: *mut Self) {
        (*this).hole_nan_value_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::hole_nan_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitI_string(this: *mut Self) {
        (*this).I_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::I_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitInfinityValue(this: *mut Self) {
        (*this).infinity_value_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::infinity_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitInfinity_string(this: *mut Self) {
        (*this).Infinity_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Infinity_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitInstructionStreamMap(this: *mut Self) {
        (*this).instruction_stream_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::instruction_stream_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitInt16Array_string(this: *mut Self) {
        (*this).Int16Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Int16Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitInt32Array_string(this: *mut Self) {
        (*this).Int32Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Int32Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitInt8Array_string(this: *mut Self) {
        (*this).Int8Array_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Int8Array_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitInterceptorInfoMap(this: *mut Self) {
        (*this).interceptor_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::interceptor_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitInternalizedOneByteStringMap(this: *mut Self) {
        (*this).internalized_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::internalized_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitInternalizedTwoByteStringMap(this: *mut Self) {
        (*this).internalized_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::internalized_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitInterpreterDataMap(this: *mut Self) {
        (*this).interpreter_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::interpreter_data_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitInvalidPrototypeValidityCell(this: *mut Self) {
        (*this).invalid_prototype_validity_cell_ = OptionalCellRef::new_CellRef(MakeRefAssumeMemoryFence_Cell(
            this,
            FactoryBase_Factory::invalid_prototype_validity_cell(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitInvalid_Date_string(this: *mut Self) {
        (*this).Invalid_Date_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Invalid_Date_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitIrRegExpDataMap(this: *mut Self) {
        (*this).ir_regexp_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::ir_regexp_data_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitIterator_string(this: *mut Self) {
        (*this).Iterator_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Iterator_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitJSMessageObjectMap(this: *mut Self) {
        (*this).message_object_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::message_object_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitJ_string(this: *mut Self) {
        (*this).J_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::J_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitK_string(this: *mut Self) {
        (*this).K_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::K_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitL_string(this: *mut Self) {
        (*this).L_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::L_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitLinkError_string(this: *mut Self) {
        (*this).LinkError_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::LinkError_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitLoadHandler1Map(this: *mut Self) {
        (*this).load_handler1_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::load_handler1_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitLoadHandler2Map(this: *mut Self) {
        (*this).load_handler2_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::load_handler2_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitLoadHandler3Map(this: *mut Self) {
        (*this).load_handler3_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::load_handler3_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitLoadHandler4Map(this: *mut Self) {
        (*this).load_handler4_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::load_handler4_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitLoadHandler5Map(this: *mut Self) {
        (*this).load_handler5_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::load_handler5_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitM_string(this: *mut Self) {
        (*this).M_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::M_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitManyClosuresCell(this: *mut Self) {
        (*this).many_closures_cell_ =
            OptionalFeedbackCellRef::new_FeedbackCellRef(MakeRefAssumeMemoryFence_FeedbackCell(
                this,
                FactoryBase_Factory::many_closures_cell(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitManyClosuresCellMap(this: *mut Self) {
        (*this).many_closures_cell_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::many_closures_cell_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitMapIterator_string(this: *mut Self) {
        (*this).MapIterator_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::MapIterator_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitMap_string(this: *mut Self) {
        (*this).Map_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Map_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitMaxSafeInteger(this: *mut Self) {
        (*this).max_safe_integer_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::max_safe_integer(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitMaxUInt32(this: *mut Self) {
        (*this).max_uint_32_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::max_uint_32(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitMegaDomHandlerMap(this: *mut Self) {
        (*this).mega_dom_handler_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::mega_dom_handler_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitMetaMap(this: *mut Self) {
        (*this).meta_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::meta_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitMinusInfinityValue(this: *mut Self) {
        (*this).minus_infinity_value_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::minus_infinity_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitMinusZeroValue(this: *mut Self) {
        (*this).minus_zero_value_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::minus_zero_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitModuleInfoMap(this: *mut Self) {
        (*this).module_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::module_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitModuleRequestMap(this: *mut Self) {
        (*this).module_request_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::module_request_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitModule_string(this: *mut Self) {
        (*this).Module_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Module_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitNFC_string(this: *mut Self) {
        (*this).NFC_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::NFC_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitNFD_string(this: *mut Self) {
        (*this).NFD_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::NFD_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitNFKC_string(this: *mut Self) {
        (*this).NFKC_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::NFKC_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitNFKD_string(this: *mut Self) {
        (*this).NFKD_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::NFKD_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitN_string(this: *mut Self) {
        (*this).N_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::N_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitNaN_string(this: *mut Self) {
        (*this).NaN_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::NaN_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitNameDictionaryMap(this: *mut Self) {
        (*this).name_dictionary_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::name_dictionary_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitNameToIndexHashTableMap(this: *mut Self) {
        (*this).name_to_index_hash_table_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::name_to_index_hash_table_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitNanValue(this: *mut Self) {
        (*this).nan_value_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::nan_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitNativeScopeInfo(this: *mut Self) {
        (*this).native_scope_info_ = OptionalScopeInfoRef::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
            this,
            FactoryBase_Factory::native_scope_info(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitNoClosuresCellMap(this: *mut Self) {
        (*this).no_closures_cell_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::no_closures_cell_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitNoOpIndexedInterceptorInfo(this: *mut Self) {
        (*this).noop_indexed_interceptor_info_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_InterceptorInfo(
                this,
                FactoryBase_Factory::noop_indexed_interceptor_info(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitNoOpNamedInterceptorInfo(this: *mut Self) {
        (*this).noop_named_interceptor_info_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_InterceptorInfo(
                this,
                FactoryBase_Factory::noop_named_interceptor_info(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitNullMap(this: *mut Self) {
        (*this).null_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::null_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitNullValue(this: *mut Self) {
        (*this).null_value_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_Null(
            this,
            FactoryBase_Factory::null_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitNumberDictionaryMap(this: *mut Self) {
        (*this).number_dictionary_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::number_dictionary_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitNumber_string(this: *mut Self) {
        (*this).Number_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Number_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitO_string(this: *mut Self) {
        (*this).O_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::O_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitObjectBoilerplateDescriptionMap(this: *mut Self) {
        (*this).object_boilerplate_description_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::object_boilerplate_description_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitObjectTemplateInfoMap(this: *mut Self) {
        (*this).object_template_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::object_template_info_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitObject_prototype_string(this: *mut Self) {
        (*this).Object_prototype_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Object_prototype_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitObject_string(this: *mut Self) {
        (*this).Object_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Object_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitOnHeapBasicBlockProfilerDataMap(this: *mut Self) {
        (*this).on_heap_basic_block_profiler_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::on_heap_basic_block_profiler_data_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitOneClosureCellMap(this: *mut Self) {
        (*this).one_closure_cell_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::one_closure_cell_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitOnePointerFillerMap(this: *mut Self) {
        (*this).one_pointer_filler_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::one_pointer_filler_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitOptimizedOut(this: *mut Self) {
        (*this).optimized_out_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_OptimizedOut(
            this,
            FactoryBase_Factory::optimized_out(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitOrderedHashMapMap(this: *mut Self) {
        (*this).ordered_hash_map_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::ordered_hash_map_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitOrderedHashSetMap(this: *mut Self) {
        (*this).ordered_hash_set_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::ordered_hash_set_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitOrderedNameDictionaryMap(this: *mut Self) {
        (*this).ordered_name_dictionary_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::ordered_name_dictionary_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitP_string(this: *mut Self) {
        (*this).P_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::P_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitPreallocatedNumberStringTable(this: *mut Self) {
        (*this).preallocated_number_string_table_ =
            OptionalFixedArrayRef::new_FixedArrayRef(MakeRefAssumeMemoryFence_FixedArray(
                this,
                FactoryBase_Factory::preallocated_number_string_table(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitPreparseDataMap(this: *mut Self) {
        (*this).preparse_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::preparse_data_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitPromiseCapabilityMap(this: *mut Self) {
        (*this).promise_capability_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::promise_capability_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitPromiseFulfillReactionJobTaskMap(this: *mut Self) {
        (*this).promise_fulfill_reaction_job_task_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::promise_fulfill_reaction_job_task_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitPromiseHoleValue(this: *mut Self) {
        (*this).promise_hole_value_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_PromiseHole(
            this,
            FactoryBase_Factory::promise_hole_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitPromiseReactionMap(this: *mut Self) {
        (*this).promise_reaction_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::promise_reaction_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitPromiseRejectReactionJobTaskMap(this: *mut Self) {
        (*this).promise_reject_reaction_job_task_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::promise_reject_reaction_job_task_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitPromiseResolveThenableJobTaskMap(this: *mut Self) {
        (*this).promise_resolve_thenable_job_task_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::promise_resolve_thenable_job_task_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitPromise_string(this: *mut Self) {
        (*this).Promise_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Promise_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitPropertyArrayMap(this: *mut Self) {
        (*this).property_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::property_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitPropertyCellHoleValue(this: *mut Self) {
        (*this).property_cell_hole_value_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_PropertyCellHole(
                this,
                FactoryBase_Factory::property_cell_hole_value(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitPropertyDescriptorObjectMap(this: *mut Self) {
        (*this).property_descriptor_object_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::property_descriptor_object_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitProtectedFixedArrayMap(this: *mut Self) {
        (*this).protected_fixed_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::protected_fixed_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitProtectedWeakFixedArrayMap(this: *mut Self) {
        (*this).protected_weak_fixed_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::protected_weak_fixed_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitPrototypeInfoMap(this: *mut Self) {
        (*this).prototype_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::prototype_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitPrototypeSharedClosureInfoMap(this: *mut Self) {
        (*this).prototype_shared_closure_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::prototype_shared_closure_info_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitProxy_string(this: *mut Self) {
        (*this).Proxy_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Proxy_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitQ_string(this: *mut Self) {
        (*this).Q_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Q_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitR_string(this: *mut Self) {
        (*this).R_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::R_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitRangeError_string(this: *mut Self) {
        (*this).RangeError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::RangeError_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitReferenceError_string(this: *mut Self) {
        (*this).ReferenceError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ReferenceError_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitReflectGet_string(this: *mut Self) {
        (*this).ReflectGet_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ReflectGet_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitReflectHas_string(this: *mut Self) {
        (*this).ReflectHas_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ReflectHas_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitRegExpBoilerplateDescriptionMap(this: *mut Self) {
        (*this).regexp_boilerplate_description_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::regexp_boilerplate_description_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitRegExpDataMap(this: *mut Self) {
        (*this).regexp_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::regexp_data_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitRegExpDataWrapperMap(this: *mut Self) {
        (*this).regexp_data_wrapper_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::regexp_data_wrapper_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitRegExpMatchInfoMap(this: *mut Self) {
        (*this).regexp_match_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::regexp_match_info_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitRegExp_string(this: *mut Self) {
        (*this).RegExp_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::RegExp_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitRegisteredSymbolTableMap(this: *mut Self) {
        (*this).registered_symbol_table_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::registered_symbol_table_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitResizableArrayBuffer_string(this: *mut Self) {
        (*this).ResizableArrayBuffer_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ResizableArrayBuffer_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitRuntimeError_string(this: *mut Self) {
        (*this).RuntimeError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::RuntimeError_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitS_string(this: *mut Self) {
        (*this).S_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::S_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitScopeInfoMap(this: *mut Self) {
        (*this).scope_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::scope_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitScriptContextTableMap(this: *mut Self) {
        (*this).script_context_table_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::script_context_table_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitScriptMap(this: *mut Self) {
        (*this).script_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::script_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitScriptOrModuleMap(this: *mut Self) {
        (*this).script_or_module_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::script_or_module_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitScript_string(this: *mut Self) {
        (*this).Script_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Script_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitSegmentIterator_string(this: *mut Self) {
        (*this).SegmentIterator_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::SegmentIterator_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSegments_string(this: *mut Self) {
        (*this).Segments_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Segments_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitSelfReferenceMarker(this: *mut Self) {
        (*this).self_reference_marker_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_SelfReferenceMarker(
                this,
                FactoryBase_Factory::self_reference_marker(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSeqOneByteStringMap(this: *mut Self) {
        (*this).seq_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::seq_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSeqTwoByteStringMap(this: *mut Self) {
        (*this).seq_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::seq_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSetIterator_string(this: *mut Self) {
        (*this).SetIterator_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::SetIterator_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSet_string(this: *mut Self) {
        (*this).Set_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Set_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitShadowRealmScopeInfo(this: *mut Self) {
        (*this).shadow_realm_scope_info_ = OptionalScopeInfoRef::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
            this,
            FactoryBase_Factory::shadow_realm_scope_info(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitShadowRealm_string(this: *mut Self) {
        (*this).ShadowRealm_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ShadowRealm_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSharedArrayBuffer_string(this: *mut Self) {
        (*this).SharedArrayBuffer_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::SharedArrayBuffer_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSharedExternalOneByteStringMap(this: *mut Self) {
        (*this).shared_external_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::shared_external_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSharedExternalTwoByteStringMap(this: *mut Self) {
        (*this).shared_external_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::shared_external_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSharedFunctionInfoMap(this: *mut Self) {
        (*this).shared_function_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::shared_function_info_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSharedFunctionInfoWrapperMap(this: *mut Self) {
        (*this).shared_function_info_wrapper_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::shared_function_info_wrapper_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSharedSeqOneByteStringMap(this: *mut Self) {
        (*this).shared_seq_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::shared_seq_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSharedSeqTwoByteStringMap(this: *mut Self) {
        (*this).shared_seq_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::shared_seq_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSharedUncachedExternalOneByteStringMap(this: *mut Self) {
        (*this).shared_uncached_external_one_byte_string_map_ =
            OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase_Factory::shared_uncached_external_one_byte_string_map(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                ),
            ));
    }

    pub unsafe fn InitSharedUncachedExternalTwoByteStringMap(this: *mut Self) {
        (*this).shared_uncached_external_two_byte_string_map_ =
            OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase_Factory::shared_uncached_external_two_byte_string_map(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                ),
            ));
    }

    pub unsafe fn InitSimpleNameDictionaryMap(this: *mut Self) {
        (*this).simple_name_dictionary_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::simple_name_dictionary_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSimpleNumberDictionaryMap(this: *mut Self) {
        (*this).simple_number_dictionary_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::simple_number_dictionary_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSlicedOneByteStringMap(this: *mut Self) {
        (*this).sliced_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::sliced_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSlicedTwoByteStringMap(this: *mut Self) {
        (*this).sliced_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::sliced_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSloppyArgumentsElementsMap(this: *mut Self) {
        (*this).sloppy_arguments_elements_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::sloppy_arguments_elements_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSmallOrderedHashMapMap(this: *mut Self) {
        (*this).small_ordered_hash_map_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::small_ordered_hash_map_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSmallOrderedHashSetMap(this: *mut Self) {
        (*this).small_ordered_hash_set_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::small_ordered_hash_set_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSmallOrderedNameDictionaryMap(this: *mut Self) {
        (*this).small_ordered_name_dictionary_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::small_ordered_name_dictionary_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSmiMaxValuePlusOne(this: *mut Self) {
        (*this).smi_max_value_plus_one_ =
            OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
                this,
                FactoryBase_Factory::smi_max_value_plus_one(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSmiMinValue(this: *mut Self) {
        (*this).smi_min_value_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::smi_min_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitSortStateMap(this: *mut Self) {
        (*this).sort_state_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::sort_state_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitSourceTextModuleInfoEntryMap(this: *mut Self) {
        (*this).module_info_entry_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::module_info_entry_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSourceTextModuleMap(this: *mut Self) {
        (*this).source_text_module_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::source_text_module_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitStackFrameInfoMap(this: *mut Self) {
        (*this).stack_frame_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::stack_frame_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitStackTraceInfoMap(this: *mut Self) {
        (*this).stack_trace_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::stack_trace_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitStaleRegister(this: *mut Self) {
        (*this).stale_register_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_StaleRegister(
            this,
            FactoryBase_Factory::stale_register(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitStoreHandler0Map(this: *mut Self) {
        (*this).store_handler0_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::store_handler0_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitStoreHandler1Map(this: *mut Self) {
        (*this).store_handler1_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::store_handler1_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitStoreHandler2Map(this: *mut Self) {
        (*this).store_handler2_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::store_handler2_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitStoreHandler3Map(this: *mut Self) {
        (*this).store_handler3_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::store_handler3_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitString_string(this: *mut Self) {
        (*this).String_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::String_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitSuppressedError_string(this: *mut Self) {
        (*this).SuppressedError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::SuppressedError_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSuspendError_string(this: *mut Self) {
        (*this).SuspendError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::SuspendError_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSwissNameDictionaryMap(this: *mut Self) {
        (*this).swiss_name_dictionary_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::swiss_name_dictionary_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitSymbolMap(this: *mut Self) {
        (*this).symbol_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::symbol_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitSymbol_iterator_string(this: *mut Self) {
        (*this).Symbol_iterator_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Symbol_iterator_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSymbol_match_all_string(this: *mut Self) {
        (*this).Symbol_match_all_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Symbol_match_all_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSymbol_replace_string(this: *mut Self) {
        (*this).Symbol_replace_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Symbol_replace_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSymbol_species_string(this: *mut Self) {
        (*this).Symbol_species_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Symbol_species_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSymbol_split_string(this: *mut Self) {
        (*this).Symbol_split_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Symbol_split_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSymbol_string(this: *mut Self) {
        (*this).Symbol_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Symbol_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitSyntaxError_string(this: *mut Self) {
        (*this).SyntaxError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::SyntaxError_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitSyntheticModuleMap(this: *mut Self) {
        (*this).synthetic_module_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::synthetic_module_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitT_string(this: *mut Self) {
        (*this).T_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::T_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitTdzHoleValue(this: *mut Self) {
        (*this).tdz_hole_value_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_TdzHole(
            this,
            FactoryBase_Factory::tdz_hole_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitTemplateObjectDescriptionMap(this: *mut Self) {
        (*this).template_object_description_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::template_object_description_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTerminationException(this: *mut Self) {
        (*this).termination_exception_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_TerminationException(
                this,
                FactoryBase_Factory::termination_exception(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitTheHoleValue(this: *mut Self) {
        (*this).the_hole_value_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_TheHole(
            this,
            FactoryBase_Factory::the_hole_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitThinOneByteStringMap(this: *mut Self) {
        (*this).thin_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::thin_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitThinTwoByteStringMap(this: *mut Self) {
        (*this).thin_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::thin_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTransitionArrayMap(this: *mut Self) {
        (*this).transition_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::transition_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitTrueValue(this: *mut Self) {
        (*this).true_value_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_True(
            this,
            FactoryBase_Factory::true_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitTrustedByteArrayMap(this: *mut Self) {
        (*this).trusted_byte_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::trusted_byte_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTrustedFixedArrayMap(this: *mut Self) {
        (*this).trusted_fixed_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::trusted_fixed_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTrustedForeignMap(this: *mut Self) {
        (*this).trusted_foreign_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::trusted_foreign_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitTrustedWeakFixedArrayMap(this: *mut Self) {
        (*this).trusted_weak_fixed_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::trusted_weak_fixed_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTuple2Map(this: *mut Self) {
        (*this).tuple2_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::tuple2_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitTurbofanBitsetTypeMap(this: *mut Self) {
        (*this).turbofan_bitset_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turbofan_bitset_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurbofanHeapConstantTypeMap(this: *mut Self) {
        (*this).turbofan_heap_constant_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turbofan_heap_constant_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurbofanOtherNumberConstantTypeMap(this: *mut Self) {
        (*this).turbofan_other_number_constant_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turbofan_other_number_constant_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurbofanRangeTypeMap(this: *mut Self) {
        (*this).turbofan_range_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turbofan_range_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurbofanUnionTypeMap(this: *mut Self) {
        (*this).turbofan_union_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turbofan_union_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurboshaftFloat64RangeTypeMap(this: *mut Self) {
        (*this).turboshaft_float64range_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turboshaft_float64range_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurboshaftFloat64SetTypeMap(this: *mut Self) {
        (*this).turboshaft_float64set_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turboshaft_float64set_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurboshaftWord32RangeTypeMap(this: *mut Self) {
        (*this).turboshaft_word32range_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turboshaft_word32range_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurboshaftWord32SetTypeMap(this: *mut Self) {
        (*this).turboshaft_word32set_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turboshaft_word32set_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurboshaftWord64RangeTypeMap(this: *mut Self) {
        (*this).turboshaft_word64range_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turboshaft_word64range_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTurboshaftWord64SetTypeMap(this: *mut Self) {
        (*this).turboshaft_word64set_type_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::turboshaft_word64set_type_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTwoPointerFillerMap(this: *mut Self) {
        (*this).two_pointer_filler_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::two_pointer_filler_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitTypeError_string(this: *mut Self) {
        (*this).TypeError_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::TypeError_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitTypedArrayLength_string(this: *mut Self) {
        (*this).TypedArrayLength_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::TypedArrayLength_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitURIError_string(this: *mut Self) {
        (*this).URIError_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::URIError_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitUTC_string(this: *mut Self) {
        (*this).UTC_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::UTC_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitU_string(this: *mut Self) {
        (*this).U_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::U_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitUint16Array_string(this: *mut Self) {
        (*this).Uint16Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Uint16Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitUint32Array_string(this: *mut Self) {
        (*this).Uint32Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Uint32Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitUint8Array_string(this: *mut Self) {
        (*this).Uint8Array_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Uint8Array_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitUint8ClampedArray_string(this: *mut Self) {
        (*this).Uint8ClampedArray_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Uint8ClampedArray_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitUncachedExternalInternalizedOneByteStringMap(this: *mut Self) {
        (*this).uncached_external_internalized_one_byte_string_map_ =
            OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase_Factory::uncached_external_internalized_one_byte_string_map(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                ),
            ));
    }

    pub unsafe fn InitUncachedExternalInternalizedTwoByteStringMap(this: *mut Self) {
        (*this).uncached_external_internalized_two_byte_string_map_ =
            OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase_Factory::uncached_external_internalized_two_byte_string_map(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                ),
            ));
    }

    pub unsafe fn InitUncachedExternalOneByteStringMap(this: *mut Self) {
        (*this).uncached_external_one_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::uncached_external_one_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitUncachedExternalTwoByteStringMap(this: *mut Self) {
        (*this).uncached_external_two_byte_string_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::uncached_external_two_byte_string_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitUncompiledDataWithPreparseDataAndJobMap(this: *mut Self) {
        (*this).uncompiled_data_with_preparse_data_and_job_map_ =
            OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase_Factory::uncompiled_data_with_preparse_data_and_job_map(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitUncompiledDataWithPreparseDataMap(this: *mut Self) {
        (*this).uncompiled_data_with_preparse_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::uncompiled_data_with_preparse_data_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitUncompiledDataWithoutPreparseDataMap(this: *mut Self) {
        (*this).uncompiled_data_without_preparse_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::uncompiled_data_without_preparse_data_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitUncompiledDataWithoutPreparseDataWithJobMap(this: *mut Self) {
        (*this).uncompiled_data_without_preparse_data_with_job_map_ =
            OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase_Factory::uncompiled_data_without_preparse_data_with_job_map(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                ),
            ));
    }

    pub unsafe fn InitUndefinedContextCell(this: *mut Self) {
        (*this).undefined_context_cell_ =
            OptionalContextCellRef::new_ContextCellRef(MakeRefAssumeMemoryFence_ContextCell(
                this,
                FactoryBase_Factory::undefined_context_cell(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitUndefinedMap(this: *mut Self) {
        (*this).undefined_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::undefined_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitUndefinedNanValue(this: *mut Self) {
        (*this).undefined_nan_value_ = OptionalHeapNumberRef::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase_Factory::undefined_nan_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitUndefinedValue(this: *mut Self) {
        (*this).undefined_value_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_Undefined(
            this,
            FactoryBase_Factory::undefined_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitUninitializedHeapNumberMap(this: *mut Self) {
        (*this).uninitialized_heap_number_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::uninitialized_heap_number_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitUninitializedValue(this: *mut Self) {
        (*this).uninitialized_value_ =
            OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_UninitializedHole(
                this,
                FactoryBase_Factory::uninitialized_value(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitV_string(this: *mut Self) {
        (*this).V_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::V_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitW_string(this: *mut Self) {
        (*this).W_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::W_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitWasmCapiFunctionDataMap(this: *mut Self) {
        (*this).wasm_capi_function_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_capi_function_data_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmContinuationObjectMap(this: *mut Self) {
        (*this).wasm_continuation_object_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_continuation_object_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmDispatchTableForImportsMap(this: *mut Self) {
        (*this).wasm_dispatch_table_for_imports_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_dispatch_table_for_imports_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmDispatchTableMap(this: *mut Self) {
        (*this).wasm_dispatch_table_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_dispatch_table_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmExceptionTagMap(this: *mut Self) {
        (*this).wasm_exception_tag_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_exception_tag_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmExportedFunctionDataMap(this: *mut Self) {
        (*this).wasm_exported_function_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_exported_function_data_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmFastApiCallDataMap(this: *mut Self) {
        (*this).wasm_fast_api_call_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_fast_api_call_data_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmFuncRefMap(this: *mut Self) {
        (*this).wasm_func_ref_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_func_ref_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWasmImportDataMap(this: *mut Self) {
        (*this).wasm_import_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_import_data_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWasmInternalFunctionMap(this: *mut Self) {
        (*this).wasm_internal_function_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_internal_function_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmNull(this: *mut Self) {
        (*this).wasm_null_ = OptionalHeapObjectRef::new_HeapObjectRef(MakeRefAssumeMemoryFence_WasmNull(
            this,
            FactoryBase_Factory::wasm_null(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWasmNullMap(this: *mut Self) {
        (*this).wasm_null_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_null_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWasmResumeDataMap(this: *mut Self) {
        (*this).wasm_resume_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_resume_data_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWasmStackObjectMap(this: *mut Self) {
        (*this).wasm_stack_object_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_stack_object_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmStringViewIterMap(this: *mut Self) {
        (*this).wasm_string_view_iter_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_string_view_iter_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmSuspenderObjectMap(this: *mut Self) {
        (*this).wasm_suspender_object_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_suspender_object_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmTrustedInstanceDataMap(this: *mut Self) {
        (*this).wasm_trusted_instance_data_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_trusted_instance_data_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWasmTypeInfoMap(this: *mut Self) {
        (*this).wasm_type_info_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::wasm_type_info_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWeakArrayListMap(this: *mut Self) {
        (*this).weak_array_list_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::weak_array_list_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWeakCellMap(this: *mut Self) {
        (*this).weak_cell_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::weak_cell_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWeakFixedArrayMap(this: *mut Self) {
        (*this).weak_fixed_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::weak_fixed_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitWeakHomomorphicFixedArrayMap(this: *mut Self) {
        (*this).weak_homomorphic_fixed_array_map_ = OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase_Factory::weak_homomorphic_fixed_array_map(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitWeakMap_string(this: *mut Self) {
        (*this).WeakMap_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::WeakMap_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitWeakRef_string(this: *mut Self) {
        (*this).WeakRef_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::WeakRef_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitWeakSet_string(this: *mut Self) {
        (*this).WeakSet_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::WeakSet_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitWebAssemblyException_string(this: *mut Self) {
        (*this).WebAssemblyException_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::WebAssemblyException_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitWebAssemblyModule_string(this: *mut Self) {
        (*this).WebAssemblyModule_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::WebAssemblyModule_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitX_string(this: *mut Self) {
        (*this).X_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::X_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitY_string(this: *mut Self) {
        (*this).Y_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Y_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitZ_string(this: *mut Self) {
        (*this).Z_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::Z_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inita_string(this: *mut Self) {
        (*this).a_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::a_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initaccounting_string(this: *mut Self) {
        (*this).accounting_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::accounting_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initadd_string(this: *mut Self) {
        (*this).add_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::add_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitadoptText_string(this: *mut Self) {
        (*this).adoptText_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::adoptText_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initalphabet_string(this: *mut Self) {
        (*this).alphabet_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::alphabet_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initalways_string(this: *mut Self) {
        (*this).always_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::always_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initampersand_string(this: *mut Self) {
        (*this).ampersand_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ampersand_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initanonymous_string(this: *mut Self) {
        (*this).anonymous_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::anonymous_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initapply_string(this: *mut Self) {
        (*this).apply_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::apply_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitapproximatelySign_string(this: *mut Self) {
        (*this).approximatelySign_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::approximatelySign_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initarguments_string(this: *mut Self) {
        (*this).arguments_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::arguments_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initarguments_to_string(this: *mut Self) {
        (*this).arguments_to_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::arguments_to_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initarray_buffer_wasm_memory_symbol(this: *mut Self) {
        (*this).array_buffer_wasm_memory_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::array_buffer_wasm_memory_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initarray_to_string(this: *mut Self) {
        (*this).array_to_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::array_to_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initas_string(this: *mut Self) {
        (*this).as_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::as_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_ack_string(this: *mut Self) {
        (*this).ascii_ack_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_ack_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_bel_string(this: *mut Self) {
        (*this).ascii_bel_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_bel_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_bs_string(this: *mut Self) {
        (*this).ascii_bs_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_bs_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_can_string(this: *mut Self) {
        (*this).ascii_can_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_can_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_cr_string(this: *mut Self) {
        (*this).ascii_cr_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_cr_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_dc1_string(this: *mut Self) {
        (*this).ascii_dc1_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_dc1_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_dc2_string(this: *mut Self) {
        (*this).ascii_dc2_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_dc2_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_dc3_string(this: *mut Self) {
        (*this).ascii_dc3_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_dc3_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_dc4_string(this: *mut Self) {
        (*this).ascii_dc4_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_dc4_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_del_string(this: *mut Self) {
        (*this).ascii_del_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_del_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_dle_string(this: *mut Self) {
        (*this).ascii_dle_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_dle_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_em_string(this: *mut Self) {
        (*this).ascii_em_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_em_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_enq_string(this: *mut Self) {
        (*this).ascii_enq_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_enq_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_eot_string(this: *mut Self) {
        (*this).ascii_eot_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_eot_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_esc_string(this: *mut Self) {
        (*this).ascii_esc_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_esc_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_etb_string(this: *mut Self) {
        (*this).ascii_etb_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_etb_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_etx_string(this: *mut Self) {
        (*this).ascii_etx_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_etx_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_ff_string(this: *mut Self) {
        (*this).ascii_ff_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_ff_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_fs_string(this: *mut Self) {
        (*this).ascii_fs_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_fs_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_gs_string(this: *mut Self) {
        (*this).ascii_gs_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_gs_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_ht_string(this: *mut Self) {
        (*this).ascii_ht_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_ht_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_lf_string(this: *mut Self) {
        (*this).ascii_lf_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_lf_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_nak_string(this: *mut Self) {
        (*this).ascii_nak_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_nak_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_nul_string(this: *mut Self) {
        (*this).ascii_nul_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_nul_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_rs_string(this: *mut Self) {
        (*this).ascii_rs_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_rs_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_si_string(this: *mut Self) {
        (*this).ascii_si_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_si_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_so_string(this: *mut Self) {
        (*this).ascii_so_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_so_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_soh_string(this: *mut Self) {
        (*this).ascii_soh_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_soh_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_stx_string(this: *mut Self) {
        (*this).ascii_stx_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_stx_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_sub_string(this: *mut Self) {
        (*this).ascii_sub_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_sub_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_syn_string(this: *mut Self) {
        (*this).ascii_syn_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_syn_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initascii_us_string(this: *mut Self) {
        (*this).ascii_us_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_us_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initascii_vt_string(this: *mut Self) {
        (*this).ascii_vt_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ascii_vt_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initassert_string(this: *mut Self) {
        (*this).assert_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::assert_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initasterisk_string(this: *mut Self) {
        (*this).asterisk_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::asterisk_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initasync_dispose_symbol(this: *mut Self) {
        (*this).async_dispose_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::async_dispose_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initasync_iterator_symbol(this: *mut Self) {
        (*this).async_iterator_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::async_iterator_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initasync_string(this: *mut Self) {
        (*this).async_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::async_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initat_sign_string(this: *mut Self) {
        (*this).at_sign_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::at_sign_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initauto_string(this: *mut Self) {
        (*this).auto_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::auto_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initb_string(this: *mut Self) {
        (*this).b_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::b_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initbackslash_string(this: *mut Self) {
        (*this).backslash_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::backslash_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initbacktick_string(this: *mut Self) {
        (*this).backtick_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::backtick_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitbaseName_string(this: *mut Self) {
        (*this).baseName_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::baseName_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initbigint_string(this: *mut Self) {
        (*this).bigint_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::bigint_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initbind_string(this: *mut Self) {
        (*this).bind_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::bind_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initblank_string(this: *mut Self) {
        (*this).blank_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::blank_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initboolean_string(this: *mut Self) {
        (*this).boolean_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::boolean_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initboolean_to_string(this: *mut Self) {
        (*this).boolean_to_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::boolean_to_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initbound__string(this: *mut Self) {
        (*this).bound__string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::bound__string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitbreakType_string(this: *mut Self) {
        (*this).breakType_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::breakType_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initbuffer_string(this: *mut Self) {
        (*this).buffer_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::buffer_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initbyte_length_string(this: *mut Self) {
        (*this).byte_length_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::byte_length_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initbyte_offset_string(this: *mut Self) {
        (*this).byte_offset_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::byte_offset_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initc_string(this: *mut Self) {
        (*this).c_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::c_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitcalendarId_string(this: *mut Self) {
        (*this).calendarId_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::calendarId_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitcalendarName_string(this: *mut Self) {
        (*this).calendarName_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::calendarName_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initcalendar_string(this: *mut Self) {
        (*this).calendar_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::calendar_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcalendars_string(this: *mut Self) {
        (*this).calendars_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::calendars_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initcall_site_info_symbol(this: *mut Self) {
        (*this).call_site_info_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::call_site_info_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initcallee_string(this: *mut Self) {
        (*this).callee_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::callee_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcaller_string(this: *mut Self) {
        (*this).caller_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::caller_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcardinal_string(this: *mut Self) {
        (*this).cardinal_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::cardinal_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcaret_string(this: *mut Self) {
        (*this).caret_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::caret_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitcaseFirst_string(this: *mut Self) {
        (*this).caseFirst_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::caseFirst_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initcause_string(this: *mut Self) {
        (*this).cause_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::cause_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initceil_string(this: *mut Self) {
        (*this).ceil_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ceil_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcharacter_string(this: *mut Self) {
        (*this).character_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::character_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initclass_fields_symbol(this: *mut Self) {
        (*this).class_fields_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::class_fields_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initclass_positions_symbol(this: *mut Self) {
        (*this).class_positions_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::class_positions_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initclose_brace_string(this: *mut Self) {
        (*this).close_brace_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::close_brace_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initclose_bracket_string(this: *mut Self) {
        (*this).close_bracket_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::close_bracket_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initclose_parenthesis_string(this: *mut Self) {
        (*this).close_parenthesis_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::close_parenthesis_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initcode_string(this: *mut Self) {
        (*this).code_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::code_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcollation_string(this: *mut Self) {
        (*this).collation_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::collation_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initcollations_string(this: *mut Self) {
        (*this).collations_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::collations_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initcolon_string(this: *mut Self) {
        (*this).colon_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::colon_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcolumn_string(this: *mut Self) {
        (*this).column_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::column_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcomma_string(this: *mut Self) {
        (*this).comma_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::comma_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitcompactDisplay_string(this: *mut Self) {
        (*this).compactDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::compactDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initcompact_string(this: *mut Self) {
        (*this).compact_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::compact_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcompare_string(this: *mut Self) {
        (*this).compare_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::compare_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcomputed_string(this: *mut Self) {
        (*this).computed_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::computed_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initconfigurable_string(this: *mut Self) {
        (*this).configurable_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::configurable_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initconjunction_string(this: *mut Self) {
        (*this).conjunction_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::conjunction_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initconsole_string(this: *mut Self) {
        (*this).console_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::console_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initconstrain_string(this: *mut Self) {
        (*this).constrain_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::constrain_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initconstruct_string(this: *mut Self) {
        (*this).construct_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::construct_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initconstructor_string(this: *mut Self) {
        (*this).constructor_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::constructor_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitcurrencyDisplay_string(this: *mut Self) {
        (*this).currencyDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::currencyDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitcurrencySign_string(this: *mut Self) {
        (*this).currencySign_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::currencySign_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initcurrency_string(this: *mut Self) {
        (*this).currency_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::currency_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initcurrent_string(this: *mut Self) {
        (*this).current_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::current_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initd_string(this: *mut Self) {
        (*this).d_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::d_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitdateAdd_string(this: *mut Self) {
        (*this).dateAdd_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dateAdd_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitdateFromFields_string(this: *mut Self) {
        (*this).dateFromFields_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dateFromFields_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitdateStyle_string(this: *mut Self) {
        (*this).dateStyle_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dateStyle_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitdateTimeField_string(this: *mut Self) {
        (*this).dateTimeField_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dateTimeField_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitdateUntil_string(this: *mut Self) {
        (*this).dateUntil_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dateUntil_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initdate_to_string(this: *mut Self) {
        (*this).date_to_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::date_to_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitdayOfWeek_string(this: *mut Self) {
        (*this).dayOfWeek_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dayOfWeek_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitdayOfYear_string(this: *mut Self) {
        (*this).dayOfYear_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dayOfYear_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitdayPeriod_string(this: *mut Self) {
        (*this).dayPeriod_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dayPeriod_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initday_string(this: *mut Self) {
        (*this).day_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::day_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitdaysDisplay_string(this: *mut Self) {
        (*this).daysDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::daysDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitdaysInMonth_string(this: *mut Self) {
        (*this).daysInMonth_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::daysInMonth_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitdaysInWeek_string(this: *mut Self) {
        (*this).daysInWeek_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::daysInWeek_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitdaysInYear_string(this: *mut Self) {
        (*this).daysInYear_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::daysInYear_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdays_string(this: *mut Self) {
        (*this).days_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::days_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdecimal_string(this: *mut Self) {
        (*this).decimal_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::decimal_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdefault_string(this: *mut Self) {
        (*this).default_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::default_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdefer_string(this: *mut Self) {
        (*this).defer_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::defer_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitdefineProperty_string(this: *mut Self) {
        (*this).defineProperty_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::defineProperty_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitdeleteProperty_string(this: *mut Self) {
        (*this).deleteProperty_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::deleteProperty_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdetached_string(this: *mut Self) {
        (*this).detached_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::detached_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdetached_symbol(this: *mut Self) {
        (*this).detached_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::detached_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initdialect_string(this: *mut Self) {
        (*this).dialect_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dialect_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdigital_string(this: *mut Self) {
        (*this).digital_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::digital_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdirection_string(this: *mut Self) {
        (*this).direction_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::direction_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initdisambiguation_string(this: *mut Self) {
        (*this).disambiguation_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::disambiguation_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdisjunction_string(this: *mut Self) {
        (*this).disjunction_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::disjunction_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdispose_symbol(this: *mut Self) {
        (*this).dispose_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::dispose_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initdisposed_string(this: *mut Self) {
        (*this).disposed_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::disposed_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdollar_string(this: *mut Self) {
        (*this).dollar_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dollar_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdone_string(this: *mut Self) {
        (*this).done_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::done_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitdotAll_string(this: *mut Self) {
        (*this).dotAll_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dotAll_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdot_brand_string(this: *mut Self) {
        (*this).dot_brand_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_brand_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initdot_catch_string(this: *mut Self) {
        (*this).dot_catch_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_catch_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initdot_default_string(this: *mut Self) {
        (*this).dot_default_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_default_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdot_for_string(this: *mut Self) {
        (*this).dot_for_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_for_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdot_generator_object_string(this: *mut Self) {
        (*this).dot_generator_object_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_generator_object_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdot_home_object_string(this: *mut Self) {
        (*this).dot_home_object_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_home_object_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdot_new_target_string(this: *mut Self) {
        (*this).dot_new_target_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_new_target_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdot_repl_result_string(this: *mut Self) {
        (*this).dot_repl_result_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_repl_result_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdot_result_string(this: *mut Self) {
        (*this).dot_result_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_result_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdot_static_home_object_string(this: *mut Self) {
        (*this).dot_static_home_object_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_static_home_object_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdot_string(this: *mut Self) {
        (*this).dot_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initdot_switch_tag_string(this: *mut Self) {
        (*this).dot_switch_tag_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_switch_tag_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdot_this_function_string(this: *mut Self) {
        (*this).dot_this_function_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::dot_this_function_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initdouble_quotes_string(this: *mut Self) {
        (*this).double_quotes_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::double_quotes_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Inite_string(this: *mut Self) {
        (*this).e_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::e_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initeight_string(this: *mut Self) {
        (*this).eight_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::eight_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initelement_string(this: *mut Self) {
        (*this).element_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::element_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initelements_transition_symbol(this: *mut Self) {
        (*this).elements_transition_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::elements_transition_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initempty_string(this: *mut Self) {
        (*this).empty_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::empty_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitendRange_string(this: *mut Self) {
        (*this).endRange_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::endRange_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initengineering_string(this: *mut Self) {
        (*this).engineering_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::engineering_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initenumerable_string(this: *mut Self) {
        (*this).enumerable_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::enumerable_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitepochMilliseconds_string(this: *mut Self) {
        (*this).epochMilliseconds_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::epochMilliseconds_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitepochNanoseconds_string(this: *mut Self) {
        (*this).epochNanoseconds_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::epochNanoseconds_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initequals_string(this: *mut Self) {
        (*this).equals_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::equals_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn IniteraYear_string(this: *mut Self) {
        (*this).eraYear_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::eraYear_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initera_string(this: *mut Self) {
        (*this).era_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::era_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initerror_end_pos_symbol(this: *mut Self) {
        (*this).error_end_pos_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::error_end_pos_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initerror_message_symbol(this: *mut Self) {
        (*this).error_message_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::error_message_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initerror_script_symbol(this: *mut Self) {
        (*this).error_script_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::error_script_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initerror_stack_symbol(this: *mut Self) {
        (*this).error_stack_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::error_stack_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initerror_start_pos_symbol(this: *mut Self) {
        (*this).error_start_pos_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::error_start_pos_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initerror_string(this: *mut Self) {
        (*this).error_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::error_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initerror_to_string(this: *mut Self) {
        (*this).error_to_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::error_to_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initerrors_string(this: *mut Self) {
        (*this).errors_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::errors_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initeval_string(this: *mut Self) {
        (*this).eval_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::eval_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitexceptZero_string(this: *mut Self) {
        (*this).exceptZero_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::exceptZero_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initexception_string(this: *mut Self) {
        (*this).exception_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::exception_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initexclamation_mark_string(this: *mut Self) {
        (*this).exclamation_mark_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::exclamation_mark_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initexec_string(this: *mut Self) {
        (*this).exec_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::exec_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initexpand_string(this: *mut Self) {
        (*this).expand_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::expand_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitexponentInteger_string(this: *mut Self) {
        (*this).exponentInteger_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::exponentInteger_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitexponentMinusSign_string(this: *mut Self) {
        (*this).exponentMinusSign_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::exponentMinusSign_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitexponentSeparator_string(this: *mut Self) {
        (*this).exponentSeparator_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::exponentSeparator_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initf_string(this: *mut Self) {
        (*this).f_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::f_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfallback_string(this: *mut Self) {
        (*this).fallback_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::fallback_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfalse_string(this: *mut Self) {
        (*this).false_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::false_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfields_string(this: *mut Self) {
        (*this).fields_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::fields_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitfirstDayOfWeek_string(this: *mut Self) {
        (*this).firstDayOfWeek_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::firstDayOfWeek_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitfirstDay_string(this: *mut Self) {
        (*this).firstDay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::firstDay_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfirst_string(this: *mut Self) {
        (*this).first_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::first_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfive_string(this: *mut Self) {
        (*this).five_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::five_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initflags_string(this: *mut Self) {
        (*this).flags_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::flags_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfloor_string(this: *mut Self) {
        (*this).floor_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::floor_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitformatMatcher_string(this: *mut Self) {
        (*this).formatMatcher_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::formatMatcher_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initformat_string(this: *mut Self) {
        (*this).format_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::format_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfour_string(this: *mut Self) {
        (*this).four_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::four_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfraction_string(this: *mut Self) {
        (*this).fraction_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::fraction_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitfractionalDigits_string(this: *mut Self) {
        (*this).fractionalDigits_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::fractionalDigits_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitfractionalSecondDigits_string(this: *mut Self) {
        (*this).fractionalSecondDigits_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::fractionalSecondDigits_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitfractionalSecond_string(this: *mut Self) {
        (*this).fractionalSecond_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::fractionalSecond_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initfrom_string(this: *mut Self) {
        (*this).from_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::from_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfrozen_symbol(this: *mut Self) {
        (*this).frozen_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::frozen_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initfull_string(this: *mut Self) {
        (*this).full_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::full_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfunction_native_code_string(this: *mut Self) {
        (*this).function_native_code_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::function_native_code_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initfunction_string(this: *mut Self) {
        (*this).function_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::function_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initfunction_to_string(this: *mut Self) {
        (*this).function_to_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::function_to_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initg_string(this: *mut Self) {
        (*this).g_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::g_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitgetOffsetNanosecondsFor_string(this: *mut Self) {
        (*this).getOffsetNanosecondsFor_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::getOffsetNanosecondsFor_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitgetOwnPropertyDescriptor_string(this: *mut Self) {
        (*this).getOwnPropertyDescriptor_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::getOwnPropertyDescriptor_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitgetPossibleInstantsFor_string(this: *mut Self) {
        (*this).getPossibleInstantsFor_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::getPossibleInstantsFor_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitgetPrototypeOf_string(this: *mut Self) {
        (*this).getPrototypeOf_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::getPrototypeOf_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitgetTimeZoneTransition_string(this: *mut Self) {
        (*this).getTimeZoneTransition_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::getTimeZoneTransition_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initget_space_string(this: *mut Self) {
        (*this).get_space_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::get_space_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initget_string(this: *mut Self) {
        (*this).get_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::get_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitglobalThis_string(this: *mut Self) {
        (*this).globalThis_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::globalThis_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initglobal_string(this: *mut Self) {
        (*this).global_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::global_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initgranularity_string(this: *mut Self) {
        (*this).granularity_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::granularity_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initgrapheme_string(this: *mut Self) {
        (*this).grapheme_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::grapheme_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initgreater_than_string(this: *mut Self) {
        (*this).greater_than_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::greater_than_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initgroup_string(this: *mut Self) {
        (*this).group_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::group_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initgroups_string(this: *mut Self) {
        (*this).groups_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::groups_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initgrowable_string(this: *mut Self) {
        (*this).growable_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::growable_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inith11_string(this: *mut Self) {
        (*this).h11_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::h11_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inith12_string(this: *mut Self) {
        (*this).h12_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::h12_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inith23_string(this: *mut Self) {
        (*this).h23_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::h23_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inith24_string(this: *mut Self) {
        (*this).h24_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::h24_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inith_string(this: *mut Self) {
        (*this).h_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::h_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InithalfCeil_string(this: *mut Self) {
        (*this).halfCeil_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::halfCeil_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InithalfEven_string(this: *mut Self) {
        (*this).halfEven_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::halfEven_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InithalfExpand_string(this: *mut Self) {
        (*this).halfExpand_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::halfExpand_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InithalfFloor_string(this: *mut Self) {
        (*this).halfFloor_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::halfFloor_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InithalfTrunc_string(this: *mut Self) {
        (*this).halfTrunc_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::halfTrunc_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InithasIndices_string(this: *mut Self) {
        (*this).hasIndices_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hasIndices_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Inithas_instance_symbol(this: *mut Self) {
        (*this).has_instance_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::has_instance_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Inithas_string(this: *mut Self) {
        (*this).has_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::has_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inithash_string(this: *mut Self) {
        (*this).hash_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hash_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inithour12_string(this: *mut Self) {
        (*this).hour12_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hour12_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InithourCycle_string(this: *mut Self) {
        (*this).hourCycle_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hourCycle_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InithourCycles_string(this: *mut Self) {
        (*this).hourCycles_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hourCycles_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Inithour_string(this: *mut Self) {
        (*this).hour_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hour_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InithoursDisplay_string(this: *mut Self) {
        (*this).hoursDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hoursDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InithoursInDay_string(this: *mut Self) {
        (*this).hoursInDay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hoursInDay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Inithours_string(this: *mut Self) {
        (*this).hours_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::hours_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initi_string(this: *mut Self) {
        (*this).i_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::i_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initid_string(this: *mut Self) {
        (*this).id_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::id_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initideo_string(this: *mut Self) {
        (*this).ideo_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ideo_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitignoreCase_string(this: *mut Self) {
        (*this).ignoreCase_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ignoreCase_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitignorePunctuation_string(this: *mut Self) {
        (*this).ignorePunctuation_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ignorePunctuation_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initillegal_access_string(this: *mut Self) {
        (*this).illegal_access_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::illegal_access_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initillegal_argument_string(this: *mut Self) {
        (*this).illegal_argument_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::illegal_argument_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initimmutable_string(this: *mut Self) {
        (*this).immutable_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::immutable_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitinLeapYear_string(this: *mut Self) {
        (*this).inLeapYear_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::inLeapYear_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initindex_string(this: *mut Self) {
        (*this).index_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::index_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initindices_string(this: *mut Self) {
        (*this).indices_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::indices_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initinfinity_string(this: *mut Self) {
        (*this).infinity_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::infinity_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initinput_string(this: *mut Self) {
        (*this).input_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::input_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initinstance_members_initializer_string(this: *mut Self) {
        (*this).instance_members_initializer_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::instance_members_initializer_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initinteger_string(this: *mut Self) {
        (*this).integer_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::integer_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initinterpreter_trampoline_symbol(this: *mut Self) {
        (*this).interpreter_trampoline_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::interpreter_trampoline_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initintl_fallback_symbol(this: *mut Self) {
        (*this).intl_fallback_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::intl_fallback_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitisExtensible_string(this: *mut Self) {
        (*this).isExtensible_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isExtensible_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitisWordLike_string(this: *mut Self) {
        (*this).isWordLike_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isWordLike_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initis_concat_spreadable_symbol(this: *mut Self) {
        (*this).is_concat_spreadable_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::is_concat_spreadable_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initiso8601_string(this: *mut Self) {
        (*this).iso8601_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::iso8601_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitisoDay_string(this: *mut Self) {
        (*this).isoDay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoDay_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitisoHour_string(this: *mut Self) {
        (*this).isoHour_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoHour_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitisoMicrosecond_string(this: *mut Self) {
        (*this).isoMicrosecond_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoMicrosecond_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitisoMillisecond_string(this: *mut Self) {
        (*this).isoMillisecond_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoMillisecond_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitisoMinute_string(this: *mut Self) {
        (*this).isoMinute_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoMinute_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitisoMonth_string(this: *mut Self) {
        (*this).isoMonth_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoMonth_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitisoNanosecond_string(this: *mut Self) {
        (*this).isoNanosecond_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoNanosecond_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitisoSecond_string(this: *mut Self) {
        (*this).isoSecond_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoSecond_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitisoYear_string(this: *mut Self) {
        (*this).isoYear_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::isoYear_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inititerator_symbol(this: *mut Self) {
        (*this).iterator_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::iterator_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initj_string(this: *mut Self) {
        (*this).j_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::j_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitjsMemoryEstimate_string(this: *mut Self) {
        (*this).jsMemoryEstimate_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::jsMemoryEstimate_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitjsMemoryRange_string(this: *mut Self) {
        (*this).jsMemoryRange_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::jsMemoryRange_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initk_string(this: *mut Self) {
        (*this).k_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::k_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initkana_string(this: *mut Self) {
        (*this).kana_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::kana_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initkeys_string(this: *mut Self) {
        (*this).keys_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::keys_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initl_string(this: *mut Self) {
        (*this).l_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::l_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitlanguageDisplay_string(this: *mut Self) {
        (*this).languageDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::languageDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initlanguage_string(this: *mut Self) {
        (*this).language_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::language_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitlargestUnit_string(this: *mut Self) {
        (*this).largestUnit_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::largestUnit_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitlastIndex_string(this: *mut Self) {
        (*this).lastIndex_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::lastIndex_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlast_chunk_handling_string(this: *mut Self) {
        (*this).last_chunk_handling_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::last_chunk_handling_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initlatin1_80_string(this: *mut Self) {
        (*this).latin1_80_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_80_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_81_string(this: *mut Self) {
        (*this).latin1_81_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_81_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_82_string(this: *mut Self) {
        (*this).latin1_82_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_82_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_83_string(this: *mut Self) {
        (*this).latin1_83_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_83_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_84_string(this: *mut Self) {
        (*this).latin1_84_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_84_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_85_string(this: *mut Self) {
        (*this).latin1_85_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_85_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_86_string(this: *mut Self) {
        (*this).latin1_86_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_86_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_87_string(this: *mut Self) {
        (*this).latin1_87_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_87_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_88_string(this: *mut Self) {
        (*this).latin1_88_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_88_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_89_string(this: *mut Self) {
        (*this).latin1_89_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_89_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_8a_string(this: *mut Self) {
        (*this).latin1_8a_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_8a_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_8b_string(this: *mut Self) {
        (*this).latin1_8b_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_8b_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_8c_string(this: *mut Self) {
        (*this).latin1_8c_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_8c_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_8d_string(this: *mut Self) {
        (*this).latin1_8d_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_8d_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_8e_string(this: *mut Self) {
        (*this).latin1_8e_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_8e_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_8f_string(this: *mut Self) {
        (*this).latin1_8f_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_8f_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_90_string(this: *mut Self) {
        (*this).latin1_90_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_90_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_91_string(this: *mut Self) {
        (*this).latin1_91_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_91_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_92_string(this: *mut Self) {
        (*this).latin1_92_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_92_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_93_string(this: *mut Self) {
        (*this).latin1_93_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_93_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_94_string(this: *mut Self) {
        (*this).latin1_94_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_94_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_95_string(this: *mut Self) {
        (*this).latin1_95_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_95_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_96_string(this: *mut Self) {
        (*this).latin1_96_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_96_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_97_string(this: *mut Self) {
        (*this).latin1_97_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_97_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_98_string(this: *mut Self) {
        (*this).latin1_98_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_98_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_99_string(this: *mut Self) {
        (*this).latin1_99_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_99_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_9a_string(this: *mut Self) {
        (*this).latin1_9a_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_9a_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_9b_string(this: *mut Self) {
        (*this).latin1_9b_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_9b_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_9c_string(this: *mut Self) {
        (*this).latin1_9c_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_9c_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_9d_string(this: *mut Self) {
        (*this).latin1_9d_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_9d_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_9e_string(this: *mut Self) {
        (*this).latin1_9e_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_9e_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_9f_string(this: *mut Self) {
        (*this).latin1_9f_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_9f_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a0_string(this: *mut Self) {
        (*this).latin1_a0_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a0_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a1_string(this: *mut Self) {
        (*this).latin1_a1_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a1_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a2_string(this: *mut Self) {
        (*this).latin1_a2_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a2_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a3_string(this: *mut Self) {
        (*this).latin1_a3_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a3_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a4_string(this: *mut Self) {
        (*this).latin1_a4_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a4_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a5_string(this: *mut Self) {
        (*this).latin1_a5_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a5_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a6_string(this: *mut Self) {
        (*this).latin1_a6_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a6_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a7_string(this: *mut Self) {
        (*this).latin1_a7_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a7_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a8_string(this: *mut Self) {
        (*this).latin1_a8_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a8_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_a9_string(this: *mut Self) {
        (*this).latin1_a9_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_a9_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_aa_string(this: *mut Self) {
        (*this).latin1_aa_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_aa_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ab_string(this: *mut Self) {
        (*this).latin1_ab_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ab_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ac_string(this: *mut Self) {
        (*this).latin1_ac_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ac_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ad_string(this: *mut Self) {
        (*this).latin1_ad_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ad_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ae_string(this: *mut Self) {
        (*this).latin1_ae_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ae_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_af_string(this: *mut Self) {
        (*this).latin1_af_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_af_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b0_string(this: *mut Self) {
        (*this).latin1_b0_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b0_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b1_string(this: *mut Self) {
        (*this).latin1_b1_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b1_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b2_string(this: *mut Self) {
        (*this).latin1_b2_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b2_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b3_string(this: *mut Self) {
        (*this).latin1_b3_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b3_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b4_string(this: *mut Self) {
        (*this).latin1_b4_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b4_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b5_string(this: *mut Self) {
        (*this).latin1_b5_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b5_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b6_string(this: *mut Self) {
        (*this).latin1_b6_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b6_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b7_string(this: *mut Self) {
        (*this).latin1_b7_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b7_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b8_string(this: *mut Self) {
        (*this).latin1_b8_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b8_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_b9_string(this: *mut Self) {
        (*this).latin1_b9_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_b9_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ba_string(this: *mut Self) {
        (*this).latin1_ba_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ba_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_bb_string(this: *mut Self) {
        (*this).latin1_bb_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_bb_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_bc_string(this: *mut Self) {
        (*this).latin1_bc_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_bc_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_bd_string(this: *mut Self) {
        (*this).latin1_bd_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_bd_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_be_string(this: *mut Self) {
        (*this).latin1_be_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_be_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_bf_string(this: *mut Self) {
        (*this).latin1_bf_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_bf_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c0_string(this: *mut Self) {
        (*this).latin1_c0_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c0_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c1_string(this: *mut Self) {
        (*this).latin1_c1_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c1_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c2_string(this: *mut Self) {
        (*this).latin1_c2_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c2_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c3_string(this: *mut Self) {
        (*this).latin1_c3_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c3_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c4_string(this: *mut Self) {
        (*this).latin1_c4_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c4_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c5_string(this: *mut Self) {
        (*this).latin1_c5_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c5_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c6_string(this: *mut Self) {
        (*this).latin1_c6_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c6_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c7_string(this: *mut Self) {
        (*this).latin1_c7_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c7_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c8_string(this: *mut Self) {
        (*this).latin1_c8_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c8_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_c9_string(this: *mut Self) {
        (*this).latin1_c9_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_c9_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ca_string(this: *mut Self) {
        (*this).latin1_ca_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ca_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_cb_string(this: *mut Self) {
        (*this).latin1_cb_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_cb_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_cc_string(this: *mut Self) {
        (*this).latin1_cc_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_cc_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_cd_string(this: *mut Self) {
        (*this).latin1_cd_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_cd_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ce_string(this: *mut Self) {
        (*this).latin1_ce_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ce_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_cf_string(this: *mut Self) {
        (*this).latin1_cf_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_cf_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d0_string(this: *mut Self) {
        (*this).latin1_d0_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d0_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d1_string(this: *mut Self) {
        (*this).latin1_d1_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d1_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d2_string(this: *mut Self) {
        (*this).latin1_d2_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d2_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d3_string(this: *mut Self) {
        (*this).latin1_d3_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d3_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d4_string(this: *mut Self) {
        (*this).latin1_d4_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d4_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d5_string(this: *mut Self) {
        (*this).latin1_d5_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d5_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d6_string(this: *mut Self) {
        (*this).latin1_d6_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d6_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d7_string(this: *mut Self) {
        (*this).latin1_d7_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d7_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d8_string(this: *mut Self) {
        (*this).latin1_d8_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d8_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_d9_string(this: *mut Self) {
        (*this).latin1_d9_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_d9_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_da_string(this: *mut Self) {
        (*this).latin1_da_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_da_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_db_string(this: *mut Self) {
        (*this).latin1_db_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_db_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_dc_string(this: *mut Self) {
        (*this).latin1_dc_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_dc_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_dd_string(this: *mut Self) {
        (*this).latin1_dd_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_dd_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_de_string(this: *mut Self) {
        (*this).latin1_de_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_de_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_df_string(this: *mut Self) {
        (*this).latin1_df_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_df_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e0_string(this: *mut Self) {
        (*this).latin1_e0_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e0_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e1_string(this: *mut Self) {
        (*this).latin1_e1_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e1_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e2_string(this: *mut Self) {
        (*this).latin1_e2_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e2_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e3_string(this: *mut Self) {
        (*this).latin1_e3_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e3_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e4_string(this: *mut Self) {
        (*this).latin1_e4_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e4_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e5_string(this: *mut Self) {
        (*this).latin1_e5_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e5_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e6_string(this: *mut Self) {
        (*this).latin1_e6_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e6_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e7_string(this: *mut Self) {
        (*this).latin1_e7_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e7_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e8_string(this: *mut Self) {
        (*this).latin1_e8_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e8_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_e9_string(this: *mut Self) {
        (*this).latin1_e9_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_e9_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ea_string(this: *mut Self) {
        (*this).latin1_ea_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ea_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_eb_string(this: *mut Self) {
        (*this).latin1_eb_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_eb_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ec_string(this: *mut Self) {
        (*this).latin1_ec_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ec_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ed_string(this: *mut Self) {
        (*this).latin1_ed_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ed_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ee_string(this: *mut Self) {
        (*this).latin1_ee_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ee_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ef_string(this: *mut Self) {
        (*this).latin1_ef_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ef_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f0_string(this: *mut Self) {
        (*this).latin1_f0_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f0_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f1_string(this: *mut Self) {
        (*this).latin1_f1_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f1_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f2_string(this: *mut Self) {
        (*this).latin1_f2_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f2_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f3_string(this: *mut Self) {
        (*this).latin1_f3_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f3_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f4_string(this: *mut Self) {
        (*this).latin1_f4_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f4_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f5_string(this: *mut Self) {
        (*this).latin1_f5_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f5_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f6_string(this: *mut Self) {
        (*this).latin1_f6_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f6_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f7_string(this: *mut Self) {
        (*this).latin1_f7_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f7_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f8_string(this: *mut Self) {
        (*this).latin1_f8_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f8_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_f9_string(this: *mut Self) {
        (*this).latin1_f9_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_f9_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_fa_string(this: *mut Self) {
        (*this).latin1_fa_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_fa_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_fb_string(this: *mut Self) {
        (*this).latin1_fb_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_fb_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_fc_string(this: *mut Self) {
        (*this).latin1_fc_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_fc_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_fd_string(this: *mut Self) {
        (*this).latin1_fd_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_fd_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_fe_string(this: *mut Self) {
        (*this).latin1_fe_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_fe_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlatin1_ff_string(this: *mut Self) {
        (*this).latin1_ff_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::latin1_ff_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlength_string(this: *mut Self) {
        (*this).length_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::length_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitlessPrecision_string(this: *mut Self) {
        (*this).lessPrecision_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::lessPrecision_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initless_than_string(this: *mut Self) {
        (*this).less_than_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::less_than_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initlet_string(this: *mut Self) {
        (*this).let_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::let_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initletter_string(this: *mut Self) {
        (*this).letter_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::letter_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initline_string(this: *mut Self) {
        (*this).line_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::line_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initlinear_string(this: *mut Self) {
        (*this).linear_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::linear_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initlist_string(this: *mut Self) {
        (*this).list_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::list_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initliteral_string(this: *mut Self) {
        (*this).literal_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::literal_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitlocaleMatcher_string(this: *mut Self) {
        (*this).localeMatcher_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::localeMatcher_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initlocale_string(this: *mut Self) {
        (*this).locale_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::locale_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initlong_string(this: *mut Self) {
        (*this).long_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::long_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initloose_string(this: *mut Self) {
        (*this).loose_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::loose_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initlower_string(this: *mut Self) {
        (*this).lower_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::lower_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initltr_string(this: *mut Self) {
        (*this).ltr_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ltr_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initm_string(this: *mut Self) {
        (*this).m_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::m_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initmatch_all_symbol(this: *mut Self) {
        (*this).match_all_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::match_all_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initmatch_symbol(this: *mut Self) {
        (*this).match_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::match_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initmax_byte_length_string(this: *mut Self) {
        (*this).max_byte_length_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::max_byte_length_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitmaximumFractionDigits_string(this: *mut Self) {
        (*this).maximumFractionDigits_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::maximumFractionDigits_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitmaximumSignificantDigits_string(this: *mut Self) {
        (*this).maximumSignificantDigits_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::maximumSignificantDigits_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmedium_string(this: *mut Self) {
        (*this).medium_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::medium_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initmega_dom_symbol(this: *mut Self) {
        (*this).mega_dom_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::mega_dom_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initmegamorphic_symbol(this: *mut Self) {
        (*this).megamorphic_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::megamorphic_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitmergeFields_string(this: *mut Self) {
        (*this).mergeFields_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::mergeFields_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmessage_string(this: *mut Self) {
        (*this).message_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::message_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initmeta_string(this: *mut Self) {
        (*this).meta_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::meta_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initmicrosecond_string(this: *mut Self) {
        (*this).microsecond_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::microsecond_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitmicrosecondsDisplay_string(this: *mut Self) {
        (*this).microsecondsDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::microsecondsDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmicroseconds_string(this: *mut Self) {
        (*this).microseconds_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::microseconds_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmillisecond_string(this: *mut Self) {
        (*this).millisecond_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::millisecond_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitmillisecondsDisplay_string(this: *mut Self) {
        (*this).millisecondsDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::millisecondsDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmilliseconds_string(this: *mut Self) {
        (*this).milliseconds_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::milliseconds_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmin2_string(this: *mut Self) {
        (*this).min2_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::min2_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitminimalDays_string(this: *mut Self) {
        (*this).minimalDays_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minimalDays_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitminimumFractionDigits_string(this: *mut Self) {
        (*this).minimumFractionDigits_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minimumFractionDigits_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitminimumIntegerDigits_string(this: *mut Self) {
        (*this).minimumIntegerDigits_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minimumIntegerDigits_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitminimumSignificantDigits_string(this: *mut Self) {
        (*this).minimumSignificantDigits_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minimumSignificantDigits_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitminusSign_string(this: *mut Self) {
        (*this).minusSign_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minusSign_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initminus_0(this: *mut Self) {
        (*this).minus_0_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minus_0(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initminus_Infinity_string(this: *mut Self) {
        (*this).minus_Infinity_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minus_Infinity_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initminus_string(this: *mut Self) {
        (*this).minus_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minus_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initminute_string(this: *mut Self) {
        (*this).minute_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minute_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitminutesDisplay_string(this: *mut Self) {
        (*this).minutesDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minutesDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initminutes_string(this: *mut Self) {
        (*this).minutes_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::minutes_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitmonthCode_string(this: *mut Self) {
        (*this).monthCode_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::monthCode_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitmonthDayFromFields_string(this: *mut Self) {
        (*this).monthDayFromFields_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::monthDayFromFields_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmonth_string(this: *mut Self) {
        (*this).month_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::month_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitmonthsDisplay_string(this: *mut Self) {
        (*this).monthsDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::monthsDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitmonthsInYear_string(this: *mut Self) {
        (*this).monthsInYear_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::monthsInYear_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmonths_string(this: *mut Self) {
        (*this).months_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::months_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitmorePrecision_string(this: *mut Self) {
        (*this).morePrecision_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::morePrecision_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initmultiline_string(this: *mut Self) {
        (*this).multiline_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::multiline_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initn_string(this: *mut Self) {
        (*this).n_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::n_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initname_string(this: *mut Self) {
        (*this).name_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::name_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnan_string(this: *mut Self) {
        (*this).nan_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::nan_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnanosecond_string(this: *mut Self) {
        (*this).nanosecond_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::nanosecond_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitnanosecondsDisplay_string(this: *mut Self) {
        (*this).nanosecondsDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::nanosecondsDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initnanoseconds_string(this: *mut Self) {
        (*this).nanoseconds_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::nanoseconds_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitnarrowSymbol_string(this: *mut Self) {
        (*this).narrowSymbol_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::narrowSymbol_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initnarrow_string(this: *mut Self) {
        (*this).narrow_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::narrow_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnative_context_index_symbol(this: *mut Self) {
        (*this).native_context_index_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::native_context_index_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initnative_string(this: *mut Self) {
        (*this).native_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::native_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnegative_string(this: *mut Self) {
        (*this).negative_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::negative_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnever_string(this: *mut Self) {
        (*this).never_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::never_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnext_string(this: *mut Self) {
        (*this).next_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::next_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnine_string(this: *mut Self) {
        (*this).nine_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::nine_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnone_string(this: *mut Self) {
        (*this).none_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::none_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnonextensible_symbol(this: *mut Self) {
        (*this).nonextensible_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::nonextensible_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initnormal_string(this: *mut Self) {
        (*this).normal_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::normal_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnot_equal_string(this: *mut Self) {
        (*this).not_equal_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::not_equal_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initnot_mapped_symbol(this: *mut Self) {
        (*this).not_mapped_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::not_mapped_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initnotation_string(this: *mut Self) {
        (*this).notation_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::notation_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnull_string(this: *mut Self) {
        (*this).null_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::null_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnull_to_string(this: *mut Self) {
        (*this).null_to_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::null_to_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnumber_string(this: *mut Self) {
        (*this).number_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::number_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initnumber_to_string(this: *mut Self) {
        (*this).number_to_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::number_to_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitnumberingSystem_string(this: *mut Self) {
        (*this).numberingSystem_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::numberingSystem_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitnumberingSystems_string(this: *mut Self) {
        (*this).numberingSystems_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::numberingSystems_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initnumeric_string(this: *mut Self) {
        (*this).numeric_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::numeric_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inito_string(this: *mut Self) {
        (*this).o_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::o_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initobject_string(this: *mut Self) {
        (*this).object_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::object_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initobject_to_string(this: *mut Self) {
        (*this).object_to_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::object_to_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitoffsetNanoseconds_string(this: *mut Self) {
        (*this).offsetNanoseconds_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::offsetNanoseconds_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initoffset_string(this: *mut Self) {
        (*this).offset_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::offset_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initok_string(this: *mut Self) {
        (*this).ok_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ok_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initone_string(this: *mut Self) {
        (*this).one_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::one_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initopen_brace_string(this: *mut Self) {
        (*this).open_brace_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::open_brace_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initopen_bracket_string(this: *mut Self) {
        (*this).open_bracket_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::open_bracket_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initopen_parenthesis_string(this: *mut Self) {
        (*this).open_parenthesis_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::open_parenthesis_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initordinal_string(this: *mut Self) {
        (*this).ordinal_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ordinal_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initother_string(this: *mut Self) {
        (*this).other_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::other_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initoverflow_string(this: *mut Self) {
        (*this).overflow_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::overflow_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitownKeys_string(this: *mut Self) {
        (*this).ownKeys_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::ownKeys_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initp_string(this: *mut Self) {
        (*this).p_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::p_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitpercentSign_string(this: *mut Self) {
        (*this).percentSign_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::percentSign_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initpercent_sign_string(this: *mut Self) {
        (*this).percent_sign_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::percent_sign_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initpercent_string(this: *mut Self) {
        (*this).percent_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::percent_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initpipe_string(this: *mut Self) {
        (*this).pipe_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::pipe_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitplainDate_string(this: *mut Self) {
        (*this).plainDate_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::plainDate_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitplainTime_string(this: *mut Self) {
        (*this).plainTime_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::plainTime_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitplusSign_string(this: *mut Self) {
        (*this).plusSign_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::plusSign_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initplus_string(this: *mut Self) {
        (*this).plus_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::plus_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initposition_string(this: *mut Self) {
        (*this).position_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::position_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitpreventExtensions_string(this: *mut Self) {
        (*this).preventExtensions_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::preventExtensions_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initprivate_constructor_string(this: *mut Self) {
        (*this).private_constructor_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::private_constructor_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initpromise_awaited_by_symbol(this: *mut Self) {
        (*this).promise_awaited_by_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::promise_awaited_by_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initpromise_debug_message_symbol(this: *mut Self) {
        (*this).promise_debug_message_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::promise_debug_message_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initpromise_forwarding_handler_symbol(this: *mut Self) {
        (*this).promise_forwarding_handler_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::promise_forwarding_handler_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initpromise_handled_by_symbol(this: *mut Self) {
        (*this).promise_handled_by_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::promise_handled_by_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initpromise_string(this: *mut Self) {
        (*this).promise_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::promise_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initproto_string(this: *mut Self) {
        (*this).proto_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::proto_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initprototype_string(this: *mut Self) {
        (*this).prototype_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::prototype_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initproxy_string(this: *mut Self) {
        (*this).proxy_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::proxy_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initq_string(this: *mut Self) {
        (*this).q_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::q_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initquarter_string(this: *mut Self) {
        (*this).quarter_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::quarter_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initquery_colon_string(this: *mut Self) {
        (*this).query_colon_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::query_colon_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initquestion_mark_string(this: *mut Self) {
        (*this).question_mark_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::question_mark_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initr_string(this: *mut Self) {
        (*this).r_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::r_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initraw_json_string(this: *mut Self) {
        (*this).raw_json_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::raw_json_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initraw_string(this: *mut Self) {
        (*this).raw_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::raw_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initread_string(this: *mut Self) {
        (*this).read_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::read_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initregexp_result_regexp_input_symbol(this: *mut Self) {
        (*this).regexp_result_regexp_input_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::regexp_result_regexp_input_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initregexp_result_regexp_last_index_symbol(this: *mut Self) {
        (*this).regexp_result_regexp_last_index_symbol_ =
            OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase_Factory::regexp_result_regexp_last_index_symbol(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initregexp_to_string(this: *mut Self) {
        (*this).regexp_to_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::regexp_to_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initregion_string(this: *mut Self) {
        (*this).region_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::region_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initreject_string(this: *mut Self) {
        (*this).reject_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::reject_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitrelatedYear_string(this: *mut Self) {
        (*this).relatedYear_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::relatedYear_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitrelativeTo_string(this: *mut Self) {
        (*this).relativeTo_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::relativeTo_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initreplace_symbol(this: *mut Self) {
        (*this).replace_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::replace_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initresizable_string(this: *mut Self) {
        (*this).resizable_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::resizable_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initresolve_string(this: *mut Self) {
        (*this).resolve_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::resolve_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initreturn_string(this: *mut Self) {
        (*this).return_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::return_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initrevoke_string(this: *mut Self) {
        (*this).revoke_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::revoke_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitroundingIncrement_string(this: *mut Self) {
        (*this).roundingIncrement_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::roundingIncrement_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitroundingMode_string(this: *mut Self) {
        (*this).roundingMode_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::roundingMode_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitroundingPriority_string(this: *mut Self) {
        (*this).roundingPriority_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::roundingPriority_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initrtl_string(this: *mut Self) {
        (*this).rtl_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::rtl_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inits_string(this: *mut Self) {
        (*this).s_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::s_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initscientific_string(this: *mut Self) {
        (*this).scientific_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::scientific_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initscript_string(this: *mut Self) {
        (*this).script_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::script_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initsealed_symbol(this: *mut Self) {
        (*this).sealed_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::sealed_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initsearch_symbol(this: *mut Self) {
        (*this).search_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::search_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initsecond_string(this: *mut Self) {
        (*this).second_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::second_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitsecondsDisplay_string(this: *mut Self) {
        (*this).secondsDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::secondsDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initseconds_string(this: *mut Self) {
        (*this).seconds_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::seconds_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initsegment_string(this: *mut Self) {
        (*this).segment_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::segment_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initsemicolon_string(this: *mut Self) {
        (*this).semicolon_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::semicolon_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initsensitivity_string(this: *mut Self) {
        (*this).sensitivity_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::sensitivity_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initsentence_string(this: *mut Self) {
        (*this).sentence_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::sentence_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initsep_string(this: *mut Self) {
        (*this).sep_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::sep_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitsetPrototypeOf_string(this: *mut Self) {
        (*this).setPrototypeOf_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::setPrototypeOf_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initset_space_string(this: *mut Self) {
        (*this).set_space_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::set_space_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initset_string(this: *mut Self) {
        (*this).set_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::set_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initseven_string(this: *mut Self) {
        (*this).seven_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::seven_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initshared_string(this: *mut Self) {
        (*this).shared_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::shared_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initshort_string(this: *mut Self) {
        (*this).short_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::short_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitsignDisplay_string(this: *mut Self) {
        (*this).signDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::signDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initsign_string(this: *mut Self) {
        (*this).sign_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::sign_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initsingle_quote_string(this: *mut Self) {
        (*this).single_quote_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::single_quote_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initsix_string(this: *mut Self) {
        (*this).six_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::six_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initsize_string(this: *mut Self) {
        (*this).size_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::size_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initslash_string(this: *mut Self) {
        (*this).slash_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::slash_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitsmallestUnit_string(this: *mut Self) {
        (*this).smallestUnit_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitsourceText_string(this: *mut Self) {
        (*this).sourceText_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::sourceText_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initsource_string(this: *mut Self) {
        (*this).source_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::source_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initspace_string(this: *mut Self) {
        (*this).space_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::space_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initspecies_symbol(this: *mut Self) {
        (*this).species_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::species_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initsplit_symbol(this: *mut Self) {
        (*this).split_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::split_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitstackTraceLimit_string(this: *mut Self) {
        (*this).stackTraceLimit_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::stackTraceLimit_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initstack_string(this: *mut Self) {
        (*this).stack_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::stack_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initstandard_string(this: *mut Self) {
        (*this).standard_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::standard_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitstartRange_string(this: *mut Self) {
        (*this).startRange_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::startRange_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initstatic_initializer_string(this: *mut Self) {
        (*this).static_initializer_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::static_initializer_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initsticky_string(this: *mut Self) {
        (*this).sticky_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::sticky_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initstrict_string(this: *mut Self) {
        (*this).strict_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::strict_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initstring_string(this: *mut Self) {
        (*this).string_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::string_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initstring_to_string(this: *mut Self) {
        (*this).string_to_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::string_to_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InitstripIfInteger_string(this: *mut Self) {
        (*this).stripIfInteger_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::stripIfInteger_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initstyle_string(this: *mut Self) {
        (*this).style_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::style_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initsuppressed_string(this: *mut Self) {
        (*this).suppressed_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::suppressed_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initsymbol_species_string(this: *mut Self) {
        (*this).symbol_species_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::symbol_species_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initsymbol_string(this: *mut Self) {
        (*this).symbol_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::symbol_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initt_string(this: *mut Self) {
        (*this).t_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::t_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inittarget_string(this: *mut Self) {
        (*this).target_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::target_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inittemplate_literal_function_literal_id_symbol(this: *mut Self) {
        (*this).template_literal_function_literal_id_symbol_ =
            OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase_Factory::template_literal_function_literal_id_symbol(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Inittemplate_literal_slot_id_symbol(this: *mut Self) {
        (*this).template_literal_slot_id_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::template_literal_slot_id_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initterm_string(this: *mut Self) {
        (*this).term_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::term_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InittextInfo_string(this: *mut Self) {
        (*this).textInfo_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::textInfo_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initthen_string(this: *mut Self) {
        (*this).then_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::then_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initthis_string(this: *mut Self) {
        (*this).this_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::this_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initthree_string(this: *mut Self) {
        (*this).three_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::three_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initthrow_string(this: *mut Self) {
        (*this).throw_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::throw_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inittilde_string(this: *mut Self) {
        (*this).tilde_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::tilde_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InittimeStyle_string(this: *mut Self) {
        (*this).timeStyle_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::timeStyle_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InittimeZoneId_string(this: *mut Self) {
        (*this).timeZoneId_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::timeZoneId_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InittimeZoneName_string(this: *mut Self) {
        (*this).timeZoneName_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::timeZoneName_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InittimeZone_string(this: *mut Self) {
        (*this).timeZone_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::timeZone_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InittimeZones_string(this: *mut Self) {
        (*this).timeZones_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::timeZones_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Inittimed_out_string(this: *mut Self) {
        (*this).timed_out_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::timed_out_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn InittoJSON_string(this: *mut Self) {
        (*this).toJSON_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::toJSON_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InittoString_string(this: *mut Self) {
        (*this).toString_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::toString_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initto_primitive_symbol(this: *mut Self) {
        (*this).to_primitive_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::to_primitive_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initto_string_tag_symbol(this: *mut Self) {
        (*this).to_string_tag_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::to_string_tag_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Inittotal_string(this: *mut Self) {
        (*this).total_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::total_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InittrailingZeroDisplay_string(this: *mut Self) {
        (*this).trailingZeroDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::trailingZeroDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Inittrue_string(this: *mut Self) {
        (*this).true_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::true_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inittrunc_string(this: *mut Self) {
        (*this).trunc_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::trunc_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inittwo_digit_string(this: *mut Self) {
        (*this).two_digit_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::two_digit_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Inittwo_string(this: *mut Self) {
        (*this).two_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::two_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inittype_string(this: *mut Self) {
        (*this).type_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::type_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initu_string(this: *mut Self) {
        (*this).u_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::u_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initundefined_string(this: *mut Self) {
        (*this).undefined_string_ = OptionalInternalizedStringRef::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::undefined_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ),
        );
    }

    pub unsafe fn Initundefined_to_string(this: *mut Self) {
        (*this).undefined_to_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::undefined_to_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initunderscore_string(this: *mut Self) {
        (*this).underscore_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::underscore_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InitunicodeSets_string(this: *mut Self) {
        (*this).unicodeSets_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::unicodeSets_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initunicode_string(this: *mut Self) {
        (*this).unicode_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::unicode_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inituninitialized_symbol(this: *mut Self) {
        (*this).uninitialized_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::uninitialized_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn InitunitDisplay_string(this: *mut Self) {
        (*this).unitDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::unitDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initunit_string(this: *mut Self) {
        (*this).unit_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::unit_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initunknown_string(this: *mut Self) {
        (*this).unknown_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::unknown_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initunscopables_symbol(this: *mut Self) {
        (*this).unscopables_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::unscopables_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
        ));
    }

    pub unsafe fn Initupper_string(this: *mut Self) {
        (*this).upper_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::upper_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initusage_string(this: *mut Self) {
        (*this).usage_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::usage_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InituseGrouping_string(this: *mut Self) {
        (*this).useGrouping_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::useGrouping_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initv_string(this: *mut Self) {
        (*this).v_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::v_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitvalueOf_string(this: *mut Self) {
        (*this).valueOf_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::valueOf_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initvalue_string(this: *mut Self) {
        (*this).value_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::value_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initvariants_string(this: *mut Self) {
        (*this).variants_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::variants_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initw_string(this: *mut Self) {
        (*this).w_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::w_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initwasm_cross_instance_call_symbol(this: *mut Self) {
        (*this).wasm_cross_instance_call_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::wasm_cross_instance_call_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initwasm_debug_proxy_cache_symbol(this: *mut Self) {
        (*this).wasm_debug_proxy_cache_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::wasm_debug_proxy_cache_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initwasm_debug_proxy_names_symbol(this: *mut Self) {
        (*this).wasm_debug_proxy_names_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::wasm_debug_proxy_names_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initwasm_exception_tag_symbol(this: *mut Self) {
        (*this).wasm_exception_tag_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::wasm_exception_tag_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initwasm_exception_values_symbol(this: *mut Self) {
        (*this).wasm_exception_values_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::wasm_exception_values_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn Initwasm_uncatchable_symbol(this: *mut Self) {
        (*this).wasm_uncatchable_symbol_ = OptionalSymbolRef::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase_Factory::wasm_uncatchable_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
            ),
        ));
    }

    pub unsafe fn InitweekInfo_string(this: *mut Self) {
        (*this).weekInfo_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::weekInfo_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitweekOfYear_string(this: *mut Self) {
        (*this).weekOfYear_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::weekOfYear_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initweek_string(this: *mut Self) {
        (*this).week_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::week_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initweekday_string(this: *mut Self) {
        (*this).weekday_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::weekday_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initweekend_string(this: *mut Self) {
        (*this).weekend_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::weekend_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InitweeksDisplay_string(this: *mut Self) {
        (*this).weeksDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::weeksDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Initweeks_string(this: *mut Self) {
        (*this).weeks_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::weeks_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initwith_string(this: *mut Self) {
        (*this).with_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::with_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initword_string(this: *mut Self) {
        (*this).word_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::word_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initwritable_string(this: *mut Self) {
        (*this).writable_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::writable_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initwritten_string(this: *mut Self) {
        (*this).written_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::written_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initx_string(this: *mut Self) {
        (*this).x_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::x_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Inity_string(this: *mut Self) {
        (*this).y_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::y_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InityearMonthFromFields_string(this: *mut Self) {
        (*this).yearMonthFromFields_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::yearMonthFromFields_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn InityearName_string(this: *mut Self) {
        (*this).yearName_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::yearName_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InityearOfWeek_string(this: *mut Self) {
        (*this).yearOfWeek_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::yearOfWeek_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Inityear_string(this: *mut Self) {
        (*this).year_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::year_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn InityearsDisplay_string(this: *mut Self) {
        (*this).yearsDisplay_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::yearsDisplay_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                ),
            ));
    }

    pub unsafe fn Inityears_string(this: *mut Self) {
        (*this).years_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::years_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initz_string(this: *mut Self) {
        (*this).z_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::z_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }

    pub unsafe fn Initzero_string(this: *mut Self) {
        (*this).zero_string_ =
            OptionalInternalizedStringRef::new_InternalizedStringRef(MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase_Factory::zero_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory),
            ));
    }
}

impl ProcessedFeedback {
    pub unsafe fn ctor(this: *mut Self, kind: ProcessedFeedback_Kind, slot_kind: FeedbackSlotKind) {
        (*this).kind_ = kind;
        (*this).slot_kind_ = slot_kind;
    }
}

impl ElementAccessFeedback {
    pub unsafe fn keyed_mode(this: *const Self) -> KeyedAccessMode { (*this).keyed_mode_ }

    pub unsafe fn transition_groups(this: *const Self) -> *const ZoneVector_ZoneVector_MapRef {
        &raw const (*this).transition_groups_
    }

    pub unsafe fn Refine_ZoneVector_MapRef_ref(
        this: *const Self,
        broker: *mut JSHeapBroker,
        inferred_maps: *const ZoneVector_MapRef,
    ) -> *const Self {
        if ZoneVector_MapRef::empty(inferred_maps) {
            return Zone::New_3bcb(
                JSHeapBroker::zone(broker),
                &mut JSHeapBroker::zone(broker),
                &mut Self::keyed_mode(this),
                &mut (*(this as *const ProcessedFeedback)).slot_kind(),
            );
        }
        let inferred = ZoneCompactSet_MapRef::new_const_MapRef_ptr_a2c6(
            ZoneVector_MapRef::begin_const(inferred_maps),
            ZoneVector_MapRef::end_const(inferred_maps),
            JSHeapBroker::zone(broker),
        );
        Self::Refine_ZoneCompactSet_MapRef_ref(this, broker, &raw const inferred, false)
    }

    pub unsafe fn Refine(
        this: *const Self,
        mut broker: *mut JSHeapBroker,
        mut name: NameRef,
    ) -> *const NamedAccessFeedback {
        rt::check!(
            ZoneVector_ZoneVector_MapRef::empty(&raw const (*this).transition_groups_),
            V8_Fatal,
            c"transition_groups_.empty()"
        );
        let mut maps = ZoneVector_MapRef::new(JSHeapBroker::zone(broker));
        Zone::New_d971(
            JSHeapBroker::zone(broker),
            &raw mut broker,
            &raw mut name,
            &raw mut maps,
            &mut (*(this as *const ProcessedFeedback)).slot_kind(),
        )
    }

    pub unsafe fn Refine_ZoneCompactSet_MapRef_ref(
        this: *const Self,
        broker: *mut JSHeapBroker,
        inferred_maps: *const ZoneCompactSet_MapRef,
        always_keep_group_target: bool,
    ) -> *const Self {
        let refined_feedback: *mut Self = Zone::New_3bcb(
            JSHeapBroker::zone(broker),
            &mut JSHeapBroker::zone(broker),
            &mut Self::keyed_mode(this),
            &mut (*(this as *const ProcessedFeedback)).slot_kind(),
        );
        if (*inferred_maps).size() == 0 {
            return refined_feedback;
        }
        let range_1: *const ZoneVector_ZoneVector_MapRef = Self::transition_groups(this);
        for group in rt::each(ZoneVector_ZoneVector_MapRef::begin(range_1), ZoneVector_ZoneVector_MapRef::end(range_1))
        {
            let mut new_group = ZoneVector_MapRef::new(JSHeapBroker::zone(broker));
            let mut i: usize = 1;
            while i < ZoneVector_MapRef::size(group) {
                let source = *ZoneVector_MapRef::op_index_const(group, i);
                if ZoneCompactSet_MapRef::contains(inferred_maps, source) {
                    ZoneVector_MapRef::internal_push_back_MapRef_ref_6dcae(&raw mut new_group, &raw const source);
                }
                i = i.wrapping_add(1);
            }
            let target = *ZoneVector_MapRef::front(group);
            let keep_target: bool = always_keep_group_target
                || ZoneCompactSet_MapRef::contains(inferred_maps, target)
                || ZoneVector_MapRef::size(&raw const new_group) > 1;
            if keep_target {
                ZoneVector_MapRef::internal_push_back_MapRef_ref_6dcae(&raw mut new_group, &raw const target);
                // The target must be at the front, the order of sources doesn't matter.
                swap_MapRef(
                    ZoneVector_MapRef::op_index(&raw mut new_group, 0),
                    ZoneVector_MapRef::op_index(
                        &raw mut new_group,
                        ZoneVector_MapRef::size(&raw const new_group).wrapping_sub(1),
                    ),
                );
            }
            if !ZoneVector_MapRef::empty(&raw const new_group) {
                ZoneVector_ZoneVector_MapRef::push_back(
                    &raw mut (*refined_feedback).transition_groups_,
                    &raw mut new_group,
                );
            }
        }
        refined_feedback
    }
}

impl InsufficientFeedback {
    pub unsafe fn ctor(this: *mut Self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kInsufficient, slot_kind);
    }
}

impl GlobalAccessFeedback {
    pub unsafe fn ctor_PropertyCellRef(this: *mut Self, cell: PropertyCellRef, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kGlobalAccess, slot_kind);
        (*this).cell_or_context_ = OptionalObjectRef::new_PropertyCellRef(cell);
        (*this).index_and_immutable_ = 0;
    }

    pub unsafe fn ctor(this: *mut Self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kGlobalAccess, slot_kind);
        (*this).cell_or_context_ = OptionalObjectRef::new();
        (*this).index_and_immutable_ = 0;
    }

    pub unsafe fn ctor_ContextRef(
        this: *mut Self,
        script_context: ContextRef,
        slot_index: i32,
        immutable: bool,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kGlobalAccess, slot_kind);
        (*this).cell_or_context_ = OptionalObjectRef::new_ContextRef(script_context);
        (*this).index_and_immutable_ =
            (BitField_u32_12_18::encode(slot_index as u32) | BitField_bool_30_1::encode(immutable)) as i32;
    }

    pub unsafe fn IsMegamorphic(this: *const Self) -> bool { !(*this).cell_or_context_.has_value() }

    pub unsafe fn IsPropertyCell(this: *const Self) -> bool {
        (*this).cell_or_context_.has_value()
            && ObjectRef::IsPropertyCell(OptionalObjectRef_ArrowOperatorHelper::op_arrow(
                &mut (*this).cell_or_context_.op_arrow(),
            ))
    }

    pub unsafe fn IsScriptContextSlot(this: *const Self) -> bool {
        (*this).cell_or_context_.has_value()
            && ObjectRef::IsContext(OptionalObjectRef_ArrowOperatorHelper::op_arrow(
                &mut (*this).cell_or_context_.op_arrow(),
            ))
    }

    pub unsafe fn property_cell(this: *const Self) -> PropertyCellRef {
        rt::check!(Self::IsPropertyCell(this), V8_Fatal, c"IsPropertyCell()");
        ObjectRef::AsPropertyCell(OptionalObjectRef_ArrowOperatorHelper::op_arrow(
            &mut (*this).cell_or_context_.op_arrow(),
        ))
    }

    pub unsafe fn script_context(this: *const Self) -> ContextRef {
        rt::check!(Self::IsScriptContextSlot(this), V8_Fatal, c"IsScriptContextSlot()");
        ObjectRef::AsContext(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut (*this).cell_or_context_.op_arrow()))
    }

    pub unsafe fn slot_index(this: *const Self) -> i32 {
        BitField_u32_12_18::decode((*this).index_and_immutable_ as u32) as i32
    }

    pub unsafe fn immutable(this: *const Self) -> bool {
        BitField_bool_30_1::decode((*this).index_and_immutable_ as u32)
    }

    pub unsafe fn GetConstantHint(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        if Self::IsPropertyCell(this) {
            let cell_cached = PropertyCellRef::Cache(&Self::property_cell(this), broker);
            rt::check!(cell_cached, V8_Fatal, c"cell_cached");
            OptionalObjectRef::new_ObjectRef(PropertyCellRef::value(&Self::property_cell(this), broker))
        } else if Self::IsScriptContextSlot(this) && Self::immutable(this) {
            ContextRef::get(&Self::script_context(this), broker, Self::slot_index(this))
        } else {
            OptionalObjectRef::new_nullopt_t(nullopt)
        }
    }
}

impl KeyedAccessMode {
    pub unsafe fn FromNexus(nexus: *const FeedbackNexus) -> Self {
        let kind = FeedbackNexus::kind(nexus);
        let kStringKeysUnsupported: bool = false;
        if IsKeyedLoadICKind(kind) {
            let string_keys: bool = FeedbackNexus::GetKeyType(nexus) == ic_check_type::kProperty;
            return {
                let mut v_1 = rt::room!(Self);
                Self::ctor(&raw mut v_1, access_mode::kLoad, FeedbackNexus::GetKeyedAccessLoadMode(nexus), string_keys);
                v_1
            };
        }
        if IsKeyedHasICKind(kind) {
            return {
                let mut v_2 = rt::room!(Self);
                Self::ctor(
                    &raw mut v_2,
                    access_mode::kHas,
                    FeedbackNexus::GetKeyedAccessLoadMode(nexus),
                    kStringKeysUnsupported,
                );
                v_2
            };
        }
        if IsDefineKeyedOwnICKind(kind) {
            return {
                let mut v_3 = rt::room!(Self);
                Self::ctor_KeyedAccessStoreMode(
                    &raw mut v_3,
                    access_mode::kDefine,
                    FeedbackNexus::GetKeyedAccessStoreMode(nexus),
                    kStringKeysUnsupported,
                );
                v_3
            };
        }
        if IsKeyedStoreICKind(kind) {
            let string_keys: bool = FeedbackNexus::GetKeyType(nexus) == ic_check_type::kProperty;
            return {
                let mut v_4 = rt::room!(Self);
                Self::ctor_KeyedAccessStoreMode(
                    &raw mut v_4,
                    access_mode::kStore,
                    FeedbackNexus::GetKeyedAccessStoreMode(nexus),
                    string_keys,
                );
                v_4
            };
        }
        if IsStoreInArrayLiteralICKind(kind) || IsDefineKeyedOwnPropertyInLiteralKind(kind) {
            return {
                let mut v_5 = rt::room!(Self);
                Self::ctor_KeyedAccessStoreMode(
                    &raw mut v_5,
                    access_mode::kStoreInLiteral,
                    FeedbackNexus::GetKeyedAccessStoreMode(nexus),
                    kStringKeysUnsupported,
                );
                v_5
            };
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn access_mode(this: *const Self) -> AccessMode { (*this).access_mode_ }

    pub unsafe fn IsLoad(this: *const Self) -> bool {
        (*this).access_mode_ == access_mode::kLoad || (*this).access_mode_ == access_mode::kHas
    }

    pub unsafe fn IsStore(this: *const Self) -> bool {
        (*this).access_mode_ == access_mode::kStore
            || (*this).access_mode_ == access_mode::kDefine
            || (*this).access_mode_ == access_mode::kStoreInLiteral
    }

    pub unsafe fn load_mode(this: *const Self) -> KeyedAccessLoadMode {
        rt::check!(Self::IsLoad(this), V8_Fatal, c"IsLoad()");
        (*this).load_mode_
    }

    pub unsafe fn store_mode(this: *const Self) -> KeyedAccessStoreMode {
        rt::check!(Self::IsStore(this), V8_Fatal, c"IsStore()");
        *(*this).store_mode_()
    }

    pub unsafe fn ctor(this: *mut Self, access_mode: AccessMode, load_mode: KeyedAccessLoadMode, string_keys: bool) {
        (*this).access_mode_ = access_mode;
        (*this).load_mode_ = load_mode;
        (*this).string_keys_ = string_keys;
        rt::check!(!Self::IsStore(this), V8_Fatal, c"!IsStore()");
        rt::check!(Self::IsLoad(this), V8_Fatal, c"IsLoad()");
    }

    pub unsafe fn ctor_KeyedAccessStoreMode(
        this: *mut Self,
        access_mode: AccessMode,
        store_mode: KeyedAccessStoreMode,
        string_keys: bool,
    ) {
        (*this).access_mode_ = access_mode;
        *(*this).store_mode_() = store_mode;
        (*this).string_keys_ = string_keys;
        rt::check!(!Self::IsLoad(this), V8_Fatal, c"!IsLoad()");
        rt::check!(Self::IsStore(this), V8_Fatal, c"IsStore()");
    }
}

impl ElementAccessFeedback {
    pub unsafe fn ctor_Zone_ptr(
        this: *mut Self,
        zone: *mut Zone,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kElementAccess, slot_kind);
        (*this).keyed_mode_ = *keyed_mode;
        (*this).transition_groups_ = ZoneVector_ZoneVector_MapRef::new(zone);
    }

    pub unsafe fn HasOnlyStringMaps(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let range_1: *const ZoneVector_ZoneVector_MapRef = Self::transition_groups(this);
        for group in rt::each(ZoneVector_ZoneVector_MapRef::begin(range_1), ZoneVector_ZoneVector_MapRef::end(range_1))
        {
            for map in rt::values(ZoneVector_MapRef::begin_const(group), ZoneVector_MapRef::end_const(group)) {
                if !MapRef::IsStringMap(&raw const map) {
                    return false;
                }
            }
        }
        true
    }
}

impl HomomorphicPropertyAccessFeedback {
    pub unsafe fn ctor(
        this: *mut Self,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler: Tagged_Smi,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::ctor(
            this as *mut ProcessedFeedback,
            ProcessedFeedback::kHomomorphicPropertyAccess,
            slot_kind,
        );
        (*this).name_ = name;
        (*this).homomorphic_array_ = homomorphic_array;
        (*this).handler_ = handler;
    }
}

impl MegaDOMPropertyAccessFeedback {
    pub unsafe fn ctor(this: *mut Self, info_ref: FunctionTemplateInfoRef, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kMegaDOMPropertyAccess, slot_kind);
        (*this).info_ = info_ref;
    }
}

impl NamedAccessFeedback {
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        maps: *const ZoneVector_MapRef,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        Self::ctor_ZoneVector_OptionalObjectRef_ref(
            this,
            broker,
            name,
            maps,
            &ZoneVector_OptionalObjectRef::new(JSHeapBroker::zone(broker)),
            slot_kind,
            has_deprecated_map_without_migration_target,
        );
    }

    pub unsafe fn ctor_ZoneVector_OptionalObjectRef_ref(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        mut name: NameRef,
        maps: *const ZoneVector_MapRef,
        handlers: *const ZoneVector_OptionalObjectRef,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kNamedAccess, slot_kind);
        (*this).name_ = NameRef::UnpackIfThin(&raw mut name, broker);
        ZoneVector_MapRef::internal_ctor_ZoneVector_MapRef_ref_28f17(&raw mut (*this).maps_, maps);
        ZoneVector_OptionalObjectRef::ctor(&raw mut (*this).handlers_, handlers);
        (*this).has_deprecated_map_without_migration_target_ = has_deprecated_map_without_migration_target;
    }
}

impl JSHeapBroker {
    pub unsafe fn SetFeedback(this: *mut Self, source: *const FeedbackSource, feedback: *const ProcessedFeedback) {
        rt::check!((*source).IsValid(), V8_Fatal, c"source.IsValid()");
        let insertion = unordered_map_FeedbackSource_0edb::insert(
            &raw mut (*this).feedback_.base,
            &mut pair_cfb2::new_230f(*source, feedback),
        );
        rt::check!(insertion.second, V8_Fatal, c"insertion.second");
    }

    pub unsafe fn HasFeedback(this: *const Self, source: *const FeedbackSource) -> bool {
        !op_eq___hash_map_const_iterator_59bc_ref(
            unordered_map_FeedbackSource_0edb::find(&raw const (*this).feedback_.base, source),
            unordered_map_FeedbackSource_0edb::end(&raw const (*this).feedback_.base),
        )
    }

    pub unsafe fn GetFeedback(this: *const Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        let it = unordered_map_FeedbackSource_0edb::find(&raw const (*this).feedback_.base, source);
        let _cmp = CmpNEImpl_0d19(it, unordered_map_FeedbackSource_0edb::end(&raw const (*this).feedback_.base));
        rt::check!(_cmp, V8_Fatal, c"it != feedback_.end()");
        (*it.op_arrow()).second
    }

    pub unsafe fn GetFeedbackSlotKind(this: *const Self, source: *const FeedbackSource) -> FeedbackSlotKind {
        if Self::HasFeedback(this, source) {
            return (*Self::GetFeedback(this, source)).slot_kind();
        }
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        FeedbackNexus::kind(&raw const nexus)
    }

    pub unsafe fn FeedbackIsInsufficient(this: *const Self, source: *const FeedbackSource) -> bool {
        if Self::HasFeedback(this, source) {
            return (*Self::GetFeedback(this, source)).IsInsufficient();
        }
        {
            let mut t_1 = rt::room!(FeedbackNexus);
            let mut t_2 = rt::room!(NexusConfig);
            FeedbackNexus::ctor_Handle_FeedbackVector(&raw mut t_1, (*source).vector, (*source).slot, {
                t_2 = Self::feedback_nexus_config(this);
                &raw const t_2
            });
            FeedbackNexus::IsUninitialized(&raw mut t_1)
        }
    }

    pub unsafe fn NewInsufficientFeedback(this: *const Self, mut kind: FeedbackSlotKind) -> *const ProcessedFeedback {
        Zone::New_e8d7(Self::zone(this), &raw mut kind) as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForPropertyAccess(
        this: *mut Self,
        source: *const FeedbackSource,
        mode: AccessMode,
        static_name: OptionalNameRef,
        allow_homomorphic: bool,
    ) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        let mut kind = FeedbackNexus::kind(&raw const nexus);
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, kind);
        }
        let mut maps = ZoneVector_MapRef::new(Self::zone(this));
        let mut handlers = ZoneVector_OptionalObjectRef::new(Self::zone(this));
        let mut has_deprecated_map_without_migration_target: bool = false;
        FeedbackNexus::IterateMapsWithUnclearedHandler_Lambda(
            &raw const nexus,
            JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda {
                this_: this,
                maps: &raw mut maps,
                handlers: &raw mut handlers,
                has_deprecated_map_without_migration_target: &raw mut has_deprecated_map_without_migration_target,
            },
        );
        let name: OptionalNameRef =
            if static_name.has_value() { static_name } else { Self::GetNameFeedback(this, &raw const nexus) };
        if FeedbackNexus::ic_state(&raw const nexus) == inline_cache_state::MEGADOM {
            let maybe_handler = FeedbackNexus::ExtractMegaDOMHandler(&raw mut nexus);
            if maybe_handler.is_null() {
                return Self::NewInsufficientFeedback(this, kind);
            }
            let mut handler = DirectHandle_MegaDomHandler::new_MegaDomHandler(Cast_MegaDomHandler_Object_Handle(
                maybe_handler.object(),
                SourceLocation::CurrentIfDebug(),
            ));
            if MegaDomHandler::accessor(handler.op_arrow().op_arrow().op_arrow(), kAcquireLoad).base.IsCleared() {
                return Self::NewInsufficientFeedback(this, kind);
            }
            let mut info = MakeRefAssumeMemoryFence_FunctionTemplateInfo(
                this,
                Cast_26ba(
                    MegaDomHandler::accessor(handler.op_arrow().op_arrow().op_arrow(), kAcquireLoad)
                        .base
                        .GetHeapObject(),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return Zone::New_aa15(Self::zone(this), &raw mut info, &raw mut kind) as *const ProcessedFeedback;
        }
        if allow_homomorphic && FeedbackNexus::ic_state(&raw const nexus) == inline_cache_state::HOMOMORPHIC {
            let mut handler = Tagged_Smi::new();
            if !TryCast_Smi_MaybeObject_Tagged(FeedbackNexus::GetFeedbackExtra(&raw const nexus), &raw mut handler) {
                return Self::NewInsufficientFeedback(this, kind);
            }
            let mut feedback_object = Tagged_HeapObject::new();
            if !FeedbackNexus::GetFeedback(&raw const nexus).base.GetHeapObjectIfStrong(&raw mut feedback_object) {
                return Self::NewInsufficientFeedback(this, kind);
            }
            let mut homomorphic_array = MakeRefAssumeMemoryFence_WeakHomomorphicFixedArray(
                this,
                Cast_6132(feedback_object, SourceLocation::CurrentIfDebug()),
            );
            return Zone::New_0257(
                Self::zone(this),
                &mut static_name.op_deref(),
                &raw mut homomorphic_array,
                &raw mut handler,
                &raw mut kind,
            ) as *const ProcessedFeedback;
        }
        // If no maps were found for a non-megamorphic access, then our maps died
        // and we should soft-deopt.
        if ZoneVector_MapRef::empty(&raw const maps)
            && FeedbackNexus::ic_state(&raw const nexus) != inline_cache_state::MEGAMORPHIC
            && FeedbackNexus::ic_state(&raw const nexus) != inline_cache_state::HOMOMORPHIC
        {
            return Self::NewInsufficientFeedback(this, kind);
        }
        if name.has_value() {
            if mode == access_mode::kLoad
                && ZoneVector_MapRef::size(&raw const maps) == 1
                && MapRef::instance_type(ZoneVector_MapRef::op_index(&raw mut maps, 0)) == JS_PROXY_TYPE
                && (*ZoneVector_OptionalObjectRef::op_index(&raw mut handlers, 0)).has_value()
                && ObjectRef::IsDataHandler(&(*ZoneVector_OptionalObjectRef::op_index(&raw mut handlers, 0)).value())
            {
                let data_handler =
                    ObjectRef::AsDataHandler(&(*ZoneVector_OptionalObjectRef::op_index(&raw mut handlers, 0)).value());
                if DataHandlerRef::IsFastProxyHandler(&raw const data_handler) {
                    let target_map_obj =
                        DataHandlerRef::data(&raw const data_handler, this, LoadHandler::kProxyTargetMapDataIndex);
                    let handler_map_obj =
                        DataHandlerRef::data(&raw const data_handler, this, LoadHandler::kProxyHandlerMapDataIndex);
                    let trap_method =
                        DataHandlerRef::data(&raw const data_handler, this, LoadHandler::kProxyTrapMethodDataIndex);
                    let smi_handler =
                        DataHandlerRef::data(&raw const data_handler, this, LoadHandler::kProxyGetSmiHandlerDataIndex);
                    if target_map_obj.has_value()
                        && ObjectRef::IsMap(&target_map_obj.value())
                        && handler_map_obj.has_value()
                        && ObjectRef::IsMap(&handler_map_obj.value())
                        && trap_method.has_value()
                        && ObjectRef::IsJSFunction(&trap_method.value())
                        && smi_handler.has_value()
                        && ObjectRef::IsSmi(&smi_handler.value())
                    {
                        let mut target_map = ObjectRef::AsMap(&target_map_obj.value());
                        let mut handler_map = ObjectRef::AsMap(&handler_map_obj.value());
                        if !MapRef::is_deprecated(&raw const target_map)
                            && !MapRef::is_deprecated(&raw const handler_map)
                        {
                            let count_obj = DataHandlerRef::data(
                                &raw const data_handler,
                                this,
                                LoadHandler::kProxyCounterDataIndex,
                            );
                            let count = ObjectRef::AsSmi(&count_obj.value());
                            let invocation_count = FeedbackVector::invocation_count_RelaxedLoadTag(
                                FeedbackNexus::vector(&raw const nexus).op_arrow(),
                                kRelaxedLoad,
                            );
                            let mut frequency: f32 = count as f32 / invocation_count.max(1) as f32;
                            return Zone::New_ProxyFeedback_a216(
                                Self::zone(this),
                                &mut NameRef::UnpackIfThin(
                                    OptionalNameRef_ArrowOperatorHelper::op_arrow(&mut name.op_arrow()),
                                    this,
                                ),
                                ZoneVector_MapRef::op_index(&raw mut maps, 0),
                                &raw mut target_map,
                                &raw mut handler_map,
                                &mut trap_method.op_deref(),
                                &mut ObjectRef::AsSmi(&smi_handler.value()),
                                &raw mut frequency,
                                &raw mut kind,
                            ) as *const ProcessedFeedback;
                        }
                    }
                }
            }
            Zone::New_e991(
                Self::zone(this),
                &mut { this },
                &mut name.op_deref(),
                &raw mut maps,
                &raw mut handlers,
                &raw mut kind,
                &raw mut has_deprecated_map_without_migration_target,
            ) as *const ProcessedFeedback
        } else if FeedbackNexus::GetKeyType(&raw const nexus) == ic_check_type::kElement
            && !ZoneVector_MapRef::empty(&raw const maps)
        {
            Self::ProcessFeedbackMapsForElementAccess(
                this,
                &raw mut maps,
                &KeyedAccessMode::FromNexus(&raw const nexus),
                kind,
            ) as *const ProcessedFeedback
        } else if FeedbackNexus::IsOneMapManyNames(&raw const nexus) && ZoneVector_MapRef::size(&raw const maps) == 1 {
            Self::ProcessFeedbackMapsForKeyedPropertyAccess(
                this,
                &raw mut maps,
                &KeyedAccessMode::FromNexus(&raw const nexus),
                kind,
            ) as *const ProcessedFeedback
        } else {
            // TODO(neis): Using ElementAccessFeedback here is kind of an abuse.
            Zone::New_ce82(
                Self::zone(this),
                &mut Self::zone(this),
                &mut KeyedAccessMode::FromNexus(&raw const nexus),
                &raw mut kind,
            ) as *const ProcessedFeedback
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda {
    pub this_: *mut JSHeapBroker,
    pub maps: *mut ZoneVector_MapRef,
    pub handlers: *mut ZoneVector_OptionalObjectRef,
    pub has_deprecated_map_without_migration_target: *mut bool,
}

impl JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map_handle: DirectHandle_Map, handler_obj: MaybeObjectDirectHandle) {
        let maybe_map_ref =
            TryMakeRef_Map_Tagged_Map((*this).this_, map_handle.op_deref(), GetOrCreateDataFlags::new());
        if !maybe_map_ref.has_value() {
            return;
        }
        let mut map: MapRef = maybe_map_ref.value();
        // May change concurrently at any time - must be guarded by a
        // dependency if non-deprecation is important.
        if MapRef::is_deprecated(&raw const map) {
            rt::check!(!FlagValues::fast_map_update.to_bool(), V8_Fatal, c"!v8_flags.fast_map_update");
            let mut maybe_map = MapUpdater::TryUpdateNoLock(
                JSHeapBroker::isolate((*this).this_),
                MapRef::object(&raw const map).op_deref(),
                concurrency_mode::kConcurrent,
            );
            if maybe_map.base.base.base.base.base.has_value() {
                let maybe_updated_ref = TryMakeRef_Map_Tagged_Map(
                    (*this).this_,
                    *optional_Tagged_Map::value(&raw mut maybe_map),
                    GetOrCreateDataFlags::new(),
                );
                if !maybe_updated_ref.has_value() {
                    return;
                }
                map = maybe_updated_ref.value();
            } else {
                return;
            }
            if !MapRef::is_migration_target(&raw const map) {
                // Maps are marked as migration targets only when an object
                // migrates, so it's possible to have a deprecated map whose updated
                // counterpart is not a migration target.
                *(*this).has_deprecated_map_without_migration_target = true;
            }
        }
        if MapRef::is_abandoned_prototype_map(&raw const map) {
            return;
        }
        ZoneVector_MapRef::internal_push_back_MapRef_ref_6dcae((*this).maps, &raw const map);
        let mut handler = OptionalObjectRef::new();
        if !handler_obj.is_null() {
            handler = TryMakeRef_Object_Tagged_Object(
                (*this).this_,
                handler_obj.object().op_deref(),
                GetOrCreateDataFlags::new(),
            );
        }
        ZoneVector_OptionalObjectRef::push_back((*this).handlers, &raw const handler);
    }
}

impl JSHeapBroker {
    pub unsafe fn ReadFeedbackForGlobalAccess(
        this: *mut Self,
        broker: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        if FeedbackNexus::ic_state(&raw const nexus) != inline_cache_state::MONOMORPHIC
            || FeedbackNexus::GetFeedback(&raw const nexus).base.IsCleared()
        {
            return Zone::New_b508(Self::zone(this), &mut FeedbackNexus::kind(&raw const nexus))
                as *const ProcessedFeedback;
        }
        let feedback_value = Self::CanonicalPersistentHandle_Object_Tagged_Object(
            this,
            FeedbackNexus::GetFeedback(&raw const nexus).base.GetHeapObjectOrSmi(),
        );
        if IsSmi_Tagged_Object(feedback_value.op_deref()) {
            // The wanted name belongs to a script-scope variable and the feedback
            // tells us where to find its value.
            let number: i32 = rt::f64_to_i32(Object::NumberValue_Tagged_Object(feedback_value.op_deref()));
            let script_context_index = BitField_u32_0_12::decode(number as u32);
            let context_slot_index = BitField_u32_12_18::decode(number as u32) as i32;
            let mut context = MakeRefAssumeMemoryFence_Context(
                this,
                ScriptContextTable::get_AcquireLoadTag(
                    ScriptContextTableRef::object(&NativeContextRef::script_context_table(
                        &Self::target_native_context(this),
                        broker,
                    ))
                    .op_arrow()
                    .op_arrow(),
                    script_context_index,
                    kAcquireLoad,
                ),
            );
            let contents = ContextRef::get(&raw const context, broker, context_slot_index);
            if contents.has_value() {
                rt::check!(
                    !ObjectRef::IsTdzHole(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut contents.op_arrow())),
                    V8_Fatal,
                    c"!contents->IsTdzHole()"
                );
            }
            // Lexical script-context const slots can be mutated via the debugger.
            let mut immutable: bool = BitField_bool_30_1::decode(number as u32)
                && !Isolate::is_context_slot_not_assigned_unreliable(Self::isolate(this));
            return Zone::New_d5e7(
                Self::zone(this),
                &raw mut context,
                &raw const context_slot_index,
                &raw mut immutable,
                &mut FeedbackNexus::kind(&raw const nexus),
            ) as *const ProcessedFeedback;
        }
        rt::check!(IsPropertyCell(feedback_value.op_deref()), V8_Fatal, c"IsPropertyCell(*feedback_value)");
        // The wanted name belongs (or did belong) to a property on the global
        // object and the feedback is the cell holding its value.
        Zone::New_6e88(
            Self::zone(this),
            &mut MakeRefAssumeMemoryFence_PropertyCell(
                this,
                Cast_PropertyCell_Object_Handle(feedback_value, SourceLocation::CurrentIfDebug()),
            ),
            &mut FeedbackNexus::kind(&raw const nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForBinaryOperation(
        this: *const Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut hint = FeedbackNexus::GetBinaryOperationFeedback(&raw const nexus);
        Zone::New_c0dd(Self::zone(this), &raw mut hint, &mut FeedbackNexus::kind(&raw const nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForTypeOf(this: *const Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        &raw const (*Zone::New_TypeOfOpFeedback_973c(
            Self::zone(this),
            &mut FeedbackNexus::GetTypeOfFeedback(&raw const nexus),
            &mut FeedbackNexus::kind(&raw const nexus),
        ))
        .base
        .base
    }

    pub unsafe fn ReadFeedbackForCompareOperation(
        this: *const Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut hint = FeedbackNexus::GetCompareOperationFeedback(&raw const nexus);
        Zone::New_194e(Self::zone(this), &raw mut hint, &mut FeedbackNexus::kind(&raw const nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForForIn(this: *const Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut hint = FeedbackNexus::GetForInFeedback(&raw const nexus);
        Zone::New_ForInFeedback_d294(Self::zone(this), &raw mut hint, &mut FeedbackNexus::kind(&raw const nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForInstanceOf(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut optional_constructor = OptionalJSObjectRef::new();
        let maybe_constructor = FeedbackNexus::GetConstructorFeedback(&raw const nexus);
        let mut constructor = DirectHandle_JSObject::new();
        if maybe_constructor.ToHandle_JSObject(&raw mut constructor) {
            // Written by generated code so this needs TryMakeRef.
            optional_constructor =
                TryMakeRef_JSObject_Tagged_JSObject(this, constructor.op_deref(), GetOrCreateDataFlags::new());
        }
        &raw const (*Zone::New_c41b(
            Self::zone(this),
            &raw mut optional_constructor,
            &mut FeedbackNexus::kind(&raw const nexus),
        ))
        .base
        .base
    }

    pub unsafe fn ReadFeedbackForJumpLoop(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut mode = FeedbackNexus::GetSpeculationMode(&raw mut nexus);
        &raw const (*Zone::New_JumpLoopFeedback_e946(
            Self::zone(this),
            &raw mut mode,
            &mut FeedbackNexus::kind(&raw const nexus),
        ))
        .base
        .base
    }

    pub unsafe fn ReadFeedbackForArrayOrObjectLiteral(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut object = Tagged_HeapObject::new();
        if !FeedbackNexus::GetFeedback(&raw const nexus).base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut object)
        {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        // Written by generated code so this needs TryMakeRef.
        let site = TryMakeRef_AllocationSite(
            this,
            Cast_AllocationSite_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()),
            GetOrCreateDataFlags::new(),
        );
        if !site.has_value() {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        &raw const (*Zone::New_LiteralFeedback_e664(
            Self::zone(this),
            &mut site.op_deref(),
            &mut FeedbackNexus::kind(&raw const nexus),
        ))
        .base
        .base
    }

    pub unsafe fn ReadFeedbackForRegExpLiteral(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut object = Tagged_HeapObject::new();
        if !FeedbackNexus::GetFeedback(&raw const nexus).base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut object)
        {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut boilerplate = MakeRefAssumeMemoryFence_RegExpBoilerplateDescription(
            this,
            Cast_22b1(object, SourceLocation::CurrentIfDebug()),
        );
        &raw const (*Zone::New_3832(Self::zone(this), &raw mut boilerplate, &mut FeedbackNexus::kind(&raw const nexus)))
            .base
            .base
    }

    pub unsafe fn ReadFeedbackForTemplateObject(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut object = Tagged_HeapObject::new();
        if !FeedbackNexus::GetFeedback(&raw const nexus).base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut object)
        {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        // Written by generated code so this needs TryMakeRef.
        let array = TryMakeRef_JSArray(
            this,
            Cast_JSArray_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()),
            GetOrCreateDataFlags::new(),
        );
        if !array.has_value() {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        &raw const (*Zone::New_9050(
            Self::zone(this),
            &mut array.op_deref(),
            &mut FeedbackNexus::kind(&raw const nexus),
        ))
        .base
        .base
    }

    pub unsafe fn ReadFeedbackForCall(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            &raw mut nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(&raw const nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(&raw const nexus));
        }
        let mut target_ref = OptionalHeapObjectRef::new();
        let maybe_target = FeedbackNexus::GetFeedback(&raw const nexus);
        let mut target_object = Tagged_HeapObject::new();
        if maybe_target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut target_object)
            && (!IsJSFunction_Tagged_HeapObject(target_object)
                || SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(
                        Cast_JSFunction_HeapObject_Tagged(target_object, SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .op_arrow(),
                    kRelaxedLoad,
                ) != 0)
        {
            target_ref = TryMakeRef_HeapObject_Tagged_HeapObject(this, target_object, GetOrCreateDataFlags::new());
        }
        let mut frequency = FeedbackNexus::ComputeCallFrequency(&raw mut nexus);
        let mut mode = FeedbackNexus::GetSpeculationMode(&raw mut nexus);
        let mut content: CallFeedbackContent = call_feedback_content::kTarget;
        if target_ref.has_value()
            && MapRef::is_callable(&HeapObjectRef::map(
                OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(&mut target_ref.op_arrow()),
                this,
            ))
        {
            content = FeedbackNexus::GetCallFeedbackContent(&raw mut nexus);
        }
        Zone::New_CallFeedback_068f(
            Self::zone(this),
            &raw mut target_ref,
            &raw mut frequency,
            &raw mut mode,
            &raw mut content,
            &mut FeedbackNexus::kind(&raw const nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn GetFeedbackForBinaryOperation(this: *mut Self, source: *const FeedbackSource) -> BinaryOperationHint {
        let feedback: *const ProcessedFeedback = Self::ProcessFeedbackForBinaryOperation(this, source);
        if (*feedback).IsInsufficient() {
            binary_operation_hint::kNone
        } else {
            (*ProcessedFeedback::AsBinaryOperation(feedback)).base.value()
        }
    }

    pub unsafe fn GetFeedbackForTypeOf(this: *mut Self, source: *const FeedbackSource) -> TypeOfFeedback_Result_ {
        let feedback: *const ProcessedFeedback = Self::ProcessFeedbackForTypeOf(this, source);
        if (*feedback).IsInsufficient() {
            TypeOfFeedback::kNone
        } else {
            (*ProcessedFeedback::AsTypeOf(feedback)).base.value()
        }
    }

    pub unsafe fn GetFeedbackForCompareOperation(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> CompareOperationHint {
        let feedback: *const ProcessedFeedback = Self::ProcessFeedbackForCompareOperation(this, source);
        if (*feedback).IsInsufficient() {
            compare_operation_hint::kNone
        } else {
            (*ProcessedFeedback::AsCompareOperation(feedback)).base.value()
        }
    }

    pub unsafe fn GetFeedbackForForIn(this: *mut Self, source: *const FeedbackSource) -> ForInHint {
        let feedback: *const ProcessedFeedback = Self::ProcessFeedbackForForIn(this, source);
        if (*feedback).IsInsufficient() {
            for_in_hint::kNone
        } else {
            (*ProcessedFeedback::AsForIn(feedback)).base.value()
        }
    }

    pub unsafe fn GetFeedbackForJumpLoop(this: *mut Self, source: *const FeedbackSource) -> SpeculationMode {
        let feedback: *const ProcessedFeedback = Self::ProcessFeedbackForJumpLoop(this, source);
        if (*feedback).IsInsufficient() {
            speculation_mode::kAllowSpeculation
        } else {
            (*ProcessedFeedback::AsJumpLoop(feedback)).base.value()
        }
    }

    pub unsafe fn GetFeedbackForArrayOrObjectLiteral(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForArrayOrObjectLiteral(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForRegExpLiteral(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForRegExpLiteral(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForTemplateObject(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForTemplateObject(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackForTypeOf(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForTypeOf(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackForBinaryOperation(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForBinaryOperation(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackForCompareOperation(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForCompareOperation(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackForForIn(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForForIn(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForPropertyAccess(
        this: *mut Self,
        source: *const FeedbackSource,
        mode: AccessMode,
        static_name: OptionalNameRef,
        allow_homomorphic: bool,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback =
            Self::ReadFeedbackForPropertyAccess(this, source, mode, static_name, allow_homomorphic);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForInstanceOf(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForInstanceOf(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackForJumpLoop(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForJumpLoop(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForCall(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            let feedback: *const ProcessedFeedback = Self::GetFeedback(this, source);
            if (*feedback).kind() as i32 == ProcessedFeedback::kProxy as i32 {
                let proxy: *const ProxyFeedback = ProcessedFeedback::AsProxy(feedback);
                return Zone::New_CallFeedback_8e33(
                    Self::zone(this),
                    &mut ObjectRef::AsHeapObject(&ProxyFeedback::trap_method(proxy)),
                    &mut ProxyFeedback::frequency(proxy),
                    &mut speculation_mode::kDisallowSpeculation,
                    &mut call_feedback_content::kTarget,
                    &mut feedback_slot_kind::kCall,
                ) as *const ProcessedFeedback;
            }
            return feedback;
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForCall(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForGlobalAccess(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback: *const ProcessedFeedback = Self::ReadFeedbackForGlobalAccess(this, this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackMapsForKeyedPropertyAccess(
        this: *mut Self,
        maps: *mut ZoneVector_MapRef,
        keyed_mode: *const KeyedAccessMode,
        mut slot_kind: FeedbackSlotKind,
    ) -> *const ElementAccessFeedback {
        let result = Zone::New_7f46(Self::zone(this), &mut Self::zone(this), keyed_mode, &raw mut slot_kind);
        ElementAccessFeedback::AddGroup(
            result,
            &mut ZoneVector_MapRef::new_usize(1, *ZoneVector_MapRef::op_index(maps, 0), Self::zone(this)),
        );
        result
    }

    pub unsafe fn ProcessFeedbackMapsForElementAccess(
        this: *mut Self,
        maps: *mut ZoneVector_MapRef,
        keyed_mode: *const KeyedAccessMode,
        mut slot_kind: FeedbackSlotKind,
    ) -> *const ElementAccessFeedback {
        // Collect possible transition targets.
        rt::large!(possible_transition_targets, MapHandles);
        MapHandles::ctor_Isolate(possible_transition_targets, Self::isolate(this));
        let _possible_transition_targets = rt::guard(possible_transition_targets);
        MapHandles::reserve(possible_transition_targets, ZoneVector_MapRef::size(maps));
        for map in rt::each(ZoneVector_MapRef::begin(maps), ZoneVector_MapRef::end(maps)) {
            if MapRef::CanInlineElementAccess(map)
                && IsFastElementsKind(MapRef::elements_kind(map))
                && GetInitialFastElementsKind() != MapRef::elements_kind(map)
            {
                MapHandles::push_back(possible_transition_targets, DirectHandle_Map::new_Map(MapRef::object(map)));
            }
        }
        let mut transition_groups = rt::room!(ZoneMap_MapRef_ZoneVector_MapRef);
        ZoneMap_MapRef_ZoneVector_MapRef::ctor(&raw mut transition_groups, Self::zone(this));
        let _transition_groups = rt::guard(&raw mut transition_groups);
        // Separate the actual receiver maps and the possible transition sources.
        for map in rt::values(ZoneVector_MapRef::begin(maps), ZoneVector_MapRef::end(maps)) {
            let mut transition_target = Tagged_Map::new();
            // Don't generate elements kind transitions from stable maps.
            if !MapRef::is_stable(&raw const map) {
                // The lock is needed for UnusedPropertyFields (called deep inside
                // FindElementsKindTransitionedMap).
                let mut mumd_scope = rt::room!(JSHeapBroker_MapUpdaterGuardIfNeeded);
                JSHeapBroker_MapUpdaterGuardIfNeeded::ctor(&raw mut mumd_scope, this);
                let _mumd_scope = rt::guard(&raw mut mumd_scope);
                transition_target = Map::FindElementsKindTransitionedMap(
                    MapRef::object(&raw const map).op_arrow().op_arrow(),
                    Self::isolate(this),
                    span_DirectHandle_Map::new_MapHandles_ref(possible_transition_targets),
                    concurrency_mode::kConcurrent,
                );
            }
            if transition_target.base.is_null() {
                let mut group = ZoneVector_MapRef::new_usize(1, map, Self::zone(this));
                {
                    let mut t_1 = rt::room!(pair_const_MapRef_ZoneVector_MapRef);
                    pair_const_MapRef_ZoneVector_MapRef::ctor_MapRef_ref_5f96(&raw mut t_1, map, &raw mut group);
                    map_MapRef_3bac::insert(&raw mut transition_groups.base, &raw mut t_1)
                };
            } else {
                let target = MakeRefAssumeMemoryFence_Map_Tagged_Map(this, transition_target);
                let mut new_group = ZoneVector_MapRef::new_usize(1, target, Self::zone(this));
                let actual_group: *mut ZoneVector_MapRef = {
                    let mut t_2 = rt::room!(pair_const_MapRef_ZoneVector_MapRef);
                    pair_const_MapRef_ZoneVector_MapRef::ctor_MapRef_ref_5f96(&raw mut t_2, target, &raw mut new_group);
                    &raw mut (*__map_iterator_57c2::op_arrow(
                        &map_MapRef_3bac::insert(&raw mut transition_groups.base, &raw mut t_2).first,
                    ))
                    .second
                };
                ZoneVector_MapRef::internal_push_back_MapRef_ref_6dcae(actual_group, &raw const map);
            }
        }
        let result = Zone::New_7f46(Self::zone(this), &mut Self::zone(this), keyed_mode, &raw mut slot_kind);
        let mut begin_3 = map_MapRef_3bac::begin(&raw mut transition_groups.base);
        let end_3 = map_MapRef_3bac::end(&raw mut transition_groups.base);
        while op_ne___map_iterator_57c2_ref(begin_3, end_3) {
            let entry: *mut pair_const_MapRef_ZoneVector_MapRef = __map_iterator_57c2::op_deref(&raw const begin_3);
            ElementAccessFeedback::AddGroup(result, &raw mut (*entry).second);
            __map_iterator_57c2::op_inc(&raw mut begin_3);
        }
        rt::check!(
            !ZoneVector_ZoneVector_MapRef::empty(ElementAccessFeedback::transition_groups(result)),
            V8_Fatal,
            c"!result->transition_groups().empty()"
        );
        result
    }
}

impl ElementAccessFeedback {
    pub unsafe fn AddGroup(this: *mut Self, group: *mut ZoneVector_MapRef) {
        rt::check!(!ZoneVector_MapRef::empty(group), V8_Fatal, c"!group.empty()");
        ZoneVector_ZoneVector_MapRef::push_back(&raw mut (*this).transition_groups_, group);
    }
}

impl JSHeapBroker {
    pub unsafe fn GetNameFeedback(this: *mut Self, nexus: *const FeedbackNexus) -> OptionalNameRef {
        let raw_name = FeedbackNexus::GetName(nexus);
        if raw_name.base.is_null() {
            return OptionalNameRef::new_nullopt_t(nullopt);
        }
        OptionalNameRef::new_NameRef(MakeRefAssumeMemoryFence_Name_Tagged_Name(this, raw_name))
    }

    pub unsafe fn GetPropertyAccessInfo(
        ret: *mut PropertyAccessInfo,
        this: *mut Self,
        map: MapRef,
        name: NameRef,
        access_mode: AccessMode,
        handler: OptionalObjectRef,
    ) {
        // Only include handler in the cache key for dictionary map loads.
        // For everything else, the handler doesn't affect the resulting
        // PropertyAccessInfo, and including it would cause a cache explosion.
        let cache_handler: OptionalObjectRef =
            if MapRef::is_dictionary_map(&raw const map) && access_mode == access_mode::kLoad {
                handler
            } else {
                OptionalObjectRef::new_nullopt_t(nullopt)
            };
        let mut target = PropertyAccessTarget { map, name, mode: access_mode, handler: cache_handler };
        let it = unordered_map_e2e3::find(&raw mut (*this).property_access_infos_.base, &raw const target);
        if !op_eq___hash_map_iterator_c1a6_ref(
            it,
            unordered_map_e2e3::end(&raw mut (*this).property_access_infos_.base),
        ) {
            PropertyAccessInfo::compiler_ctor_PropertyAccessInfo_ref_68478(ret, &raw const (*it.op_arrow()).second);
            return;
        }
        let mut factory = rt::room!(AccessInfoFactory);
        AccessInfoFactory::ctor(&raw mut factory, this, Self::zone(this));
        AccessInfoFactory::ComputePropertyAccessInfo(ret, &raw const factory, map, name, access_mode, handler);
        if Self::tracing_enabled(this) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_i8_0(
                    op_shl_StdoutStream_MapRef_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_NameRef_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8(
                                    op_shl_StdoutStream_AccessMode_0(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(
                                            op_shl_StdoutStream_string_0(t_1.live(), {
                                                Self::Trace(t_2.p(), this);
                                                t_2.live()
                                            }),
                                            c"Storing PropertyAccessInfo for ".as_ptr() as *const [i8; 32],
                                        ),
                                        access_mode,
                                    ),
                                    c" of property ".as_ptr() as *const [i8; 14],
                                ),
                                name,
                            ),
                            c" on map ".as_ptr() as *const [i8; 9],
                        ),
                        map,
                    ),
                    b'\n' as i8,
                )
            };
        }
        {
            rt::large!(t_3, pair_454e);
            pair_454e::ctor_33e1(t_3, &raw mut target, ret);
            unordered_map_e2e3::insert(&raw mut (*this).property_access_infos_.base, t_3)
        };
    }
}

impl ProcessedFeedback {
    pub unsafe fn AsTypeOf(this: *const Self) -> *const TypeOfOpFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kTypeOf, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kTypeOf == kind()");
        this as *const TypeOfOpFeedback
    }

    pub unsafe fn AsBinaryOperation(this: *const Self) -> *const BinaryOperationFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kBinaryOperation, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kBinaryOperation == kind()");
        this as *const BinaryOperationFeedback
    }

    pub unsafe fn AsCall(this: *const Self) -> *const CallFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kCall, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kCall == kind()");
        this as *const CallFeedback
    }

    pub unsafe fn AsCompareOperation(this: *const Self) -> *const CompareOperationFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kCompareOperation, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kCompareOperation == kind()");
        this as *const CompareOperationFeedback
    }

    pub unsafe fn AsElementAccess(this: *const Self) -> *const ElementAccessFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kElementAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kElementAccess == kind()");
        this as *const ElementAccessFeedback
    }

    pub unsafe fn AsForIn(this: *const Self) -> *const ForInFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kForIn, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kForIn == kind()");
        this as *const ForInFeedback
    }

    pub unsafe fn AsGlobalAccess(this: *const Self) -> *const GlobalAccessFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kGlobalAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kGlobalAccess == kind()");
        this as *const GlobalAccessFeedback
    }

    pub unsafe fn AsInstanceOf(this: *const Self) -> *const InstanceOfFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kInstanceOf, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kInstanceOf == kind()");
        this as *const InstanceOfFeedback
    }

    pub unsafe fn AsJumpLoop(this: *const Self) -> *const JumpLoopFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kJumpLoop, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kJumpLoop == kind()");
        this as *const JumpLoopFeedback
    }

    pub unsafe fn AsNamedAccess(this: *const Self) -> *const NamedAccessFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kNamedAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kNamedAccess == kind()");
        this as *const NamedAccessFeedback
    }

    pub unsafe fn AsProxy(this: *const Self) -> *const ProxyFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kProxy, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kProxy == kind()");
        this as *const ProxyFeedback
    }

    pub unsafe fn AsHomomorphicPropertyAccess(this: *const Self) -> *const HomomorphicPropertyAccessFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kHomomorphicPropertyAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kHomomorphicPropertyAccess == kind()");
        this as *const HomomorphicPropertyAccessFeedback
    }

    pub unsafe fn AsMegaDOMPropertyAccess(this: *const Self) -> *const MegaDOMPropertyAccessFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kMegaDOMPropertyAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kMegaDOMPropertyAccess == kind()");
        this as *const MegaDOMPropertyAccessFeedback
    }

    pub unsafe fn AsLiteral(this: *const Self) -> *const LiteralFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kLiteral, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kLiteral == kind()");
        this as *const LiteralFeedback
    }

    pub unsafe fn AsRegExpLiteral(this: *const Self) -> *const RegExpLiteralFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kRegExpLiteral, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kRegExpLiteral == kind()");
        this as *const RegExpLiteralFeedback
    }

    pub unsafe fn AsTemplateObject(this: *const Self) -> *const TemplateObjectFeedback {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(Self::kTemplateObject, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kTemplateObject == kind()");
        this as *const TemplateObjectFeedback
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessTarget {
    pub map: MapRef,
    pub name: NameRef,
    pub mode: AccessMode,
    pub handler: OptionalObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessTarget_Hash {
    pub _empty: u8,
}

impl PropertyAccessTarget_Hash {
    #[inline]
    pub unsafe fn call(self, pair: *const PropertyAccessTarget) -> usize {
        Hasher::Combine_usize_usize_AccessMode_usize(
            MapRef::object(&raw const (*pair).map).base.address(),
            &NameRef::object(&raw const (*pair).name).base.address(),
            &raw const (*pair).mode,
            &if (*pair).handler.has_value() {
                ObjectRef::object(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut (*pair).handler.op_arrow()))
                    .base
                    .address()
            } else {
                0
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessTarget_Equal {
    pub _empty: u8,
}

impl PropertyAccessTarget_Equal {
    #[inline]
    pub unsafe fn call(self, lhs: *const PropertyAccessTarget, rhs: *const PropertyAccessTarget) -> bool {
        ObjectRef::equals(&raw const (*lhs).map.base.base, (*rhs).map.base.base)
            && ObjectRef::equals(&raw const (*lhs).name.base.base, (*rhs).name.base.base)
            && (*lhs).mode == (*rhs).mode
            && op_eq_ObjectRef((*lhs).handler, (*rhs).handler)
    }
}

pub type GetOrCreateDataFlag = u32;
pub const kCrashOnError: GetOrCreateDataFlag = 1 << 0;
pub const kAssumeMemoryFence: GetOrCreateDataFlag = 1 << 1;

#[inline]
pub unsafe fn op_or(lhs: GetOrCreateDataFlag, rhs: GetOrCreateDataFlag) -> GetOrCreateDataFlags {
    op_or_GetOrCreateDataFlags_ref_GetOrCreateDataFlag(GetOrCreateDataFlags::new_GetOrCreateDataFlag(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker {
    pub isolate_: *mut Isolate,
    pub cage_base_: PtrComprCageBase,
    pub zone_: *mut Zone,
    pub target_native_context_: OptionalNativeContextRef,
    pub refs_: *mut RefsMap,
    pub root_index_map_: RootIndexMap,
    pub mode_: JSHeapBroker_BrokerMode,
    pub tracing_enabled_: bool,
    pub code_kind_: CodeKind,
    pub ph_: unique_ptr_PersistentHandles,
    pub local_isolate_: *mut LocalIsolate,
    // The CanonicalHandlesMap is owned by the compilation info.
    pub canonical_handles_: *mut CanonicalHandlesMap,
    pub trace_indentation_: u32,
    pub js_function_cache_worklist_: *mut JSFunctionData,
    pub is_draining_js_function_cache_worklist_: bool,
    pub feedback_: ZoneUnorderedMap_FeedbackSource_7de8,
    pub property_access_infos_: ZoneUnorderedMap_0fd0,
    pub undefined_value_: OptionalHeapObjectRef,
    pub the_hole_value_: OptionalHeapObjectRef,
    pub null_value_: OptionalHeapObjectRef,
    pub true_value_: OptionalHeapObjectRef,
    pub false_value_: OptionalHeapObjectRef,
    pub empty_string_: OptionalInternalizedStringRef,
    pub prototype_string_: OptionalInternalizedStringRef,
    pub name_string_: OptionalInternalizedStringRef,
    pub length_string_: OptionalInternalizedStringRef,
    pub byte_array_map_: OptionalMapRef,
    pub fixed_array_map_: OptionalMapRef,
    pub fixed_cow_array_map_: OptionalMapRef,
    pub fixed_double_array_map_: OptionalMapRef,
    pub hash_table_map_: OptionalMapRef,
    pub symbol_map_: OptionalMapRef,
    pub seq_one_byte_string_map_: OptionalMapRef,
    pub internalized_one_byte_string_map_: OptionalMapRef,
    pub shared_function_info_map_: OptionalMapRef,
    pub cell_map_: OptionalMapRef,
    pub global_property_cell_map_: OptionalMapRef,
    pub heap_number_map_: OptionalMapRef,
    pub transition_array_map_: OptionalMapRef,
    pub property_array_map_: OptionalMapRef,
    pub weak_fixed_array_map_: OptionalMapRef,
    pub empty_enum_cache_: OptionalHeapObjectRef,
    pub empty_scope_info_: OptionalScopeInfoRef,
    pub empty_property_array_: OptionalHeapObjectRef,
    pub empty_fixed_array_: OptionalFixedArrayRef,
    pub empty_descriptor_array_: OptionalDescriptorArrayRef,
    pub empty_weak_array_list_: OptionalHeapObjectRef,
    pub invalid_prototype_validity_cell_: OptionalCellRef,
    pub many_closures_cell_: OptionalFeedbackCellRef,
    pub arguments_marker_: OptionalHeapObjectRef,
    pub exception_: OptionalHeapObjectRef,
    pub hash_table_hole_value_: OptionalHeapObjectRef,
    pub optimized_out_: OptionalHeapObjectRef,
    pub promise_hole_value_: OptionalHeapObjectRef,
    pub property_cell_hole_value_: OptionalHeapObjectRef,
    pub stale_register_: OptionalHeapObjectRef,
    pub termination_exception_: OptionalHeapObjectRef,
    pub tdz_hole_value_: OptionalHeapObjectRef,
    pub uninitialized_value_: OptionalHeapObjectRef,
    pub meta_map_: OptionalMapRef,
    pub weak_homomorphic_fixed_array_map_: OptionalMapRef,
    pub free_space_map_: OptionalMapRef,
    pub one_pointer_filler_map_: OptionalMapRef,
    pub two_pointer_filler_map_: OptionalMapRef,
    pub accessor_info_map_: OptionalMapRef,
    pub array_list_map_: OptionalMapRef,
    pub bigint_map_: OptionalMapRef,
    pub closure_feedback_cell_array_map_: OptionalMapRef,
    pub context_cell_map_: OptionalMapRef,
    pub coverage_info_map_: OptionalMapRef,
    pub dictionary_template_info_map_: OptionalMapRef,
    pub double_string_cache_map_: OptionalMapRef,
    pub feedback_metadata_map_: OptionalMapRef,
    pub feedback_vector_map_: OptionalMapRef,
    pub foreign_map_: OptionalMapRef,
    pub hash_seed_wrapper_map_: OptionalMapRef,
    pub function_template_info_map_: OptionalMapRef,
    pub global_dictionary_map_: OptionalMapRef,
    pub interceptor_info_map_: OptionalMapRef,
    pub many_closures_cell_map_: OptionalMapRef,
    pub mega_dom_handler_map_: OptionalMapRef,
    pub module_info_map_: OptionalMapRef,
    pub name_dictionary_map_: OptionalMapRef,
    pub name_to_index_hash_table_map_: OptionalMapRef,
    pub no_closures_cell_map_: OptionalMapRef,
    pub number_dictionary_map_: OptionalMapRef,
    pub object_boilerplate_description_map_: OptionalMapRef,
    pub object_template_info_map_: OptionalMapRef,
    pub one_closure_cell_map_: OptionalMapRef,
    pub ordered_hash_map_map_: OptionalMapRef,
    pub ordered_hash_set_map_: OptionalMapRef,
    pub ordered_name_dictionary_map_: OptionalMapRef,
    pub preparse_data_map_: OptionalMapRef,
    pub regexp_match_info_map_: OptionalMapRef,
    pub registered_symbol_table_map_: OptionalMapRef,
    pub scope_info_map_: OptionalMapRef,
    pub script_context_table_map_: OptionalMapRef,
    pub sloppy_arguments_elements_map_: OptionalMapRef,
    pub simple_name_dictionary_map_: OptionalMapRef,
    pub simple_number_dictionary_map_: OptionalMapRef,
    pub small_ordered_hash_map_map_: OptionalMapRef,
    pub small_ordered_hash_set_map_: OptionalMapRef,
    pub small_ordered_name_dictionary_map_: OptionalMapRef,
    pub source_text_module_map_: OptionalMapRef,
    pub swiss_name_dictionary_map_: OptionalMapRef,
    pub synthetic_module_map_: OptionalMapRef,
    pub wasm_func_ref_map_: OptionalMapRef,
    pub wasm_null_map_: OptionalMapRef,
    pub wasm_resume_data_map_: OptionalMapRef,
    pub wasm_continuation_object_map_: OptionalMapRef,
    pub wasm_stack_object_map_: OptionalMapRef,
    pub wasm_type_info_map_: OptionalMapRef,
    pub weak_array_list_map_: OptionalMapRef,
    pub ephemeron_hash_table_map_: OptionalMapRef,
    pub embedder_data_array_map_: OptionalMapRef,
    pub weak_cell_map_: OptionalMapRef,
    pub uninitialized_heap_number_map_: OptionalMapRef,
    pub atom_regexp_data_map_: OptionalMapRef,
    pub code_map_: OptionalMapRef,
    pub debug_info_map_: OptionalMapRef,
    pub instruction_stream_map_: OptionalMapRef,
    pub interpreter_data_map_: OptionalMapRef,
    pub ir_regexp_data_map_: OptionalMapRef,
    pub protected_fixed_array_map_: OptionalMapRef,
    pub protected_weak_fixed_array_map_: OptionalMapRef,
    pub regexp_data_map_: OptionalMapRef,
    pub shared_function_info_wrapper_map_: OptionalMapRef,
    pub trusted_foreign_map_: OptionalMapRef,
    pub trusted_weak_fixed_array_map_: OptionalMapRef,
    pub wasm_capi_function_data_map_: OptionalMapRef,
    pub wasm_dispatch_table_map_: OptionalMapRef,
    pub wasm_dispatch_table_for_imports_map_: OptionalMapRef,
    pub wasm_exported_function_data_map_: OptionalMapRef,
    pub wasm_import_data_map_: OptionalMapRef,
    pub wasm_internal_function_map_: OptionalMapRef,
    pub wasm_suspender_object_map_: OptionalMapRef,
    pub wasm_trusted_instance_data_map_: OptionalMapRef,
    pub bytecode_array_map_: OptionalMapRef,
    pub trusted_byte_array_map_: OptionalMapRef,
    pub trusted_fixed_array_map_: OptionalMapRef,
    pub uncompiled_data_without_preparse_data_map_: OptionalMapRef,
    pub uncompiled_data_with_preparse_data_map_: OptionalMapRef,
    pub uncompiled_data_without_preparse_data_with_job_map_: OptionalMapRef,
    pub uncompiled_data_with_preparse_data_and_job_map_: OptionalMapRef,
    pub seq_two_byte_string_map_: OptionalMapRef,
    pub cons_two_byte_string_map_: OptionalMapRef,
    pub cons_one_byte_string_map_: OptionalMapRef,
    pub thin_two_byte_string_map_: OptionalMapRef,
    pub thin_one_byte_string_map_: OptionalMapRef,
    pub sliced_two_byte_string_map_: OptionalMapRef,
    pub sliced_one_byte_string_map_: OptionalMapRef,
    pub external_two_byte_string_map_: OptionalMapRef,
    pub external_one_byte_string_map_: OptionalMapRef,
    pub internalized_two_byte_string_map_: OptionalMapRef,
    pub external_internalized_two_byte_string_map_: OptionalMapRef,
    pub external_internalized_one_byte_string_map_: OptionalMapRef,
    pub uncached_external_internalized_two_byte_string_map_: OptionalMapRef,
    pub uncached_external_internalized_one_byte_string_map_: OptionalMapRef,
    pub uncached_external_two_byte_string_map_: OptionalMapRef,
    pub uncached_external_one_byte_string_map_: OptionalMapRef,
    pub shared_seq_one_byte_string_map_: OptionalMapRef,
    pub shared_seq_two_byte_string_map_: OptionalMapRef,
    pub shared_external_one_byte_string_map_: OptionalMapRef,
    pub shared_external_two_byte_string_map_: OptionalMapRef,
    pub shared_uncached_external_one_byte_string_map_: OptionalMapRef,
    pub shared_uncached_external_two_byte_string_map_: OptionalMapRef,
    pub undefined_map_: OptionalMapRef,
    pub null_map_: OptionalMapRef,
    pub boolean_map_: OptionalMapRef,
    pub hole_map_: OptionalMapRef,
    pub descriptor_array_map_: OptionalMapRef,
    pub on_heap_basic_block_profiler_data_map_: OptionalMapRef,
    pub turbofan_bitset_type_map_: OptionalMapRef,
    pub turbofan_union_type_map_: OptionalMapRef,
    pub turbofan_range_type_map_: OptionalMapRef,
    pub turbofan_heap_constant_type_map_: OptionalMapRef,
    pub turbofan_other_number_constant_type_map_: OptionalMapRef,
    pub turboshaft_word32range_type_map_: OptionalMapRef,
    pub turboshaft_word32set_type_map_: OptionalMapRef,
    pub turboshaft_word64range_type_map_: OptionalMapRef,
    pub turboshaft_word64set_type_map_: OptionalMapRef,
    pub turboshaft_float64range_type_map_: OptionalMapRef,
    pub turboshaft_float64set_type_map_: OptionalMapRef,
    pub sort_state_map_: OptionalMapRef,
    pub wasm_fast_api_call_data_map_: OptionalMapRef,
    pub wasm_string_view_iter_map_: OptionalMapRef,
    pub empty_byte_array_: OptionalHeapObjectRef,
    pub empty_object_boilerplate_description_: OptionalObjectBoilerplateDescriptionRef,
    pub empty_array_boilerplate_description_: OptionalArrayBoilerplateDescriptionRef,
    pub empty_closure_feedback_cell_array_: OptionalHeapObjectRef,
    pub empty_slow_element_dictionary_: OptionalHeapObjectRef,
    pub empty_ordered_hash_map_: OptionalHeapObjectRef,
    pub empty_ordered_hash_set_: OptionalHeapObjectRef,
    pub empty_feedback_metadata_: OptionalHeapObjectRef,
    pub empty_property_dictionary_: OptionalHeapObjectRef,
    pub empty_ordered_property_dictionary_: OptionalHeapObjectRef,
    pub empty_swiss_property_dictionary_: OptionalHeapObjectRef,
    pub noop_named_interceptor_info_: OptionalHeapObjectRef,
    pub noop_indexed_interceptor_info_: OptionalHeapObjectRef,
    pub empty_array_list_: OptionalHeapObjectRef,
    pub empty_weak_fixed_array_: OptionalHeapObjectRef,
    pub nan_value_: OptionalHeapNumberRef,
    pub undefined_nan_value_: OptionalHeapNumberRef,
    pub hole_nan_value_: OptionalHeapNumberRef,
    pub infinity_value_: OptionalHeapNumberRef,
    pub minus_zero_value_: OptionalHeapNumberRef,
    pub minus_infinity_value_: OptionalHeapNumberRef,
    pub max_safe_integer_: OptionalHeapNumberRef,
    pub max_uint_32_: OptionalHeapNumberRef,
    pub smi_min_value_: OptionalHeapNumberRef,
    pub smi_max_value_plus_one_: OptionalHeapNumberRef,
    pub self_reference_marker_: OptionalHeapObjectRef,
    pub basic_block_counters_marker_: OptionalHeapObjectRef,
    pub global_this_binding_scope_info_: OptionalScopeInfoRef,
    pub empty_function_scope_info_: OptionalScopeInfoRef,
    pub native_scope_info_: OptionalScopeInfoRef,
    pub shadow_realm_scope_info_: OptionalScopeInfoRef,
    pub empty_symbol_table_: OptionalHeapObjectRef,
    pub undefined_context_cell_: OptionalContextCellRef,
    pub hash_seed_: OptionalHeapObjectRef,
    pub preallocated_number_string_table_: OptionalFixedArrayRef,
    pub wasm_null_: OptionalHeapObjectRef,
    pub enumerable_string_: OptionalInternalizedStringRef,
    pub configurable_string_: OptionalInternalizedStringRef,
    pub value_string_: OptionalInternalizedStringRef,
    pub writable_string_: OptionalInternalizedStringRef,
    pub adoptText_string_: OptionalInternalizedStringRef,
    pub approximatelySign_string_: OptionalInternalizedStringRef,
    pub baseName_string_: OptionalInternalizedStringRef,
    pub accounting_string_: OptionalInternalizedStringRef,
    pub breakType_string_: OptionalInternalizedStringRef,
    pub calendars_string_: OptionalInternalizedStringRef,
    pub cardinal_string_: OptionalInternalizedStringRef,
    pub caseFirst_string_: OptionalInternalizedStringRef,
    pub ceil_string_: OptionalInternalizedStringRef,
    pub compare_string_: OptionalInternalizedStringRef,
    pub collation_string_: OptionalInternalizedStringRef,
    pub collations_string_: OptionalInternalizedStringRef,
    pub compact_string_: OptionalInternalizedStringRef,
    pub compactDisplay_string_: OptionalInternalizedStringRef,
    pub currency_string_: OptionalInternalizedStringRef,
    pub currencyDisplay_string_: OptionalInternalizedStringRef,
    pub currencySign_string_: OptionalInternalizedStringRef,
    pub dateStyle_string_: OptionalInternalizedStringRef,
    pub dateTimeField_string_: OptionalInternalizedStringRef,
    pub dayPeriod_string_: OptionalInternalizedStringRef,
    pub daysDisplay_string_: OptionalInternalizedStringRef,
    pub decimal_string_: OptionalInternalizedStringRef,
    pub dialect_string_: OptionalInternalizedStringRef,
    pub digital_string_: OptionalInternalizedStringRef,
    pub endRange_string_: OptionalInternalizedStringRef,
    pub engineering_string_: OptionalInternalizedStringRef,
    pub exceptZero_string_: OptionalInternalizedStringRef,
    pub expand_string_: OptionalInternalizedStringRef,
    pub exponentInteger_string_: OptionalInternalizedStringRef,
    pub exponentMinusSign_string_: OptionalInternalizedStringRef,
    pub exponentSeparator_string_: OptionalInternalizedStringRef,
    pub fallback_string_: OptionalInternalizedStringRef,
    pub first_string_: OptionalInternalizedStringRef,
    pub firstDay_string_: OptionalInternalizedStringRef,
    pub firstDayOfWeek_string_: OptionalInternalizedStringRef,
    pub floor_string_: OptionalInternalizedStringRef,
    pub format_string_: OptionalInternalizedStringRef,
    pub formatMatcher_string_: OptionalInternalizedStringRef,
    pub fraction_string_: OptionalInternalizedStringRef,
    pub fractionalDigits_string_: OptionalInternalizedStringRef,
    pub fractionalSecond_string_: OptionalInternalizedStringRef,
    pub full_string_: OptionalInternalizedStringRef,
    pub granularity_string_: OptionalInternalizedStringRef,
    pub grapheme_string_: OptionalInternalizedStringRef,
    pub group_string_: OptionalInternalizedStringRef,
    pub h11_string_: OptionalInternalizedStringRef,
    pub h12_string_: OptionalInternalizedStringRef,
    pub h23_string_: OptionalInternalizedStringRef,
    pub h24_string_: OptionalInternalizedStringRef,
    pub halfCeil_string_: OptionalInternalizedStringRef,
    pub halfEven_string_: OptionalInternalizedStringRef,
    pub halfExpand_string_: OptionalInternalizedStringRef,
    pub halfFloor_string_: OptionalInternalizedStringRef,
    pub halfTrunc_string_: OptionalInternalizedStringRef,
    pub hour12_string_: OptionalInternalizedStringRef,
    pub hourCycle_string_: OptionalInternalizedStringRef,
    pub hourCycles_string_: OptionalInternalizedStringRef,
    pub hoursDisplay_string_: OptionalInternalizedStringRef,
    pub ideo_string_: OptionalInternalizedStringRef,
    pub ignorePunctuation_string_: OptionalInternalizedStringRef,
    pub Invalid_Date_string_: OptionalInternalizedStringRef,
    pub integer_string_: OptionalInternalizedStringRef,
    pub isWordLike_string_: OptionalInternalizedStringRef,
    pub kana_string_: OptionalInternalizedStringRef,
    pub language_string_: OptionalInternalizedStringRef,
    pub languageDisplay_string_: OptionalInternalizedStringRef,
    pub lessPrecision_string_: OptionalInternalizedStringRef,
    pub letter_string_: OptionalInternalizedStringRef,
    pub list_string_: OptionalInternalizedStringRef,
    pub literal_string_: OptionalInternalizedStringRef,
    pub locale_string_: OptionalInternalizedStringRef,
    pub localeMatcher_string_: OptionalInternalizedStringRef,
    pub loose_string_: OptionalInternalizedStringRef,
    pub lower_string_: OptionalInternalizedStringRef,
    pub ltr_string_: OptionalInternalizedStringRef,
    pub maximumFractionDigits_string_: OptionalInternalizedStringRef,
    pub maximumSignificantDigits_string_: OptionalInternalizedStringRef,
    pub microsecondsDisplay_string_: OptionalInternalizedStringRef,
    pub millisecondsDisplay_string_: OptionalInternalizedStringRef,
    pub min2_string_: OptionalInternalizedStringRef,
    pub minimalDays_string_: OptionalInternalizedStringRef,
    pub minimumFractionDigits_string_: OptionalInternalizedStringRef,
    pub minimumIntegerDigits_string_: OptionalInternalizedStringRef,
    pub minimumSignificantDigits_string_: OptionalInternalizedStringRef,
    pub minus_0_: OptionalInternalizedStringRef,
    pub minusSign_string_: OptionalInternalizedStringRef,
    pub minutesDisplay_string_: OptionalInternalizedStringRef,
    pub monthsDisplay_string_: OptionalInternalizedStringRef,
    pub morePrecision_string_: OptionalInternalizedStringRef,
    pub nan_string_: OptionalInternalizedStringRef,
    pub nanosecondsDisplay_string_: OptionalInternalizedStringRef,
    pub narrowSymbol_string_: OptionalInternalizedStringRef,
    pub negative_string_: OptionalInternalizedStringRef,
    pub never_string_: OptionalInternalizedStringRef,
    pub none_string_: OptionalInternalizedStringRef,
    pub notation_string_: OptionalInternalizedStringRef,
    pub normal_string_: OptionalInternalizedStringRef,
    pub numberingSystem_string_: OptionalInternalizedStringRef,
    pub numberingSystems_string_: OptionalInternalizedStringRef,
    pub numeric_string_: OptionalInternalizedStringRef,
    pub ordinal_string_: OptionalInternalizedStringRef,
    pub percentSign_string_: OptionalInternalizedStringRef,
    pub plusSign_string_: OptionalInternalizedStringRef,
    pub quarter_string_: OptionalInternalizedStringRef,
    pub region_string_: OptionalInternalizedStringRef,
    pub relatedYear_string_: OptionalInternalizedStringRef,
    pub roundingPriority_string_: OptionalInternalizedStringRef,
    pub rtl_string_: OptionalInternalizedStringRef,
    pub scientific_string_: OptionalInternalizedStringRef,
    pub secondsDisplay_string_: OptionalInternalizedStringRef,
    pub segment_string_: OptionalInternalizedStringRef,
    pub SegmentIterator_string_: OptionalInternalizedStringRef,
    pub Segments_string_: OptionalInternalizedStringRef,
    pub sensitivity_string_: OptionalInternalizedStringRef,
    pub sep_string_: OptionalInternalizedStringRef,
    pub shared_string_: OptionalInternalizedStringRef,
    pub signDisplay_string_: OptionalInternalizedStringRef,
    pub standard_string_: OptionalInternalizedStringRef,
    pub startRange_string_: OptionalInternalizedStringRef,
    pub strict_string_: OptionalInternalizedStringRef,
    pub stripIfInteger_string_: OptionalInternalizedStringRef,
    pub style_string_: OptionalInternalizedStringRef,
    pub term_string_: OptionalInternalizedStringRef,
    pub textInfo_string_: OptionalInternalizedStringRef,
    pub timeStyle_string_: OptionalInternalizedStringRef,
    pub timeZones_string_: OptionalInternalizedStringRef,
    pub trailingZeroDisplay_string_: OptionalInternalizedStringRef,
    pub trunc_string_: OptionalInternalizedStringRef,
    pub two_digit_string_: OptionalInternalizedStringRef,
    pub type_string_: OptionalInternalizedStringRef,
    pub unknown_string_: OptionalInternalizedStringRef,
    pub upper_string_: OptionalInternalizedStringRef,
    pub usage_string_: OptionalInternalizedStringRef,
    pub useGrouping_string_: OptionalInternalizedStringRef,
    pub unitDisplay_string_: OptionalInternalizedStringRef,
    pub variants_string_: OptionalInternalizedStringRef,
    pub weekday_string_: OptionalInternalizedStringRef,
    pub weekend_string_: OptionalInternalizedStringRef,
    pub weeksDisplay_string_: OptionalInternalizedStringRef,
    pub weekInfo_string_: OptionalInternalizedStringRef,
    pub yearName_string_: OptionalInternalizedStringRef,
    pub yearsDisplay_string_: OptionalInternalizedStringRef,
    pub ascii_nul_string_: OptionalInternalizedStringRef,
    pub ascii_soh_string_: OptionalInternalizedStringRef,
    pub ascii_stx_string_: OptionalInternalizedStringRef,
    pub ascii_etx_string_: OptionalInternalizedStringRef,
    pub ascii_eot_string_: OptionalInternalizedStringRef,
    pub ascii_enq_string_: OptionalInternalizedStringRef,
    pub ascii_ack_string_: OptionalInternalizedStringRef,
    pub ascii_bel_string_: OptionalInternalizedStringRef,
    pub ascii_bs_string_: OptionalInternalizedStringRef,
    pub ascii_ht_string_: OptionalInternalizedStringRef,
    pub ascii_lf_string_: OptionalInternalizedStringRef,
    pub ascii_vt_string_: OptionalInternalizedStringRef,
    pub ascii_ff_string_: OptionalInternalizedStringRef,
    pub ascii_cr_string_: OptionalInternalizedStringRef,
    pub ascii_so_string_: OptionalInternalizedStringRef,
    pub ascii_si_string_: OptionalInternalizedStringRef,
    pub ascii_dle_string_: OptionalInternalizedStringRef,
    pub ascii_dc1_string_: OptionalInternalizedStringRef,
    pub ascii_dc2_string_: OptionalInternalizedStringRef,
    pub ascii_dc3_string_: OptionalInternalizedStringRef,
    pub ascii_dc4_string_: OptionalInternalizedStringRef,
    pub ascii_nak_string_: OptionalInternalizedStringRef,
    pub ascii_syn_string_: OptionalInternalizedStringRef,
    pub ascii_etb_string_: OptionalInternalizedStringRef,
    pub ascii_can_string_: OptionalInternalizedStringRef,
    pub ascii_em_string_: OptionalInternalizedStringRef,
    pub ascii_sub_string_: OptionalInternalizedStringRef,
    pub ascii_esc_string_: OptionalInternalizedStringRef,
    pub ascii_fs_string_: OptionalInternalizedStringRef,
    pub ascii_gs_string_: OptionalInternalizedStringRef,
    pub ascii_rs_string_: OptionalInternalizedStringRef,
    pub ascii_us_string_: OptionalInternalizedStringRef,
    pub space_string_: OptionalInternalizedStringRef,
    pub exclamation_mark_string_: OptionalInternalizedStringRef,
    pub double_quotes_string_: OptionalInternalizedStringRef,
    pub hash_string_: OptionalInternalizedStringRef,
    pub dollar_string_: OptionalInternalizedStringRef,
    pub percent_sign_string_: OptionalInternalizedStringRef,
    pub ampersand_string_: OptionalInternalizedStringRef,
    pub single_quote_string_: OptionalInternalizedStringRef,
    pub open_parenthesis_string_: OptionalInternalizedStringRef,
    pub close_parenthesis_string_: OptionalInternalizedStringRef,
    pub asterisk_string_: OptionalInternalizedStringRef,
    pub plus_string_: OptionalInternalizedStringRef,
    pub comma_string_: OptionalInternalizedStringRef,
    pub minus_string_: OptionalInternalizedStringRef,
    pub dot_string_: OptionalInternalizedStringRef,
    pub slash_string_: OptionalInternalizedStringRef,
    pub zero_string_: OptionalInternalizedStringRef,
    pub one_string_: OptionalInternalizedStringRef,
    pub two_string_: OptionalInternalizedStringRef,
    pub three_string_: OptionalInternalizedStringRef,
    pub four_string_: OptionalInternalizedStringRef,
    pub five_string_: OptionalInternalizedStringRef,
    pub six_string_: OptionalInternalizedStringRef,
    pub seven_string_: OptionalInternalizedStringRef,
    pub eight_string_: OptionalInternalizedStringRef,
    pub nine_string_: OptionalInternalizedStringRef,
    pub colon_string_: OptionalInternalizedStringRef,
    pub semicolon_string_: OptionalInternalizedStringRef,
    pub less_than_string_: OptionalInternalizedStringRef,
    pub equals_string_: OptionalInternalizedStringRef,
    pub greater_than_string_: OptionalInternalizedStringRef,
    pub question_mark_string_: OptionalInternalizedStringRef,
    pub at_sign_string_: OptionalInternalizedStringRef,
    pub A_string_: OptionalInternalizedStringRef,
    pub B_string_: OptionalInternalizedStringRef,
    pub C_string_: OptionalInternalizedStringRef,
    pub D_string_: OptionalInternalizedStringRef,
    pub E_string_: OptionalInternalizedStringRef,
    pub F_string_: OptionalInternalizedStringRef,
    pub G_string_: OptionalInternalizedStringRef,
    pub H_string_: OptionalInternalizedStringRef,
    pub I_string_: OptionalInternalizedStringRef,
    pub J_string_: OptionalInternalizedStringRef,
    pub K_string_: OptionalInternalizedStringRef,
    pub L_string_: OptionalInternalizedStringRef,
    pub M_string_: OptionalInternalizedStringRef,
    pub N_string_: OptionalInternalizedStringRef,
    pub O_string_: OptionalInternalizedStringRef,
    pub P_string_: OptionalInternalizedStringRef,
    pub Q_string_: OptionalInternalizedStringRef,
    pub R_string_: OptionalInternalizedStringRef,
    pub S_string_: OptionalInternalizedStringRef,
    pub T_string_: OptionalInternalizedStringRef,
    pub U_string_: OptionalInternalizedStringRef,
    pub V_string_: OptionalInternalizedStringRef,
    pub W_string_: OptionalInternalizedStringRef,
    pub X_string_: OptionalInternalizedStringRef,
    pub Y_string_: OptionalInternalizedStringRef,
    pub Z_string_: OptionalInternalizedStringRef,
    pub open_bracket_string_: OptionalInternalizedStringRef,
    pub backslash_string_: OptionalInternalizedStringRef,
    pub close_bracket_string_: OptionalInternalizedStringRef,
    pub caret_string_: OptionalInternalizedStringRef,
    pub underscore_string_: OptionalInternalizedStringRef,
    pub backtick_string_: OptionalInternalizedStringRef,
    pub a_string_: OptionalInternalizedStringRef,
    pub b_string_: OptionalInternalizedStringRef,
    pub c_string_: OptionalInternalizedStringRef,
    pub d_string_: OptionalInternalizedStringRef,
    pub e_string_: OptionalInternalizedStringRef,
    pub f_string_: OptionalInternalizedStringRef,
    pub g_string_: OptionalInternalizedStringRef,
    pub h_string_: OptionalInternalizedStringRef,
    pub i_string_: OptionalInternalizedStringRef,
    pub j_string_: OptionalInternalizedStringRef,
    pub k_string_: OptionalInternalizedStringRef,
    pub l_string_: OptionalInternalizedStringRef,
    pub m_string_: OptionalInternalizedStringRef,
    pub n_string_: OptionalInternalizedStringRef,
    pub o_string_: OptionalInternalizedStringRef,
    pub p_string_: OptionalInternalizedStringRef,
    pub q_string_: OptionalInternalizedStringRef,
    pub r_string_: OptionalInternalizedStringRef,
    pub s_string_: OptionalInternalizedStringRef,
    pub t_string_: OptionalInternalizedStringRef,
    pub u_string_: OptionalInternalizedStringRef,
    pub v_string_: OptionalInternalizedStringRef,
    pub w_string_: OptionalInternalizedStringRef,
    pub x_string_: OptionalInternalizedStringRef,
    pub y_string_: OptionalInternalizedStringRef,
    pub z_string_: OptionalInternalizedStringRef,
    pub open_brace_string_: OptionalInternalizedStringRef,
    pub pipe_string_: OptionalInternalizedStringRef,
    pub close_brace_string_: OptionalInternalizedStringRef,
    pub tilde_string_: OptionalInternalizedStringRef,
    pub ascii_del_string_: OptionalInternalizedStringRef,
    pub latin1_80_string_: OptionalInternalizedStringRef,
    pub latin1_81_string_: OptionalInternalizedStringRef,
    pub latin1_82_string_: OptionalInternalizedStringRef,
    pub latin1_83_string_: OptionalInternalizedStringRef,
    pub latin1_84_string_: OptionalInternalizedStringRef,
    pub latin1_85_string_: OptionalInternalizedStringRef,
    pub latin1_86_string_: OptionalInternalizedStringRef,
    pub latin1_87_string_: OptionalInternalizedStringRef,
    pub latin1_88_string_: OptionalInternalizedStringRef,
    pub latin1_89_string_: OptionalInternalizedStringRef,
    pub latin1_8a_string_: OptionalInternalizedStringRef,
    pub latin1_8b_string_: OptionalInternalizedStringRef,
    pub latin1_8c_string_: OptionalInternalizedStringRef,
    pub latin1_8d_string_: OptionalInternalizedStringRef,
    pub latin1_8e_string_: OptionalInternalizedStringRef,
    pub latin1_8f_string_: OptionalInternalizedStringRef,
    pub latin1_90_string_: OptionalInternalizedStringRef,
    pub latin1_91_string_: OptionalInternalizedStringRef,
    pub latin1_92_string_: OptionalInternalizedStringRef,
    pub latin1_93_string_: OptionalInternalizedStringRef,
    pub latin1_94_string_: OptionalInternalizedStringRef,
    pub latin1_95_string_: OptionalInternalizedStringRef,
    pub latin1_96_string_: OptionalInternalizedStringRef,
    pub latin1_97_string_: OptionalInternalizedStringRef,
    pub latin1_98_string_: OptionalInternalizedStringRef,
    pub latin1_99_string_: OptionalInternalizedStringRef,
    pub latin1_9a_string_: OptionalInternalizedStringRef,
    pub latin1_9b_string_: OptionalInternalizedStringRef,
    pub latin1_9c_string_: OptionalInternalizedStringRef,
    pub latin1_9d_string_: OptionalInternalizedStringRef,
    pub latin1_9e_string_: OptionalInternalizedStringRef,
    pub latin1_9f_string_: OptionalInternalizedStringRef,
    pub latin1_a0_string_: OptionalInternalizedStringRef,
    pub latin1_a1_string_: OptionalInternalizedStringRef,
    pub latin1_a2_string_: OptionalInternalizedStringRef,
    pub latin1_a3_string_: OptionalInternalizedStringRef,
    pub latin1_a4_string_: OptionalInternalizedStringRef,
    pub latin1_a5_string_: OptionalInternalizedStringRef,
    pub latin1_a6_string_: OptionalInternalizedStringRef,
    pub latin1_a7_string_: OptionalInternalizedStringRef,
    pub latin1_a8_string_: OptionalInternalizedStringRef,
    pub latin1_a9_string_: OptionalInternalizedStringRef,
    pub latin1_aa_string_: OptionalInternalizedStringRef,
    pub latin1_ab_string_: OptionalInternalizedStringRef,
    pub latin1_ac_string_: OptionalInternalizedStringRef,
    pub latin1_ad_string_: OptionalInternalizedStringRef,
    pub latin1_ae_string_: OptionalInternalizedStringRef,
    pub latin1_af_string_: OptionalInternalizedStringRef,
    pub latin1_b0_string_: OptionalInternalizedStringRef,
    pub latin1_b1_string_: OptionalInternalizedStringRef,
    pub latin1_b2_string_: OptionalInternalizedStringRef,
    pub latin1_b3_string_: OptionalInternalizedStringRef,
    pub latin1_b4_string_: OptionalInternalizedStringRef,
    pub latin1_b5_string_: OptionalInternalizedStringRef,
    pub latin1_b6_string_: OptionalInternalizedStringRef,
    pub latin1_b7_string_: OptionalInternalizedStringRef,
    pub latin1_b8_string_: OptionalInternalizedStringRef,
    pub latin1_b9_string_: OptionalInternalizedStringRef,
    pub latin1_ba_string_: OptionalInternalizedStringRef,
    pub latin1_bb_string_: OptionalInternalizedStringRef,
    pub latin1_bc_string_: OptionalInternalizedStringRef,
    pub latin1_bd_string_: OptionalInternalizedStringRef,
    pub latin1_be_string_: OptionalInternalizedStringRef,
    pub latin1_bf_string_: OptionalInternalizedStringRef,
    pub latin1_c0_string_: OptionalInternalizedStringRef,
    pub latin1_c1_string_: OptionalInternalizedStringRef,
    pub latin1_c2_string_: OptionalInternalizedStringRef,
    pub latin1_c3_string_: OptionalInternalizedStringRef,
    pub latin1_c4_string_: OptionalInternalizedStringRef,
    pub latin1_c5_string_: OptionalInternalizedStringRef,
    pub latin1_c6_string_: OptionalInternalizedStringRef,
    pub latin1_c7_string_: OptionalInternalizedStringRef,
    pub latin1_c8_string_: OptionalInternalizedStringRef,
    pub latin1_c9_string_: OptionalInternalizedStringRef,
    pub latin1_ca_string_: OptionalInternalizedStringRef,
    pub latin1_cb_string_: OptionalInternalizedStringRef,
    pub latin1_cc_string_: OptionalInternalizedStringRef,
    pub latin1_cd_string_: OptionalInternalizedStringRef,
    pub latin1_ce_string_: OptionalInternalizedStringRef,
    pub latin1_cf_string_: OptionalInternalizedStringRef,
    pub latin1_d0_string_: OptionalInternalizedStringRef,
    pub latin1_d1_string_: OptionalInternalizedStringRef,
    pub latin1_d2_string_: OptionalInternalizedStringRef,
    pub latin1_d3_string_: OptionalInternalizedStringRef,
    pub latin1_d4_string_: OptionalInternalizedStringRef,
    pub latin1_d5_string_: OptionalInternalizedStringRef,
    pub latin1_d6_string_: OptionalInternalizedStringRef,
    pub latin1_d7_string_: OptionalInternalizedStringRef,
    pub latin1_d8_string_: OptionalInternalizedStringRef,
    pub latin1_d9_string_: OptionalInternalizedStringRef,
    pub latin1_da_string_: OptionalInternalizedStringRef,
    pub latin1_db_string_: OptionalInternalizedStringRef,
    pub latin1_dc_string_: OptionalInternalizedStringRef,
    pub latin1_dd_string_: OptionalInternalizedStringRef,
    pub latin1_de_string_: OptionalInternalizedStringRef,
    pub latin1_df_string_: OptionalInternalizedStringRef,
    pub latin1_e0_string_: OptionalInternalizedStringRef,
    pub latin1_e1_string_: OptionalInternalizedStringRef,
    pub latin1_e2_string_: OptionalInternalizedStringRef,
    pub latin1_e3_string_: OptionalInternalizedStringRef,
    pub latin1_e4_string_: OptionalInternalizedStringRef,
    pub latin1_e5_string_: OptionalInternalizedStringRef,
    pub latin1_e6_string_: OptionalInternalizedStringRef,
    pub latin1_e7_string_: OptionalInternalizedStringRef,
    pub latin1_e8_string_: OptionalInternalizedStringRef,
    pub latin1_e9_string_: OptionalInternalizedStringRef,
    pub latin1_ea_string_: OptionalInternalizedStringRef,
    pub latin1_eb_string_: OptionalInternalizedStringRef,
    pub latin1_ec_string_: OptionalInternalizedStringRef,
    pub latin1_ed_string_: OptionalInternalizedStringRef,
    pub latin1_ee_string_: OptionalInternalizedStringRef,
    pub latin1_ef_string_: OptionalInternalizedStringRef,
    pub latin1_f0_string_: OptionalInternalizedStringRef,
    pub latin1_f1_string_: OptionalInternalizedStringRef,
    pub latin1_f2_string_: OptionalInternalizedStringRef,
    pub latin1_f3_string_: OptionalInternalizedStringRef,
    pub latin1_f4_string_: OptionalInternalizedStringRef,
    pub latin1_f5_string_: OptionalInternalizedStringRef,
    pub latin1_f6_string_: OptionalInternalizedStringRef,
    pub latin1_f7_string_: OptionalInternalizedStringRef,
    pub latin1_f8_string_: OptionalInternalizedStringRef,
    pub latin1_f9_string_: OptionalInternalizedStringRef,
    pub latin1_fa_string_: OptionalInternalizedStringRef,
    pub latin1_fb_string_: OptionalInternalizedStringRef,
    pub latin1_fc_string_: OptionalInternalizedStringRef,
    pub latin1_fd_string_: OptionalInternalizedStringRef,
    pub latin1_fe_string_: OptionalInternalizedStringRef,
    pub latin1_ff_string_: OptionalInternalizedStringRef,
    pub add_string_: OptionalInternalizedStringRef,
    pub AggregateError_string_: OptionalInternalizedStringRef,
    pub alphabet_string_: OptionalInternalizedStringRef,
    pub always_string_: OptionalInternalizedStringRef,
    pub anonymous_string_: OptionalInternalizedStringRef,
    pub apply_string_: OptionalInternalizedStringRef,
    pub Arguments_string_: OptionalInternalizedStringRef,
    pub arguments_string_: OptionalInternalizedStringRef,
    pub arguments_to_string_: OptionalInternalizedStringRef,
    pub Array_string_: OptionalInternalizedStringRef,
    pub array_to_string_: OptionalInternalizedStringRef,
    pub ArrayBuffer_string_: OptionalInternalizedStringRef,
    pub ArrayIterator_string_: OptionalInternalizedStringRef,
    pub as_string_: OptionalInternalizedStringRef,
    pub assert_string_: OptionalInternalizedStringRef,
    pub async_string_: OptionalInternalizedStringRef,
    pub auto_string_: OptionalInternalizedStringRef,
    pub BigInt64Array_string_: OptionalInternalizedStringRef,
    pub BigInt_string_: OptionalInternalizedStringRef,
    pub bigint_string_: OptionalInternalizedStringRef,
    pub BigUint64Array_string_: OptionalInternalizedStringRef,
    pub bind_string_: OptionalInternalizedStringRef,
    pub blank_string_: OptionalInternalizedStringRef,
    pub Boolean_string_: OptionalInternalizedStringRef,
    pub boolean_string_: OptionalInternalizedStringRef,
    pub boolean_to_string_: OptionalInternalizedStringRef,
    pub bound__string_: OptionalInternalizedStringRef,
    pub buffer_string_: OptionalInternalizedStringRef,
    pub byte_length_string_: OptionalInternalizedStringRef,
    pub byte_offset_string_: OptionalInternalizedStringRef,
    pub calendar_string_: OptionalInternalizedStringRef,
    pub calendarId_string_: OptionalInternalizedStringRef,
    pub calendarName_string_: OptionalInternalizedStringRef,
    pub callee_string_: OptionalInternalizedStringRef,
    pub caller_string_: OptionalInternalizedStringRef,
    pub cause_string_: OptionalInternalizedStringRef,
    pub character_string_: OptionalInternalizedStringRef,
    pub code_string_: OptionalInternalizedStringRef,
    pub column_string_: OptionalInternalizedStringRef,
    pub CompileError_string_: OptionalInternalizedStringRef,
    pub computed_string_: OptionalInternalizedStringRef,
    pub conjunction_string_: OptionalInternalizedStringRef,
    pub console_string_: OptionalInternalizedStringRef,
    pub constrain_string_: OptionalInternalizedStringRef,
    pub construct_string_: OptionalInternalizedStringRef,
    pub current_string_: OptionalInternalizedStringRef,
    pub Date_string_: OptionalInternalizedStringRef,
    pub date_to_string_: OptionalInternalizedStringRef,
    pub dateAdd_string_: OptionalInternalizedStringRef,
    pub dateFromFields_string_: OptionalInternalizedStringRef,
    pub dateUntil_string_: OptionalInternalizedStringRef,
    pub day_string_: OptionalInternalizedStringRef,
    pub dayOfWeek_string_: OptionalInternalizedStringRef,
    pub dayOfYear_string_: OptionalInternalizedStringRef,
    pub days_string_: OptionalInternalizedStringRef,
    pub daysInMonth_string_: OptionalInternalizedStringRef,
    pub daysInWeek_string_: OptionalInternalizedStringRef,
    pub daysInYear_string_: OptionalInternalizedStringRef,
    pub default_string_: OptionalInternalizedStringRef,
    pub defer_string_: OptionalInternalizedStringRef,
    pub Deferred_Module_string_: OptionalInternalizedStringRef,
    pub defineProperty_string_: OptionalInternalizedStringRef,
    pub deleteProperty_string_: OptionalInternalizedStringRef,
    pub detached_string_: OptionalInternalizedStringRef,
    pub direction_string_: OptionalInternalizedStringRef,
    pub disambiguation_string_: OptionalInternalizedStringRef,
    pub disjunction_string_: OptionalInternalizedStringRef,
    pub disposed_string_: OptionalInternalizedStringRef,
    pub done_string_: OptionalInternalizedStringRef,
    pub dot_brand_string_: OptionalInternalizedStringRef,
    pub dot_catch_string_: OptionalInternalizedStringRef,
    pub dot_default_string_: OptionalInternalizedStringRef,
    pub dot_for_string_: OptionalInternalizedStringRef,
    pub dot_generator_object_string_: OptionalInternalizedStringRef,
    pub dot_home_object_string_: OptionalInternalizedStringRef,
    pub dot_new_target_string_: OptionalInternalizedStringRef,
    pub dot_repl_result_string_: OptionalInternalizedStringRef,
    pub dot_result_string_: OptionalInternalizedStringRef,
    pub dot_static_home_object_string_: OptionalInternalizedStringRef,
    pub dot_switch_tag_string_: OptionalInternalizedStringRef,
    pub dot_this_function_string_: OptionalInternalizedStringRef,
    pub dotAll_string_: OptionalInternalizedStringRef,
    pub element_string_: OptionalInternalizedStringRef,
    pub epochMilliseconds_string_: OptionalInternalizedStringRef,
    pub epochNanoseconds_string_: OptionalInternalizedStringRef,
    pub era_string_: OptionalInternalizedStringRef,
    pub eraYear_string_: OptionalInternalizedStringRef,
    pub Error_string_: OptionalInternalizedStringRef,
    pub error_string_: OptionalInternalizedStringRef,
    pub error_to_string_: OptionalInternalizedStringRef,
    pub errors_string_: OptionalInternalizedStringRef,
    pub eval_string_: OptionalInternalizedStringRef,
    pub EvalError_string_: OptionalInternalizedStringRef,
    pub exception_string_: OptionalInternalizedStringRef,
    pub exec_string_: OptionalInternalizedStringRef,
    pub false_string_: OptionalInternalizedStringRef,
    pub fields_string_: OptionalInternalizedStringRef,
    pub FinalizationRegistry_string_: OptionalInternalizedStringRef,
    pub flags_string_: OptionalInternalizedStringRef,
    pub Float16Array_string_: OptionalInternalizedStringRef,
    pub Float32Array_string_: OptionalInternalizedStringRef,
    pub Float64Array_string_: OptionalInternalizedStringRef,
    pub fractionalSecondDigits_string_: OptionalInternalizedStringRef,
    pub from_string_: OptionalInternalizedStringRef,
    pub function_native_code_string_: OptionalInternalizedStringRef,
    pub Function_prototype_apply_string_: OptionalInternalizedStringRef,
    pub Function_prototype_call_string_: OptionalInternalizedStringRef,
    pub Function_string_: OptionalInternalizedStringRef,
    pub function_string_: OptionalInternalizedStringRef,
    pub function_to_string_: OptionalInternalizedStringRef,
    pub Generator_string_: OptionalInternalizedStringRef,
    pub get_space_string_: OptionalInternalizedStringRef,
    pub get_string_: OptionalInternalizedStringRef,
    pub getOffsetNanosecondsFor_string_: OptionalInternalizedStringRef,
    pub getOwnPropertyDescriptor_string_: OptionalInternalizedStringRef,
    pub getPossibleInstantsFor_string_: OptionalInternalizedStringRef,
    pub getPrototypeOf_string_: OptionalInternalizedStringRef,
    pub getTimeZoneTransition_string_: OptionalInternalizedStringRef,
    pub global_string_: OptionalInternalizedStringRef,
    pub globalThis_string_: OptionalInternalizedStringRef,
    pub groups_string_: OptionalInternalizedStringRef,
    pub growable_string_: OptionalInternalizedStringRef,
    pub has_string_: OptionalInternalizedStringRef,
    pub hasIndices_string_: OptionalInternalizedStringRef,
    pub hour_string_: OptionalInternalizedStringRef,
    pub hours_string_: OptionalInternalizedStringRef,
    pub hoursInDay_string_: OptionalInternalizedStringRef,
    pub id_string_: OptionalInternalizedStringRef,
    pub ignoreCase_string_: OptionalInternalizedStringRef,
    pub illegal_access_string_: OptionalInternalizedStringRef,
    pub illegal_argument_string_: OptionalInternalizedStringRef,
    pub immutable_string_: OptionalInternalizedStringRef,
    pub index_string_: OptionalInternalizedStringRef,
    pub indices_string_: OptionalInternalizedStringRef,
    pub Infinity_string_: OptionalInternalizedStringRef,
    pub infinity_string_: OptionalInternalizedStringRef,
    pub inLeapYear_string_: OptionalInternalizedStringRef,
    pub input_string_: OptionalInternalizedStringRef,
    pub instance_members_initializer_string_: OptionalInternalizedStringRef,
    pub Int16Array_string_: OptionalInternalizedStringRef,
    pub Int32Array_string_: OptionalInternalizedStringRef,
    pub Int8Array_string_: OptionalInternalizedStringRef,
    pub isExtensible_string_: OptionalInternalizedStringRef,
    pub iso8601_string_: OptionalInternalizedStringRef,
    pub isoDay_string_: OptionalInternalizedStringRef,
    pub isoHour_string_: OptionalInternalizedStringRef,
    pub isoMicrosecond_string_: OptionalInternalizedStringRef,
    pub isoMillisecond_string_: OptionalInternalizedStringRef,
    pub isoMinute_string_: OptionalInternalizedStringRef,
    pub isoMonth_string_: OptionalInternalizedStringRef,
    pub isoNanosecond_string_: OptionalInternalizedStringRef,
    pub isoSecond_string_: OptionalInternalizedStringRef,
    pub isoYear_string_: OptionalInternalizedStringRef,
    pub Iterator_string_: OptionalInternalizedStringRef,
    pub jsMemoryEstimate_string_: OptionalInternalizedStringRef,
    pub jsMemoryRange_string_: OptionalInternalizedStringRef,
    pub keys_string_: OptionalInternalizedStringRef,
    pub largestUnit_string_: OptionalInternalizedStringRef,
    pub last_chunk_handling_string_: OptionalInternalizedStringRef,
    pub lastIndex_string_: OptionalInternalizedStringRef,
    pub let_string_: OptionalInternalizedStringRef,
    pub line_string_: OptionalInternalizedStringRef,
    pub linear_string_: OptionalInternalizedStringRef,
    pub LinkError_string_: OptionalInternalizedStringRef,
    pub long_string_: OptionalInternalizedStringRef,
    pub Map_string_: OptionalInternalizedStringRef,
    pub MapIterator_string_: OptionalInternalizedStringRef,
    pub max_byte_length_string_: OptionalInternalizedStringRef,
    pub medium_string_: OptionalInternalizedStringRef,
    pub mergeFields_string_: OptionalInternalizedStringRef,
    pub message_string_: OptionalInternalizedStringRef,
    pub meta_string_: OptionalInternalizedStringRef,
    pub microsecond_string_: OptionalInternalizedStringRef,
    pub microseconds_string_: OptionalInternalizedStringRef,
    pub millisecond_string_: OptionalInternalizedStringRef,
    pub milliseconds_string_: OptionalInternalizedStringRef,
    pub minus_Infinity_string_: OptionalInternalizedStringRef,
    pub minute_string_: OptionalInternalizedStringRef,
    pub minutes_string_: OptionalInternalizedStringRef,
    pub Module_string_: OptionalInternalizedStringRef,
    pub month_string_: OptionalInternalizedStringRef,
    pub monthCode_string_: OptionalInternalizedStringRef,
    pub monthDayFromFields_string_: OptionalInternalizedStringRef,
    pub months_string_: OptionalInternalizedStringRef,
    pub monthsInYear_string_: OptionalInternalizedStringRef,
    pub multiline_string_: OptionalInternalizedStringRef,
    pub NaN_string_: OptionalInternalizedStringRef,
    pub nanosecond_string_: OptionalInternalizedStringRef,
    pub nanoseconds_string_: OptionalInternalizedStringRef,
    pub narrow_string_: OptionalInternalizedStringRef,
    pub native_string_: OptionalInternalizedStringRef,
    pub NFC_string_: OptionalInternalizedStringRef,
    pub NFD_string_: OptionalInternalizedStringRef,
    pub NFKC_string_: OptionalInternalizedStringRef,
    pub NFKD_string_: OptionalInternalizedStringRef,
    pub not_equal_string_: OptionalInternalizedStringRef,
    pub null_string_: OptionalInternalizedStringRef,
    pub null_to_string_: OptionalInternalizedStringRef,
    pub Number_string_: OptionalInternalizedStringRef,
    pub number_string_: OptionalInternalizedStringRef,
    pub number_to_string_: OptionalInternalizedStringRef,
    pub Object_prototype_string_: OptionalInternalizedStringRef,
    pub Object_string_: OptionalInternalizedStringRef,
    pub object_string_: OptionalInternalizedStringRef,
    pub object_to_string_: OptionalInternalizedStringRef,
    pub offset_string_: OptionalInternalizedStringRef,
    pub offsetNanoseconds_string_: OptionalInternalizedStringRef,
    pub ok_string_: OptionalInternalizedStringRef,
    pub other_string_: OptionalInternalizedStringRef,
    pub overflow_string_: OptionalInternalizedStringRef,
    pub ownKeys_string_: OptionalInternalizedStringRef,
    pub percent_string_: OptionalInternalizedStringRef,
    pub plainDate_string_: OptionalInternalizedStringRef,
    pub plainTime_string_: OptionalInternalizedStringRef,
    pub position_string_: OptionalInternalizedStringRef,
    pub preventExtensions_string_: OptionalInternalizedStringRef,
    pub private_constructor_string_: OptionalInternalizedStringRef,
    pub Promise_string_: OptionalInternalizedStringRef,
    pub promise_string_: OptionalInternalizedStringRef,
    pub proto_string_: OptionalInternalizedStringRef,
    pub proxy_string_: OptionalInternalizedStringRef,
    pub Proxy_string_: OptionalInternalizedStringRef,
    pub query_colon_string_: OptionalInternalizedStringRef,
    pub RangeError_string_: OptionalInternalizedStringRef,
    pub raw_json_string_: OptionalInternalizedStringRef,
    pub raw_string_: OptionalInternalizedStringRef,
    pub read_string_: OptionalInternalizedStringRef,
    pub ReferenceError_string_: OptionalInternalizedStringRef,
    pub ReflectGet_string_: OptionalInternalizedStringRef,
    pub ReflectHas_string_: OptionalInternalizedStringRef,
    pub RegExp_string_: OptionalInternalizedStringRef,
    pub regexp_to_string_: OptionalInternalizedStringRef,
    pub reject_string_: OptionalInternalizedStringRef,
    pub relativeTo_string_: OptionalInternalizedStringRef,
    pub resizable_string_: OptionalInternalizedStringRef,
    pub ResizableArrayBuffer_string_: OptionalInternalizedStringRef,
    pub return_string_: OptionalInternalizedStringRef,
    pub revoke_string_: OptionalInternalizedStringRef,
    pub roundingIncrement_string_: OptionalInternalizedStringRef,
    pub roundingMode_string_: OptionalInternalizedStringRef,
    pub RuntimeError_string_: OptionalInternalizedStringRef,
    pub Script_string_: OptionalInternalizedStringRef,
    pub script_string_: OptionalInternalizedStringRef,
    pub second_string_: OptionalInternalizedStringRef,
    pub seconds_string_: OptionalInternalizedStringRef,
    pub sentence_string_: OptionalInternalizedStringRef,
    pub set_space_string_: OptionalInternalizedStringRef,
    pub Set_string_: OptionalInternalizedStringRef,
    pub set_string_: OptionalInternalizedStringRef,
    pub SetIterator_string_: OptionalInternalizedStringRef,
    pub setPrototypeOf_string_: OptionalInternalizedStringRef,
    pub ShadowRealm_string_: OptionalInternalizedStringRef,
    pub SharedArrayBuffer_string_: OptionalInternalizedStringRef,
    pub short_string_: OptionalInternalizedStringRef,
    pub sign_string_: OptionalInternalizedStringRef,
    pub size_string_: OptionalInternalizedStringRef,
    pub smallestUnit_string_: OptionalInternalizedStringRef,
    pub source_string_: OptionalInternalizedStringRef,
    pub sourceText_string_: OptionalInternalizedStringRef,
    pub stack_string_: OptionalInternalizedStringRef,
    pub stackTraceLimit_string_: OptionalInternalizedStringRef,
    pub static_initializer_string_: OptionalInternalizedStringRef,
    pub sticky_string_: OptionalInternalizedStringRef,
    pub String_string_: OptionalInternalizedStringRef,
    pub string_string_: OptionalInternalizedStringRef,
    pub string_to_string_: OptionalInternalizedStringRef,
    pub suppressed_string_: OptionalInternalizedStringRef,
    pub SuppressedError_string_: OptionalInternalizedStringRef,
    pub SuspendError_string_: OptionalInternalizedStringRef,
    pub Symbol_iterator_string_: OptionalInternalizedStringRef,
    pub Symbol_match_all_string_: OptionalInternalizedStringRef,
    pub Symbol_replace_string_: OptionalInternalizedStringRef,
    pub symbol_species_string_: OptionalInternalizedStringRef,
    pub Symbol_species_string_: OptionalInternalizedStringRef,
    pub Symbol_split_string_: OptionalInternalizedStringRef,
    pub Symbol_string_: OptionalInternalizedStringRef,
    pub symbol_string_: OptionalInternalizedStringRef,
    pub SyntaxError_string_: OptionalInternalizedStringRef,
    pub target_string_: OptionalInternalizedStringRef,
    pub this_string_: OptionalInternalizedStringRef,
    pub throw_string_: OptionalInternalizedStringRef,
    pub timed_out_string_: OptionalInternalizedStringRef,
    pub timeZone_string_: OptionalInternalizedStringRef,
    pub timeZoneId_string_: OptionalInternalizedStringRef,
    pub timeZoneName_string_: OptionalInternalizedStringRef,
    pub toJSON_string_: OptionalInternalizedStringRef,
    pub toString_string_: OptionalInternalizedStringRef,
    pub total_string_: OptionalInternalizedStringRef,
    pub true_string_: OptionalInternalizedStringRef,
    pub TypedArrayLength_string_: OptionalInternalizedStringRef,
    pub TypeError_string_: OptionalInternalizedStringRef,
    pub Uint16Array_string_: OptionalInternalizedStringRef,
    pub Uint32Array_string_: OptionalInternalizedStringRef,
    pub Uint8Array_string_: OptionalInternalizedStringRef,
    pub Uint8ClampedArray_string_: OptionalInternalizedStringRef,
    pub undefined_string_: OptionalInternalizedStringRef,
    pub undefined_to_string_: OptionalInternalizedStringRef,
    pub unicode_string_: OptionalInternalizedStringRef,
    pub unicodeSets_string_: OptionalInternalizedStringRef,
    pub unit_string_: OptionalInternalizedStringRef,
    pub URIError_string_: OptionalInternalizedStringRef,
    pub UTC_string_: OptionalInternalizedStringRef,
    pub WeakMap_string_: OptionalInternalizedStringRef,
    pub WeakRef_string_: OptionalInternalizedStringRef,
    pub WeakSet_string_: OptionalInternalizedStringRef,
    pub WebAssemblyException_string_: OptionalInternalizedStringRef,
    pub WebAssemblyModule_string_: OptionalInternalizedStringRef,
    pub week_string_: OptionalInternalizedStringRef,
    pub weekOfYear_string_: OptionalInternalizedStringRef,
    pub weeks_string_: OptionalInternalizedStringRef,
    pub with_string_: OptionalInternalizedStringRef,
    pub word_string_: OptionalInternalizedStringRef,
    pub written_string_: OptionalInternalizedStringRef,
    pub year_string_: OptionalInternalizedStringRef,
    pub yearMonthFromFields_string_: OptionalInternalizedStringRef,
    pub yearOfWeek_string_: OptionalInternalizedStringRef,
    pub years_string_: OptionalInternalizedStringRef,
    pub not_mapped_symbol_: OptionalSymbolRef,
    pub uninitialized_symbol_: OptionalSymbolRef,
    pub megamorphic_symbol_: OptionalSymbolRef,
    pub elements_transition_symbol_: OptionalSymbolRef,
    pub mega_dom_symbol_: OptionalSymbolRef,
    pub array_buffer_wasm_memory_symbol_: OptionalSymbolRef,
    pub call_site_info_symbol_: OptionalSymbolRef,
    pub class_fields_symbol_: OptionalSymbolRef,
    pub class_positions_symbol_: OptionalSymbolRef,
    pub detached_symbol_: OptionalSymbolRef,
    pub error_end_pos_symbol_: OptionalSymbolRef,
    pub error_message_symbol_: OptionalSymbolRef,
    pub error_script_symbol_: OptionalSymbolRef,
    pub error_stack_symbol_: OptionalSymbolRef,
    pub error_start_pos_symbol_: OptionalSymbolRef,
    pub frozen_symbol_: OptionalSymbolRef,
    pub interpreter_trampoline_symbol_: OptionalSymbolRef,
    pub native_context_index_symbol_: OptionalSymbolRef,
    pub nonextensible_symbol_: OptionalSymbolRef,
    pub promise_debug_message_symbol_: OptionalSymbolRef,
    pub promise_forwarding_handler_symbol_: OptionalSymbolRef,
    pub promise_handled_by_symbol_: OptionalSymbolRef,
    pub promise_awaited_by_symbol_: OptionalSymbolRef,
    pub regexp_result_regexp_input_symbol_: OptionalSymbolRef,
    pub regexp_result_regexp_last_index_symbol_: OptionalSymbolRef,
    pub sealed_symbol_: OptionalSymbolRef,
    pub template_literal_function_literal_id_symbol_: OptionalSymbolRef,
    pub template_literal_slot_id_symbol_: OptionalSymbolRef,
    pub wasm_cross_instance_call_symbol_: OptionalSymbolRef,
    pub wasm_exception_tag_symbol_: OptionalSymbolRef,
    pub wasm_exception_values_symbol_: OptionalSymbolRef,
    pub wasm_uncatchable_symbol_: OptionalSymbolRef,
    pub wasm_debug_proxy_cache_symbol_: OptionalSymbolRef,
    pub wasm_debug_proxy_names_symbol_: OptionalSymbolRef,
    pub async_iterator_symbol_: OptionalSymbolRef,
    pub intl_fallback_symbol_: OptionalSymbolRef,
    pub match_symbol_: OptionalSymbolRef,
    pub search_symbol_: OptionalSymbolRef,
    pub unscopables_symbol_: OptionalSymbolRef,
    pub dispose_symbol_: OptionalSymbolRef,
    pub async_dispose_symbol_: OptionalSymbolRef,
    pub has_instance_symbol_: OptionalSymbolRef,
    pub to_string_tag_symbol_: OptionalSymbolRef,
    pub promise_fulfill_reaction_job_task_map_: OptionalMapRef,
    pub promise_reject_reaction_job_task_map_: OptionalMapRef,
    pub async_resume_task_map_: OptionalMapRef,
    pub callable_task_map_: OptionalMapRef,
    pub callback_task_map_: OptionalMapRef,
    pub promise_resolve_thenable_job_task_map_: OptionalMapRef,
    pub access_check_info_map_: OptionalMapRef,
    pub accessor_pair_map_: OptionalMapRef,
    pub aliased_arguments_entry_map_: OptionalMapRef,
    pub array_boilerplate_description_map_: OptionalMapRef,
    pub async_generator_request_map_: OptionalMapRef,
    pub break_point_map_: OptionalMapRef,
    pub break_point_info_map_: OptionalMapRef,
    pub bytecode_wrapper_map_: OptionalMapRef,
    pub call_site_info_map_: OptionalMapRef,
    pub class_boilerplate_map_: OptionalMapRef,
    pub class_positions_map_: OptionalMapRef,
    pub code_wrapper_map_: OptionalMapRef,
    pub debug_script_scope_info_map_: OptionalMapRef,
    pub enum_cache_map_: OptionalMapRef,
    pub error_stack_data_map_: OptionalMapRef,
    pub for_in_enumerator_holder_map_: OptionalMapRef,
    pub function_template_rare_data_map_: OptionalMapRef,
    pub module_request_map_: OptionalMapRef,
    pub promise_capability_map_: OptionalMapRef,
    pub promise_reaction_map_: OptionalMapRef,
    pub property_descriptor_object_map_: OptionalMapRef,
    pub prototype_info_map_: OptionalMapRef,
    pub prototype_shared_closure_info_map_: OptionalMapRef,
    pub regexp_boilerplate_description_map_: OptionalMapRef,
    pub regexp_data_wrapper_map_: OptionalMapRef,
    pub script_map_: OptionalMapRef,
    pub script_or_module_map_: OptionalMapRef,
    pub module_info_entry_map_: OptionalMapRef,
    pub stack_frame_info_map_: OptionalMapRef,
    pub stack_trace_info_map_: OptionalMapRef,
    pub template_object_description_map_: OptionalMapRef,
    pub tuple2_map_: OptionalMapRef,
    pub wasm_exception_tag_map_: OptionalMapRef,
    pub allocation_site_map_: OptionalMapRef,
    pub constructor_string_: OptionalInternalizedStringRef,
    pub next_string_: OptionalInternalizedStringRef,
    pub resolve_string_: OptionalInternalizedStringRef,
    pub then_string_: OptionalInternalizedStringRef,
    pub valueOf_string_: OptionalInternalizedStringRef,
    pub iterator_symbol_: OptionalSymbolRef,
    pub match_all_symbol_: OptionalSymbolRef,
    pub replace_symbol_: OptionalSymbolRef,
    pub species_symbol_: OptionalSymbolRef,
    pub split_symbol_: OptionalSymbolRef,
    pub to_primitive_symbol_: OptionalSymbolRef,
    pub is_concat_spreadable_symbol_: OptionalSymbolRef,
    pub load_handler1_map_: OptionalMapRef,
    pub load_handler2_map_: OptionalMapRef,
    pub load_handler3_map_: OptionalMapRef,
    pub load_handler4_map_: OptionalMapRef,
    pub load_handler5_map_: OptionalMapRef,
    pub store_handler0_map_: OptionalMapRef,
    pub store_handler1_map_: OptionalMapRef,
    pub store_handler2_map_: OptionalMapRef,
    pub store_handler3_map_: OptionalMapRef,
    pub external_map_: OptionalMapRef,
    pub message_object_map_: OptionalMapRef,
    pub cpp_heap_external_map_: OptionalMapRef,
    pub cpp_gc_managed_base_map_: OptionalMapRef,
    pub dependencies_: *mut CompilationDependencies,
    // The MapUpdater mutex is used in recursive patterns; for example,
    // ComputePropertyAccessInfo may call itself recursively. Thus we need to
    // emulate a recursive mutex, which we do by checking if this heap broker
    // instance already holds the mutex when a lock is requested. This field
    // holds the locking depth, i.e. how many times the mutex has been
    // recursively locked. Only the outermost locker actually locks underneath.
    pub map_updater_mutex_depth_: i32,
    // Likewise for boilerplate migrations.
    pub boilerplate_migration_mutex_depth_: i32,
}

impl JSHeapBroker {
    // For use only in tests, sets default values for some arguments. Avoids
    // churn when new flags are added.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, broker_zone: *mut Zone) {
        Self::ctor_bool(
            this,
            isolate,
            broker_zone,
            (*v8_flags.p()).trace_heap_broker.to_bool(),
            code_kind::TURBOFAN_JS,
        );
    }

    // The compilation target's native context. We need the setter because at
    // broker construction time we don't yet have the canonical handle.
    #[inline]
    pub unsafe fn target_native_context(this: *const Self) -> NativeContextRef {
        (*this).target_native_context_.value()
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn tracing_enabled(this: *const Self) -> bool { (*this).tracing_enabled_ }

    #[inline]
    pub unsafe fn feedback_nexus_config(this: *const Self) -> NexusConfig {
        if Self::IsMainThread(this) {
            NexusConfig::FromMainThread(Self::isolate(this))
        } else {
            NexusConfig::FromBackgroundThread(Self::isolate(this), LocalIsolate::heap(Self::local_isolate(this)))
        }
    }
}

pub type JSHeapBroker_BrokerMode = u32;
impl JSHeapBroker {
    pub const kDisabled: JSHeapBroker_BrokerMode = 0;
    pub const kSerializing: JSHeapBroker_BrokerMode = 1;
    pub const kSerialized: JSHeapBroker_BrokerMode = 2;
    pub const kRetired: JSHeapBroker_BrokerMode = 3;

    #[inline]
    pub unsafe fn mode(this: *const Self) -> JSHeapBroker_BrokerMode { (*this).mode_ }

    // Attaches the canonical handles map from the compilation info to the broker.
    // Ownership of the map remains in the compilation info.
    #[inline]
    pub unsafe fn AttachCompilationInfo_OptimizedCompilationInfo(this: *mut Self, info: *mut OptimizedCompilationInfo) {
        Self::set_canonical_handles(this, OptimizedCompilationInfo::canonical_handles(info));
    }

    #[inline]
    pub unsafe fn AttachCompilationInfo_MaglevCompilationInfo(this: *mut Self, info: *mut MaglevCompilationInfo) {
        Self::set_canonical_handles(this, MaglevCompilationInfo::canonical_handles(info));
    }

    #[inline]
    pub unsafe fn DetachCanonicalHandles_OptimizedCompilationInfo(
        this: *mut Self,
        info: *mut OptimizedCompilationInfo,
    ) {
        Self::set_canonical_handles(this, std::ptr::null_mut::<CanonicalHandlesMap>());
        {
            let mut canonical_handles = OptimizedCompilationInfo::DetachCanonicalHandles(info);
            let _canonical_handles = rt::guard(&raw mut canonical_handles);
            if canonical_handles.to_bool() {
                CanonicalHandlesMap::Clear(canonical_handles.op_arrow());
            }
        }
    }

    #[inline]
    pub unsafe fn DetachCanonicalHandles_MaglevCompilationInfo(this: *mut Self, info: *mut MaglevCompilationInfo) {
        Self::set_canonical_handles(this, std::ptr::null_mut::<CanonicalHandlesMap>());
        {
            let mut canonical_handles = MaglevCompilationInfo::DetachCanonicalHandles(info);
            let _canonical_handles = rt::guard(&raw mut canonical_handles);
            if canonical_handles.to_bool() {
                CanonicalHandlesMap::Clear(canonical_handles.op_arrow());
            }
        }
    }

    #[inline]
    pub unsafe fn GetOrCreateData_HeapObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::GetOrCreateData(
            this,
            Handle_Object::new_HeapObject(Self::CanonicalPersistentHandle_HeapObject_Tagged_HeapObject(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn GetOrCreateData_Map(
        this: *mut Self,
        object: Tagged_Map,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::GetOrCreateData(this, Handle_Object::new_Map(Self::CanonicalPersistentHandle_Map(this, object)), flags)
    }

    #[inline]
    pub unsafe fn GetOrCreateData_Object(
        this: *mut Self,
        object: Tagged_Object,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::GetOrCreateData(this, Self::CanonicalPersistentHandle_Object_Tagged_Object(this, object), flags)
    }

    #[inline]
    pub unsafe fn GetOrCreateData_eb42(
        this: *mut Self,
        object: Tagged_5e7b,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::GetOrCreateData(this, Handle_Object::new_7b13(Self::CanonicalPersistentHandle_1bbd(this, object)), flags)
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_AllocationSite(
        this: *mut Self,
        object: Tagged_AllocationSite,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_AllocationSite(Self::CanonicalPersistentHandle_AllocationSite(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_BytecodeArray(
        this: *mut Self,
        object: Tagged_BytecodeArray,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_BytecodeArray(Self::CanonicalPersistentHandle_BytecodeArray(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Cell(
        this: *mut Self,
        object: Tagged_Cell,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_Cell(Self::CanonicalPersistentHandle_Cell(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_ClosureFeedbackCellArray(
        this: *mut Self,
        object: Tagged_ClosureFeedbackCellArray,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_ClosureFeedbackCellArray(Self::CanonicalPersistentHandle_ClosureFeedbackCellArray(
                this, object,
            )),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Code(
        this: *mut Self,
        object: Tagged_Code,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_Code(Self::CanonicalPersistentHandle_Code(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Context(
        this: *mut Self,
        object: Tagged_Context,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_Context(Self::CanonicalPersistentHandle_Context(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_DescriptorArray(
        this: *mut Self,
        object: Tagged_DescriptorArray,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_DescriptorArray(Self::CanonicalPersistentHandle_DescriptorArray(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_FeedbackCell(
        this: *mut Self,
        object: Tagged_FeedbackCell,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_FeedbackCell(Self::CanonicalPersistentHandle_FeedbackCell(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_FixedArray(
        this: *mut Self,
        object: Tagged_FixedArray,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_FixedArray(Self::CanonicalPersistentHandle_FixedArray(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_FixedArrayBase(
        this: *mut Self,
        object: Tagged_FixedArrayBase,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_FixedArrayBase(Self::CanonicalPersistentHandle_FixedArrayBase(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_FunctionTemplateInfo(
        this: *mut Self,
        object: Tagged_FunctionTemplateInfo,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_FunctionTemplateInfo(Self::CanonicalPersistentHandle_FunctionTemplateInfo(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_HeapObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_HeapObject(Self::CanonicalPersistentHandle_HeapObject_Tagged_HeapObject(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_InternalizedString(
        this: *mut Self,
        object: Tagged_InternalizedString,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_InternalizedString(Self::CanonicalPersistentHandle_InternalizedString(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_JSArray(
        this: *mut Self,
        object: Tagged_JSArray,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_JSArray(Self::CanonicalPersistentHandle_JSArray(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_JSFunction(
        this: *mut Self,
        object: Tagged_JSFunction,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_JSFunction(Self::CanonicalPersistentHandle_JSFunction_Tagged_JSFunction(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_JSGlobalObject(
        this: *mut Self,
        object: Tagged_JSGlobalObject,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_JSGlobalObject(Self::CanonicalPersistentHandle_JSGlobalObject(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_JSGlobalProxy(
        this: *mut Self,
        object: Tagged_JSGlobalProxy,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_JSGlobalProxy(Self::CanonicalPersistentHandle_JSGlobalProxy(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_JSObject(
        this: *mut Self,
        object: Tagged_JSObject,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_JSObject(Self::CanonicalPersistentHandle_JSObject_Tagged_JSObject(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Map(
        this: *mut Self,
        object: Tagged_Map,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(this, Handle_Object::new_Map(Self::CanonicalPersistentHandle_Map(this, object)), flags)
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Name(
        this: *mut Self,
        object: Tagged_Name,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_Name(Self::CanonicalPersistentHandle_Name_Tagged_Name(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_NativeContext(
        this: *mut Self,
        object: Tagged_NativeContext,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_NativeContext(Self::CanonicalPersistentHandle_NativeContext(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Object(
        this: *mut Self,
        object: Tagged_Object,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(this, Self::CanonicalPersistentHandle_Object_Tagged_Object(this, object), flags)
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_PropertyCell(
        this: *mut Self,
        object: Tagged_PropertyCell,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_PropertyCell(Self::CanonicalPersistentHandle_PropertyCell(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_RegExpBoilerplateDescription(
        this: *mut Self,
        object: Tagged_RegExpBoilerplateDescription,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_RegExpBoilerplateDescription(
                Self::CanonicalPersistentHandle_RegExpBoilerplateDescription(this, object),
            ),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_ScopeInfo(
        this: *mut Self,
        object: Tagged_ScopeInfo,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_ScopeInfo(Self::CanonicalPersistentHandle_ScopeInfo_Tagged_ScopeInfo(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_ScriptContextTable(
        this: *mut Self,
        object: Tagged_ScriptContextTable,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_ScriptContextTable(Self::CanonicalPersistentHandle_ScriptContextTable(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_SharedFunctionInfo(
        this: *mut Self,
        object: Tagged_SharedFunctionInfo,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_SharedFunctionInfo(
                Self::CanonicalPersistentHandle_SharedFunctionInfo_Tagged_SharedFunctionInfo(this, object),
            ),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Smi(
        this: *mut Self,
        object: Tagged_Smi,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(this, Handle_Object::new_Smi(Self::CanonicalPersistentHandle_Smi(this, object)), flags)
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_String_(
        this: *mut Self,
        object: Tagged_String_,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_String_(Self::CanonicalPersistentHandle_String__Tagged_String_(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_JSCallable(
        this: *mut Self,
        object: Tagged_JSCallable,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_JSCallable(Self::CanonicalPersistentHandle_JSCallable(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_JSPrototype(
        this: *mut Self,
        object: Tagged_JSPrototype,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_JSPrototype(Self::CanonicalPersistentHandle_JSPrototype(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Union_Smi_AllocationSite(
        this: *mut Self,
        object: Tagged_Union_Smi_AllocationSite,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_Union_Smi_AllocationSite(Self::CanonicalPersistentHandle_Union_Smi_AllocationSite(
                this, object,
            )),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_24b4(
        this: *mut Self,
        object: Tagged_accb,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_1f33(Self::CanonicalPersistentHandle_48fd(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_JSAny(
        this: *mut Self,
        object: Tagged_JSAny,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_JSAny(Self::CanonicalPersistentHandle_JSAny(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Number(
        this: *mut Self,
        object: Tagged_Number,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_Number(Self::CanonicalPersistentHandle_Number(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_1283(
        this: *mut Self,
        object: Tagged_1f9b,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_3ca9(Self::CanonicalPersistentHandle_db55(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Union_TheHole_JSObject(
        this: *mut Self,
        object: Tagged_Union_TheHole_JSObject,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_Union_TheHole_JSObject(Self::CanonicalPersistentHandle_Union_TheHole_JSObject(
                this, object,
            )),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_a3ee(
        this: *mut Self,
        object: Tagged_69f1,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_e098(Self::CanonicalPersistentHandle_6e65(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_WeakHomomorphicFixedArray(
        this: *mut Self,
        object: Tagged_WeakHomomorphicFixedArray,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle_Object::new_WeakHomomorphicFixedArray(Self::CanonicalPersistentHandle_WeakHomomorphicFixedArray(
                this, object,
            )),
            flags,
        )
    }

    #[inline]
    pub unsafe fn IsMainThread(this: *const Self) -> bool {
        Self::local_isolate(this).is_null() || LocalIsolate::is_main_thread(Self::local_isolate(this))
    }

    #[inline]
    pub unsafe fn local_isolate(this: *const Self) -> *mut LocalIsolate { (*this).local_isolate_ }

    // TODO(jgruber): Consider always having local_isolate_ set to a real value.
    // This seems not entirely trivial since we currently reset local_isolate_ to
    // nullptr at some point in the JSHeapBroker lifecycle.
    #[inline]
    pub unsafe fn local_isolate_or_isolate(this: *const Self) -> *mut LocalIsolate {
        if !Self::local_isolate(this).is_null() {
            Self::local_isolate(this)
        } else {
            Isolate::AsLocalIsolate(Self::isolate(this))
        }
    }

    // Return the corresponding canonical persistent handle for {object}. Create
    // one if it does not exist.
    // If a local isolate is attached, we can create the persistent handle through
    // it. This commonly happens during the Execute phase.
    // If we don't, that means we are calling this method from serialization. If
    // that happens, we should be inside a persistent handle scope. Then, we would
    // just use the regular handle creation.
    #[inline]
    pub unsafe fn CanonicalPersistentHandle_AllocationSite(
        this: *mut Self,
        object: Tagged_AllocationSite,
    ) -> Handle_AllocationSite {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_AllocationSite_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_AllocationSite::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_AllocationSite::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_AllocationSite(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_AllocationSite::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_ArrayBoilerplateDescription_Tagged_ArrayBoilerplateDescription(
        this: *mut Self,
        object: Tagged_ArrayBoilerplateDescription,
    ) -> Handle_ArrayBoilerplateDescription {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_bf00(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_ArrayBoilerplateDescription::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_ArrayBoilerplateDescription::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_ArrayBoilerplateDescription(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_ArrayBoilerplateDescription::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_BytecodeArray(
        this: *mut Self,
        object: Tagged_BytecodeArray,
    ) -> Handle_BytecodeArray {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_BytecodeArray_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_BytecodeArray::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_BytecodeArray::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_BytecodeArray(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_BytecodeArray::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Cell(this: *mut Self, object: Tagged_Cell) -> Handle_Cell {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Cell_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Cell::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_Cell::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_Cell(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_Cell::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_ClosureFeedbackCellArray(
        this: *mut Self,
        object: Tagged_ClosureFeedbackCellArray,
    ) -> Handle_ClosureFeedbackCellArray {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_437e(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_ClosureFeedbackCellArray::new(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_ClosureFeedbackCellArray::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_ClosureFeedbackCellArray(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_ClosureFeedbackCellArray::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Code(this: *mut Self, object: Tagged_Code) -> Handle_Code {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Code_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Code::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_Code::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_Code(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_Code::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Context(this: *mut Self, object: Tagged_Context) -> Handle_Context {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Context_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Context::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_Context::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_Context(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_Context::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_DescriptorArray(
        this: *mut Self,
        object: Tagged_DescriptorArray,
    ) -> Handle_DescriptorArray {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_206a(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_DescriptorArray::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_DescriptorArray::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_DescriptorArray(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_DescriptorArray::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_FeedbackCell(
        this: *mut Self,
        object: Tagged_FeedbackCell,
    ) -> Handle_FeedbackCell {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_FeedbackCell_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_FeedbackCell::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_FeedbackCell::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_FeedbackCell(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_FeedbackCell::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_FieldType(this: *mut Self, object: Tagged_FieldType) -> Handle_FieldType {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_FieldType_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_FieldType::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle_FieldType::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_FieldType(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object.base);
        }
        Handle_FieldType::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_FixedArray(
        this: *mut Self,
        object: Tagged_FixedArray,
    ) -> Handle_FixedArray {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_FixedArray_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_FixedArray::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_FixedArray::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_FixedArray(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_FixedArray::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_FixedArrayBase(
        this: *mut Self,
        object: Tagged_FixedArrayBase,
    ) -> Handle_FixedArrayBase {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_FixedArrayBase_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_FixedArrayBase::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_FixedArrayBase::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_FixedArrayBase(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_FixedArrayBase::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_FunctionTemplateInfo(
        this: *mut Self,
        object: Tagged_FunctionTemplateInfo,
    ) -> Handle_FunctionTemplateInfo {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_8e60(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_FunctionTemplateInfo::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_FunctionTemplateInfo::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_FunctionTemplateInfo(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_FunctionTemplateInfo::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_HeapNumber_Tagged_HeapNumber(
        this: *mut Self,
        object: Tagged_HeapNumber,
    ) -> Handle_HeapNumber {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_HeapNumber_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_HeapNumber::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_HeapNumber::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_HeapNumber(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_HeapNumber::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_HeapObject_Tagged_HeapObject(
        this: *mut Self,
        object: Tagged_HeapObject,
    ) -> Handle_HeapObject {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_HeapObject_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_HeapObject::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base),
        );
        if find_result.already_exists {
            return Handle_HeapObject::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_HeapObject(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base));
        }
        Handle_HeapObject::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_InternalizedString(
        this: *mut Self,
        object: Tagged_InternalizedString,
    ) -> Handle_InternalizedString {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_d00d(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_InternalizedString::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_InternalizedString::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_InternalizedString(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_InternalizedString::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSArray(this: *mut Self, object: Tagged_JSArray) -> Handle_JSArray {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_JSArray_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSArray::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_JSArray::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSArray(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_JSArray::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSFunction_Tagged_JSFunction(
        this: *mut Self,
        object: Tagged_JSFunction,
    ) -> Handle_JSFunction {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_JSFunction_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSFunction::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_JSFunction::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSFunction(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_JSFunction::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSGlobalObject(
        this: *mut Self,
        object: Tagged_JSGlobalObject,
    ) -> Handle_JSGlobalObject {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_JSGlobalObject_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSGlobalObject::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_JSGlobalObject::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSGlobalObject(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_JSGlobalObject::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSGlobalProxy(
        this: *mut Self,
        object: Tagged_JSGlobalProxy,
    ) -> Handle_JSGlobalProxy {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_JSGlobalProxy_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSGlobalProxy::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_JSGlobalProxy::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSGlobalProxy(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_JSGlobalProxy::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSModuleNamespace(
        this: *mut Self,
        object: Tagged_JSModuleNamespace,
    ) -> Handle_JSModuleNamespace {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_d0bc(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSModuleNamespace::new(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_JSModuleNamespace::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSModuleNamespace(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_JSModuleNamespace::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSObject_Tagged_JSObject(
        this: *mut Self,
        object: Tagged_JSObject,
    ) -> Handle_JSObject {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_JSObject_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSObject::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_JSObject::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSObject(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_JSObject::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Map(this: *mut Self, object: Tagged_Map) -> Handle_Map {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Map_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Map::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_Map::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_Map(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_Map::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Name_Tagged_Name(this: *mut Self, object: Tagged_Name) -> Handle_Name {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Name_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Name::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_Name::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_Name(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_Name::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_NativeContext(
        this: *mut Self,
        object: Tagged_NativeContext,
    ) -> Handle_NativeContext {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_NativeContext_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_NativeContext::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_NativeContext::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_NativeContext(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_NativeContext::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Object_Tagged_Object(
        this: *mut Self,
        object: Tagged_Object,
    ) -> Handle_Object {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Object_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Object::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert((*this).canonical_handles_, object);
        if find_result.already_exists {
            return Handle_Object::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_Object(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object);
        }
        Handle_Object::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_ObjectBoilerplateDescription_Tagged_ObjectBoilerplateDescription(
        this: *mut Self,
        object: Tagged_ObjectBoilerplateDescription,
    ) -> Handle_ObjectBoilerplateDescription {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_3fe9(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_ObjectBoilerplateDescription::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_ObjectBoilerplateDescription::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_ObjectBoilerplateDescription(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_ObjectBoilerplateDescription::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_PropertyCell(
        this: *mut Self,
        object: Tagged_PropertyCell,
    ) -> Handle_PropertyCell {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_PropertyCell_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_PropertyCell::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_PropertyCell::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_PropertyCell(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_PropertyCell::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_PrototypeInfo(
        this: *mut Self,
        object: Tagged_PrototypeInfo,
    ) -> Handle_PrototypeInfo {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_PrototypeInfo_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_PrototypeInfo::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_PrototypeInfo::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_PrototypeInfo(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_PrototypeInfo::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_RegExpBoilerplateDescription(
        this: *mut Self,
        object: Tagged_RegExpBoilerplateDescription,
    ) -> Handle_RegExpBoilerplateDescription {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_a945(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_RegExpBoilerplateDescription::new(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_RegExpBoilerplateDescription::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_RegExpBoilerplateDescription(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_RegExpBoilerplateDescription::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_ScopeInfo_Tagged_ScopeInfo(
        this: *mut Self,
        object: Tagged_ScopeInfo,
    ) -> Handle_ScopeInfo {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_ScopeInfo_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_ScopeInfo::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_ScopeInfo::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_ScopeInfo(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_ScopeInfo::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_ScriptContextTable(
        this: *mut Self,
        object: Tagged_ScriptContextTable,
    ) -> Handle_ScriptContextTable {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_8556(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_ScriptContextTable::new(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_ScriptContextTable::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_ScriptContextTable(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_ScriptContextTable::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_SeqOneByteString_Tagged_SeqOneByteString(
        this: *mut Self,
        object: Tagged_SeqOneByteString,
    ) -> Handle_SeqOneByteString {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_73d7(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_SeqOneByteString::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_SeqOneByteString::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_SeqOneByteString(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_SeqOneByteString::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_SeqTwoByteString_Tagged_SeqTwoByteString(
        this: *mut Self,
        object: Tagged_SeqTwoByteString,
    ) -> Handle_SeqTwoByteString {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_ad8b(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_SeqTwoByteString::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_SeqTwoByteString::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_SeqTwoByteString(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_SeqTwoByteString::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_SharedFunctionInfo_Tagged_SharedFunctionInfo(
        this: *mut Self,
        object: Tagged_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_d5fd(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_SharedFunctionInfo::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_SharedFunctionInfo::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_SharedFunctionInfo(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_SharedFunctionInfo::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Smi(this: *mut Self, object: Tagged_Smi) -> Handle_Smi {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Smi_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Smi::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base),
        );
        if find_result.already_exists {
            return Handle_Smi::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_Smi(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base));
        }
        Handle_Smi::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_String__Tagged_String_(
        this: *mut Self,
        object: Tagged_String_,
    ) -> Handle_String_ {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_String__Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_String_::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_String_::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_String_(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_String_::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_TemplateObjectDescription_Tagged_TemplateObjectDescription(
        this: *mut Self,
        object: Tagged_TemplateObjectDescription,
    ) -> Handle_TemplateObjectDescription {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_1f36(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_TemplateObjectDescription::new(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_TemplateObjectDescription::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_TemplateObjectDescription(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_TemplateObjectDescription::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_TrustedByteArray(
        this: *mut Self,
        object: Tagged_TrustedByteArray,
    ) -> Handle_TrustedByteArray {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_e780(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_TrustedByteArray::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_TrustedByteArray::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_TrustedByteArray(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_TrustedByteArray::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_TrustedObject(
        this: *mut Self,
        object: Tagged_TrustedObject,
    ) -> Handle_TrustedObject {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_TrustedObject_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_TrustedObject::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_TrustedObject::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_TrustedObject(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_TrustedObject::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSCallable(
        this: *mut Self,
        object: Tagged_JSCallable,
    ) -> Handle_JSCallable {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_JSCallable_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSCallable::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_JSCallable::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSCallable(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_JSCallable::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_1bbd(this: *mut Self, object: Tagged_5e7b) -> Handle_c4ac {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_18bc(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_c4ac::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_c4ac::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_d98e(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_c4ac::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSPrototype(
        this: *mut Self,
        object: Tagged_JSPrototype,
    ) -> Handle_JSPrototype {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_JSPrototype_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSPrototype::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_JSPrototype::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSPrototype(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_JSPrototype::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Union_Smi_AllocationSite(
        this: *mut Self,
        object: Tagged_Union_Smi_AllocationSite,
    ) -> Handle_Union_Smi_AllocationSite {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_8221(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Union_Smi_AllocationSite::new(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle_Union_Smi_AllocationSite::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_Union_Smi_AllocationSite(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object.base);
        }
        Handle_Union_Smi_AllocationSite::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_48fd(this: *mut Self, object: Tagged_accb) -> Handle_9ed8 {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_afb9(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_9ed8::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle_9ed8::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_2ab0(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object.base);
        }
        Handle_9ed8::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSAny(this: *mut Self, object: Tagged_JSAny) -> Handle_JSAny {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_JSAny_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_JSAny::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle_JSAny::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_JSAny(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object.base);
        }
        Handle_JSAny::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Number(this: *mut Self, object: Tagged_Number) -> Handle_Number {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Number_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Number::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle_Number::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_Number(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object.base);
        }
        Handle_Number::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_2dde(this: *mut Self, object: Tagged_b0e7) -> Handle_5bfd {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_bf1b(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_5bfd::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle_5bfd::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_a28c(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object.base);
        }
        Handle_5bfd::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_db55(this: *mut Self, object: Tagged_1f9b) -> Handle_4efa {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_7740(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_4efa::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle_4efa::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_bc84(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object.base);
        }
        Handle_4efa::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Union_TheHole_JSObject(
        this: *mut Self,
        object: Tagged_Union_TheHole_JSObject,
    ) -> Handle_Union_TheHole_JSObject {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_eb4c(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_Union_TheHole_JSObject::new(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_Union_TheHole_JSObject::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_Union_TheHole_JSObject(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_Union_TheHole_JSObject::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_6e65(this: *mut Self, object: Tagged_69f1) -> Handle_dedd {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_e99d(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_dedd::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_dedd::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_d35c(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_dedd::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_9729(this: *mut Self, object: Tagged_8a87) -> Handle_7884 {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_ec4f(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_7884::new(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_7884::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::NewPersistentHandle_af93(LocalIsolate::heap(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_7884::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_WasmInternalFunction(
        this: *mut Self,
        object: Tagged_WasmInternalFunction,
    ) -> Handle_WasmInternalFunction {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_1d60(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_WasmInternalFunction::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_WasmInternalFunction::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_WasmInternalFunction(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_WasmInternalFunction::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_WasmTrustedInstanceData(
        this: *mut Self,
        object: Tagged_WasmTrustedInstanceData,
    ) -> Handle_WasmTrustedInstanceData {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_7ace(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_WasmTrustedInstanceData::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_WasmTrustedInstanceData::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_WasmTrustedInstanceData(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_WasmTrustedInstanceData::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_WeakHomomorphicFixedArray(
        this: *mut Self,
        object: Tagged_WeakHomomorphicFixedArray,
    ) -> Handle_WeakHomomorphicFixedArray {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_75b6(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle_WeakHomomorphicFixedArray::new(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle_WeakHomomorphicFixedArray::new(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::NewPersistentHandle_WeakHomomorphicFixedArray(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle_WeakHomomorphicFixedArray::new(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_ArrayBoilerplateDescription(
        this: *mut Self,
        object: Handle_ArrayBoilerplateDescription,
    ) -> Handle_ArrayBoilerplateDescription {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_ArrayBoilerplateDescription_Tagged_ArrayBoilerplateDescription(
            this,
            object.op_deref(),
        )
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_HeapNumber(
        this: *mut Self,
        object: Handle_HeapNumber,
    ) -> Handle_HeapNumber {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_HeapNumber_Tagged_HeapNumber(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_HeapObject(
        this: *mut Self,
        object: Handle_HeapObject,
    ) -> Handle_HeapObject {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_HeapObject_Tagged_HeapObject(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSFunction(
        this: *mut Self,
        object: Handle_JSFunction,
    ) -> Handle_JSFunction {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_JSFunction_Tagged_JSFunction(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_JSObject(this: *mut Self, object: Handle_JSObject) -> Handle_JSObject {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_JSObject_Tagged_JSObject(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Name(this: *mut Self, object: Handle_Name) -> Handle_Name {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_Name_Tagged_Name(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Object(this: *mut Self, object: Handle_Object) -> Handle_Object {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_Object_Tagged_Object(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_ObjectBoilerplateDescription(
        this: *mut Self,
        object: Handle_ObjectBoilerplateDescription,
    ) -> Handle_ObjectBoilerplateDescription {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_ObjectBoilerplateDescription_Tagged_ObjectBoilerplateDescription(
            this,
            object.op_deref(),
        )
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_ScopeInfo(this: *mut Self, object: Handle_ScopeInfo) -> Handle_ScopeInfo {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_ScopeInfo_Tagged_ScopeInfo(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_SeqOneByteString(
        this: *mut Self,
        object: Handle_SeqOneByteString,
    ) -> Handle_SeqOneByteString {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_SeqOneByteString_Tagged_SeqOneByteString(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_SeqTwoByteString(
        this: *mut Self,
        object: Handle_SeqTwoByteString,
    ) -> Handle_SeqTwoByteString {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_SeqTwoByteString_Tagged_SeqTwoByteString(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_SharedFunctionInfo(
        this: *mut Self,
        object: Handle_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_SharedFunctionInfo_Tagged_SharedFunctionInfo(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_String_(this: *mut Self, object: Handle_String_) -> Handle_String_ {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_String__Tagged_String_(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_TemplateObjectDescription(
        this: *mut Self,
        object: Handle_TemplateObjectDescription,
    ) -> Handle_TemplateObjectDescription {
        if object.base.is_null() {
            return object;
        }
        Self::CanonicalPersistentHandle_TemplateObjectDescription_Tagged_TemplateObjectDescription(
            this,
            object.op_deref(),
        )
    }
}

// Locks {mutex} through the duration of this scope iff it is the first
// occurrence. This is done to have a recursive shared lock on {mutex}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker_RecursiveMutexGuardIfNeeded {
    pub mutex_depth_address_: *mut i32,
    pub initial_mutex_depth_: i32,
    pub mutex_guard_: ParkedMutexGuardIf,
}

impl JSHeapBroker_RecursiveMutexGuardIfNeeded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(*this).mutex_depth_address_ = (*(*this).mutex_depth_address_).wrapping_sub(1);
        ParkedMutexGuardIf::dtor(&raw mut (*this).mutex_guard_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker_MapUpdaterGuardIfNeeded {
    pub base: JSHeapBroker_RecursiveMutexGuardIfNeeded,
}

impl rt::Destroy for JSHeapBroker_MapUpdaterGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSHeapBroker_MapUpdaterGuardIfNeeded) {
        JSHeapBroker_MapUpdaterGuardIfNeeded::dtor(this)
    }
}

impl JSHeapBroker_MapUpdaterGuardIfNeeded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JSHeapBroker_RecursiveMutexGuardIfNeeded::dtor(this as *mut JSHeapBroker_RecursiveMutexGuardIfNeeded);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker_BoilerplateMigrationGuardIfNeeded {
    pub base: JSHeapBroker_RecursiveMutexGuardIfNeeded,
}

impl rt::Destroy for JSHeapBroker_BoilerplateMigrationGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSHeapBroker_BoilerplateMigrationGuardIfNeeded) {
        JSHeapBroker_BoilerplateMigrationGuardIfNeeded::dtor(this)
    }
}

impl JSHeapBroker_BoilerplateMigrationGuardIfNeeded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JSHeapBroker_RecursiveMutexGuardIfNeeded::dtor(this as *mut JSHeapBroker_RecursiveMutexGuardIfNeeded);
    }
}

impl JSHeapBroker {
    #[inline]
    pub unsafe fn set_dependencies(this: *mut Self, dependencies: *mut CompilationDependencies) {
        (*this).dependencies_ = dependencies;
    }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies_ }

    #[inline]
    pub unsafe fn set_canonical_handles(this: *mut Self, canonical_handles: *mut CanonicalHandlesMap) {
        (*this).canonical_handles_ = canonical_handles;
    }

    pub const kMinimalRefsBucketCount: u32 = 8;
}

pub static JSHeapBroker_kMinimalRefsBucketCount_: rt::Const<u32> =
    rt::Const::new(JSHeapBroker::kMinimalRefsBucketCount);

impl JSHeapBroker {
    pub const kInitialRefsBucketCount: u32 = 16;
}

pub static JSHeapBroker_kInitialRefsBucketCount_: rt::Const<u32> =
    rt::Const::new(JSHeapBroker::kInitialRefsBucketCount);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentHeapBrokerScope {
    pub _empty: u8,
}

impl CurrentHeapBrokerScope {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceScope {
    pub broker_: *mut JSHeapBroker,
}

impl rt::Destroy for TraceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceScope) { TraceScope::dtor(this) }
}

impl TraceScope {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, label: *const i8) -> Self {
        Self::new_void_ptr(broker, broker as *mut rt::c_void, label)
    }

    #[inline]
    pub unsafe fn new_ObjectData_ptr(broker: *mut JSHeapBroker, data: *mut ObjectData, label: *const i8) -> Self {
        Self::new_void_ptr(broker, data as *mut rt::c_void, label)
    }

    #[inline]
    pub unsafe fn new_void_ptr(broker: *mut JSHeapBroker, subject: *mut rt::c_void, label: *const i8) -> Self {
        let this = Self { broker_: broker };
        if JSHeapBroker::tracing_enabled(this.broker_) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_i8_0(
                    op_shl_StdoutStream_void_ptr_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(
                            op_shl_StdoutStream_const_i8_ptr_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                        JSHeapBroker::Trace(t_2.p(), this.broker_);
                                        t_2.live()
                                    }),
                                    c"Running ".as_ptr() as *const [i8; 9],
                                ),
                                label,
                            ),
                            c" on ".as_ptr() as *const [i8; 5],
                        ),
                        subject,
                    ),
                    b'\n' as i8,
                )
            };
        }
        JSHeapBroker::IncrementTracingIndentation(this.broker_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSHeapBroker::DecrementTracingIndentation((*this).broker_); }
}

// Scope that unparks the LocalHeap, if:
//   a) We have a JSHeapBroker,
//   b) Said JSHeapBroker has a LocalIsolate and thus a LocalHeap,
//   c) Said LocalHeap has been parked and
//   d) The given condition evaluates to true.
// Used, for example, when printing the graph with --trace-turbo with a
// previously parked LocalHeap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnparkedScopeIfNeeded {
    pub unparked_scope: optional_UnparkedScope,
}

impl rt::Destroy for UnparkedScopeIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScopeIfNeeded) { UnparkedScopeIfNeeded::dtor(this) }
}

impl UnparkedScopeIfNeeded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_UnparkedScope::dtor(&raw mut (*this).unparked_scope); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, broker: *mut JSHeapBroker, extra_condition: bool) {
        (*this).unparked_scope = optional_UnparkedScope::new();
        if !broker.is_null() && extra_condition {
            let local_isolate = JSHeapBroker::local_isolate(broker);
            if !local_isolate.is_null() && LocalHeap::IsParked(LocalIsolate::heap(local_isolate)) {
                optional_UnparkedScope::emplace_LocalHeap_ptr_0(
                    &raw mut (*this).unparked_scope,
                    &mut LocalIsolate::heap(local_isolate),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate, extra_condition: bool) {
        (*this).unparked_scope = optional_UnparkedScope::new();
        if extra_condition && !local_isolate.is_null() && LocalHeap::IsParked(LocalIsolate::heap(local_isolate)) {
            optional_UnparkedScope::emplace_LocalHeap_ptr_0(
                &raw mut (*this).unparked_scope,
                &mut LocalIsolate::heap(local_isolate),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBrokerScopeForTesting {
    pub canonical_handles_: unique_ptr_CanonicalHandlesMap,
    pub broker_: *mut JSHeapBroker,
}

impl JSHeapBrokerScopeForTesting {
    #[inline]
    pub unsafe fn new_Isolate_ptr(broker: *mut JSHeapBroker, isolate: *mut Isolate, zone: *mut Zone) -> Self {
        Self::new(broker, make_unique_4c41(Isolate::heap(isolate), ZoneAllocationPolicy::new_Zone_ptr(zone)))
    }

    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, mut canonical_handles: unique_ptr_CanonicalHandlesMap) -> Self {
        let _canonical_handles = rt::guard(&raw mut canonical_handles);
        let this = Self {
            canonical_handles_: unique_ptr_CanonicalHandlesMap::new(&raw mut canonical_handles),
            broker_: broker,
        };
        JSHeapBroker::set_canonical_handles(this.broker_, this.canonical_handles_.get());
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JSHeapBroker::set_canonical_handles((*this).broker_, std::ptr::null_mut::<CanonicalHandlesMap>());
        unique_ptr_CanonicalHandlesMap::dtor(&raw mut (*this).canonical_handles_);
    }
}

pub unsafe fn TryMakeRefFromData_AllocationSite(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalAllocationSiteRef {
    if data.is_null() {
        return OptionalAllocationSiteRef::new();
    }
    OptionalAllocationSiteRef::new_AllocationSiteRef({
        let mut v_1 = rt::room!(AllocationSiteRef);
        AllocationSiteRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ArgumentsMarker(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ArrayBoilerplateDescription(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalArrayBoilerplateDescriptionRef {
    if data.is_null() {
        return OptionalArrayBoilerplateDescriptionRef::new();
    }
    OptionalArrayBoilerplateDescriptionRef::new_ArrayBoilerplateDescriptionRef({
        let mut v_1 = rt::room!(ArrayBoilerplateDescriptionRef);
        ArrayBoilerplateDescriptionRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ArrayList(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_BasicBlockCountersMarker(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ByteArray(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_BytecodeArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalBytecodeArrayRef {
    if data.is_null() {
        return OptionalBytecodeArrayRef::new();
    }
    OptionalBytecodeArrayRef::new_BytecodeArrayRef({
        let mut v_1 = rt::room!(BytecodeArrayRef);
        BytecodeArrayRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Cell(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalCellRef {
    if data.is_null() {
        return OptionalCellRef::new();
    }
    OptionalCellRef::new_CellRef({
        let mut v_1 = rt::room!(CellRef);
        CellRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ClosureFeedbackCellArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Code(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalCodeRef {
    if data.is_null() {
        return OptionalCodeRef::new();
    }
    OptionalCodeRef::new_CodeRef({
        let mut v_1 = rt::room!(CodeRef);
        CodeRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Context(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalContextRef {
    if data.is_null() {
        return OptionalContextRef::new();
    }
    OptionalContextRef::new_ContextRef({
        let mut v_1 = rt::room!(ContextRef);
        ContextRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ContextCell(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalContextCellRef {
    if data.is_null() {
        return OptionalContextCellRef::new();
    }
    OptionalContextCellRef::new_ContextCellRef({
        let mut v_1 = rt::room!(ContextCellRef);
        ContextCellRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_DescriptorArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalDescriptorArrayRef {
    if data.is_null() {
        return OptionalDescriptorArrayRef::new();
    }
    OptionalDescriptorArrayRef::new_DescriptorArrayRef({
        let mut v_1 = rt::room!(DescriptorArrayRef);
        DescriptorArrayRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_EnumCache(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ExceptionHole(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_False(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_FeedbackCell(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalFeedbackCellRef {
    if data.is_null() {
        return OptionalFeedbackCellRef::new();
    }
    OptionalFeedbackCellRef::new_FeedbackCellRef({
        let mut v_1 = rt::room!(FeedbackCellRef);
        FeedbackCellRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_FeedbackMetadata(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_FixedArray(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalFixedArrayRef {
    if data.is_null() {
        return OptionalFixedArrayRef::new();
    }
    OptionalFixedArrayRef::new_FixedArrayRef({
        let mut v_1 = rt::room!(FixedArrayRef);
        FixedArrayRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_FixedArrayBase(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalFixedArrayBaseRef {
    if data.is_null() {
        return OptionalFixedArrayBaseRef::new();
    }
    OptionalFixedArrayBaseRef::new_FixedArrayBaseRef({
        let mut v_1 = rt::room!(FixedArrayBaseRef);
        FixedArrayBaseRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_FunctionTemplateInfo(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalFunctionTemplateInfoRef {
    if data.is_null() {
        return OptionalFunctionTemplateInfoRef::new();
    }
    OptionalFunctionTemplateInfoRef::new_FunctionTemplateInfoRef({
        let mut v_1 = rt::room!(FunctionTemplateInfoRef);
        FunctionTemplateInfoRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_HashSeedWrapper(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_HashTableHole(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_HeapNumber(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapNumberRef {
    if data.is_null() {
        return OptionalHeapNumberRef::new();
    }
    OptionalHeapNumberRef::new_HeapNumberRef({
        let mut v_1 = rt::room!(HeapNumberRef);
        HeapNumberRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_HeapObject(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_InterceptorInfo(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_InternalizedString(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalInternalizedStringRef {
    if data.is_null() {
        return OptionalInternalizedStringRef::new();
    }
    OptionalInternalizedStringRef::new_InternalizedStringRef({
        let mut v_1 = rt::room!(InternalizedStringRef);
        InternalizedStringRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSArray(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalJSArrayRef {
    if data.is_null() {
        return OptionalJSArrayRef::new();
    }
    OptionalJSArrayRef::new_JSArrayRef({
        let mut v_1 = rt::room!(JSArrayRef);
        JSArrayRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSFunction(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalJSFunctionRef {
    if data.is_null() {
        return OptionalJSFunctionRef::new();
    }
    OptionalJSFunctionRef::new_JSFunctionRef({
        let mut v_1 = rt::room!(JSFunctionRef);
        JSFunctionRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSGlobalObject(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalJSGlobalObjectRef {
    if data.is_null() {
        return OptionalJSGlobalObjectRef::new();
    }
    OptionalJSGlobalObjectRef::new_JSGlobalObjectRef({
        let mut v_1 = rt::room!(JSGlobalObjectRef);
        JSGlobalObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSGlobalProxy(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalJSGlobalProxyRef {
    if data.is_null() {
        return OptionalJSGlobalProxyRef::new();
    }
    OptionalJSGlobalProxyRef::new_JSGlobalProxyRef({
        let mut v_1 = rt::room!(JSGlobalProxyRef);
        JSGlobalProxyRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSObject(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalJSObjectRef {
    if data.is_null() {
        return OptionalJSObjectRef::new();
    }
    OptionalJSObjectRef::new_JSObjectRef({
        let mut v_1 = rt::room!(JSObjectRef);
        JSObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Map(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalMapRef {
    if data.is_null() {
        return OptionalMapRef::new();
    }
    OptionalMapRef::new_MapRef({
        let mut v_1 = rt::room!(MapRef);
        MapRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Name(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalNameRef {
    if data.is_null() {
        return OptionalNameRef::new();
    }
    OptionalNameRef::new_NameRef({
        let mut v_1 = rt::room!(NameRef);
        NameRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_NameDictionary(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_NativeContext(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalNativeContextRef {
    if data.is_null() {
        return OptionalNativeContextRef::new();
    }
    OptionalNativeContextRef::new_NativeContextRef({
        let mut v_1 = rt::room!(NativeContextRef);
        NativeContextRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Null(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_NumberDictionary(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Object(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_ObjectBoilerplateDescription(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalObjectBoilerplateDescriptionRef {
    if data.is_null() {
        return OptionalObjectBoilerplateDescriptionRef::new();
    }
    OptionalObjectBoilerplateDescriptionRef::new_ObjectBoilerplateDescriptionRef({
        let mut v_1 = rt::room!(ObjectBoilerplateDescriptionRef);
        ObjectBoilerplateDescriptionRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_OptimizedOut(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_OrderedHashMap(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_OrderedHashSet(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_OrderedNameDictionary(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_PromiseHole(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_PropertyArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_PropertyCell(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalPropertyCellRef {
    if data.is_null() {
        return OptionalPropertyCellRef::new();
    }
    OptionalPropertyCellRef::new_PropertyCellRef({
        let mut v_1 = rt::room!(PropertyCellRef);
        PropertyCellRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_PropertyCellHole(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_RegExpBoilerplateDescription(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRegExpBoilerplateDescriptionRef {
    if data.is_null() {
        return OptionalRegExpBoilerplateDescriptionRef::new();
    }
    OptionalRegExpBoilerplateDescriptionRef::new_RegExpBoilerplateDescriptionRef({
        let mut v_1 = rt::room!(RegExpBoilerplateDescriptionRef);
        RegExpBoilerplateDescriptionRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_RegisteredSymbolTable(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ScopeInfo(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalScopeInfoRef {
    if data.is_null() {
        return OptionalScopeInfoRef::new();
    }
    OptionalScopeInfoRef::new_ScopeInfoRef({
        let mut v_1 = rt::room!(ScopeInfoRef);
        ScopeInfoRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_ScriptContextTable(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalScriptContextTableRef {
    if data.is_null() {
        return OptionalScriptContextTableRef::new();
    }
    OptionalScriptContextTableRef::new_ScriptContextTableRef({
        let mut v_1 = rt::room!(ScriptContextTableRef);
        ScriptContextTableRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_SelfReferenceMarker(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalSharedFunctionInfoRef {
    if data.is_null() {
        return OptionalSharedFunctionInfoRef::new();
    }
    OptionalSharedFunctionInfoRef::new_SharedFunctionInfoRef({
        let mut v_1 = rt::room!(SharedFunctionInfoRef);
        SharedFunctionInfoRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Smi(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_StaleRegister(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_String_(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalStringRef {
    if data.is_null() {
        return OptionalStringRef::new();
    }
    OptionalStringRef::new_StringRef({
        let mut v_1 = rt::room!(StringRef);
        StringRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_SwissNameDictionary(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Symbol(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalSymbolRef {
    if data.is_null() {
        return OptionalSymbolRef::new();
    }
    OptionalSymbolRef::new_SymbolRef({
        let mut v_1 = rt::room!(SymbolRef);
        SymbolRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_TdzHole(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_TemplateObjectDescription(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalTemplateObjectDescriptionRef {
    if data.is_null() {
        return OptionalTemplateObjectDescriptionRef::new();
    }
    OptionalTemplateObjectDescriptionRef::new_TemplateObjectDescriptionRef({
        let mut v_1 = rt::room!(TemplateObjectDescriptionRef);
        TemplateObjectDescriptionRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_TerminationException(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_TheHole(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_True(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_Undefined(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_UninitializedHole(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSCallable(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalJSReceiverRef {
    if data.is_null() {
        return OptionalJSReceiverRef::new();
    }
    OptionalJSReceiverRef::new_JSReceiverRef({
        let mut v_1 = rt::room!(JSReceiverRef);
        JSReceiverRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSPrototype(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_Union_Smi_AllocationSite(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_f76c(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_JSAny(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_Number(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_b05e(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_Union_TheHole_JSObject(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_b35e(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_WasmNull(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_WeakArrayList(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_WeakFixedArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalHeapObjectRef {
    if data.is_null() {
        return OptionalHeapObjectRef::new();
    }
    OptionalHeapObjectRef::new_HeapObjectRef({
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

pub unsafe fn TryMakeRefFromData_WeakHomomorphicFixedArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalWeakHomomorphicFixedArrayRef {
    if data.is_null() {
        return OptionalWeakHomomorphicFixedArrayRef::new();
    }
    OptionalWeakHomomorphicFixedArrayRef::new_WeakHomomorphicFixedArrayRef({
        let mut v_1 = rt::room!(WeakHomomorphicFixedArrayRef);
        WeakHomomorphicFixedArrayRef::ctor(&raw mut v_1, data, true);
        v_1
    })
}

// Usage:
//
//  OptionalFooRef ref = TryMakeRef(broker, o);
//  if (!ref.has_value()) return {};  // bailout
//
// or
//
//  FooRef ref = MakeRef(broker, o);
pub unsafe fn TryMakeRef_AllocationSite(
    broker: *mut JSHeapBroker,
    object: Tagged_AllocationSite,
    flags: GetOrCreateDataFlags,
) -> OptionalAllocationSiteRef {
    let data = JSHeapBroker::TryGetOrCreateData_AllocationSite(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_AllocationSite(broker, data)
}

pub unsafe fn TryMakeRef_BytecodeArray_Tagged_BytecodeArray(
    broker: *mut JSHeapBroker,
    object: Tagged_BytecodeArray,
    flags: GetOrCreateDataFlags,
) -> OptionalBytecodeArrayRef {
    let data = JSHeapBroker::TryGetOrCreateData_BytecodeArray(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_BytecodeArray(broker, data)
}

pub unsafe fn TryMakeRef_Cell_Tagged_Cell(
    broker: *mut JSHeapBroker,
    object: Tagged_Cell,
    flags: GetOrCreateDataFlags,
) -> OptionalCellRef {
    let data = JSHeapBroker::TryGetOrCreateData_Cell(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Cell(broker, data)
}

pub unsafe fn TryMakeRef_ClosureFeedbackCellArray_Tagged_ClosureFeedbackCellArray(
    broker: *mut JSHeapBroker,
    object: Tagged_ClosureFeedbackCellArray,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_ClosureFeedbackCellArray(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ClosureFeedbackCellArray(broker, data)
}

pub unsafe fn TryMakeRef_Code(
    broker: *mut JSHeapBroker,
    object: Tagged_Code,
    flags: GetOrCreateDataFlags,
) -> OptionalCodeRef {
    let data = JSHeapBroker::TryGetOrCreateData_Code(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Code(broker, data)
}

pub unsafe fn TryMakeRef_Context_Tagged_Context(
    broker: *mut JSHeapBroker,
    object: Tagged_Context,
    flags: GetOrCreateDataFlags,
) -> OptionalContextRef {
    let data = JSHeapBroker::TryGetOrCreateData_Context(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Context(broker, data)
}

pub unsafe fn TryMakeRef_DescriptorArray_Tagged_DescriptorArray(
    broker: *mut JSHeapBroker,
    object: Tagged_DescriptorArray,
    flags: GetOrCreateDataFlags,
) -> OptionalDescriptorArrayRef {
    let data = JSHeapBroker::TryGetOrCreateData_DescriptorArray(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_DescriptorArray(broker, data)
}

pub unsafe fn TryMakeRef_FeedbackCell_Tagged_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: Tagged_FeedbackCell,
    flags: GetOrCreateDataFlags,
) -> OptionalFeedbackCellRef {
    let data = JSHeapBroker::TryGetOrCreateData_FeedbackCell(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_FeedbackCell(broker, data)
}

pub unsafe fn TryMakeRef_FixedArray_Tagged_FixedArray(
    broker: *mut JSHeapBroker,
    object: Tagged_FixedArray,
    flags: GetOrCreateDataFlags,
) -> OptionalFixedArrayRef {
    let data = JSHeapBroker::TryGetOrCreateData_FixedArray(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_FixedArray(broker, data)
}

pub unsafe fn TryMakeRef_FixedArrayBase(
    broker: *mut JSHeapBroker,
    object: Tagged_FixedArrayBase,
    flags: GetOrCreateDataFlags,
) -> OptionalFixedArrayBaseRef {
    let data = JSHeapBroker::TryGetOrCreateData_FixedArrayBase(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_FixedArrayBase(broker, data)
}

pub unsafe fn TryMakeRef_FunctionTemplateInfo(
    broker: *mut JSHeapBroker,
    object: Tagged_FunctionTemplateInfo,
    flags: GetOrCreateDataFlags,
) -> OptionalFunctionTemplateInfoRef {
    let data = JSHeapBroker::TryGetOrCreateData_FunctionTemplateInfo(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_FunctionTemplateInfo(broker, data)
}

pub unsafe fn TryMakeRef_HeapObject_Tagged_HeapObject(
    broker: *mut JSHeapBroker,
    object: Tagged_HeapObject,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_HeapObject(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_HeapObject(broker, data)
}

pub unsafe fn TryMakeRef_InternalizedString_Tagged_InternalizedString(
    broker: *mut JSHeapBroker,
    object: Tagged_InternalizedString,
    flags: GetOrCreateDataFlags,
) -> OptionalInternalizedStringRef {
    let data = JSHeapBroker::TryGetOrCreateData_InternalizedString(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_InternalizedString(broker, data)
}

pub unsafe fn TryMakeRef_JSArray(
    broker: *mut JSHeapBroker,
    object: Tagged_JSArray,
    flags: GetOrCreateDataFlags,
) -> OptionalJSArrayRef {
    let data = JSHeapBroker::TryGetOrCreateData_JSArray(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSArray(broker, data)
}

pub unsafe fn TryMakeRef_JSFunction_Tagged_JSFunction(
    broker: *mut JSHeapBroker,
    object: Tagged_JSFunction,
    flags: GetOrCreateDataFlags,
) -> OptionalJSFunctionRef {
    let data = JSHeapBroker::TryGetOrCreateData_JSFunction(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSFunction(broker, data)
}

pub unsafe fn TryMakeRef_JSGlobalObject(
    broker: *mut JSHeapBroker,
    object: Tagged_JSGlobalObject,
    flags: GetOrCreateDataFlags,
) -> OptionalJSGlobalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_JSGlobalObject(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSGlobalObject(broker, data)
}

pub unsafe fn TryMakeRef_JSGlobalProxy(
    broker: *mut JSHeapBroker,
    object: Tagged_JSGlobalProxy,
    flags: GetOrCreateDataFlags,
) -> OptionalJSGlobalProxyRef {
    let data = JSHeapBroker::TryGetOrCreateData_JSGlobalProxy(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSGlobalProxy(broker, data)
}

pub unsafe fn TryMakeRef_JSObject_Tagged_JSObject(
    broker: *mut JSHeapBroker,
    object: Tagged_JSObject,
    flags: GetOrCreateDataFlags,
) -> OptionalJSObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_JSObject(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSObject(broker, data)
}

pub unsafe fn TryMakeRef_Map_Tagged_Map(
    broker: *mut JSHeapBroker,
    object: Tagged_Map,
    flags: GetOrCreateDataFlags,
) -> OptionalMapRef {
    let data = JSHeapBroker::TryGetOrCreateData_Map(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Map(broker, data)
}

pub unsafe fn TryMakeRef_Name_Tagged_Name(
    broker: *mut JSHeapBroker,
    object: Tagged_Name,
    flags: GetOrCreateDataFlags,
) -> OptionalNameRef {
    let data = JSHeapBroker::TryGetOrCreateData_Name(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Name(broker, data)
}

pub unsafe fn TryMakeRef_NativeContext(
    broker: *mut JSHeapBroker,
    object: Tagged_NativeContext,
    flags: GetOrCreateDataFlags,
) -> OptionalNativeContextRef {
    let data = JSHeapBroker::TryGetOrCreateData_NativeContext(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_NativeContext(broker, data)
}

pub unsafe fn TryMakeRef_Object_Tagged_Object(
    broker: *mut JSHeapBroker,
    object: Tagged_Object,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_Object(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Object(broker, data)
}

pub unsafe fn TryMakeRef_PropertyCell_Tagged_PropertyCell(
    broker: *mut JSHeapBroker,
    object: Tagged_PropertyCell,
    flags: GetOrCreateDataFlags,
) -> OptionalPropertyCellRef {
    let data = JSHeapBroker::TryGetOrCreateData_PropertyCell(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_PropertyCell(broker, data)
}

pub unsafe fn TryMakeRef_RegExpBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Tagged_RegExpBoilerplateDescription,
    flags: GetOrCreateDataFlags,
) -> OptionalRegExpBoilerplateDescriptionRef {
    let data = JSHeapBroker::TryGetOrCreateData_RegExpBoilerplateDescription(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_RegExpBoilerplateDescription(broker, data)
}

pub unsafe fn TryMakeRef_ScopeInfo_Tagged_ScopeInfo(
    broker: *mut JSHeapBroker,
    object: Tagged_ScopeInfo,
    flags: GetOrCreateDataFlags,
) -> OptionalScopeInfoRef {
    let data = JSHeapBroker::TryGetOrCreateData_ScopeInfo(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ScopeInfo(broker, data)
}

pub unsafe fn TryMakeRef_ScriptContextTable(
    broker: *mut JSHeapBroker,
    object: Tagged_ScriptContextTable,
    flags: GetOrCreateDataFlags,
) -> OptionalScriptContextTableRef {
    let data = JSHeapBroker::TryGetOrCreateData_ScriptContextTable(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ScriptContextTable(broker, data)
}

pub unsafe fn TryMakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Tagged_SharedFunctionInfo,
    flags: GetOrCreateDataFlags,
) -> OptionalSharedFunctionInfoRef {
    let data = JSHeapBroker::TryGetOrCreateData_SharedFunctionInfo(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_SharedFunctionInfo(broker, data)
}

pub unsafe fn TryMakeRef_Smi(
    broker: *mut JSHeapBroker,
    object: Tagged_Smi,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_Smi(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Smi(broker, data)
}

pub unsafe fn TryMakeRef_String__Tagged_String_(
    broker: *mut JSHeapBroker,
    object: Tagged_String_,
    flags: GetOrCreateDataFlags,
) -> OptionalStringRef {
    let data = JSHeapBroker::TryGetOrCreateData_String_(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_String_(broker, data)
}

pub unsafe fn TryMakeRef_JSCallable(
    broker: *mut JSHeapBroker,
    object: Tagged_JSCallable,
    flags: GetOrCreateDataFlags,
) -> OptionalJSReceiverRef {
    let data = JSHeapBroker::TryGetOrCreateData_JSCallable(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSCallable(broker, data)
}

pub unsafe fn TryMakeRef_JSPrototype(
    broker: *mut JSHeapBroker,
    object: Tagged_JSPrototype,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_JSPrototype(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSPrototype(broker, data)
}

pub unsafe fn TryMakeRef_Union_Smi_AllocationSite(
    broker: *mut JSHeapBroker,
    object: Tagged_Union_Smi_AllocationSite,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_Union_Smi_AllocationSite(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Union_Smi_AllocationSite(broker, data)
}

pub unsafe fn TryMakeRef_0da7(
    broker: *mut JSHeapBroker,
    object: Tagged_accb,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_24b4(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_f76c(broker, data)
}

pub unsafe fn TryMakeRef_JSAny(
    broker: *mut JSHeapBroker,
    object: Tagged_JSAny,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_JSAny(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSAny(broker, data)
}

pub unsafe fn TryMakeRef_Number(
    broker: *mut JSHeapBroker,
    object: Tagged_Number,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_Number(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Number(broker, data)
}

pub unsafe fn TryMakeRef_7e22(
    broker: *mut JSHeapBroker,
    object: Tagged_1f9b,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_1283(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_b05e(broker, data)
}

pub unsafe fn TryMakeRef_Union_TheHole_JSObject(
    broker: *mut JSHeapBroker,
    object: Tagged_Union_TheHole_JSObject,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_Union_TheHole_JSObject(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Union_TheHole_JSObject(broker, data)
}

pub unsafe fn TryMakeRef_3052(
    broker: *mut JSHeapBroker,
    object: Tagged_69f1,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData_a3ee(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_b35e(broker, data)
}

pub unsafe fn TryMakeRef_WeakHomomorphicFixedArray(
    broker: *mut JSHeapBroker,
    object: Tagged_WeakHomomorphicFixedArray,
    flags: GetOrCreateDataFlags,
) -> OptionalWeakHomomorphicFixedArrayRef {
    let data = JSHeapBroker::TryGetOrCreateData_WeakHomomorphicFixedArray(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 639), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_WeakHomomorphicFixedArray(broker, data)
}

pub unsafe fn TryMakeRef_ArgumentsMarker(
    broker: *mut JSHeapBroker,
    object: Handle_ArgumentsMarker,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ArgumentsMarker(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ArgumentsMarker(broker, data)
}

pub unsafe fn TryMakeRef_ArrayBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Handle_ArrayBoilerplateDescription,
    flags: GetOrCreateDataFlags,
) -> OptionalArrayBoilerplateDescriptionRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ArrayBoilerplateDescription(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ArrayBoilerplateDescription(broker, data)
}

pub unsafe fn TryMakeRef_ArrayList(
    broker: *mut JSHeapBroker,
    object: Handle_ArrayList,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ArrayList(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ArrayList(broker, data)
}

pub unsafe fn TryMakeRef_BasicBlockCountersMarker(
    broker: *mut JSHeapBroker,
    object: Handle_BasicBlockCountersMarker,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_BasicBlockCountersMarker(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_BasicBlockCountersMarker(broker, data)
}

pub unsafe fn TryMakeRef_ByteArray(
    broker: *mut JSHeapBroker,
    object: Handle_ByteArray,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ByteArray(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ByteArray(broker, data)
}

pub unsafe fn TryMakeRef_BytecodeArray(
    broker: *mut JSHeapBroker,
    object: Handle_BytecodeArray,
    flags: GetOrCreateDataFlags,
) -> OptionalBytecodeArrayRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_BytecodeArray(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_BytecodeArray(broker, data)
}

pub unsafe fn TryMakeRef_Cell(
    broker: *mut JSHeapBroker,
    object: Handle_Cell,
    flags: GetOrCreateDataFlags,
) -> OptionalCellRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_Cell(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Cell(broker, data)
}

pub unsafe fn TryMakeRef_ClosureFeedbackCellArray(
    broker: *mut JSHeapBroker,
    object: Handle_ClosureFeedbackCellArray,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ClosureFeedbackCellArray(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ClosureFeedbackCellArray(broker, data)
}

pub unsafe fn TryMakeRef_Context(
    broker: *mut JSHeapBroker,
    object: Handle_Context,
    flags: GetOrCreateDataFlags,
) -> OptionalContextRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_Context(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Context(broker, data)
}

pub unsafe fn TryMakeRef_ContextCell(
    broker: *mut JSHeapBroker,
    object: Handle_ContextCell,
    flags: GetOrCreateDataFlags,
) -> OptionalContextCellRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ContextCell(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ContextCell(broker, data)
}

pub unsafe fn TryMakeRef_DescriptorArray(
    broker: *mut JSHeapBroker,
    object: Handle_DescriptorArray,
    flags: GetOrCreateDataFlags,
) -> OptionalDescriptorArrayRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_DescriptorArray(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_DescriptorArray(broker, data)
}

pub unsafe fn TryMakeRef_EnumCache(
    broker: *mut JSHeapBroker,
    object: Handle_EnumCache,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_EnumCache(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_EnumCache(broker, data)
}

pub unsafe fn TryMakeRef_ExceptionHole(
    broker: *mut JSHeapBroker,
    object: Handle_ExceptionHole,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ExceptionHole(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ExceptionHole(broker, data)
}

pub unsafe fn TryMakeRef_False(
    broker: *mut JSHeapBroker,
    object: Handle_False,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_False(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_False(broker, data)
}

pub unsafe fn TryMakeRef_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: Handle_FeedbackCell,
    flags: GetOrCreateDataFlags,
) -> OptionalFeedbackCellRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_FeedbackCell(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_FeedbackCell(broker, data)
}

pub unsafe fn TryMakeRef_FeedbackMetadata(
    broker: *mut JSHeapBroker,
    object: Handle_FeedbackMetadata,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_FeedbackMetadata(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_FeedbackMetadata(broker, data)
}

pub unsafe fn TryMakeRef_FixedArray(
    broker: *mut JSHeapBroker,
    object: Handle_FixedArray,
    flags: GetOrCreateDataFlags,
) -> OptionalFixedArrayRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_FixedArray(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_FixedArray(broker, data)
}

pub unsafe fn TryMakeRef_HashSeedWrapper(
    broker: *mut JSHeapBroker,
    object: Handle_HashSeedWrapper,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_HashSeedWrapper(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_HashSeedWrapper(broker, data)
}

pub unsafe fn TryMakeRef_HashTableHole(
    broker: *mut JSHeapBroker,
    object: Handle_HashTableHole,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_HashTableHole(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_HashTableHole(broker, data)
}

pub unsafe fn TryMakeRef_HeapNumber(
    broker: *mut JSHeapBroker,
    object: Handle_HeapNumber,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapNumberRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_HeapNumber(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_HeapNumber(broker, data)
}

pub unsafe fn TryMakeRef_HeapObject(
    broker: *mut JSHeapBroker,
    object: Handle_HeapObject,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_HeapObject(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_HeapObject(broker, data)
}

pub unsafe fn TryMakeRef_InterceptorInfo(
    broker: *mut JSHeapBroker,
    object: Handle_InterceptorInfo,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_InterceptorInfo(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_InterceptorInfo(broker, data)
}

pub unsafe fn TryMakeRef_InternalizedString(
    broker: *mut JSHeapBroker,
    object: Handle_InternalizedString,
    flags: GetOrCreateDataFlags,
) -> OptionalInternalizedStringRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_InternalizedString(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_InternalizedString(broker, data)
}

pub unsafe fn TryMakeRef_JSFunction(
    broker: *mut JSHeapBroker,
    object: Handle_JSFunction,
    flags: GetOrCreateDataFlags,
) -> OptionalJSFunctionRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_JSFunction(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSFunction(broker, data)
}

pub unsafe fn TryMakeRef_JSObject(
    broker: *mut JSHeapBroker,
    object: Handle_JSObject,
    flags: GetOrCreateDataFlags,
) -> OptionalJSObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_JSObject(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_JSObject(broker, data)
}

pub unsafe fn TryMakeRef_Map(
    broker: *mut JSHeapBroker,
    object: Handle_Map,
    flags: GetOrCreateDataFlags,
) -> OptionalMapRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_Map(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Map(broker, data)
}

pub unsafe fn TryMakeRef_Name(
    broker: *mut JSHeapBroker,
    object: Handle_Name,
    flags: GetOrCreateDataFlags,
) -> OptionalNameRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_Name(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Name(broker, data)
}

pub unsafe fn TryMakeRef_NameDictionary(
    broker: *mut JSHeapBroker,
    object: Handle_NameDictionary,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_NameDictionary(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_NameDictionary(broker, data)
}

pub unsafe fn TryMakeRef_Null(
    broker: *mut JSHeapBroker,
    object: Handle_Null,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_Null(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Null(broker, data)
}

pub unsafe fn TryMakeRef_NumberDictionary(
    broker: *mut JSHeapBroker,
    object: Handle_NumberDictionary,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_NumberDictionary(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_NumberDictionary(broker, data)
}

pub unsafe fn TryMakeRef_Object(
    broker: *mut JSHeapBroker,
    object: Handle_Object,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Object(broker, data)
}

pub unsafe fn TryMakeRef_ObjectBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Handle_ObjectBoilerplateDescription,
    flags: GetOrCreateDataFlags,
) -> OptionalObjectBoilerplateDescriptionRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ObjectBoilerplateDescription(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ObjectBoilerplateDescription(broker, data)
}

pub unsafe fn TryMakeRef_OptimizedOut(
    broker: *mut JSHeapBroker,
    object: Handle_OptimizedOut,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_OptimizedOut(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_OptimizedOut(broker, data)
}

pub unsafe fn TryMakeRef_OrderedHashMap(
    broker: *mut JSHeapBroker,
    object: Handle_OrderedHashMap,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_OrderedHashMap(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_OrderedHashMap(broker, data)
}

pub unsafe fn TryMakeRef_OrderedHashSet(
    broker: *mut JSHeapBroker,
    object: Handle_OrderedHashSet,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_OrderedHashSet(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_OrderedHashSet(broker, data)
}

pub unsafe fn TryMakeRef_OrderedNameDictionary(
    broker: *mut JSHeapBroker,
    object: Handle_OrderedNameDictionary,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_OrderedNameDictionary(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_OrderedNameDictionary(broker, data)
}

pub unsafe fn TryMakeRef_PromiseHole(
    broker: *mut JSHeapBroker,
    object: Handle_PromiseHole,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_PromiseHole(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_PromiseHole(broker, data)
}

pub unsafe fn TryMakeRef_PropertyArray(
    broker: *mut JSHeapBroker,
    object: Handle_PropertyArray,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_PropertyArray(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_PropertyArray(broker, data)
}

pub unsafe fn TryMakeRef_PropertyCell(
    broker: *mut JSHeapBroker,
    object: Handle_PropertyCell,
    flags: GetOrCreateDataFlags,
) -> OptionalPropertyCellRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_PropertyCell(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_PropertyCell(broker, data)
}

pub unsafe fn TryMakeRef_PropertyCellHole(
    broker: *mut JSHeapBroker,
    object: Handle_PropertyCellHole,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_PropertyCellHole(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_PropertyCellHole(broker, data)
}

pub unsafe fn TryMakeRef_RegisteredSymbolTable(
    broker: *mut JSHeapBroker,
    object: Handle_RegisteredSymbolTable,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_RegisteredSymbolTable(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_RegisteredSymbolTable(broker, data)
}

pub unsafe fn TryMakeRef_ScopeInfo(
    broker: *mut JSHeapBroker,
    object: Handle_ScopeInfo,
    flags: GetOrCreateDataFlags,
) -> OptionalScopeInfoRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_ScopeInfo(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_ScopeInfo(broker, data)
}

pub unsafe fn TryMakeRef_SelfReferenceMarker(
    broker: *mut JSHeapBroker,
    object: Handle_SelfReferenceMarker,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_SelfReferenceMarker(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_SelfReferenceMarker(broker, data)
}

pub unsafe fn TryMakeRef_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Handle_SharedFunctionInfo,
    flags: GetOrCreateDataFlags,
) -> OptionalSharedFunctionInfoRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_SharedFunctionInfo(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_SharedFunctionInfo(broker, data)
}

pub unsafe fn TryMakeRef_StaleRegister(
    broker: *mut JSHeapBroker,
    object: Handle_StaleRegister,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_StaleRegister(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_StaleRegister(broker, data)
}

pub unsafe fn TryMakeRef_String_(
    broker: *mut JSHeapBroker,
    object: Handle_String_,
    flags: GetOrCreateDataFlags,
) -> OptionalStringRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_String_(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_String_(broker, data)
}

pub unsafe fn TryMakeRef_SwissNameDictionary(
    broker: *mut JSHeapBroker,
    object: Handle_SwissNameDictionary,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_SwissNameDictionary(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_SwissNameDictionary(broker, data)
}

pub unsafe fn TryMakeRef_Symbol(
    broker: *mut JSHeapBroker,
    object: Handle_Symbol,
    flags: GetOrCreateDataFlags,
) -> OptionalSymbolRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_Symbol(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Symbol(broker, data)
}

pub unsafe fn TryMakeRef_TdzHole(
    broker: *mut JSHeapBroker,
    object: Handle_TdzHole,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_TdzHole(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_TdzHole(broker, data)
}

pub unsafe fn TryMakeRef_TemplateObjectDescription(
    broker: *mut JSHeapBroker,
    object: Handle_TemplateObjectDescription,
    flags: GetOrCreateDataFlags,
) -> OptionalTemplateObjectDescriptionRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_TemplateObjectDescription(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_TemplateObjectDescription(broker, data)
}

pub unsafe fn TryMakeRef_TerminationException(
    broker: *mut JSHeapBroker,
    object: Handle_TerminationException,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_TerminationException(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_TerminationException(broker, data)
}

pub unsafe fn TryMakeRef_TheHole(
    broker: *mut JSHeapBroker,
    object: Handle_TheHole,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_TheHole(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_TheHole(broker, data)
}

pub unsafe fn TryMakeRef_True(
    broker: *mut JSHeapBroker,
    object: Handle_True,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_True(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_True(broker, data)
}

pub unsafe fn TryMakeRef_Undefined(
    broker: *mut JSHeapBroker,
    object: Handle_Undefined,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_Undefined(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_Undefined(broker, data)
}

pub unsafe fn TryMakeRef_UninitializedHole(
    broker: *mut JSHeapBroker,
    object: Handle_UninitializedHole,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_UninitializedHole(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_UninitializedHole(broker, data)
}

pub unsafe fn TryMakeRef_WasmNull(
    broker: *mut JSHeapBroker,
    object: Handle_WasmNull,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_WasmNull(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_WasmNull(broker, data)
}

pub unsafe fn TryMakeRef_WeakArrayList(
    broker: *mut JSHeapBroker,
    object: Handle_WeakArrayList,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_WeakArrayList(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_WeakArrayList(broker, data)
}

pub unsafe fn TryMakeRef_WeakFixedArray(
    broker: *mut JSHeapBroker,
    object: Handle_WeakFixedArray,
    flags: GetOrCreateDataFlags,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle_Object::new_WeakFixedArray(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Brief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"ObjectData for ".as_ptr() as *const [i8; 16]), &Brief::new_1(object.op_deref().base.base)), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36]), c":".as_ptr() as *const [i8; 2]), 652), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
    }
    TryMakeRefFromData_WeakFixedArray(broker, data)
}

pub unsafe fn MakeRef_Context_Tagged_Context(broker: *mut JSHeapBroker, object: Tagged_Context) -> ContextRef {
    TryMakeRef_Context_Tagged_Context(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError))
        .value()
}

pub unsafe fn MakeRef_FeedbackCell_Tagged_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: Tagged_FeedbackCell,
) -> FeedbackCellRef {
    TryMakeRef_FeedbackCell_Tagged_FeedbackCell(
        broker,
        object,
        GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError),
    )
    .value()
}

pub unsafe fn MakeRef_HeapObject_Tagged_HeapObject(
    broker: *mut JSHeapBroker,
    object: Tagged_HeapObject,
) -> HeapObjectRef {
    TryMakeRef_HeapObject_Tagged_HeapObject(
        broker,
        object,
        GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError),
    )
    .value()
}

pub unsafe fn MakeRef_Map_Tagged_Map(broker: *mut JSHeapBroker, object: Tagged_Map) -> MapRef {
    TryMakeRef_Map_Tagged_Map(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_NativeContext(broker: *mut JSHeapBroker, object: Tagged_NativeContext) -> NativeContextRef {
    TryMakeRef_NativeContext(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_Object_Tagged_Object(broker: *mut JSHeapBroker, object: Tagged_Object) -> ObjectRef {
    TryMakeRef_Object_Tagged_Object(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError))
        .value()
}

pub unsafe fn MakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Tagged_SharedFunctionInfo,
) -> SharedFunctionInfoRef {
    TryMakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(
        broker,
        object,
        GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError),
    )
    .value()
}

pub unsafe fn MakeRef_BytecodeArray(broker: *mut JSHeapBroker, object: Handle_BytecodeArray) -> BytecodeArrayRef {
    TryMakeRef_BytecodeArray(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_Context(broker: *mut JSHeapBroker, object: Handle_Context) -> ContextRef {
    TryMakeRef_Context(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_FeedbackCell(broker: *mut JSHeapBroker, object: Handle_FeedbackCell) -> FeedbackCellRef {
    TryMakeRef_FeedbackCell(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_FixedArray(broker: *mut JSHeapBroker, object: Handle_FixedArray) -> FixedArrayRef {
    TryMakeRef_FixedArray(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_HeapNumber(broker: *mut JSHeapBroker, object: Handle_HeapNumber) -> HeapNumberRef {
    TryMakeRef_HeapNumber(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_HeapObject(broker: *mut JSHeapBroker, object: Handle_HeapObject) -> HeapObjectRef {
    TryMakeRef_HeapObject(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_JSFunction(broker: *mut JSHeapBroker, object: Handle_JSFunction) -> JSFunctionRef {
    TryMakeRef_JSFunction(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_Map(broker: *mut JSHeapBroker, object: Handle_Map) -> MapRef {
    TryMakeRef_Map(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_Object(broker: *mut JSHeapBroker, object: Handle_Object) -> ObjectRef {
    TryMakeRef_Object(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_PropertyCell(broker: *mut JSHeapBroker, object: Handle_PropertyCell) -> PropertyCellRef {
    TryMakeRef_PropertyCell(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRef_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Handle_SharedFunctionInfo,
) -> SharedFunctionInfoRef {
    TryMakeRef_SharedFunctionInfo(broker, object, GetOrCreateDataFlags::new_GetOrCreateDataFlag(kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_BytecodeArray(
    broker: *mut JSHeapBroker,
    object: Tagged_BytecodeArray,
) -> BytecodeArrayRef {
    TryMakeRef_BytecodeArray_Tagged_BytecodeArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ClosureFeedbackCellArray_Tagged_ClosureFeedbackCellArray(
    broker: *mut JSHeapBroker,
    object: Tagged_ClosureFeedbackCellArray,
) -> HeapObjectRef {
    TryMakeRef_ClosureFeedbackCellArray_Tagged_ClosureFeedbackCellArray(
        broker,
        object,
        op_or(kAssumeMemoryFence, kCrashOnError),
    )
    .value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Context(broker: *mut JSHeapBroker, object: Tagged_Context) -> ContextRef {
    TryMakeRef_Context_Tagged_Context(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_DescriptorArray_Tagged_DescriptorArray(
    broker: *mut JSHeapBroker,
    object: Tagged_DescriptorArray,
) -> DescriptorArrayRef {
    TryMakeRef_DescriptorArray_Tagged_DescriptorArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_FeedbackCell_Tagged_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: Tagged_FeedbackCell,
) -> FeedbackCellRef {
    TryMakeRef_FeedbackCell_Tagged_FeedbackCell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_FixedArray_Tagged_FixedArray(
    broker: *mut JSHeapBroker,
    object: Tagged_FixedArray,
) -> FixedArrayRef {
    TryMakeRef_FixedArray_Tagged_FixedArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_FunctionTemplateInfo(
    broker: *mut JSHeapBroker,
    object: Tagged_FunctionTemplateInfo,
) -> FunctionTemplateInfoRef {
    TryMakeRef_FunctionTemplateInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_HeapObject_Tagged_HeapObject(
    broker: *mut JSHeapBroker,
    object: Tagged_HeapObject,
) -> HeapObjectRef {
    TryMakeRef_HeapObject_Tagged_HeapObject(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_InternalizedString_Tagged_InternalizedString(
    broker: *mut JSHeapBroker,
    object: Tagged_InternalizedString,
) -> InternalizedStringRef {
    TryMakeRef_InternalizedString_Tagged_InternalizedString(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .value()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
    broker: *mut JSHeapBroker,
    object: Tagged_JSFunction,
) -> JSFunctionRef {
    TryMakeRef_JSFunction_Tagged_JSFunction(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSGlobalObject(
    broker: *mut JSHeapBroker,
    object: Tagged_JSGlobalObject,
) -> JSGlobalObjectRef {
    TryMakeRef_JSGlobalObject(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSGlobalProxy(
    broker: *mut JSHeapBroker,
    object: Tagged_JSGlobalProxy,
) -> JSGlobalProxyRef {
    TryMakeRef_JSGlobalProxy(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSObject(broker: *mut JSHeapBroker, object: Tagged_JSObject) -> JSObjectRef {
    TryMakeRef_JSObject_Tagged_JSObject(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Map_Tagged_Map(broker: *mut JSHeapBroker, object: Tagged_Map) -> MapRef {
    TryMakeRef_Map_Tagged_Map(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Name_Tagged_Name(broker: *mut JSHeapBroker, object: Tagged_Name) -> NameRef {
    TryMakeRef_Name_Tagged_Name(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_NativeContext(
    broker: *mut JSHeapBroker,
    object: Tagged_NativeContext,
) -> NativeContextRef {
    TryMakeRef_NativeContext(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Object_Tagged_Object(
    broker: *mut JSHeapBroker,
    object: Tagged_Object,
) -> ObjectRef {
    TryMakeRef_Object_Tagged_Object(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_RegExpBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Tagged_RegExpBoilerplateDescription,
) -> RegExpBoilerplateDescriptionRef {
    TryMakeRef_RegExpBoilerplateDescription(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo(
    broker: *mut JSHeapBroker,
    object: Tagged_ScopeInfo,
) -> ScopeInfoRef {
    TryMakeRef_ScopeInfo_Tagged_ScopeInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ScriptContextTable(
    broker: *mut JSHeapBroker,
    object: Tagged_ScriptContextTable,
) -> ScriptContextTableRef {
    TryMakeRef_ScriptContextTable(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_SharedFunctionInfo_Tagged_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Tagged_SharedFunctionInfo,
) -> SharedFunctionInfoRef {
    TryMakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Smi(broker: *mut JSHeapBroker, object: Tagged_Smi) -> ObjectRef {
    TryMakeRef_Smi(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSCallable(
    broker: *mut JSHeapBroker,
    object: Tagged_JSCallable,
) -> JSReceiverRef {
    TryMakeRef_JSCallable(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSPrototype(broker: *mut JSHeapBroker, object: Tagged_JSPrototype) -> ObjectRef {
    TryMakeRef_JSPrototype(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Union_Smi_AllocationSite(
    broker: *mut JSHeapBroker,
    object: Tagged_Union_Smi_AllocationSite,
) -> ObjectRef {
    TryMakeRef_Union_Smi_AllocationSite(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_368b(broker: *mut JSHeapBroker, object: Tagged_accb) -> ObjectRef {
    TryMakeRef_0da7(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_4c7c(broker: *mut JSHeapBroker, object: Tagged_69f1) -> ObjectRef {
    TryMakeRef_3052(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_WeakHomomorphicFixedArray(
    broker: *mut JSHeapBroker,
    object: Tagged_WeakHomomorphicFixedArray,
) -> WeakHomomorphicFixedArrayRef {
    TryMakeRef_WeakHomomorphicFixedArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ArgumentsMarker(
    broker: *mut JSHeapBroker,
    object: Handle_ArgumentsMarker,
) -> HeapObjectRef {
    TryMakeRef_ArgumentsMarker(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ArrayBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Handle_ArrayBoilerplateDescription,
) -> ArrayBoilerplateDescriptionRef {
    TryMakeRef_ArrayBoilerplateDescription(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ArrayList(broker: *mut JSHeapBroker, object: Handle_ArrayList) -> HeapObjectRef {
    TryMakeRef_ArrayList(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_BasicBlockCountersMarker(
    broker: *mut JSHeapBroker,
    object: Handle_BasicBlockCountersMarker,
) -> HeapObjectRef {
    TryMakeRef_BasicBlockCountersMarker(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ByteArray(broker: *mut JSHeapBroker, object: Handle_ByteArray) -> HeapObjectRef {
    TryMakeRef_ByteArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Cell(broker: *mut JSHeapBroker, object: Handle_Cell) -> CellRef {
    TryMakeRef_Cell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ClosureFeedbackCellArray(
    broker: *mut JSHeapBroker,
    object: Handle_ClosureFeedbackCellArray,
) -> HeapObjectRef {
    TryMakeRef_ClosureFeedbackCellArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ContextCell(
    broker: *mut JSHeapBroker,
    object: Handle_ContextCell,
) -> ContextCellRef {
    TryMakeRef_ContextCell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_DescriptorArray(
    broker: *mut JSHeapBroker,
    object: Handle_DescriptorArray,
) -> DescriptorArrayRef {
    TryMakeRef_DescriptorArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_EnumCache(broker: *mut JSHeapBroker, object: Handle_EnumCache) -> HeapObjectRef {
    TryMakeRef_EnumCache(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ExceptionHole(
    broker: *mut JSHeapBroker,
    object: Handle_ExceptionHole,
) -> HeapObjectRef {
    TryMakeRef_ExceptionHole(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_False(broker: *mut JSHeapBroker, object: Handle_False) -> HeapObjectRef {
    TryMakeRef_False(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: Handle_FeedbackCell,
) -> FeedbackCellRef {
    TryMakeRef_FeedbackCell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_FeedbackMetadata(
    broker: *mut JSHeapBroker,
    object: Handle_FeedbackMetadata,
) -> HeapObjectRef {
    TryMakeRef_FeedbackMetadata(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_FixedArray(
    broker: *mut JSHeapBroker,
    object: Handle_FixedArray,
) -> FixedArrayRef {
    TryMakeRef_FixedArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_HashSeedWrapper(
    broker: *mut JSHeapBroker,
    object: Handle_HashSeedWrapper,
) -> HeapObjectRef {
    TryMakeRef_HashSeedWrapper(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_HashTableHole(
    broker: *mut JSHeapBroker,
    object: Handle_HashTableHole,
) -> HeapObjectRef {
    TryMakeRef_HashTableHole(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_HeapNumber(
    broker: *mut JSHeapBroker,
    object: Handle_HeapNumber,
) -> HeapNumberRef {
    TryMakeRef_HeapNumber(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_HeapObject(
    broker: *mut JSHeapBroker,
    object: Handle_HeapObject,
) -> HeapObjectRef {
    TryMakeRef_HeapObject(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_InterceptorInfo(
    broker: *mut JSHeapBroker,
    object: Handle_InterceptorInfo,
) -> HeapObjectRef {
    TryMakeRef_InterceptorInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_InternalizedString(
    broker: *mut JSHeapBroker,
    object: Handle_InternalizedString,
) -> InternalizedStringRef {
    TryMakeRef_InternalizedString(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSFunction(
    broker: *mut JSHeapBroker,
    object: Handle_JSFunction,
) -> JSFunctionRef {
    TryMakeRef_JSFunction(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Map(broker: *mut JSHeapBroker, object: Handle_Map) -> MapRef {
    TryMakeRef_Map(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Name(broker: *mut JSHeapBroker, object: Handle_Name) -> NameRef {
    TryMakeRef_Name(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_NameDictionary(
    broker: *mut JSHeapBroker,
    object: Handle_NameDictionary,
) -> HeapObjectRef {
    TryMakeRef_NameDictionary(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Null(broker: *mut JSHeapBroker, object: Handle_Null) -> HeapObjectRef {
    TryMakeRef_Null(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_NumberDictionary(
    broker: *mut JSHeapBroker,
    object: Handle_NumberDictionary,
) -> HeapObjectRef {
    TryMakeRef_NumberDictionary(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Object(broker: *mut JSHeapBroker, object: Handle_Object) -> ObjectRef {
    TryMakeRef_Object(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ObjectBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Handle_ObjectBoilerplateDescription,
) -> ObjectBoilerplateDescriptionRef {
    TryMakeRef_ObjectBoilerplateDescription(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_OptimizedOut(
    broker: *mut JSHeapBroker,
    object: Handle_OptimizedOut,
) -> HeapObjectRef {
    TryMakeRef_OptimizedOut(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_OrderedHashMap(
    broker: *mut JSHeapBroker,
    object: Handle_OrderedHashMap,
) -> HeapObjectRef {
    TryMakeRef_OrderedHashMap(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_OrderedHashSet(
    broker: *mut JSHeapBroker,
    object: Handle_OrderedHashSet,
) -> HeapObjectRef {
    TryMakeRef_OrderedHashSet(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_OrderedNameDictionary(
    broker: *mut JSHeapBroker,
    object: Handle_OrderedNameDictionary,
) -> HeapObjectRef {
    TryMakeRef_OrderedNameDictionary(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_PromiseHole(
    broker: *mut JSHeapBroker,
    object: Handle_PromiseHole,
) -> HeapObjectRef {
    TryMakeRef_PromiseHole(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_PropertyArray(
    broker: *mut JSHeapBroker,
    object: Handle_PropertyArray,
) -> HeapObjectRef {
    TryMakeRef_PropertyArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_PropertyCell(
    broker: *mut JSHeapBroker,
    object: Handle_PropertyCell,
) -> PropertyCellRef {
    TryMakeRef_PropertyCell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_PropertyCellHole(
    broker: *mut JSHeapBroker,
    object: Handle_PropertyCellHole,
) -> HeapObjectRef {
    TryMakeRef_PropertyCellHole(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_RegisteredSymbolTable(
    broker: *mut JSHeapBroker,
    object: Handle_RegisteredSymbolTable,
) -> HeapObjectRef {
    TryMakeRef_RegisteredSymbolTable(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_ScopeInfo(broker: *mut JSHeapBroker, object: Handle_ScopeInfo) -> ScopeInfoRef {
    TryMakeRef_ScopeInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_SelfReferenceMarker(
    broker: *mut JSHeapBroker,
    object: Handle_SelfReferenceMarker,
) -> HeapObjectRef {
    TryMakeRef_SelfReferenceMarker(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Handle_SharedFunctionInfo,
) -> SharedFunctionInfoRef {
    TryMakeRef_SharedFunctionInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_StaleRegister(
    broker: *mut JSHeapBroker,
    object: Handle_StaleRegister,
) -> HeapObjectRef {
    TryMakeRef_StaleRegister(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_String_(broker: *mut JSHeapBroker, object: Handle_String_) -> StringRef {
    TryMakeRef_String_(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_SwissNameDictionary(
    broker: *mut JSHeapBroker,
    object: Handle_SwissNameDictionary,
) -> HeapObjectRef {
    TryMakeRef_SwissNameDictionary(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Symbol(broker: *mut JSHeapBroker, object: Handle_Symbol) -> SymbolRef {
    TryMakeRef_Symbol(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_TdzHole(broker: *mut JSHeapBroker, object: Handle_TdzHole) -> HeapObjectRef {
    TryMakeRef_TdzHole(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_TemplateObjectDescription(
    broker: *mut JSHeapBroker,
    object: Handle_TemplateObjectDescription,
) -> TemplateObjectDescriptionRef {
    TryMakeRef_TemplateObjectDescription(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_TerminationException(
    broker: *mut JSHeapBroker,
    object: Handle_TerminationException,
) -> HeapObjectRef {
    TryMakeRef_TerminationException(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_TheHole(broker: *mut JSHeapBroker, object: Handle_TheHole) -> HeapObjectRef {
    TryMakeRef_TheHole(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_True(broker: *mut JSHeapBroker, object: Handle_True) -> HeapObjectRef {
    TryMakeRef_True(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_Undefined(broker: *mut JSHeapBroker, object: Handle_Undefined) -> HeapObjectRef {
    TryMakeRef_Undefined(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_UninitializedHole(
    broker: *mut JSHeapBroker,
    object: Handle_UninitializedHole,
) -> HeapObjectRef {
    TryMakeRef_UninitializedHole(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_WasmNull(broker: *mut JSHeapBroker, object: Handle_WasmNull) -> HeapObjectRef {
    TryMakeRef_WasmNull(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_WeakArrayList(
    broker: *mut JSHeapBroker,
    object: Handle_WeakArrayList,
) -> HeapObjectRef {
    TryMakeRef_WeakArrayList(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

pub unsafe fn MakeRefAssumeMemoryFence_WeakFixedArray(
    broker: *mut JSHeapBroker,
    object: Handle_WeakFixedArray,
) -> HeapObjectRef {
    TryMakeRef_WeakFixedArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).value()
}

impl JSHeapBroker {
    #[inline]
    pub unsafe fn BigInt64Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).BigInt64Array_string_.to_bool() {
            Self::InitBigInt64Array_string(this);
        }
        (*this).BigInt64Array_string_.value()
    }

    #[inline]
    pub unsafe fn BigUint64Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).BigUint64Array_string_.to_bool() {
            Self::InitBigUint64Array_string(this);
        }
        (*this).BigUint64Array_string_.value()
    }

    #[inline]
    pub unsafe fn Float16Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Float16Array_string_.to_bool() {
            Self::InitFloat16Array_string(this);
        }
        (*this).Float16Array_string_.value()
    }

    #[inline]
    pub unsafe fn Float32Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Float32Array_string_.to_bool() {
            Self::InitFloat32Array_string(this);
        }
        (*this).Float32Array_string_.value()
    }

    #[inline]
    pub unsafe fn Float64Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Float64Array_string_.to_bool() {
            Self::InitFloat64Array_string(this);
        }
        (*this).Float64Array_string_.value()
    }

    #[inline]
    pub unsafe fn Int16Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Int16Array_string_.to_bool() {
            Self::InitInt16Array_string(this);
        }
        (*this).Int16Array_string_.value()
    }

    #[inline]
    pub unsafe fn Int32Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Int32Array_string_.to_bool() {
            Self::InitInt32Array_string(this);
        }
        (*this).Int32Array_string_.value()
    }

    #[inline]
    pub unsafe fn Int8Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Int8Array_string_.to_bool() {
            Self::InitInt8Array_string(this);
        }
        (*this).Int8Array_string_.value()
    }

    #[inline]
    pub unsafe fn NaN_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).NaN_string_.to_bool() {
            Self::InitNaN_string(this);
        }
        (*this).NaN_string_.value()
    }

    #[inline]
    pub unsafe fn Uint16Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Uint16Array_string_.to_bool() {
            Self::InitUint16Array_string(this);
        }
        (*this).Uint16Array_string_.value()
    }

    #[inline]
    pub unsafe fn Uint32Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Uint32Array_string_.to_bool() {
            Self::InitUint32Array_string(this);
        }
        (*this).Uint32Array_string_.value()
    }

    #[inline]
    pub unsafe fn Uint8Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Uint8Array_string_.to_bool() {
            Self::InitUint8Array_string(this);
        }
        (*this).Uint8Array_string_.value()
    }

    #[inline]
    pub unsafe fn Uint8ClampedArray_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Uint8ClampedArray_string_.to_bool() {
            Self::InitUint8ClampedArray_string(this);
        }
        (*this).Uint8ClampedArray_string_.value()
    }

    #[inline]
    pub unsafe fn async_resume_task_map(this: *mut Self) -> MapRef {
        if !(*this).async_resume_task_map_.to_bool() {
            Self::InitAsyncResumeTaskMap(this);
        }
        (*this).async_resume_task_map_.value()
    }

    #[inline]
    pub unsafe fn bigint_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).bigint_string_.to_bool() {
            Self::Initbigint_string(this);
        }
        (*this).bigint_string_.value()
    }

    #[inline]
    pub unsafe fn boolean_map(this: *mut Self) -> MapRef {
        if !(*this).boolean_map_.to_bool() {
            Self::InitBooleanMap(this);
        }
        (*this).boolean_map_.value()
    }

    #[inline]
    pub unsafe fn boolean_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).boolean_string_.to_bool() {
            Self::Initboolean_string(this);
        }
        (*this).boolean_string_.value()
    }

    #[inline]
    pub unsafe fn done_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).done_string_.to_bool() {
            Self::Initdone_string(this);
        }
        (*this).done_string_.value()
    }

    #[inline]
    pub unsafe fn eight_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).eight_string_.to_bool() {
            Self::Initeight_string(this);
        }
        (*this).eight_string_.value()
    }

    #[inline]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> FixedArrayRef {
        if !(*this).empty_fixed_array_.to_bool() {
            Self::InitEmptyFixedArray(this);
        }
        (*this).empty_fixed_array_.value()
    }

    #[inline]
    pub unsafe fn empty_function_scope_info(this: *mut Self) -> ScopeInfoRef {
        if !(*this).empty_function_scope_info_.to_bool() {
            Self::InitEmptyFunctionScopeInfo(this);
        }
        (*this).empty_function_scope_info_.value()
    }

    #[inline]
    pub unsafe fn empty_property_array(this: *mut Self) -> HeapObjectRef {
        if !(*this).empty_property_array_.to_bool() {
            Self::InitEmptyPropertyArray(this);
        }
        (*this).empty_property_array_.value()
    }

    #[inline]
    pub unsafe fn empty_scope_info(this: *mut Self) -> ScopeInfoRef {
        if !(*this).empty_scope_info_.to_bool() {
            Self::InitEmptyScopeInfo(this);
        }
        (*this).empty_scope_info_.value()
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary(this: *mut Self) -> HeapObjectRef {
        if !(*this).empty_slow_element_dictionary_.to_bool() {
            Self::InitEmptySlowElementDictionary(this);
        }
        (*this).empty_slow_element_dictionary_.value()
    }

    #[inline]
    pub unsafe fn empty_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).empty_string_.to_bool() {
            Self::Initempty_string(this);
        }
        (*this).empty_string_.value()
    }

    #[inline]
    pub unsafe fn exec_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).exec_string_.to_bool() {
            Self::Initexec_string(this);
        }
        (*this).exec_string_.value()
    }

    #[inline]
    pub unsafe fn false_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).false_string_.to_bool() {
            Self::Initfalse_string(this);
        }
        (*this).false_string_.value()
    }

    #[inline]
    pub unsafe fn false_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).false_value_.to_bool() {
            Self::InitFalseValue(this);
        }
        (*this).false_value_.value()
    }

    #[inline]
    pub unsafe fn five_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).five_string_.to_bool() {
            Self::Initfive_string(this);
        }
        (*this).five_string_.value()
    }

    #[inline]
    pub unsafe fn fixed_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_array_map_.to_bool() {
            Self::InitFixedArrayMap(this);
        }
        (*this).fixed_array_map_.value()
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_cow_array_map_.to_bool() {
            Self::InitFixedCOWArrayMap(this);
        }
        (*this).fixed_cow_array_map_.value()
    }

    #[inline]
    pub unsafe fn fixed_double_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_double_array_map_.to_bool() {
            Self::InitFixedDoubleArrayMap(this);
        }
        (*this).fixed_double_array_map_.value()
    }

    #[inline]
    pub unsafe fn four_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).four_string_.to_bool() {
            Self::Initfour_string(this);
        }
        (*this).four_string_.value()
    }

    #[inline]
    pub unsafe fn function_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).function_string_.to_bool() {
            Self::Initfunction_string(this);
        }
        (*this).function_string_.value()
    }

    #[inline]
    pub unsafe fn get_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).get_string_.to_bool() {
            Self::Initget_string(this);
        }
        (*this).get_string_.value()
    }

    #[inline]
    pub unsafe fn has_instance_symbol(this: *mut Self) -> SymbolRef {
        if !(*this).has_instance_symbol_.to_bool() {
            Self::Inithas_instance_symbol(this);
        }
        (*this).has_instance_symbol_.value()
    }

    #[inline]
    pub unsafe fn heap_number_map(this: *mut Self) -> MapRef {
        if !(*this).heap_number_map_.to_bool() {
            Self::InitHeapNumberMap(this);
        }
        (*this).heap_number_map_.value()
    }

    #[inline]
    pub unsafe fn infinity_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).infinity_value_.to_bool() {
            Self::InitInfinityValue(this);
        }
        (*this).infinity_value_.value()
    }

    #[inline]
    pub unsafe fn iterator_symbol(this: *mut Self) -> SymbolRef {
        if !(*this).iterator_symbol_.to_bool() {
            Self::Inititerator_symbol(this);
        }
        (*this).iterator_symbol_.value()
    }

    #[inline]
    pub unsafe fn length_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).length_string_.to_bool() {
            Self::Initlength_string(this);
        }
        (*this).length_string_.value()
    }

    #[inline]
    pub unsafe fn many_closures_cell_map(this: *mut Self) -> MapRef {
        if !(*this).many_closures_cell_map_.to_bool() {
            Self::InitManyClosuresCellMap(this);
        }
        (*this).many_closures_cell_map_.value()
    }

    #[inline]
    pub unsafe fn minus_infinity_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).minus_infinity_value_.to_bool() {
            Self::InitMinusInfinityValue(this);
        }
        (*this).minus_infinity_value_.value()
    }

    #[inline]
    pub unsafe fn name_dictionary_map(this: *mut Self) -> MapRef {
        if !(*this).name_dictionary_map_.to_bool() {
            Self::InitNameDictionaryMap(this);
        }
        (*this).name_dictionary_map_.value()
    }

    #[inline]
    pub unsafe fn name_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).name_string_.to_bool() {
            Self::Initname_string(this);
        }
        (*this).name_string_.value()
    }

    #[inline]
    pub unsafe fn nan_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).nan_value_.to_bool() {
            Self::InitNanValue(this);
        }
        (*this).nan_value_.value()
    }

    #[inline]
    pub unsafe fn next_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).next_string_.to_bool() {
            Self::Initnext_string(this);
        }
        (*this).next_string_.value()
    }

    #[inline]
    pub unsafe fn nine_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).nine_string_.to_bool() {
            Self::Initnine_string(this);
        }
        (*this).nine_string_.value()
    }

    #[inline]
    pub unsafe fn null_map(this: *mut Self) -> MapRef {
        if !(*this).null_map_.to_bool() {
            Self::InitNullMap(this);
        }
        (*this).null_map_.value()
    }

    #[inline]
    pub unsafe fn null_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).null_string_.to_bool() {
            Self::Initnull_string(this);
        }
        (*this).null_string_.value()
    }

    #[inline]
    pub unsafe fn null_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).null_value_.to_bool() {
            Self::InitNullValue(this);
        }
        (*this).null_value_.value()
    }

    #[inline]
    pub unsafe fn number_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).number_string_.to_bool() {
            Self::Initnumber_string(this);
        }
        (*this).number_string_.value()
    }

    #[inline]
    pub unsafe fn object_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).object_string_.to_bool() {
            Self::Initobject_string(this);
        }
        (*this).object_string_.value()
    }

    #[inline]
    pub unsafe fn one_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).one_string_.to_bool() {
            Self::Initone_string(this);
        }
        (*this).one_string_.value()
    }

    #[inline]
    pub unsafe fn property_array_map(this: *mut Self) -> MapRef {
        if !(*this).property_array_map_.to_bool() {
            Self::InitPropertyArrayMap(this);
        }
        (*this).property_array_map_.value()
    }

    #[inline]
    pub unsafe fn prototype_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).prototype_string_.to_bool() {
            Self::Initprototype_string(this);
        }
        (*this).prototype_string_.value()
    }

    #[inline]
    pub unsafe fn set_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).set_string_.to_bool() {
            Self::Initset_string(this);
        }
        (*this).set_string_.value()
    }

    #[inline]
    pub unsafe fn seven_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).seven_string_.to_bool() {
            Self::Initseven_string(this);
        }
        (*this).seven_string_.value()
    }

    #[inline]
    pub unsafe fn six_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).six_string_.to_bool() {
            Self::Initsix_string(this);
        }
        (*this).six_string_.value()
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map(this: *mut Self) -> MapRef {
        if !(*this).sloppy_arguments_elements_map_.to_bool() {
            Self::InitSloppyArgumentsElementsMap(this);
        }
        (*this).sloppy_arguments_elements_map_.value()
    }

    #[inline]
    pub unsafe fn string_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).string_string_.to_bool() {
            Self::Initstring_string(this);
        }
        (*this).string_string_.value()
    }

    #[inline]
    pub unsafe fn symbol_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).symbol_string_.to_bool() {
            Self::Initsymbol_string(this);
        }
        (*this).symbol_string_.value()
    }

    #[inline]
    pub unsafe fn the_hole_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).the_hole_value_.to_bool() {
            Self::InitTheHoleValue(this);
        }
        (*this).the_hole_value_.value()
    }

    #[inline]
    pub unsafe fn then_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).then_string_.to_bool() {
            Self::Initthen_string(this);
        }
        (*this).then_string_.value()
    }

    #[inline]
    pub unsafe fn three_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).three_string_.to_bool() {
            Self::Initthree_string(this);
        }
        (*this).three_string_.value()
    }

    #[inline]
    pub unsafe fn true_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).true_string_.to_bool() {
            Self::Inittrue_string(this);
        }
        (*this).true_string_.value()
    }

    #[inline]
    pub unsafe fn true_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).true_value_.to_bool() {
            Self::InitTrueValue(this);
        }
        (*this).true_value_.value()
    }

    #[inline]
    pub unsafe fn two_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).two_string_.to_bool() {
            Self::Inittwo_string(this);
        }
        (*this).two_string_.value()
    }

    #[inline]
    pub unsafe fn undefined_map(this: *mut Self) -> MapRef {
        if !(*this).undefined_map_.to_bool() {
            Self::InitUndefinedMap(this);
        }
        (*this).undefined_map_.value()
    }

    #[inline]
    pub unsafe fn undefined_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).undefined_string_.to_bool() {
            Self::Initundefined_string(this);
        }
        (*this).undefined_string_.value()
    }

    #[inline]
    pub unsafe fn undefined_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).undefined_value_.to_bool() {
            Self::InitUndefinedValue(this);
        }
        (*this).undefined_value_.value()
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map(this: *mut Self) -> MapRef {
        if !(*this).uninitialized_heap_number_map_.to_bool() {
            Self::InitUninitializedHeapNumberMap(this);
        }
        (*this).uninitialized_heap_number_map_.value()
    }

    #[inline]
    pub unsafe fn uninitialized_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).uninitialized_value_.to_bool() {
            Self::InitUninitializedValue(this);
        }
        (*this).uninitialized_value_.value()
    }

    #[inline]
    pub unsafe fn value_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).value_string_.to_bool() {
            Self::Initvalue_string(this);
        }
        (*this).value_string_.value()
    }

    #[inline]
    pub unsafe fn zero_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).zero_string_.to_bool() {
            Self::Initzero_string(this);
        }
        (*this).zero_string_.value()
    }
}
